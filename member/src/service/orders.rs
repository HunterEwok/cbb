// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What another device of the group tells this computer to do
//! (`cbb_engine::cpb::Place::command`): a remote paste, a quick action, and
//! turning both off. Each goes through the switches of this computer's own
//! user first, and is kept in this computer's log of pastes or actions.

use cbb_api::v1::{self as api, command_send::paste::What, event::Event as E, request::Op, response::Result as R};
use cbb_core::bytes::hex;
use cbb_core::refusal;
use cbb_engine::Engine as _;
use cbb_engine::cpb::{Command, Commander};
use cbb_engine::error::{self, Details};

use super::*;

/// How long the service waits before it restarts at another device's
/// request, so that the answer reaches that device first.
const RESTART_AFTER: Duration = Duration::from_millis(500);

/// How long the group's copy of a remote paste has to come, when the command
/// was faster.
const COPY_WAIT: Duration = Duration::from_secs(5);
/// How long the user's session has to put images or files in.
const COPY_PASTE_WAIT: Duration = Duration::from_secs(8);

/// A remote paste.
struct RemotePaste {
    /// Its text, or the ID of the group's copy, in hex.
    text: String,
    /// It is a copy of images or files, whose ID `text` is.
    media: bool,
    secret: bool,
    /// Typed out rather than pasted.
    typed: bool,
    enter: bool,
}

impl RemotePaste {
    fn method(&self) -> &'static str {
        if self.typed { "type" } else { "paste" }
    }

    fn kind(&self) -> &'static str {
        match self {
            RemotePaste { media: true, .. } => "media",
            RemotePaste { secret: true, .. } => "secret",
            _ => "text",
        }
    }
}

/// Whom the limits per device count a command for.
fn key_of(from: &Commander) -> String {
    hex(&from.device.id)
}

/// How a command ended, as the engine tells its sender.
fn outcome(e: Ended) -> Result<(), api::Error> {
    match e.status.as_str() {
        "done" => Ok(()),
        "refused" => Err(error::command_refused(&e.why, &e.reason)),
        _ => Err(error::failed("command/failed", "The device could not do it.").details(e.reason)),
    }
}

fn not_saved(e: &Error) -> api::Error {
    error::failed("computer/save", "This computer could not keep the setting.").details(e.for_log())
}

impl Service {
    /// The outcome of a paste or of the quick action `action` from the device
    /// `who`. A refusal that this computer's user can lift here becomes a
    /// notice, with which the app offers to.
    fn ended(&self, who: &str, action: &str, e: Ended) -> Result<(), api::Error> {
        if let Some(n) = self.refusals.note(&e.why, who, action, uptime::wall_ms()) {
            self.api.emit(E::GroupNotice(n));
            self.notices_changed();
        }
        outcome(e)
    }

    pub(super) fn carry_out(&self, from: &Commander, command: Command) -> Result<(), api::Error> {
        let who = &from.device.name;
        match command {
            Command::Paste(p) => {
                let (text, media, secret) = match p.what {
                    Some(What::Text(text)) => (text, false, p.secret),
                    Some(What::Copy(id)) => match self.copy_to_paste(&id) {
                        Some(c) if matches!(c.kind(), api::CopyKind::Media | api::CopyKind::Files) => {
                            (hex(&id), true, false)
                        }
                        Some(c) => (c.text.clone(), false, c.kind() == api::CopyKind::Secret),
                        None => {
                            (self.log)(&cbb_core::said!("cbb: {who} asked to paste a copy that is not here"));
                            return Err(error::command_refused(refusal::COPY_MISSING, "the group's copy is not here"));
                        }
                    },
                    None => return Err(error::refused("api/args", "Say what to paste.")),
                };
                let paste = RemotePaste { text, media, secret, typed: p.r#type, enter: p.enter };
                self.ended(who, "", self.paste_from(from, &paste))
            }
            Command::Action(a) => self.ended(who, &a.id, self.act_from(from, &a.id)),
            Command::PasteOff(_) => {
                self.save_paste(remotepaste::Settings::default()).map_err(|e| not_saved(&e))?;
                (self.log)(&cbb_core::said!("cbb: {who} turned remote paste off here"));
                Ok(())
            }
            Command::ActionsOff(_) => {
                self.actions_off().map_err(|e| not_saved(&e))?;
                (self.log)(&cbb_core::said!("cbb: {who} turned the quick actions off here"));
                Ok(())
            }
            Command::Relay(r) => self.ended(who, "", self.hub_from(who, r.on)),
            // The group itself mutes this device, and turns its exchange and
            // its way over the internet off.
            Command::Mute(_) | Command::Unmute(_) | Command::SyncOff(_) | Command::SyncOn(_) | Command::AwayOff(_) => {
                Err(error::unavailable("this command, from the group"))
            }
            Command::Attest(_) => Err(error::unavailable("this command, on a computer")),
        }
    }

    /// Turns every quick action of this computer off; its user's own stay in
    /// the list.
    pub(super) fn actions_off(&self) -> Result<()> {
        let mut set = actions::load(&self.state_dir)?;
        set.all_off();
        self.save_actions(&set)
    }

    /// The device `who` makes this computer a hub, or ends that.
    fn hub_from(&self, who: &str, on: bool) -> Ended {
        let refused = |why: &str, reason: String| Ended { status: "refused".into(), why: why.into(), reason };
        if let Err(e) = self.hub.allow(on) {
            return Ended { status: "failed".into(), reason: e.for_log(), ..Default::default() };
        }
        let turned = if on { "made this computer a hub" } else { "ended this computer's being a hub" };
        (self.log)(&cbb_core::said!("cbb: {who} {turned}"));
        self.engine().hub_changed();
        if on && !self.hub.serves() {
            return refused(refusal::NOT_A_HUB, "no address leads to this computer from the internet".into());
        }
        if on && !self.internet() {
            return refused(refusal::HUB_OFF, "the way over the internet is off here".into());
        }
        Ended { status: "done".into(), ..Default::default() }
    }

    /// Whether the way over the internet is on here.
    fn internet(&self) -> bool {
        matches!(self.engine().call(Op::AwayStatus(api::AwayStatus {})), Ok(R::Away(a)) if a.on)
    }

    /// The group's copy with this ID, for which it waits a little.
    fn copy_to_paste(&self, id: &[u8]) -> Option<api::Copy> {
        let until = Instant::now() + COPY_WAIT;
        loop {
            let now = self.engine.get()?.call(Op::ClipCurrent(api::ClipCurrent {}));
            match now {
                Ok(R::ClipCurrent(c)) if c.copy.as_ref().is_some_and(|c| c.id == id) => return c.copy,
                Ok(_) if Instant::now() < until => std::thread::sleep(Duration::from_millis(100)),
                _ => return None,
            }
        }
    }

    /// Runs the quick action `name` for `from`, where this computer's user
    /// turned it on for that device.
    fn act_from(&self, from: &Commander, name: &str) -> Ended {
        let mut res = Ended { status: "refused".into(), ..Default::default() };
        match actions::load(&self.state_dir) {
            Err(e) => {
                res.status = "failed".into();
                res.reason = format!("reading the quick actions: {}", e.for_log());
            }
            Ok(set) if !set.has(name) => {
                res.why = refusal::ACTION_MISSING.into();
                res.reason = format!("this device has no action {:?}", name);
            }
            Ok(set) => {
                let role = match from.kind {
                    api::DeviceKind::Phone => "phone",
                    api::DeviceKind::Watch => "watch",
                    _ => "member",
                };
                // Where the sender's key is comes with the proof of it.
                let signer = actions::Signer { root: from.host, role: role.into(), store: String::new() };
                if let Some((word, why)) = actions::check(&set.get(name), &signer) {
                    res.why = word.into();
                    res.reason = why;
                } else if !self.acts.lock().unwrap().allow(&key_of(from), uptime::wall_ms()) {
                    res.why = refusal::TOO_MANY.into();
                    res.reason = "too many actions: at most one a second and 30 a minute from one device".into();
                } else {
                    res = self.run_action(name, &set.get(name).command);
                }
            }
        }
        if res.status == "done" {
            (self.log)(&cbb_core::said!("cbb: {} ran the action {} here", from.device.name, name));
        } else {
            (self.log)(&cbb_core::said!(
                "cbb: the action {} from {}: {}: {}",
                name,
                from.device.name,
                res.status,
                res.reason
            ));
        }
        let e = actions::Entry {
            time_ms: uptime::wall_ms(),
            by: hex(&from.device.id),
            name: from.device.name.clone(),
            unverified: false,
            action: name.into(),
            result: res.status.clone(),
            reason: res.reason.clone(),
        };
        if let Err(e) = actions::append(&self.state_dir, e) {
            (self.log)(&cbb_core::said!("cbb: keeping the action log: {}", e.for_log()));
        }
        res
    }

    /// Runs an action that passed the checks: the user's own (command) and,
    /// but on Linux, the presets of the system in the signed-in user's
    /// session through CBB's agent, as Go's sessionRunner; on Linux the
    /// presets through logind.
    fn run_action(&self, name: &str, command: &[String]) -> Ended {
        let mut res = Ended { status: "done".into(), ..Default::default() };
        if name == actions::RESTART {
            std::thread::spawn(|| {
                std::thread::sleep(RESTART_AFTER);
                RESTART.store(true, Ordering::SeqCst);
                STOP.store(true, Ordering::SeqCst);
            });
            return res;
        }
        let ran = if name == actions::LAYOUT {
            self.peripherals.next_layout()
        } else if !command.is_empty() || !cfg!(target_os = "linux") {
            self.in_session(name, command)
        } else {
            actions::run(name)
        };
        match ran {
            Ok(()) => {}
            Err(actions::Failure::Refused(why)) => (res.status, res.reason) = ("refused".into(), why),
            Err(actions::Failure::Failed(e)) => (res.status, res.reason) = ("failed".into(), e.for_log()),
        }
        res
    }

    /// Hands the action name, with command the user's own, to an agent
    /// that offers to run the actions as the user at the screen, as Go's
    /// sessionRunner: the first that answers decides.
    fn in_session(&self, name: &str, command: &[String]) -> std::result::Result<(), actions::Failure> {
        let ws: Vec<(Option<peer::Who>, SyncSender<ToWatcher>)> =
            self.watchers.lock().unwrap().iter().filter(|w| w.act).map(|w| (w.uid, w.tx.clone())).collect();
        if ws.is_empty() {
            return Err(actions::Failure::Refused(
                "nobody is signed in here with CBB's agent running, and the actions run in the user's session".into(),
            ));
        }
        let ws = act_takers(ws, peer::at_screen);
        if ws.is_empty() {
            return Err(actions::Failure::Refused(
                "CBB's agent runs here only as users who are not signed in at the screen, and the actions run in that user's session".into(),
            ));
        }
        let mut reasons: Vec<String> = Vec::new();
        for tx in ws {
            let (done, answer) = mpsc::sync_channel(1);
            let a = Act { name: name.into(), command: command.to_vec(), done };
            if tx.try_send(ToWatcher::Act(a)).is_err() {
                continue;
            }
            let Ok(Ended { status, reason, .. }) = answer.recv_timeout(crate::admin::ACTION_WAIT) else {
                return Err(actions::Failure::Failed(Error::msg(cbb_core::en!("the agent did not answer"))));
            };
            match status.as_str() {
                "done" => return Ok(()),
                "refused" => return Err(actions::Failure::Refused(reason)),
                _ => reasons.push(reason),
            }
        }
        if reasons.is_empty() {
            return Err(actions::Failure::Failed(Error::msg(cbb_core::en!("the agent is busy"))));
        }
        reasons.dedup();
        Err(actions::Failure::Failed(Error::msg(reasons.join("; "))))
    }

    /// Puts the text of a remote paste from `from` where the focus is on
    /// this computer, as far as its user's switches let it.
    fn paste_from(&self, from: &Commander, body: &RemotePaste) -> Ended {
        let mut res = Ended { status: "refused".into(), ..Default::default() };
        match remotepaste::load(&self.state_dir) {
            Err(e) => {
                res.status = "failed".into();
                res.reason = format!("reading the remote paste settings: {}", e.for_log());
            }
            Ok(set) if !set.on => {
                res.why = refusal::PASTE_OFF.into();
                res.reason = format!(
                    "remote paste is off on this device; its user turns it on there with {}cbb paste-receive on",
                    crate::rootless::sudo()
                );
            }
            Ok(set) if body.enter && !set.enter => {
                res.why = refusal::ENTER_OFF.into();
                res.reason = format!(
                    "this device takes pastes without Enter only; its user allows Enter with {}cbb paste-receive on -enter",
                    crate::rootless::sudo()
                );
            }
            Ok(_) if !self.pastes.lock().unwrap().allow(&key_of(from), uptime::wall_ms()) => {
                res.why = refusal::TOO_MANY.into();
                res.reason = "too many pastes: at most one a second and 30 a minute from one device".into();
            }
            Ok(set) if body.media => res = self.inject_copy(body, set, &from.device.name),
            Ok(set) => {
                let text = remotepaste::clean(&body.text);
                match (!text.is_empty()).then(|| self.peripherals.paste(&text, set.enter, body.enter)).flatten() {
                    Some((status, reason)) => {
                        (res.status, res.reason) = (status, reason);
                    }
                    None => res = self.inject(body, &text, set, &from.device.name),
                }
            }
        }
        if res.status == "done" && body.media {
            (self.log)(&cbb_core::said!("cbb: {} pasted the group's copy {} here", from.device.name, body.text));
        } else if res.status == "done" {
            (self.log)(&cbb_core::said!("cbb: {} pasted {} bytes here", from.device.name, body.text.len()));
        } else {
            (self.log)(&cbb_core::said!("cbb: a paste from {}: {}: {}", from.device.name, res.status, res.reason));
        }
        if !body.secret {
            let e = remotepaste::Entry {
                time_ms: uptime::wall_ms(),
                by: hex(&from.device.id),
                name: from.device.name.clone(),
                unverified: false,
                len: if body.media { 0 } else { body.text.len() },
                method: body.method().into(),
                enter: body.enter,
                result: res.status.clone(),
                reason: res.reason.clone(),
            };
            if let Err(e) = remotepaste::append(&self.state_dir, e) {
                (self.log)(&cbb_core::said!("cbb: keeping the paste log: {}", e.for_log()));
            }
        }
        res
    }

    /// Hands the text to the watchers that can put it in, best target
    /// first, until one did: a desktop session, then tmux, then a text
    /// console when the user allowed consoles.
    fn inject(&self, body: &RemotePaste, text: &str, set: remotepaste::Settings, name: &str) -> Ended {
        let mut res = Ended { status: "refused".into(), ..Default::default() };
        if text.is_empty() {
            res.reason = "the text has nothing that may be pasted: only control characters".into();
            return res;
        }
        // A line break runs what comes before it wherever the focused
        // program does not take a paste bracketed: a typed text, tmux, a
        // console, and on a desktop a shell or console window that does not
        // ask for it, which no target can tell. So a text with one needs the
        // user's leave for Enter on every target.
        if text.contains('\n') && !set.enter {
            res.why = refusal::ENTER_OFF.into();
            res.reason = format!(
                "the text has a line break, which may run what comes before it, and this device takes pastes without Enter only; send it as one line, or its user allows Enter with {}cbb paste-receive on -enter",
                crate::rootless::sudo()
            );
            return res;
        }
        let mut order = vec![DESKTOP, TMUX, NEXT];
        if set.console {
            order.push(CONSOLE);
        }
        let (targets, console) = {
            let ws = self.watchers.lock().unwrap();
            let targets: Vec<(String, Option<peer::Who>, SyncSender<ToWatcher>)> = order
                .iter()
                .flat_map(|t| ws.iter().filter(move |w| w.target == *t))
                .map(|w| (w.target.clone(), w.uid, w.tx.clone()))
                .collect();
            let console = ws.iter().any(|w| w.target == CONSOLE);
            (targets, console)
        };
        if targets.is_empty() {
            let (word, why) = no_target(console, set.console, cfg!(target_os = "macos"));
            res.why = word.into();
            res.reason = why.into();
            return res;
        }
        // Only the user at the screen takes them, and a secret only where
        // the system tells who that is.
        let targets = match paste_takers(targets, body.secret, peer::at_screen) {
            Ok(t) => t,
            Err(why) => {
                res.why = refusal::LOCKED.into();
                res.reason = why.into();
                return res;
            }
        };
        let wait = inject_wait(body.method(), text.len());
        self.hand(body, text, set, name, targets, wait)
    }

    /// Hands a copy of images or files to the desktop sessions whose
    /// clipboard takes it, once all of it is here.
    fn inject_copy(&self, body: &RemotePaste, set: remotepaste::Settings, name: &str) -> Ended {
        let mut res = Ended { status: "refused".into(), ..Default::default() };
        let id = crate::releases::unhex(&body.text).unwrap_or_default();
        let limit = u64::try_from(self.limits.lock().unwrap().home).unwrap_or(0);
        let has = match self.engine().fetch(&id, limit) {
            Ok(f) => media::Forms::of(f.manifest.parts.iter().map(|p| (p.kind.as_str(), !p.path.is_empty()))),
            Err(e) => {
                res.why = refusal::COPY_MISSING.into();
                res.reason = format!("the copy's images or files did not arrive here: {} ({})", e.message, e.details);
                return res;
            }
        };
        let (targets, others) = {
            let ws = self.watchers.lock().unwrap();
            let targets = ws.iter().filter(|w| w.target == DESKTOP && w.takes.whole(has));
            let targets: Vec<_> = targets.map(|w| (w.target.clone(), w.uid, w.tx.clone())).collect();
            (targets, ws.iter().any(|w| !w.target.is_empty()))
        };
        if targets.is_empty() {
            res.why = refusal::NO_TARGET.into();
            res.reason = if others {
                "the paste targets here take only text: tmux, a text console, the ZX Spectrum Next, or a desktop whose clipboard takes no images or files"
            } else {
                "nothing on this device can paste images or files: no desktop session of CBB runs here"
            }
            .into();
            return res;
        }
        match paste_takers(targets, false, peer::at_screen) {
            Ok(targets) => self.hand(body, &body.text, set, name, targets, COPY_PASTE_WAIT),
            Err(why) => Ended { why: refusal::LOCKED.into(), reason: why.into(), ..res },
        }
    }

    /// Hands a paste to each of the targets in turn until one did it, each
    /// within `wait`.
    fn hand(
        &self,
        body: &RemotePaste,
        text: &str,
        set: remotepaste::Settings,
        name: &str,
        targets: Vec<(String, Option<peer::Who>, SyncSender<ToWatcher>)>,
        wait: Duration,
    ) -> Ended {
        let mut res = Ended { status: "refused".into(), ..Default::default() };
        let mut reasons: Vec<String> = Vec::new();
        for (target, uid, tx) in targets {
            let (done, answer) = mpsc::sync_channel(1);
            let keys = match uid {
                Some(uid) if target == DESKTOP => self.grant_keys(uid, body.enter, wait),
                _ => String::new(),
            };
            let i = Inject {
                text: text.to_string(),
                method: body.method().into(),
                enter: body.enter,
                no_lock_check: set.no_lock_check,
                keys: keys.clone(),
                kind: body.kind().into(),
                name: name.to_string(),
                done,
            };
            if tx.try_send(ToWatcher::Inject(i)).is_err() {
                self.grants.lock().unwrap().remove(&keys);
                continue;
            }
            let answered = answer.recv_timeout(wait);
            // The grant ends with the session's answer.
            self.grants.lock().unwrap().remove(&keys);
            let reason = match answered {
                Ok(i) if i.status == "done" => {
                    res.status = i.status;
                    return res;
                }
                Ok(i) => {
                    // The session's own refusal, with the catalogue's word
                    // it sent, which the sender says in its language.
                    if !i.why.is_empty() {
                        res.why = i.why;
                    }
                    res.status = i.status;
                    i.reason
                }
                Err(RecvTimeoutError::Timeout) => {
                    if res.why.is_empty() {
                        res.why = refusal::BUSY.into();
                    }
                    format!("the {target} target did not answer")
                }
                Err(RecvTimeoutError::Disconnected) => {
                    res.status = "failed".into();
                    "the connection to the paste target closed".into()
                }
            };
            if reasons.last() != Some(&reason) {
                reasons.push(reason);
            }
        }
        if reasons.is_empty() {
            res.why = refusal::BUSY.into();
            reasons.push("the paste targets here are busy; try again".into());
        }
        if res.status != "refused" {
            res.why.clear();
        }
        res.reason = reasons.join("; ");
        res
    }

    /// Makes the grant of a remote paste for uid, a desktop session's user,
    /// valid for wait, as Go's grantKeys.
    fn grant_keys(&self, uid: peer::Who, enter: bool, wait: Duration) -> String {
        grant_keys(&mut self.grants.lock().unwrap(), uid, enter, wait)
    }

    /// Answers the uinput helper's keys (Go's takeKeys): whether it may
    /// press the keys req, paste or enter, for the user uid under the grant.
    pub(super) fn take_keys(&self, grant: &str, req: &str, uid: &str) -> Result<()> {
        if take_keys(&mut self.grants.lock().unwrap(), grant, req, uid) {
            Ok(())
        } else {
            Err(Error::msg(cbb_core::en!("no remote paste asked for these keys now")))
        }
    }
}

/// Makes a grant of a remote paste for uid, a desktop session's user,
/// valid for wait, as Go's grantKeys; its token, empty when none.
pub(super) fn grant_keys(grants: &mut HashMap<String, Grant>, uid: peer::Who, enter: bool, wait: Duration) -> String {
    let mut b = [0u8; 16];
    if getrandom::fill(&mut b).is_err() {
        return String::new();
    }
    let token: String = b.iter().map(|x| format!("{x:02x}")).collect();
    let now = Instant::now();
    grants.retain(|_, g| g.until > now);
    grants.insert(token.clone(), Grant { uid, enter, pasted: false, done: false, until: now + wait });
    token
}

/// Whether the uinput helper may press the keys req, paste or enter, for
/// the user uid under the grant, as Go's takeKeys: the paste keys once,
/// then Enter once when the paste asked for it.
pub(super) fn take_keys(grants: &mut HashMap<String, Grant>, grant: &str, req: &str, uid: &str) -> bool {
    match grants.get_mut(grant) {
        Some(g) if g.until > Instant::now() && g.uid.to_string() == uid => match req {
            "paste" if !g.pasted => {
                g.pasted = true;
                true
            }
            "enter" if g.enter && g.pasted && !g.done => {
                g.done = true;
                true
            }
            _ => false,
        },
        _ => false,
    }
}

/// A paste target: its kind, its user, and what reaches it.
type Target<T> = (String, Option<peer::Who>, T);

/// The paste targets that take a remote paste: those of the user at the
/// screen, as at_screen tells, and of root and the service's own user, and
/// where the system cannot tell who is at the screen, those that are no
/// secret's. None left, it gives why, as Go's.
pub(super) fn paste_takers<T>(
    targets: Vec<Target<T>>,
    secret: bool,
    at_screen: impl Fn(peer::Who, &str) -> peer::Verdict + Copy,
) -> std::result::Result<Vec<Target<T>>, &'static str> {
    let mut why = "";
    let out: Vec<_> = targets
        .into_iter()
        .filter(|(t, uid, _)| match peer::may_take(*uid, t, at_screen) {
            peer::Verdict::Allowed => true,
            peer::Verdict::Unchecked if !secret => true,
            peer::Verdict::Unchecked => {
                why = "this device cannot tell which user is at its screen, so it takes no secret pastes; send it as a paste or a typed text";
                false
            }
            peer::Verdict::Refused => {
                if why.is_empty() {
                    why = "the paste targets here run as users who are not at the screen";
                }
                false
            }
        })
        .collect();
    if out.is_empty() { Err(why) } else { Ok(out) }
}

/// Why nothing pastes here: only a console its user did not allow, a Mac
/// without the app, or no paste target at all.
pub(super) fn no_target(console_here: bool, consoles_allowed: bool, macos: bool) -> (&'static str, &'static str) {
    if console_here && !consoles_allowed {
        (
            cbb_core::refusal::CONSOLE_OFF,
            "only a text console is here, and its user did not allow consoles (sudo cbb paste-receive on -console)",
        )
    } else if macos {
        // Only the app pastes on a Mac, as Go's: macOS lets an app press
        // keys once its user allowed it in Accessibility, and the service
        // and its agent are not apps.
        (
            cbb_core::refusal::APP_CLOSED,
            "a Mac pastes through the CBB app, and it is not open here; its user opens it and allows it in System Settings, Privacy & Security, Accessibility",
        )
    } else {
        (
            cbb_core::refusal::NO_TARGET,
            "nothing on this device can paste: no tmux or console helper of CBB, nor cbb next link, runs here",
        )
    }
}

/// The agents that run the quick actions: only those of the user at the
/// screen, as Go's sessionRunner, never where the system cannot tell.
pub(super) fn act_takers<T>(
    agents: Vec<(Option<peer::Who>, T)>,
    at_screen: impl Fn(peer::Who, &str) -> peer::Verdict + Copy,
) -> Vec<T> {
    agents
        .into_iter()
        .filter(|(uid, _)| peer::may_take(*uid, ACT, at_screen) == peer::Verdict::Allowed)
        .map(|(_, tx)| tx)
        .collect()
}

#[cfg(all(test, unix))]
mod tests;
