// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The processes on the core 0.6 (docs/api.md, "Messages"): adding a device
//! on the local network (the pairing window), joining (the joiner), inviting from afar
//! (the invitation), creating a group, and changing the main device with
//! the recovery key. Each runs the code the apps run today; a thread
//! follows its states and sends each as the event `process`. A state of
//! the core 0.6 that the API has no step for is left out: pairing on the local network
//! has no confirmation of 0.6's own.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::time::{Duration, Instant};

use cbb_api::v1::{self as api, process_state as s, process_state::State as Ps, response::Result as R};
use cbb_core::bytes::{b64, hex};
use cbb_core::secret::Zeroizing;
use cbb_engine::Answer;
use cbb_engine::error::{self, Details as _, refused};
use serde_json::{Value, json};

use super::{At, put};

use super::{Inner, KeyCtx, Kind, core_error, json_answer, lock, sign_with};
use cbb_engine::v06::convert::{device_ref, text};

/// What a state waits for from the person.
#[derive(Clone, Copy, PartialEq)]
enum Waits {
    Nothing,
    Confirm,
    Sheet,
    Key,
    Preview,
    Signature,
    /// A join by its own code on a host that browses itself: the window
    /// the host found (D-154).
    Found,
}

enum Work {
    /// A remote invitation, which takes the admin's answer; its thread
    /// follows the core's states and stops when the flag is set.
    Invite(Arc<AtomicBool>, Arc<crate::invite::Invite>),
    /// The same, for the home window, which closes with its process.
    Window(Arc<AtomicBool>, Arc<crate::window::Window>),
    /// The same, for a join, which takes the window the host found and
    /// gives up with its process.
    Join(Arc<AtomicBool>, Arc<crate::joiner::Joiner>),
    /// A new group, whose recovery secret may go on a YubiKey.
    Created { recovery: Kept, group: String, device: api::DeviceRef },
    /// A change of the main device: the recovery key once given, and
    /// whether the preview showed a change whose records never came, which
    /// the person's yes then writes over.
    ChangeRoot { recovery: Option<Kept>, over_waiting: bool, leave_out: Vec<String> },
    /// A watch's operation: its thread waits for the watch's signature.
    WatchSign(Arc<Signature>),
    /// A restore of the group with its recovery key on a device in no
    /// group: its thread takes the members the host found.
    Restore(Arc<Members>),
    /// A process whose work is over: once it ends it keeps nothing, the
    /// recovery key least of all.
    Finished,
}

/// The recovery key as a process keeps it until it ends: its JSON, wiped
/// when dropped.
type Kept = Zeroizing<String>;

fn keep(v: &Value) -> Kept {
    Zeroizing::new(v.to_string())
}

fn kept(k: &Kept) -> Value {
    serde_json::from_str(k).unwrap_or(Value::Null)
}

struct Slot {
    version: u64,
    state: Ps,
    waits: Waits,
    work: Work,
}

impl Slot {
    fn ended(&self) -> bool {
        matches!(self.state, Ps::Done(_) | Ps::Closed(_)) || matches!(&self.state, Ps::Failed(f) if !f.retry)
    }

    /// Once the process ended, its work keeps nothing: the recovery key of
    /// a new group or of a change of the main device goes, wiped, at the
    /// sheet's answer or the change's end, not when the app closes it.
    fn settle(&mut self) {
        if self.ended() && matches!(self.work, Work::Created { .. } | Work::ChangeRoot { .. }) {
            self.work = Work::Finished;
        }
    }

    fn stop(&self) {
        match &self.work {
            // The window or invitation ends here, not when its thread lets
            // go of it: a device that comes after the close gets no way in.
            Work::Invite(stop, inv) => {
                stop.store(true, Ordering::SeqCst);
                inv.close();
            }
            Work::Window(stop, w) => {
                stop.store(true, Ordering::SeqCst);
                w.close();
            }
            Work::Join(stop, j) => {
                stop.store(true, Ordering::SeqCst);
                j.cancel();
            }
            Work::WatchSign(sig) => sig.end(),
            Work::Restore(m) => m.end(),
            _ => {}
        }
    }
}

#[derive(Default)]
pub(super) struct Procs {
    map: Mutex<BTreeMap<String, Slot>>,
    changed: Condvar,
    next: AtomicU64,
}

impl Procs {
    pub(super) fn close_all(&self) {
        let mut map = lock(&self.map);
        for slot in map.values() {
            slot.stop();
        }
        map.clear();
        self.changed.notify_all();
    }
}

fn state_of(name: &str, slot: &Slot) -> api::ProcessState {
    api::ProcessState { process: name.into(), version: slot.version, state: Some(slot.state.clone()) }
}

/// Moves a process to a state and tells the app.
fn set(inner: &Inner, name: &str, state: Ps, waits: Waits) {
    let ev = {
        let mut map = lock(&inner.procs.map);
        let Some(slot) = map.get_mut(name) else { return };
        if slot.ended() {
            return;
        }
        slot.version = slot.version.saturating_add(1);
        slot.state = state;
        slot.waits = waits;
        slot.settle();
        state_of(name, slot)
    };
    inner.procs.changed.notify_all();
    inner.emit(api::event::Event::Process(ev));
}

fn failed(e: api::Error, retry: bool) -> Ps {
    Ps::Failed(s::Failed { error: Some(e), retry })
}

fn wall_ms() -> u64 {
    crate::join::wall_ms().max(0).unsigned_abs()
}

/// The modules of a QR code as the core gives them.
fn modules(v: &Value) -> Vec<String> {
    v.as_array().map(|m| m.iter().map(text).collect()).unwrap_or_default()
}

fn key_b64(k: &KeyCtx) -> String {
    b64::encode(&k.key)
}

/// Opens a process with its first state, and starts what follows it.
fn add(inner: &Inner, state: Ps, waits: Waits, work: Work) -> (String, api::ProcessState) {
    let n = inner.procs.next.fetch_add(1, Ordering::Relaxed).saturating_add(1);
    let name = format!("p{n}");
    let slot = Slot { version: 1, state, waits, work };
    let st = state_of(&name, &slot);
    lock(&inner.procs.map).insert(name.clone(), slot);
    (name, st)
}

/// Follows a core's object through its `next`, turning each state into the
/// API's with `step`, until the process ends or is let go.
fn follow(
    inner: &Arc<Inner>,
    name: String,
    stop: Arc<AtomicBool>,
    next: impl Fn(u64) -> Vec<u8> + Send + 'static,
    step: impl Fn(&Arc<Inner>, &Value) -> Option<(Ps, Waits)> + Send + 'static,
) {
    let weak: Weak<Inner> = Arc::downgrade(inner);
    std::thread::spawn(move || {
        let mut version = 0;
        loop {
            if stop.load(Ordering::SeqCst) {
                return;
            }
            let v = match json_answer(&next(version), Kind::Failed) {
                Ok(v) => v,
                Err(e) => {
                    if let Some(inner) = weak.upgrade() {
                        set(&inner, &name, failed(e, false), Waits::Nothing);
                    }
                    return;
                }
            };
            let Some(inner) = weak.upgrade() else { return };
            let seen = v.at("version").as_u64().unwrap_or(version);
            if seen > version {
                version = seen;
                if let Some((state, waits)) = step(&inner, &v) {
                    let end =
                        matches!(state, Ps::Done(_) | Ps::Closed(_)) || matches!(&state, Ps::Failed(f) if !f.retry);
                    set(&inner, &name, state, waits);
                    if end {
                        return;
                    }
                }
            }
        }
    });
}

fn state_error(v: &Value) -> api::Error {
    core_error(v.at("error"), Kind::Failed)
}

pub(super) fn open(inner: &Arc<Inner>, o: api::ProcessOpen) -> Answer {
    use api::process_open::Kind as K;
    let kind = o.kind.ok_or_else(|| refused("api/args", "Say which process to open."))?;
    let (name, st) = match kind {
        K::AddDevice(a) => add_device(inner, a)?,
        K::Join(j) => join(inner, j)?,
        K::Invite(i) => invite(inner, i)?,
        K::CreateGroup(c) => create_group(inner, c)?,
        K::ChangeRoot(_) if !inner.in_group() => {
            add(inner, Ps::NeedKey(s::NeedKey {}), Waits::Key, Work::Restore(Arc::new(Members::default())))
        }
        K::ChangeRoot(_) => {
            inner.member()?;
            add(
                inner,
                Ps::NeedKey(s::NeedKey {}),
                Waits::Key,
                Work::ChangeRoot { recovery: None, over_waiting: false, leave_out: Vec::new() },
            )
        }
        K::AdmitRequest(_) => return Err(error::unavailable("join requests: they come with the cpb core")),
        K::WatchSign(w) => watch_sign(inner, w)?,
    };
    Ok(R::ProcessOpen(api::ProcessOpenResult { process: name, state: Some(st) }))
}

fn add_device(inner: &Arc<Inner>, a: api::process_open::AddDevice) -> Result<(String, api::ProcessState), api::Error> {
    let m = inner.member()?;
    let key = inner.group_key().ok_or_else(error::not_admin)?;
    let expires = if a.expires_s == 0 { 300 } else { a.expires_s.min(3600) };
    let req = json!({
        "public": key_b64(key), "addrs": a.addrs, "expires": expires, "mdns": inner.cfg.mdns, "joiner": a.joiner,
    });
    let (w, ans) = m.window(req.to_string().as_bytes(), sign_with, key as *const KeyCtx as usize);
    let first = json_answer(&ans, Kind::Refused)?;
    let w = w.ok_or_else(|| error::bug("engine/window", "no window and no error"))?;
    // A window for a joining device's own code (a.joiner, D-154) shows no
    // digits and no QR code: the phone scanned that device, which finds the
    // window by its announcement and dials it.
    let code = Ps::ShowCode(s::ShowCode {
        qr: text(first.at("qr")),
        digits: text(first.at("digits")),
        invite: String::new(),
        expires_ms: wall_ms()
            .saturating_add(first.at("expires").as_u64().unwrap_or(u64::from(expires)).saturating_mul(1000)),
        modules: modules(first.at("modules")),
        announce: (!inner.cfg.mdns).then(|| s::show_code::Announce {
            port: first.at("port").as_u64().unwrap_or_default() as u32,
            window: text(first.at("id")),
            fingerprint: text(first.at("fingerprint")),
        }),
    });
    let stop = Arc::new(AtomicBool::new(false));
    let w = Arc::new(w);
    let (name, st) = add(inner, code.clone(), Waits::Nothing, Work::Window(stop.clone(), w.clone()));
    follow(
        inner,
        name.clone(),
        stop,
        move |v| w.next(v, 1000),
        move |_, v| {
            Some(match v.at("state").as_str()? {
                "open" => (code.clone(), Waits::Nothing),
                "joining" => (Ps::Connecting(s::Connecting { name: text(v.at("name")), browse: None }), Waits::Nothing),
                "done" => (
                    Ps::Done(s::Done {
                        device: Some(device_ref(&text(v.at("device")), &text(v.at("name")))),
                        ..Default::default()
                    }),
                    Waits::Nothing,
                ),
                "failed" => (failed(state_error(v), true), Waits::Nothing),
                "closed" => (
                    Ps::Closed(s::Closed { reason: v.at("error").as_str().unwrap_or("closed").into() }),
                    Waits::Nothing,
                ),
                _ => return None,
            })
        },
    );
    Ok((name, st))
}

fn join(inner: &Arc<Inner>, j: api::process_open::Join) -> Result<(String, api::ProcessState), api::Error> {
    use api::process_open::join::Code;
    if inner.in_group() {
        return Err(refused("group/already", "This device is already in a group."));
    }
    let mut req = json!({
        "dir": inner.cfg.dir, "name": if j.name.is_empty() { inner.cfg.name.clone() } else { j.name.clone() },
        "os": inner.cfg.os, "public": key_b64(inner.device),
        "store": if inner.cfg.keys_in_file { "file" } else { "hardware" }, "mdns": inner.cfg.mdns,
    });
    match j.code.ok_or_else(|| refused("api/args", "Give the code to join with."))? {
        Code::Qr(q) => put(&mut req, "qr", json!(q)),
        Code::Digits(d) => put(&mut req, "digits", json!(d)),
        // The phone shows its own code for a computer of the group to scan,
        // then finds that computer's window and dials it (D-154).
        Code::OwnCode(_) => put(&mut req, "show", json!(true)),
        Code::Invite(i) => {
            if !j.consent {
                return Err(refused("join/consent", "Agree to reach a server on the internet first."));
            }
            put(&mut req, "invite", json!(i));
        }
    }
    // The admin key the app handed over (host.group_key) is offered with
    // its proof over this pairing, as a computer offers its own: the root
    // keeps it, and "Make it an admin" names it later (D-141).
    let admin = inner.group_key().map(|k| {
        put(&mut req, "admin_public", json!(key_b64(k)));
        (sign_with as crate::join::SignFn, k as *const KeyCtx as usize)
    });
    let key = inner.device;
    let (joiner, ans) =
        crate::joiner::Joiner::new(req.to_string().as_bytes(), sign_with, key as *const KeyCtx as usize, admin);
    let first = json_answer(&ans, Kind::Failed)?;
    let joiner = Arc::new(joiner.ok_or_else(|| error::bug("engine/joiner", "no joiner and no error"))?);
    let first_state = joining_state(&first).unwrap_or(Ps::Starting(s::Starting {}));
    let stop = Arc::new(AtomicBool::new(false));
    let first_waits = waits_of(&first_state);
    let (name, st) = add(inner, first_state, first_waits, Work::Join(stop.clone(), joiner.clone()));
    follow(
        inner,
        name.clone(),
        stop,
        move |v| joiner.next(v, 1000),
        |inner, v| {
            if v.at("state").as_str() == Some("done")
                && let Err(e) = inner.start_member()
            {
                return Some((failed(e, false), Waits::Nothing));
            }
            // The admin key offered over the pairing is offered on the
            // member's connection too, signed now while the app holds it
            // unlocked: a root that is not the one that admitted keeps it
            // from there (D-141).
            if v.at("state").as_str() == Some("done")
                && inner.group_key().is_some()
                && let Err(e) = inner.offer_admin()
            {
                (inner.log)(&cbb_core::said!("engine: the admin key was not offered: {} ({})", e.message, e.details));
            }
            joining_state(v).map(|s| {
                let w = waits_of(&s);
                (s, w)
            })
        },
    );
    Ok((name, st))
}

/// What a joining state waits for: the window the host finds, while the
/// own code shows on a host that browses itself.
fn waits_of(s: &Ps) -> Waits {
    match s {
        Ps::ShowCode(c) if c.announce.as_ref().is_some_and(|a| !a.window.is_empty()) => Waits::Found,
        _ => Waits::Nothing,
    }
}

/// How long the joiner shows its own code (src/joiner.rs, SHOW).
const SHOW_OWN_CODE_MS: u64 = 600_000;

/// A state of the joiner (src/joiner.rs).
fn joining_state(v: &Value) -> Option<Ps> {
    Some(match v.at("state").as_str()? {
        "showing" => Ps::ShowCode(s::ShowCode {
            qr: text(v.at("qr")),
            modules: modules(v.at("modules")),
            expires_ms: wall_ms().saturating_add(SHOW_OWN_CODE_MS),
            // The window to browse for, on a host that browses itself.
            announce: v
                .at("window")
                .as_str()
                .filter(|w| !w.is_empty())
                .map(|w| s::show_code::Announce { window: w.into(), ..Default::default() }),
            ..Default::default()
        }),
        "dialing" => match v.at("fingerprint").as_str().filter(|f| !f.is_empty()) {
            Some(f) => Ps::ShowFingerprint(s::ShowFingerprint { fingerprint: f.into() }),
            None => Ps::Connecting(s::Connecting { name: String::new(), browse: None }),
        },
        "done" => Ps::Done(s::Done {
            device: Some(device_ref(&text(v.at("device")), "")),
            group: text(v.at("group")),
            admitted_by: Some(device_ref("", &text(v.at("name")))),
            root_generation: 0,
        }),
        "failed" => failed(state_error(v), false),
        _ => return None,
    })
}

fn invite(inner: &Arc<Inner>, i: api::process_open::Invite) -> Result<(String, api::ProcessState), api::Error> {
    let m = inner.member()?;
    let key = inner.group_key().ok_or_else(error::not_admin)?;
    let expires = if i.expires_s == 0 { 3600 } else { i.expires_s.min(86_400) };
    let req = json!({
        "public": key_b64(key), "expires": expires, "hub": hex(&i.hub),
    });
    let (inv, ans) = m.invite(req.to_string().as_bytes(), sign_with, key as *const KeyCtx as usize);
    let first = json_answer(&ans, Kind::Failed)?;
    let inv = Arc::new(inv.ok_or_else(|| error::bug("engine/invite", "no invitation and no error"))?);
    let code = Ps::ShowCode(s::ShowCode {
        invite: text(first.at("invite")),
        expires_ms: wall_ms()
            .saturating_add(first.at("expires").as_u64().unwrap_or(u64::from(expires)).saturating_mul(1000)),
        modules: modules(first.at("modules")),
        ..Default::default()
    });
    let stop = Arc::new(AtomicBool::new(false));
    let (name, st) = add(inner, code.clone(), Waits::Nothing, Work::Invite(stop.clone(), inv.clone()));
    follow(
        inner,
        name.clone(),
        stop,
        move |v| inv.next(v, 1000),
        move |_, v| {
            Some(match v.at("state").as_str()? {
                "open" => (code.clone(), Waits::Nothing),
                "joining" => {
                    let j = v.at("joining");
                    (
                        Ps::Confirm(s::Confirm {
                            name: text(j.at("name")),
                            os: text(j.at("os")),
                            fingerprint: text(j.at("fingerprint")),
                            accepted_by: None,
                        }),
                        Waits::Confirm,
                    )
                }
                "done" => (
                    Ps::Done(s::Done {
                        device: Some(device_ref(&text(v.at("device")), &text(v.at("name")))),
                        ..Default::default()
                    }),
                    Waits::Nothing,
                ),
                "failed" => (failed(state_error(v), false), Waits::Nothing),
                _ => return None,
            })
        },
    );
    Ok((name, st))
}

fn create_group(
    inner: &Arc<Inner>,
    c: api::process_open::CreateGroup,
) -> Result<(String, api::ProcessState), api::Error> {
    if inner.in_group() {
        return Err(refused("group/already", "This device is already in a group."));
    }
    let root =
        inner.group_key().ok_or_else(|| error::unavailable("group.create: the app gave no key for the main device"))?;
    let name = if c.name.trim().is_empty() { inner.cfg.name.clone() } else { c.name.clone() };
    let req = json!({
        "dir": inner.cfg.dir, "name": name, "os": inner.cfg.os,
        "store": if inner.cfg.keys_in_file { "file" } else { "hardware" },
        "root_public": key_b64(root), "public": key_b64(inner.device),
    });
    let made = json_answer(
        &crate::found::new_group(req.to_string().as_bytes(), sign_with, root as *const KeyCtx as usize),
        Kind::Refused,
    )?;
    // The group runs from now on, as it would after the app's next start;
    // the process waits until the person kept the recovery sheet.
    inner.start_member()?;
    let r = made.at("recovery");
    let sheet = Ps::ShowRecovery(s::ShowRecovery {
        text: modules(r.at("text")),
        qr: text(r.at("qr")),
        modules: modules(r.at("modules")),
    });
    let work = Work::Created {
        recovery: keep(&json!({ "qr": r.at("qr") })),
        group: text(made.at("group")),
        device: device_ref(&text(made.at("device")), &name),
    };
    Ok(add(inner, sheet, Waits::Sheet, work))
}

pub(super) fn answer(inner: &Arc<Inner>, a: api::ProcessAnswer) -> Answer {
    use api::process_answer::Answer as A;
    let answer = a.answer.ok_or_else(|| refused("api/args", "Give the answer."))?;
    let (waits, work, version, asked) = {
        let map = lock(&inner.procs.map);
        let slot = map.get(&a.process).ok_or_else(|| refused("process/unknown", "There is no such process."))?;
        // The device a confirm is about, by its key's fingerprint.
        let asked = match &slot.state {
            Ps::Confirm(c) => c.fingerprint.clone(),
            _ => String::new(),
        };
        let work = match &slot.work {
            Work::Invite(_, inv) => Some(Answering::Invite(inv.clone())),
            Work::Created { recovery, group, device } => {
                Some(Answering::Created(recovery.clone(), group.clone(), device.clone()))
            }
            Work::ChangeRoot { recovery, over_waiting, leave_out } => {
                Some(Answering::ChangeRoot(recovery.clone(), *over_waiting, leave_out.clone()))
            }
            Work::WatchSign(sig) => Some(Answering::WatchSign(sig.clone())),
            Work::Join(_, j) => Some(Answering::Join(j.clone())),
            Work::Restore(m) => Some(Answering::Restore(m.clone())),
            Work::Window(..) | Work::Finished => None,
        };
        (slot.waits, work, slot.version, asked)
    };
    let wrong = || Err(refused("process/answer", "This step does not take that answer."));
    match (waits, answer, work) {
        (Waits::Confirm, A::Confirm(_), _) if a.version != version => return Err(stale()),
        (Waits::Confirm, A::Confirm(yes), Some(Answering::Invite(inv))) => inv.answer(yes, &asked),
        (Waits::Sheet, A::Saved(true) | A::Skip(true), Some(Answering::Created(_, group, device))) => {
            created(inner, &a.process, group, device);
        }
        (Waits::Sheet, A::Card(c), Some(Answering::Created(recovery, group, device))) => {
            let req = json!({
                "op": "seal", "group": group_hex(&group), "pin": c.pin, "recovery": kept(&recovery),
                "management": (!c.management.is_empty()).then(|| b64::encode(&c.management)),
            });
            piv(inner, with_transport(req, &c.transport))?;
            created(inner, &a.process, group, device);
        }
        (Waits::Key, A::Sheet(sh), Some(Answering::ChangeRoot(..))) => {
            use api::process_answer::sheet::Sheet as S;
            let recovery = match sh.sheet {
                Some(S::Text(t)) => json!({ "text": t }),
                Some(S::Qr(q)) => json!({ "qr": q }),
                None => return wrong(),
            };
            preview(inner, &a.process, recovery)?;
        }
        (Waits::Key, A::Sheet(sh), Some(Answering::Restore(m))) => {
            use api::process_answer::sheet::Sheet as S;
            let text = match sh.sheet {
                Some(S::Text(t)) => Zeroizing::new(t),
                Some(S::Qr(q)) => Zeroizing::new(q),
                None => return wrong(),
            };
            restore(inner, &a.process, &text, m)?;
        }
        (Waits::Found, A::Found(f), Some(Answering::Restore(m))) => m.give(&f.addrs),
        (Waits::Key, A::Card(c), Some(Answering::ChangeRoot(..))) => {
            let group = text(inner.group_view()?.at("group"));
            let req = json!({ "op": "open", "group": group_hex(&group), "pin": c.pin });
            let opened = piv(inner, with_transport(req, &c.transport))?;
            preview(inner, &a.process, json!({ "secret": opened.at("secret") }))?;
        }
        (Waits::Signature, A::Signature(sig), Some(Answering::WatchSign(waiting))) => waiting.give(sig),
        (Waits::Found, A::Found(f), Some(Answering::Join(j))) => {
            j.found(&f.addrs, &f.fingerprint).map_err(|e| refused("join/found", &e.to_string()))?;
        }
        (Waits::Preview, A::Confirm(false), Some(Answering::ChangeRoot(..))) => {
            set(inner, &a.process, Ps::Closed(s::Closed { reason: "declined".into() }), Waits::Nothing);
        }
        (Waits::Preview, A::LeaveOut(l), Some(Answering::ChangeRoot(Some(recovery), ..))) => {
            let leave = l.devices.iter().map(|d| hex(d)).collect();
            preview_leaving(inner, &a.process, kept(&recovery), leave)?;
        }
        (Waits::Preview, A::Confirm(true), Some(Answering::ChangeRoot(Some(recovery), over_waiting, leave))) => {
            // The key of the new main device, which the app made for it
            // (host.group_key) once the person said yes.
            inner
                .group_key()
                .ok_or_else(|| refused("process/no_key", "This device has no key to be the main device with."))?;
            let r = inner.manage(
                "change_root",
                json!({ "recovery": kept(&recovery), "leave_out": leave, "over_waiting": over_waiting }),
                Kind::Refused,
            )?;
            let me = text(inner.group_view()?.at("me").at("device"));
            let done = s::Done {
                device: Some(device_ref(&me, &inner.cfg.name)),
                root_generation: r.at("seq").as_u64().unwrap_or_default(),
                ..Default::default()
            };
            set(inner, &a.process, Ps::Done(done), Waits::Nothing);
        }
        _ => return wrong(),
    }
    Ok(R::Done(api::Done {}))
}

/// How long a restore looks for a device of the group on the local network.
const RESTORE_LOOK: Duration = Duration::from_secs(30);

/// The members a host that browses itself found for a restore, until the
/// restore ends.
#[derive(Default)]
pub(super) struct Members {
    found: Mutex<(Vec<Vec<std::net::SocketAddr>>, bool)>,
    rung: Condvar,
}

impl Members {
    fn give(&self, addrs: &[String]) {
        use std::net::ToSocketAddrs as _;
        let a: Vec<std::net::SocketAddr> =
            addrs.iter().filter_map(|a| a.to_socket_addrs().ok().and_then(|mut i| i.next())).take(4).collect();
        if !a.is_empty() {
            lock(&self.found).0.push(a);
            self.rung.notify_all();
        }
    }

    fn end(&self) {
        lock(&self.found).1 = true;
        self.rung.notify_all();
    }

    /// The members found since `from`, waiting for one up to `until`.
    fn next(&self, from: usize, until: Instant) -> Option<Vec<Vec<std::net::SocketAddr>>> {
        let mut g = lock(&self.found);
        loop {
            if g.1 {
                return None;
            }
            if let Some(new) = g.0.get(from..).filter(|new| !new.is_empty()) {
                return Some(new.to_vec());
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return None;
            }
            g = self.rung.wait_timeout(g, left).unwrap_or_else(|e| e.into_inner()).0;
        }
    }
}

/// Restores the group with the sheet's recovery key on this device, in no
/// group (`cbb_member::restoring`): its thread finds a device of the group
/// on the local network (by mDNS, or the members the host hands it), takes the group
/// from it and makes this device its main device with the key the app
/// gave (host.group_key); the member then starts on the group.
fn restore(inner: &Arc<Inner>, name: &str, text: &str, members: Arc<Members>) -> Result<(), api::Error> {
    use cbb_member::restoring::{self, Keys, Me, Sheet};
    let root = inner
        .group_key()
        .ok_or_else(|| refused("process/no_key", "This device has no key to be the main device with."))?;
    let sheet = Sheet::read(text).map_err(|e| refused("restore/sheet", &e.to_string()))?;
    let tag = sheet.group.as_ref().map(|g| hex(&g.0[..8])).unwrap_or_default();
    let browse = (!inner.cfg.mdns).then_some(s::connecting::Browse { group: tag });
    let waits = if browse.is_some() { Waits::Found } else { Waits::Nothing };
    set(inner, name, Ps::Connecting(s::Connecting { name: String::new(), browse }), waits);
    let (inner, name) = (inner.clone(), name.to_string());
    std::thread::spawn(move || {
        let key = |k: &'static KeyCtx| -> Arc<dyn cbb_core::identity::ExternalKey> {
            Arc::new(crate::join::AppKey { public: k.key.clone(), sign: sign_with, ctx: k as *const KeyCtx as usize })
        };
        let device = key(inner.device);
        let root = key(root);
        let make = move || Ok(root.clone());
        let me = Me {
            name: &inner.cfg.name,
            os: cbb_core::format::print::os_number(&inner.cfg.os),
            caps: 0,
            role: cbb_core::records::body::ROLE_PHONE,
        };
        let store = if inner.cfg.keys_in_file {
            cbb_core::records::body::STORE_FILE
        } else {
            cbb_core::records::body::STORE_HARDWARE
        };
        let dir = std::path::PathBuf::from(&inner.cfg.dir);
        let run = || -> cbb_core::error::Result<restoring::Restored> {
            let keys = Keys {
                tls: cbb_core::tls::bykey::OwnKey::external(device.clone())?,
                member: cbb_core::records::Key::es256(inner.device.key.clone()),
                store,
                root: &make,
            };
            if inner.cfg.mdns {
                return restoring::restore_from(&dir, &sheet, &me, &restoring::members_of(&sheet)?, &keys);
            }
            let until = Instant::now().checked_add(RESTORE_LOOK).unwrap_or_else(Instant::now);
            let (mut tried, mut last) = (0, None);
            while let Some(found) = members.next(tried, until) {
                tried = tried.saturating_add(found.len());
                match restoring::restore_from(&dir, &sheet, &me, &found, &keys) {
                    Ok(r) => return Ok(r),
                    Err(e) => last = Some(e),
                }
            }
            Err(last.unwrap_or_else(|| {
                cbb_core::error::Error::msg(cbb_core::en!(
                    "no device of the group found on this network: turn one on on the local network, on the same network as this device"
                ))
            }))
        };
        match run() {
            Ok(r) => {
                if let Err(e) = inner.start_member() {
                    set(&inner, &name, failed(e, false), Waits::Nothing);
                    return;
                }
                let me = cbb_core::records::Key::es256(inner.device.key.clone()).device_id();
                let done = s::Done {
                    device: Some(device_ref(&cbb_member::roster::id_text(&me), &inner.cfg.name)),
                    group: cbb_member::roster::id_text(&r.group),
                    admitted_by: None,
                    root_generation: 0,
                };
                set(&inner, &name, Ps::Done(done), Waits::Nothing);
            }
            Err(e) => {
                let err = core_error(&json!({ "message": e.to_string() }), Kind::Failed);
                set(&inner, &name, failed(err, true), Waits::Key);
            }
        }
    });
    Ok(())
}

/// How long a watch's operation waits for the wrist: long enough to raise
/// the arm and read the action.
const WATCH_WAIT: Duration = Duration::from_secs(120);

/// The watch's signature as the answer brings it, and whether the process
/// ended first.
#[derive(Default)]
pub(super) struct Signature {
    given: Mutex<(Option<Vec<u8>>, bool)>,
    rung: Condvar,
}

impl Signature {
    fn give(&self, sig: Vec<u8>) {
        lock(&self.given).0 = Some(sig);
        self.rung.notify_all();
    }

    fn end(&self) {
        lock(&self.given).1 = true;
        self.rung.notify_all();
    }

    /// The signature once given, or why there is none: the process ended,
    /// or the wrist took longer than WATCH_WAIT.
    fn wait(&self) -> cbb_core::error::Result<Vec<u8>> {
        let start = Instant::now();
        let mut g = lock(&self.given);
        loop {
            if let Some(sig) = g.0.take() {
                return Ok(sig);
            }
            if g.1 {
                return Err(cbb_core::error::Error::msg("the watch's operation was closed before the watch signed"));
            }
            let left = WATCH_WAIT.saturating_sub(start.elapsed());
            if left.is_zero() {
                return Err(cbb_core::error::Error::msg("the watch did not sign in time"));
            }
            g = self.rung.wait_timeout(g, left).map(|(g, _)| g).unwrap_or_else(|e| e.into_inner().0);
        }
    }
}

/// A watch's admin key on its wrist (D-140): it signs the whole message,
/// which the process hands the app in need_signature for the watch to read
/// and sign, never a digest the watch could not read.
struct WatchKey {
    inner: Weak<Inner>,
    process: String,
    watch: Vec<u8>,
    point: Vec<u8>,
    signature: Arc<Signature>,
}

impl cbb_core::identity::ExternalKey for WatchKey {
    fn public(&self) -> Vec<u8> {
        self.point.clone()
    }

    fn sign_digest(&self, _: &[u8; 32]) -> cbb_core::error::Result<Vec<u8>> {
        Err(cbb_core::error::Error::msg("a watch's key signs the message itself, never a digest"))
    }

    /// The core checks what comes back against the key
    /// (`identity::sign_external`).
    fn sign_data(&self, data: &[u8]) -> cbb_core::error::Result<Vec<u8>> {
        let inner = self.inner.upgrade().ok_or_else(|| cbb_core::error::Error::msg("the engine stopped"))?;
        let need = s::NeedSignature { watch: self.watch.clone(), message: data.to_vec() };
        set(&inner, &self.process, Ps::NeedSignature(need), Waits::Signature);
        let der = self.signature.wait()?;
        set(&inner, &self.process, Ps::Starting(s::Starting {}), Waits::Nothing);
        Ok(der)
    }
}

thread_local! {
    /// The watch's key the operation this thread runs signs with (a
    /// watch_sign process's thread); None for the app's own key.
    static WATCH: std::cell::RefCell<Option<Arc<WatchKey>>> = const { std::cell::RefCell::new(None) };
}

/// The watch's key this thread's operation signs with, if any.
pub(super) fn watch_key() -> Option<Arc<dyn cbb_core::identity::ExternalKey>> {
    WATCH.with(|w| w.borrow().clone().map(|k| k as Arc<dyn cbb_core::identity::ExternalKey>))
}

/// Runs an admin operation signed on the wrist of a watch that is an admin
/// of the group (D-140): checked against the records first, so the watch is
/// asked only for what its key may sign; its thread runs the operation as
/// the app's call would, with the watch's key.
fn watch_sign(inner: &Arc<Inner>, w: api::process_open::WatchSign) -> Result<(String, api::ProcessState), api::Error> {
    use api::process_open::watch_sign::Op as W;
    let m = inner.member()?;
    let op = match w.op.ok_or_else(|| refused("api/args", "Say what the watch signs."))? {
        W::AdminsMake(a) => api::request::Op::AdminsMake(a),
        W::AdminsTake(a) => api::request::Op::AdminsTake(a),
        W::AdminsFreeze(a) => api::request::Op::AdminsFreeze(a),
        W::AdminsThaw(a) => api::request::Op::AdminsThaw(a),
        W::MembersRemove(r) => api::request::Op::MembersRemove(r),
        W::AwayServe(a) => api::request::Op::AwayServe(a),
        W::CommandSend(c) => api::request::Op::CommandSend(c),
    };
    if w.key.len() != 65 {
        return Err(refused("api/args", "The watch's key is a SEC1 point of 65 bytes."));
    }
    m.watch_admin(&hex(&w.watch), &w.key)
        .map_err(|why| refused("rights/not_admin", "The watch is no admin of the group.").details(why))?;
    let signature = Arc::new(Signature::default());
    let (name, st) = add(inner, Ps::Starting(s::Starting {}), Waits::Nothing, Work::WatchSign(signature.clone()));
    let key = Arc::new(WatchKey {
        inner: Arc::downgrade(inner),
        process: name.clone(),
        watch: w.watch.clone(),
        point: w.key,
        signature,
    });
    let engine = super::V06 { inner: inner.clone() };
    let process = name.clone();
    std::thread::spawn(move || {
        WATCH.with(|w| *w.borrow_mut() = Some(key));
        let r = cbb_engine::Engine::call(&engine, op);
        WATCH.with(|w| *w.borrow_mut() = None);
        let state = match r {
            Ok(_) => Ps::Done(s::Done::default()),
            Err(e) => failed(e, false),
        };
        set(&engine.inner, &process, state, Waits::Nothing);
    });
    Ok((name, st))
}

/// A confirm for a state that is no longer the process's.
fn stale() -> api::Error {
    refused("process/stale", "The question this answers has changed: answer the one shown now.")
}

enum Answering {
    Invite(Arc<crate::invite::Invite>),
    Created(Kept, String, api::DeviceRef),
    ChangeRoot(Option<Kept>, bool, Vec<String>),
    WatchSign(Arc<Signature>),
    Join(Arc<crate::joiner::Joiner>),
    Restore(Arc<Members>),
}

/// The group's ID in hex, as cbb_piv takes it, from the base64 or hex the
/// core gives.
fn group_hex(group: &str) -> String {
    if group.len() == 32 && group.chars().all(|c| c.is_ascii_hexdigit()) {
        return group.to_string();
    }
    b64::decode_str(group).map(|b| hex(&b)).unwrap_or_else(|| group.to_string())
}

/// The group runs and the sheet is kept: the process ends.
fn created(inner: &Arc<Inner>, name: &str, group: String, device: api::DeviceRef) {
    let state = Ps::Done(s::Done { device: Some(device), group, admitted_by: None, root_generation: 1 });
    set(inner, name, state, Waits::Nothing);
}

/// The preview of the change of the main device, once the recovery key is
/// given.
fn preview(inner: &Arc<Inner>, name: &str, recovery: Value) -> Result<(), api::Error> {
    preview_leaving(inner, name, recovery, Vec::new())
}

/// The preview of a change of the main device that leaves the devices
/// `leave` out, which the person's yes then writes.
fn preview_leaving(inner: &Arc<Inner>, name: &str, recovery: Value, leave: Vec<String>) -> Result<(), api::Error> {
    let p = inner.manage_unsigned("change_preview", json!({ "recovery": recovery, "leave_out": leave }))?;
    let rows = p
        .at("rows")
        .as_array()
        .map(|rows| {
            rows.iter()
                .map(|r| s::preview::Row {
                    device: Some(device_ref(&text(r.at("device")), &text(r.at("name")))),
                    os: text(r.at("os")),
                    outcome: if r.at("frozen").as_bool() == Some(true) {
                        "frozen".into()
                    } else {
                        text(r.at("outcome"))
                    },
                })
                .collect()
        })
        .unwrap_or_default();
    let waiting = p.at("waiting").as_bool().unwrap_or(false);
    if let Some(slot) = lock(&inner.procs.map).get_mut(name) {
        slot.work = Work::ChangeRoot { recovery: Some(keep(&recovery)), over_waiting: waiting, leave_out: leave };
    }
    let state = Ps::Preview(s::Preview { rows, waiting });
    set(inner, name, state, Waits::Preview);
    Ok(())
}

/// The request with the transport the app named, if it named one.
fn with_transport(mut req: Value, transport: &str) -> Value {
    if !transport.is_empty() {
        put(&mut req, "transport", json!(transport));
    }
    req
}

/// A step on a YubiKey through the host's card callback (src/piv.rs).
fn piv(inner: &Inner, mut req: Value) -> Result<Value, api::Error> {
    let transmit =
        inner.host.transmit.ok_or_else(|| error::unavailable("recovery.card: the app has no card callback"))?;
    if req.get("transport").is_none() {
        put(&mut req, "transport", json!("apdu"));
    }
    json_answer(&crate::piv::run(req.to_string().as_bytes(), transmit, inner.host.ctx as usize), Kind::Failed)
}

/// host.card: seals or opens the recovery secret on a YubiKey.
pub(super) fn card(inner: &Inner, c: api::HostCard) -> Result<api::HostCardResult, api::Error> {
    use api::host_card::Op;
    let mut req = match c.op.ok_or_else(|| refused("api/args", "Say whether to seal or open."))? {
        Op::Seal(s) => {
            let recovery = if s.recovery.starts_with("CBBR") {
                json!({ "qr": s.recovery })
            } else {
                json!({ "text": s.recovery })
            };
            json!({
                "op": "seal", "pin": s.pin, "recovery": recovery,
                "management": (!s.management.is_empty()).then(|| b64::encode(&s.management)),
            })
        }
        Op::Open(o) => json!({ "op": "open", "pin": o.pin }),
    };
    put(&mut req, "group", json!(c.group));
    let r = piv(inner, with_transport(req, &c.transport))?;
    Ok(api::HostCardResult {
        slot: r.at("slot").as_u64().unwrap_or_default() as u32,
        default_key: r.at("default_key").as_bool().unwrap_or(false),
        secret: cbb_engine::v06::convert::b64_field(r.at("secret")),
    })
}

pub(super) fn next(inner: &Inner, n: api::ProcessNext) -> Answer {
    let wait = Duration::from_millis(u64::from(n.timeout_ms).min(60_000));
    let until = Instant::now().checked_add(wait).unwrap_or_else(Instant::now);
    let mut map = lock(&inner.procs.map);
    loop {
        let slot = map.get(&n.process).ok_or_else(|| refused("process/unknown", "There is no such process."))?;
        if slot.version > n.version || slot.ended() {
            return Ok(R::ProcessState(state_of(&n.process, slot)));
        }
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(R::ProcessState(state_of(&n.process, slot)));
        }
        map = inner.procs.changed.wait_timeout(map, left).map(|(g, _)| g).unwrap_or_else(|e| e.into_inner().0);
    }
}

pub(super) fn close(inner: &Inner, c: api::ProcessClose) -> Answer {
    let ev = {
        let mut map = lock(&inner.procs.map);
        let slot = map.remove(&c.process).ok_or_else(|| refused("process/unknown", "There is no such process."))?;
        slot.stop();
        (!slot.ended()).then(|| api::ProcessState {
            process: c.process.clone(),
            version: slot.version.saturating_add(1),
            state: Some(Ps::Closed(s::Closed { reason: "closed".into() })),
        })
    };
    inner.procs.changed.notify_all();
    if let Some(ev) = ev {
        inner.emit(api::event::Event::Process(ev));
    }
    Ok(R::Done(api::Done {}))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A process that ended keeps no recovery key; one under way keeps it.
    #[test]
    fn an_ended_process_keeps_no_recovery_key() {
        let slot = |state, work| Slot { version: 1, state, waits: Waits::Nothing, work };
        let created = || Work::Created {
            recovery: keep(&json!({ "qr": "CBBR" })),
            group: String::new(),
            device: Default::default(),
        };
        let mut s = slot(Ps::ShowRecovery(Default::default()), created());
        s.settle();
        assert!(matches!(&s.work, Work::Created { recovery, .. } if kept(recovery) == json!({ "qr": "CBBR" })));
        let mut s = slot(Ps::Done(Default::default()), created());
        s.settle();
        assert!(matches!(s.work, Work::Finished), "the sheet was answered");
        let change =
            Work::ChangeRoot { recovery: Some(keep(&json!({ "text": "x" }))), over_waiting: false, leave_out: vec![] };
        let mut s = slot(Ps::Closed(Default::default()), change);
        s.settle();
        assert!(matches!(s.work, Work::Finished), "the change was declined");
    }
}
