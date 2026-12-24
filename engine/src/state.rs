// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app's state (docs/api.md, "The app's state"): one snapshot that every
//! screen draws, kept in one place for every engine.
//!
//! The [`Keeper`] reads the engine's own answers (group.snapshot,
//! devices.list, devices.view, engine.status, away.status, group.notices)
//! whenever the engine says something changed, settles them by the rules of
//! the app scenario (docs/scenario.md) and sends `state_changed` only when
//! the result differs from the last one sent:
//!
//! - a device shows offline once every way to it has been gone for
//!   [`Timing::offline`]; online at once;
//! - a device that stops being a hub shows so after [`Timing::hub`], unless
//!   an action stopped it or it left;
//! - a change of the internet connection shows once it lasts
//!   [`Timing::internet`]; turning it on or off shows at once;
//! - changes closer than [`Timing::merge`] make one revision.
//!
//! An action that needs another device's answer (the scenario's "Actions
//! that wait") is an intent: it shows in `pending` from the moment it is
//! asked until its outcome shows in the state, or until
//! [`Timing::pending`], when it ends with a notice. Cancelling one sends
//! its reverse once the device answered, and nothing when it did not.
//! Nothing here changes the protocol between devices.
//!
//! [`Stateful`] puts a keeper in front of an engine whose events reach one
//! app (ffi, the fake); the service keeps one keeper for all its clients.

use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Weak};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use cbb_api::v1::{self as api, request::Op, response::Result as R};
use prost::Message as _;

use crate::error;
use crate::{Answer, Engine, Events};

/// What the keeper waits for; the defaults are the scenario's.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    /// A device shows offline after this long without a way to it.
    pub offline: Duration,
    /// A change of the internet connection shows after it lasts this long.
    pub internet: Duration,
    /// A device that stops being a hub by itself shows so after this long.
    pub hub: Duration,
    /// Changes closer than this make one revision.
    pub merge: Duration,
    /// A pending action ends with a notice after this long: the lifetime
    /// of a command.
    pub pending: Duration,
}

impl Default for Timing {
    fn default() -> Timing {
        Timing {
            offline: Duration::from_secs(5),
            internet: Duration::from_secs(1),
            hub: Duration::from_secs(2),
            merge: Duration::from_millis(100),
            pending: Duration::from_secs(30),
        }
    }
}

/// Reads the engine: the operations the state is made of, and the reverse
/// of a cancelled action.
pub type Read = Arc<dyn Fn(Op) -> Answer + Send + Sync>;

/// Tells the keeper that something it shows may have changed.
pub type Poke = Arc<dyn Fn() + Send + Sync>;

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// A new epoch: random enough that a client tells two runs apart.
fn new_epoch(old: u64) -> u64 {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u64(old);
    h.write_u128(SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
    h.finish().max(1)
}

/// When an intent's outcome shows in the state.
#[derive(Clone, Debug, PartialEq)]
enum Outcome {
    Hub(bool),
    Admin(bool),
    Frozen(bool),
    Name(String),
    Gone,
    /// The answer is the outcome: the state shows nothing of it.
    Answer,
}

/// The name a device is shown by: the one the main device gave it, else
/// its own (an engine on the core 0.6 renames the device itself).
fn shown_name(d: &api::Device) -> &str {
    if d.display_name.is_empty() { &d.name } else { &d.display_name }
}

impl Outcome {
    /// The device as the state shows it has the outcome.
    fn shown(&self, d: Option<&api::Device>) -> bool {
        match (self, d) {
            (Outcome::Gone, d) => d.is_none(),
            (Outcome::Answer, _) => true,
            (_, None) => false,
            (Outcome::Hub(on), Some(d)) => (d.relay || d.hub_rank > 0) == *on,
            (Outcome::Admin(on), Some(d)) => d.admin == *on,
            (Outcome::Frozen(on), Some(d)) => d.frozen == *on,
            (Outcome::Name(n), Some(d)) => shown_name(d) == n,
        }
    }

    /// Shows the device as it was before the action: while it is being
    /// cancelled, the screen keeps what was (DC21).
    fn undo(&self, d: &mut api::Device) {
        match self {
            Outcome::Hub(on) => {
                d.relay = !on;
                if *on {
                    d.hub_rank = 0;
                }
            }
            Outcome::Admin(on) => d.admin = !on,
            Outcome::Frozen(on) => d.frozen = !on,
            Outcome::Name(_) | Outcome::Gone | Outcome::Answer => {}
        }
    }
}

/// What an operation is as an intent: its name, device, outcome and
/// reverse.
struct Spec {
    action: &'static str,
    device: Vec<u8>,
    outcome: Outcome,
    reverse: Option<Op>,
    /// Shows at once, and goes back when refused: mute and unmute
    /// (HM11, DC2, DC3).
    shown_at_once: Option<bool>,
}

/// The operation as an intent, or None for one that does not wait for
/// another device.
fn spec(op: &Op, state: &api::AppState) -> Option<Spec> {
    let root = state.devices.iter().any(|d| d.self_ && d.root);
    // Another device the state knows: this one, or one the state has not
    // shown yet, waits for nobody.
    let other = |device: &[u8]| !device.is_empty() && state.devices.iter().any(|d| d.id == device && !d.self_);
    let s = |action, device: &[u8], outcome, reverse| Spec {
        action,
        device: device.to_vec(),
        outcome,
        reverse,
        shown_at_once: None,
    };
    match op {
        Op::AwayServe(a) if other(&a.device) => {
            if !a.on {
                let back = api::AwayServe { device: a.device.clone(), on: true, ..Default::default() };
                Some(s("stop_hub", &a.device, Outcome::Hub(false), Some(Op::AwayServe(back))))
            } else if a.keep {
                // How the hub hid its tunnel before is in the state when it
                // is the hub this device goes through: the reverse sets that
                // again (DC20). Of another hub the state does not know it.
                let before = state
                    .internet
                    .as_ref()
                    .filter(|i| i.hub.as_ref().is_some_and(|h| h.id == a.device))
                    .map(|i| (i.obfuscated, i.vless));
                let back = before.map(|(obfuscated, vless)| {
                    Op::AwayServe(api::AwayServe {
                        device: a.device.clone(),
                        on: true,
                        keep: true,
                        obfuscate_on: obfuscated,
                        obfuscate_off: !obfuscated,
                        vless_on: vless,
                        vless_off: !vless,
                        ..Default::default()
                    })
                });
                Some(s("strict_networks", &a.device, Outcome::Answer, back))
            } else {
                let back = api::AwayServe { device: a.device.clone(), on: false, force: true, ..Default::default() };
                Some(s("make_hub", &a.device, Outcome::Hub(true), Some(Op::AwayServe(back))))
            }
        }
        Op::AdminsMake(a) => {
            let back = Op::AdminsTake(api::AdminsTake { device: a.device.clone() });
            Some(s("make_admin", &a.device, Outcome::Admin(true), Some(back)))
        }
        Op::AdminsTake(a) => {
            let back = Op::AdminsMake(api::AdminsMake { device: a.device.clone() });
            Some(s("take_admin", &a.device, Outcome::Admin(false), Some(back)))
        }
        Op::AdminsFreeze(a) => {
            // Only the main device thaws (DC10).
            let back = root.then(|| Op::AdminsThaw(api::AdminsThaw { device: a.device.clone() }));
            Some(s("freeze", &a.device, Outcome::Frozen(true), back))
        }
        Op::AdminsThaw(a) => {
            let back = Op::AdminsFreeze(api::AdminsFreeze { device: a.device.clone() });
            Some(s("thaw", &a.device, Outcome::Frozen(false), Some(back)))
        }
        Op::DevicesDisplayName(r) if other(&r.device) => {
            let before = state.devices.iter().find(|d| d.id == r.device).map(|d| shown_name(d).to_string());
            let back =
                before.map(|name| Op::DevicesDisplayName(api::DevicesDisplayName { device: r.device.clone(), name }));
            Some(s("rename", &r.device, Outcome::Name(r.name.clone()), back))
        }
        Op::MembersRemove(m) => Some(s("remove", &m.device, Outcome::Gone, None)),
        // A command to this device itself waits for no other.
        Op::CommandSend(c) if other(&c.device) => {
            use api::command_send::Command as C;
            match c.command.as_ref()? {
                C::Paste(_) => Some(s("paste", &c.device, Outcome::Answer, None)),
                C::Action(_) => Some(s("action", &c.device, Outcome::Answer, None)),
                C::Mute(_) => Some(Spec { shown_at_once: Some(true), ..s("mute", &c.device, Outcome::Answer, None) }),
                C::Unmute(_) => {
                    Some(Spec { shown_at_once: Some(false), ..s("unmute", &c.device, Outcome::Answer, None) })
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// An intent in progress.
struct Intent {
    id: String,
    action: &'static str,
    device: Vec<u8>,
    since_ms: u64,
    until: Instant,
    until_ms: u64,
    stage: api::pending::Stage,
    outcome: Outcome,
    reverse: Option<Op>,
    shown_at_once: Option<bool>,
    /// The person cancelled it.
    cancelled: bool,
    /// What sends its reverse.
    send: Option<Read>,
    /// The device answered and did it.
    answered: bool,
}

impl Intent {
    fn pending(&self) -> api::Pending {
        api::Pending {
            id: self.id.clone(),
            action: self.action.into(),
            device: self.device.clone(),
            since_ms: self.since_ms,
            until_ms: self.until_ms,
            stage: self.stage as i32,
            can_cancel: self.reverse.is_some() && !self.cancelled,
        }
    }
}

/// What the engine said, before the keeper settles it.
#[derive(Default)]
struct Raw {
    status: Option<api::EngineStatusResult>,
    group: Option<api::GroupSnapshotResult>,
    devices: Vec<api::Device>,
    view: Option<api::DevicesViewResult>,
    internet: Option<api::Away>,
    notices: Vec<api::Notice>,
}

#[derive(Default)]
struct St {
    epoch: u64,
    revision: u64,
    /// The last state sent, with its revision.
    last: api::AppState,
    dirty: bool,
    sent_at: Option<Instant>,
    closed: bool,
    abilities: api::HostAbilities,
    /// Until when the person's entry counts (host.entered).
    entered_until_ms: u64,
    intents: Vec<Intent>,
    next_intent: u64,
    /// The keeper's own notices: the outcomes of actions and the root's
    /// change.
    notices: Vec<api::Notice>,
    /// Devices shown online whose last way went, and when it went.
    lost: BTreeMap<Vec<u8>, Instant>,
    /// Devices shown as hubs that stopped by themselves, and when.
    unhubbed: BTreeMap<Vec<u8>, Instant>,
    /// The internet as shown, and a change of it waiting to last.
    internet: Option<api::Away>,
    internet_next: Option<(Option<api::Away>, Instant)>,
    /// The main device and its generation the last state showed.
    root: Option<(Vec<u8>, u64)>,
}

impl St {
    /// The next moment a rule's time runs out.
    fn next_due(&self, t: &Timing) -> Option<Instant> {
        let lost = self.lost.values().map(|&at| at + t.offline);
        let hubs = self.unhubbed.values().map(|&at| at + t.hub);
        let internet = self.internet_next.iter().map(|&(_, at)| at + t.internet);
        let intents = self.intents.iter().map(|i| i.until);
        lost.chain(hubs).chain(internet).chain(intents).min()
    }
}

/// Keeps the app's state for one engine and sends its revisions.
pub struct Keeper {
    read: Read,
    publish: Events,
    timing: Timing,
    st: Mutex<St>,
    cv: Condvar,
}

impl Keeper {
    /// A keeper that reads with `read` and sends each new revision to
    /// `publish` as `state_changed`; its thread ends with [`Keeper::close`].
    pub fn new(read: Read, publish: Events, timing: Timing) -> Arc<Keeper> {
        let epoch = new_epoch(0);
        let k = Arc::new(Keeper {
            read,
            publish,
            timing,
            st: Mutex::new(St { epoch, dirty: true, ..Default::default() }),
            cv: Condvar::new(),
        });
        let weak = Arc::downgrade(&k);
        let spawned = std::thread::Builder::new().name("cbb-state".into()).spawn(move || run(&weak));
        if spawned.is_err() {
            // Without its thread the keeper still answers state.get with
            // what it reads then.
            k.lock().closed = true;
        }
        k
    }

    fn lock(&self) -> MutexGuard<'_, St> {
        self.st.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Something the state shows may have changed.
    pub fn poke(&self) {
        self.lock().dirty = true;
        self.cv.notify_all();
    }

    /// A poke for the engine to call.
    pub fn poker(self: &Arc<Keeper>) -> Poke {
        let weak = Arc::downgrade(self);
        Arc::new(move || {
            if let Some(k) = weak.upgrade() {
                k.poke();
            }
        })
    }

    /// Stops the keeper's thread; it sends no more revisions.
    pub fn close(&self) {
        self.lock().closed = true;
        self.cv.notify_all();
    }

    /// The state now, settled and with its revision.
    pub fn state(&self) -> api::AppState {
        let raw = self.read_raw();
        let mut st = self.lock();
        self.settle(&mut st, raw, Instant::now());
        st.last.clone()
    }

    /// Answers the keeper's own operations; None for any other. A cancel
    /// sends its reverse with the keeper's reader; [`Keeper::cancel`]
    /// takes another.
    pub fn answer(self: &Arc<Keeper>, op: &Op) -> Option<Answer> {
        Some(match op {
            Op::StateWatch(_) | Op::StateGet(_) => Ok(R::State(self.state())),
            Op::IntentCancel(c) => self.cancel(&c.id, self.read.clone()),
            Op::HostAbilities(a) => {
                self.lock().abilities = *a;
                self.poke();
                Ok(R::Done(api::Done {}))
            }
            Op::HostEntered(e) => {
                self.lock().entered_until_ms = e.until_ms;
                self.poke();
                Ok(R::Done(api::Done {}))
            }
            Op::GroupDismiss(d) if d.id.starts_with(OWN_NOTICE) => {
                self.lock().notices.retain(|n| n.id != d.id);
                self.poke();
                Ok(R::Done(api::Done {}))
            }
            _ => return None,
        })
    }

    /// Runs `op` with `run`: as an intent when it waits for another
    /// device, else as it is, and then looks at the state again.
    pub fn run(self: &Arc<Keeper>, op: Op, run: impl FnOnce(Op) -> Answer) -> Answer {
        if matches!(op, Op::GroupRootChangeSeen(_)) {
            self.lock().notices.retain(|n| !n.id.starts_with(ROOT_NOTICE));
        }
        let spec = {
            let st = self.lock();
            spec(&op, &st.last)
        };
        let Some(spec) = spec else {
            let answer = run(op);
            self.poke();
            return answer;
        };
        let id = self.start(spec)?;
        let answer = run(op).and_then(refused_command);
        self.answered(&id, answer.as_ref().err());
        if answer.is_ok() {
            self.end_if_shown(&id);
        }
        answer
    }

    /// Ends the intent `id` at once when the engine shows its outcome
    /// already, as a change this device writes itself: the next action
    /// on the device need not wait for the next revision (DC15).
    fn end_if_shown(&self, id: &str) {
        let want = {
            let st = self.lock();
            st.intents
                .iter()
                .find(|i| i.id == id && i.answered && !i.cancelled)
                .map(|i| (i.device.clone(), i.outcome.clone()))
        };
        let Some((device, outcome)) = want else { return };
        let devices = match outcome {
            // A hub that stops shows through the hold of the next revision.
            Outcome::Hub(false) => return,
            Outcome::Answer => Vec::new(),
            _ => match (self.read)(Op::DevicesList(api::DevicesList { offline: true })) {
                Ok(R::DevicesList(l)) => l.devices,
                _ => return,
            },
        };
        if !outcome.shown(devices.iter().find(|d| d.id == device)) {
            return;
        }
        let mut st = self.lock();
        st.intents.retain(|i| !(i.id == id && i.answered && !i.cancelled));
        st.dirty = true;
        self.cv.notify_all();
    }

    /// Starts an intent; refused while another waits on the device (DC15).
    fn start(&self, spec: Spec) -> Result<String, api::Error> {
        let mut st = self.lock();
        if st.intents.iter().any(|i| i.device == spec.device) {
            return Err(error::refused("intent/waiting", "Another action on this device is waiting."));
        }
        st.next_intent += 1;
        let id = format!("i{}", st.next_intent);
        let since_ms = now_ms();
        st.intents.push(Intent {
            id: id.clone(),
            action: spec.action,
            device: spec.device,
            since_ms,
            until: Instant::now() + self.timing.pending,
            until_ms: since_ms + self.timing.pending.as_millis() as u64,
            stage: api::pending::Stage::Sent,
            outcome: spec.outcome,
            reverse: spec.reverse,
            shown_at_once: spec.shown_at_once,
            cancelled: false,
            send: None,
            answered: false,
        });
        st.dirty = true;
        self.cv.notify_all();
        Ok(id)
    }

    /// The device answered the intent `id`: did it, or refused with `err`.
    fn answered(self: &Arc<Keeper>, id: &str, err: Option<&api::Error>) {
        let mut st = self.lock();
        let Some(i) = st.intents.iter().position(|i| i.id == id) else { return };
        match err {
            Some(e) => {
                let it = st.intents.remove(i);
                // A cancelled action that was not done needs nothing more.
                if !it.cancelled {
                    let args = [("action", it.action.to_string()), ("code", e.code.clone())];
                    push_notice(&mut st, &it, "action_refused", &args);
                }
            }
            None => {
                st.intents[i].answered = true;
                if st.intents[i].cancelled {
                    let reverse = self.begin_reverse(&mut st.intents[i]);
                    drop(st);
                    self.send_reverse(id, reverse);
                    self.poke();
                    return;
                }
                st.intents[i].stage = api::pending::Stage::WaitingDevice;
            }
        }
        st.dirty = true;
        self.cv.notify_all();
    }

    /// The reverse a cancel of the intent `id` would send, for the
    /// service's gate to confirm before the cancel.
    pub fn reverse_of(&self, id: &str) -> Option<Op> {
        self.lock().intents.iter().find(|i| i.id == id && !i.cancelled).and_then(|i| i.reverse.clone())
    }

    /// Cancels the intent `id` (DC20): its reverse goes with `send` once
    /// the device answered. The service sends it as the caller that
    /// cancelled, through the same gate as any change.
    pub fn cancel(self: &Arc<Keeper>, id: &str, send: Read) -> Answer {
        let mut st = self.lock();
        let it = st.intents.iter_mut().find(|i| i.id == id);
        let it = it.ok_or_else(|| error::refused("intent/unknown", "That action is not waiting any more."))?;
        if it.reverse.is_none() || it.cancelled {
            return Err(error::refused("intent/no_cancel", "This action cannot be cancelled."));
        }
        it.cancelled = true;
        it.stage = api::pending::Stage::Cancelling;
        it.send = Some(send);
        let reverse = if it.answered { self.begin_reverse(it) } else { None };
        drop(st);
        self.send_reverse(id, reverse);
        self.poke();
        Ok(R::Done(api::Done {}))
    }

    /// The reverse of a cancelled intent the device did: from now on the
    /// intent waits for the state to show what was before.
    fn begin_reverse(&self, it: &mut Intent) -> Option<(Op, Read)> {
        let reverse = (it.reverse.take()?, it.send.take().unwrap_or_else(|| self.read.clone()));
        it.outcome = reverse_outcome(&it.outcome);
        it.until = Instant::now() + self.timing.pending;
        it.until_ms = now_ms() + self.timing.pending.as_millis() as u64;
        Some(reverse)
    }

    /// Sends the reverse, off the caller's thread.
    fn send_reverse(self: &Arc<Keeper>, id: &str, reverse: Option<(Op, Read)>) {
        let Some((reverse, send)) = reverse else { return };
        let weak = Arc::downgrade(self);
        let id = id.to_string();
        let _ = std::thread::Builder::new().name("cbb-state-cancel".into()).spawn(move || {
            let Some(k) = weak.upgrade() else { return };
            let answer = send(reverse).and_then(refused_command);
            let mut st = k.lock();
            if let Err(e) = answer
                && let Some(i) = st.intents.iter().position(|i| i.id == id)
            {
                // The state shows what is; the notice says why.
                let it = st.intents.remove(i);
                let args = [("action", it.action.to_string()), ("code", e.code.clone())];
                push_notice(&mut st, &it, "cancel_refused", &args);
            }
            st.dirty = true;
            k.cv.notify_all();
        });
    }

    fn read_raw(&self) -> Raw {
        let read = |op| (self.read)(op).ok();
        let mut raw = Raw::default();
        if let Some(R::EngineStatus(s)) = read(Op::EngineStatus(api::EngineStatus {})) {
            raw.status = Some(s);
        }
        let in_group = raw.status.as_ref().is_some_and(|s| !s.group.is_empty());
        if !in_group {
            return raw;
        }
        if let Some(R::GroupSnapshot(g)) = read(Op::GroupSnapshot(api::GroupSnapshot {})) {
            raw.group = Some(g);
        }
        if let Some(R::DevicesList(l)) = read(Op::DevicesList(api::DevicesList { offline: true })) {
            raw.devices = l.devices;
        }
        if let Some(R::DevicesView(v)) = read(Op::DevicesView(api::DevicesView {})) {
            raw.view = Some(v);
        }
        if let Some(R::Away(a)) = read(Op::AwayStatus(api::AwayStatus {})) {
            raw.internet = Some(a);
        }
        if let Some(R::GroupNotices(n)) = read(Op::GroupNotices(api::GroupNotices {})) {
            raw.notices = n.notices;
        }
        raw
    }

    /// Makes the state from what the engine said and the rules, and sends
    /// it when it differs from the last one.
    fn settle(&self, st: &mut St, raw: Raw, now: Instant) {
        let t = self.timing;
        let mut devices = raw.devices;
        devices.sort_by(|a, b| a.id.cmp(&b.id));
        for d in &mut devices {
            if d.online {
                d.last_seen_ms = 0;
            }
        }

        // A new main device starts a new epoch (MV6, MV8): pending actions
        // end, and one notice names it.
        let root = raw.group.as_ref().and_then(|g| g.root.as_ref().map(|r| (r.id.clone(), g.root_generation)));
        let mut new_epoch_now = false;
        if let (Some((was, _)), Some((is, generation))) = (&st.root, &root)
            && was != is
        {
            new_epoch_now = true;
            st.intents.clear();
            st.lost.clear();
            st.unhubbed.clear();
            let name = |id: &[u8]| {
                let d = devices.iter().chain(&st.last.devices).find(|d| d.id == id);
                d.map(|d| shown_name(d).to_string()).unwrap_or_default()
            };
            let args = [("name".to_string(), name(is)), ("from".to_string(), name(was))];
            st.notices.retain(|n| !n.id.starts_with(ROOT_NOTICE));
            st.notices.push(api::Notice {
                id: format!("{ROOT_NOTICE}{generation}"),
                kind: "root_changed".into(),
                args: args.into_iter().collect(),
                dismissable: true,
            });
        }
        if root.is_some() || raw.group.is_none() {
            st.root = root;
        }

        // Intents whose outcome shows end now; those out of time end with a
        // notice.
        let mut released: Vec<Vec<u8>> = Vec::new();
        let mut ended: Vec<Intent> = Vec::new();
        let mut kept: Vec<Intent> = Vec::new();
        for it in std::mem::take(&mut st.intents) {
            let d = devices.iter().find(|d| d.id == it.device);
            if it.answered && (it.reverse.is_none() || !it.cancelled) && it.outcome.shown(d) {
                released.push(it.device.clone());
                continue;
            }
            if now >= it.until {
                ended.push(it);
                continue;
            }
            kept.push(it);
        }
        st.intents = kept;
        for it in ended {
            if !it.answered {
                push_notice(st, &it, "action_no_answer", &[("action", it.action.to_string())]);
            }
        }

        let shown: BTreeMap<Vec<u8>, api::Device> = st.last.devices.iter().map(|d| (d.id.clone(), d.clone())).collect();
        for d in &mut devices {
            let before = shown.get(&d.id);
            // Offline only once every way has been gone long enough.
            if d.online || d.self_ {
                st.lost.remove(&d.id);
            } else if let Some(b) = before.filter(|b| b.online) {
                let since = *st.lost.entry(d.id.clone()).or_insert(now);
                if now < since + t.offline {
                    d.online = true;
                    d.through_hub = b.through_hub;
                    d.near = b.near;
                    d.last_seen_ms = 0;
                } else {
                    st.lost.remove(&d.id);
                }
            } else {
                st.lost.remove(&d.id);
            }
            // A hub that stops by itself: held, unless an action stopped it.
            let hub_now = d.relay || d.hub_rank > 0;
            let stopping = st.intents.iter().any(|i| i.device == d.id && i.action == "stop_hub");
            if hub_now || released.contains(&d.id) || stopping {
                st.unhubbed.remove(&d.id);
            } else if let Some(b) = before.filter(|b| b.relay || b.hub_rank > 0) {
                let since = *st.unhubbed.entry(d.id.clone()).or_insert(now);
                if now < since + t.hub {
                    d.relay = b.relay;
                    d.hub_rank = b.hub_rank;
                    d.actions.clone_from(&b.actions);
                    if let (Some(r), Some(br)) = (d.rights.as_mut(), b.rights.as_ref()) {
                        r.relay = br.relay;
                    }
                } else {
                    st.unhubbed.remove(&d.id);
                }
            } else {
                st.unhubbed.remove(&d.id);
            }
            // The hub's step: starting while it is asked to be one, moving
            // while it is asked to stop and its clients go on; a hub that
            // stops by itself for a moment stays serving, as held above.
            let asked =
                |action: &str| st.intents.iter().any(|i| i.device == d.id && i.action == action && !i.cancelled);
            let (starting, moving) = (asked("make_hub"), asked("stop_hub"));
            d.hub_stage = if moving {
                api::HubStage::Moving
            } else if d.relay || d.hub_rank > 0 {
                api::HubStage::Serving
            } else if starting {
                api::HubStage::Starting
            } else {
                api::HubStage::NoHub
            } as i32;
            // While an intent waits, nothing else may be pressed on the
            // device; while it is cancelled, the device shows what was.
            let id = d.id.clone();
            for it in st.intents.iter().filter(|i| i.device == id) {
                if it.cancelled {
                    it.outcome.undo(d);
                }
                if let Some(muted) = it.shown_at_once {
                    d.standing.get_or_insert_with(Default::default).muted = muted;
                }
            }
        }
        st.lost.retain(|id, _| devices.iter().any(|d| &d.id == id));
        let mut view = raw.view;
        if let Some(v) = &mut view {
            // As the devices show: the offline ones held online count.
            v.online = devices.iter().filter(|d| !d.self_ && d.online).count() as u32;
        }
        st.unhubbed.retain(|id, _| devices.iter().any(|d| &d.id == id));

        // The internet: its connection's changes wait to last; on and off
        // and the server credentials show at once.
        let mut internet = raw.internet;
        if let Some(a) = &mut internet {
            for e in [&mut a.relay, &mut a.forwarder].into_iter().flatten() {
                e.seen_ms = 0;
            }
        }
        if internet != st.internet {
            let at_once = match (&internet, &st.internet) {
                (Some(a), Some(b)) => {
                    a.on != b.on || a.period_due != b.period_due || a.period_overdue != b.period_overdue
                }
                _ => true,
            };
            let lasting = match &st.internet_next {
                Some((next, since)) if *next == internet => now >= *since + t.internet,
                _ => {
                    st.internet_next = Some((internet.clone(), now));
                    false
                }
            };
            if at_once || lasting {
                st.internet = internet;
                st.internet_next = None;
            }
        } else {
            st.internet_next = None;
        }

        let me = devices.iter().find(|d| d.self_).cloned();
        let mut notices = raw.notices;
        notices.extend(st.notices.iter().cloned());
        let mut status = raw.status.unwrap_or_default();
        let standing = status.standing.take();
        let why = std::mem::take(&mut status.why);
        let mut state = api::AppState {
            revision: 0,
            epoch: 0,
            group: raw.group,
            view,
            standing,
            internet: st.internet.clone(),
            why,
            notices,
            pending: st.intents.iter().map(Intent::pending).collect(),
            capabilities: Some(capabilities(me.as_ref(), &st.abilities)),
            duties: duties(me.as_ref(), st.internet.as_ref()),
            entered_until_ms: st.entered_until_ms,
            engine: Some(status),
            can: None,
            devices,
        };
        state.can = Some(can(&state));

        if new_epoch_now {
            st.epoch = new_epoch(st.epoch);
            st.revision = 0;
        }
        let mut last = std::mem::take(&mut st.last);
        (last.revision, last.epoch) = (0, 0);
        if last == state && st.revision > 0 {
            last.revision = st.revision;
            last.epoch = st.epoch;
            st.last = last;
            return;
        }
        st.revision += 1;
        state.revision = st.revision;
        state.epoch = st.epoch;
        st.last = state.clone();
        st.sent_at = Some(now);
        (self.publish)(api::Event { event: Some(api::event::Event::StateChanged(state)) });
    }
}

/// The ids of the keeper's own notices.
const OWN_NOTICE: &str = "state/";
const ROOT_NOTICE: &str = "state/root/";

fn push_notice(st: &mut St, it: &Intent, kind: &str, args: &[(&str, String)]) {
    let mut a: BTreeMap<String, String> = args.iter().map(|(k, v)| ((*k).to_string(), v.clone())).collect();
    a.insert("device".into(), cbb_hex(&it.device));
    st.notices.push(api::Notice {
        id: format!("{OWN_NOTICE}{}", it.id),
        kind: kind.into(),
        args: a,
        dismissable: true,
    });
}

fn cbb_hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// A command the device refused or did not take answers success with its
/// status; as an intent's outcome it is a refusal.
fn refused_command(r: R) -> Answer {
    if let R::CommandSend(c) = &r
        && c.status != api::CommandStatus::Done as i32
    {
        let code = if c.why.is_empty() { "commands/not_done".to_string() } else { format!("command/{}", c.why) };
        let message = cbb_core::refusal::advice(&c.why).unwrap_or("The device did not do it.");
        return Err(api::Error {
            code,
            kind: api::error::Kind::Failed as i32,
            message: message.into(),
            details: c.reason.clone(),
        });
    }
    Ok(r)
}

fn reverse_outcome(o: &Outcome) -> Outcome {
    match o {
        Outcome::Hub(on) => Outcome::Hub(!on),
        Outcome::Admin(on) => Outcome::Admin(!on),
        Outcome::Frozen(on) => Outcome::Frozen(!on),
        // The name before is what the reverse sets; any name shows it done.
        Outcome::Name(_) | Outcome::Gone | Outcome::Answer => Outcome::Answer,
    }
}

fn capabilities(me: Option<&api::Device>, host: &api::HostAbilities) -> api::Capabilities {
    let kind = me.map_or(0, |d| d.kind);
    api::Capabilities {
        kind,
        form: me.map(|d| d.form.clone()).unwrap_or_default(),
        hardware_key: me.is_some_and(|d| d.key >= api::KeyLevel::KeyHardware as i32),
        may_hub: me.is_some_and(|d| d.may_hub && d.kind == api::DeviceKind::Computer as i32),
        camera: host.camera,
        push: host.push,
        push_allowed: host.push_allowed,
        paired_watch: host.paired_watch,
    }
}

/// HM21: a main phone renews the group's server credentials at the app's
/// entry when the period ends within 14 days.
fn duties(me: Option<&api::Device>, internet: Option<&api::Away>) -> Vec<String> {
    let phone = me.is_some_and(|d| d.root && d.kind == api::DeviceKind::Phone as i32);
    let due = internet.is_some_and(|a| a.period_due || a.period_overdue);
    if phone && due { vec!["renew_server_keys".into()] } else { Vec::new() }
}

/// The actions of a device a screen offers, in pairs by its state.
fn offered(d: &api::Device) -> Vec<&'static str> {
    let muted = d.standing.as_ref().is_some_and(|s| s.muted);
    let mut out = vec!["rename", if muted { "unmute" } else { "mute" }];
    if d.self_ {
        return out;
    }
    out.push("remove");
    if d.kind == api::DeviceKind::Computer as i32 {
        out.push(if d.relay || d.hub_rank > 0 { "stop_hub" } else { "make_hub" });
        out.extend(["paste", "actions"]);
    }
    out.push(if d.admin { "take_admin" } else { "make_admin" });
    if d.admin || d.frozen {
        out.push(if d.frozen { "thaw" } else { "freeze" });
    }
    out
}

/// What may be pressed: what the engine lets this device do to each
/// device, unless an action on it waits (DC15).
fn can(state: &api::AppState) -> api::Can {
    let devices = state
        .devices
        .iter()
        .map(|d| {
            let waiting = state.pending.iter().any(|p| p.device == d.id);
            let actions = offered(d)
                .into_iter()
                .map(|a| {
                    let allowed = !waiting && d.actions.iter().any(|x| x == a);
                    let why = if allowed {
                        ""
                    } else if waiting {
                        "waiting"
                    } else if a == "make_admin" && d.key == api::KeyLevel::KeyFiles as i32 {
                        "file_key"
                    } else if !d.online
                        && matches!(a, "make_hub" | "stop_hub" | "mute" | "unmute" | "paste" | "actions")
                    {
                        "offline"
                    } else if matches!(a, "paste" | "actions") {
                        "off"
                    } else {
                        "rights"
                    };
                    api::Allowed { action: a.into(), allowed, why: why.into() }
                })
                .collect();
            api::DeviceCan { device: d.id.clone(), actions }
        })
        .collect();
    let role = state.group.as_ref().map_or(0, |g| g.role);
    let manages =
        role == api::engine_hello_result::Role::Root as i32 || role == api::engine_hello_result::Role::Admin as i32;
    let rights =
        |a: &str, ok: bool| api::Allowed { action: a.into(), allowed: ok, why: if ok { "" } else { "rights" }.into() };
    let root = role == api::engine_hello_result::Role::Root as i32;
    let group = if let Some(g) = &state.group {
        // A group that is closed or stopped changes no more.
        vec![rights("add_device", manages && !g.halted), rights("move_group", root && !g.halted)]
    } else {
        Vec::new()
    };
    api::Can { devices, group }
}

fn run(weak: &Weak<Keeper>) {
    loop {
        let Some(k) = weak.upgrade() else { return };
        let mut st = k.lock();
        if st.closed {
            return;
        }
        let now = Instant::now();
        let due = st.next_due(&k.timing);
        let merge_until = st.sent_at.map(|at| at + k.timing.merge).filter(|&u| u > now);
        let wake = if st.dirty { merge_until } else { Some(due.map_or(now + IDLE, |d| d.max(now))) };
        if let Some(until) = wake.filter(|&u| u > now) {
            // Waits without keeping the keeper alive past its last owner.
            let wait = until - now;
            let (g, _) = k.cv.wait_timeout(st, wait.min(IDLE)).unwrap_or_else(std::sync::PoisonError::into_inner);
            drop(g);
            drop(k);
            continue;
        }
        st.dirty = false;
        drop(st);
        let raw = k.read_raw();
        let mut st = k.lock();
        if st.closed {
            return;
        }
        k.settle(&mut st, raw, Instant::now());
    }
}

/// How long the keeper's thread sleeps at most between looks at whether
/// it still has an owner.
const IDLE: Duration = Duration::from_secs(1);

/// An engine with a keeper in front: answers state.watch, state.get and
/// intent.cancel, runs actions as intents, and sends the state's
/// revisions to the engine's events.
pub struct Stateful {
    inner: Arc<dyn Engine>,
    keeper: Arc<Keeper>,
}

impl Stateful {
    /// Puts a keeper in front of `inner`, which sends its events to
    /// `events`; the keeper sends its revisions there too.
    pub fn new(inner: Arc<dyn Engine>, events: Events, timing: Timing) -> Stateful {
        let reader = inner.clone();
        let read: Read = Arc::new(move |op| reader.call(op));
        let keeper = Keeper::new(read, events, timing);
        inner.watch(keeper.poker());
        Stateful { inner, keeper }
    }

    pub fn keeper(&self) -> &Arc<Keeper> {
        &self.keeper
    }
}

impl Engine for Stateful {
    fn hello(&self, hello: &api::EngineHello) -> api::EngineHelloResult {
        self.inner.hello(hello)
    }

    fn call(&self, op: Op) -> Answer {
        if let Some(answer) = self.keeper.answer(&op) {
            return answer;
        }
        let inner = &self.inner;
        self.keeper.run(op, |op| inner.call(op))
    }

    fn watch(&self, poke: Poke) {
        self.inner.watch(poke);
    }

    fn close(&self) {
        self.keeper.close();
        self.inner.close();
    }
}

/// The size of a state on the wire, for the measure docs/api.md gives.
pub fn size(state: &api::AppState) -> usize {
    state.encoded_len()
}
