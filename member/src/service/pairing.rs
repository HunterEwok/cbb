// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A device joins a group on the sockets' JSON table: `pair` on the main
//! device and `join` on the new one begin it, and `process` follows it and
//! gives the person's answers (docs/core-api.md).

use std::sync::Weak;

use cbb_api::v1::{
    self as api,
    process_answer::Answer,
    process_open,
    process_state::{State, carried::Stage},
    request::Op,
};
use cbb_api::v1::{ProcessOpen, response::Result as R};
use cbb_engine::error::refused;

use super::group::{error, other_answer};
use super::*;
use crate::control::{EngineError, Process};

/// A process that nobody asks about for this long is left: who began it is
/// gone, and this device would let others in, or wait to be let in, unseen.
const LEFT_AFTER: Duration = Duration::from_secs(30);

/// In so many steps the service waits that long.
const STEPS: u32 = 30;

/// How long `process` waits for news at most.
const NEWS: Duration = Duration::from_millis(500);

/// The process that somebody follows on the socket.
pub(super) struct Followed {
    me: Weak<Service>,
    /// Its ID, and how often somebody asked about it.
    process: Mutex<Option<(String, u64)>>,
    /// The IDs of those whose place it took, one after the other, before its own.
    line: Mutex<Vec<String>>,
}

impl Followed {
    pub fn new(me: Weak<Service>) -> Followed {
        Followed { me, process: Mutex::default(), line: Mutex::default() }
    }

    /// Somebody asked about `process`, which may not be the one followed.
    pub fn asked(&self, process: &str) {
        if let Some((id, times)) = &mut *self.process.lock().unwrap()
            && id == process
        {
            *times += 1;
        }
    }

    /// The process that took the place of `process`, or this one itself.
    fn present(&self, process: &str) -> String {
        let line = self.line.lock().unwrap();
        line.iter().any(|id| id == process).then(|| line.last().cloned()).flatten().unwrap_or_else(|| process.into())
    }

    fn begin(&self, process: &str) -> Result<()> {
        *self.process.lock().unwrap() = Some((process.into(), 0));
        let (me, id) = (self.me.clone(), process.to_owned());
        let looks = std::thread::Builder::new().name("cbb-followed".into());
        looks.spawn(move || leave_unasked(&me, &id, LEFT_AFTER)).context(cbb_core::en!("cannot start a thread"))?;
        Ok(())
    }
}

/// Leaves `process` once nobody asked about it for `patience`. It is counted in
/// steps, not by a clock: some go on while the computer sleeps, and after that whoever
/// follows an invitation needs a moment to ask again.
pub(super) fn leave_unasked(me: &Weak<Service>, process: &str, patience: Duration) {
    let (step, mut quiet, mut seen) = (patience / STEPS, 0, None);
    loop {
        let Some(svc) = me.upgrade() else { return };
        let asked = match &*svc.followed.process.lock().unwrap() {
            Some((id, times)) if id == process => Some(*times),
            _ => return,
        };
        if seen != asked {
            (seen, quiet) = (asked, 0);
        }
        if quiet >= STEPS || patience.is_zero() {
            if svc.close_process(process).is_ok() {
                (svc.log)("cbb: nobody waits for the device that joins any more");
            }
            return;
        }
        drop(svc);
        std::thread::sleep(step);
        quiet += 1;
    }
}

impl Service {
    /// cbb pair on a device of the group. On the main one, with the digits or
    /// the code of the new device it looks for that one, with neither it shows a
    /// code of its own, and with the `code` of a request it asks about the device
    /// whose code an admin brought. An admin takes what was typed to the main one.
    pub(super) fn pair(&self, h: &Header, typed: &[u8]) -> Result<Message> {
        if h.code.is_empty() {
            return self.add(typed, String::new());
        }
        self.begin(process_open::Kind::AdmitRequest(process_open::AdmitRequest { request: h.code.clone() }))
    }

    fn add(&self, typed: &[u8], replaces: String) -> Result<Message> {
        let mut add = process_open::AddDevice::default();
        let typed = text(typed)?;
        if typed.contains("://") {
            add.joiner = typed;
        } else {
            add.digits = typed;
        }
        self.begins(process_open::Kind::AddDevice(add), replaces)
    }

    /// cbb pair on a device in no group: it joins by the code of the main
    /// device, or shows its own code and digits. With an invitation the person
    /// agreed to reach a server on the internet.
    pub(super) fn join(&self, h: &Header, code: &[u8]) -> Result<Message> {
        use process_open::join::Code;
        if h.kind != "invite" {
            return self.join_by(code, String::new());
        }
        let join =
            process_open::Join { code: Some(Code::Invite(text(code)?)), consent: h.consent, ..Default::default() };
        self.begin(process_open::Kind::Join(join))
    }

    fn join_by(&self, code: &[u8], replaces: String) -> Result<Message> {
        use process_open::join::{Code, OwnCode};
        let code = match text(code)? {
            code if code.is_empty() => Code::OwnCode(OwnCode::default()),
            code => Code::Qr(code),
        };
        self.begins(process_open::Kind::Join(process_open::Join { code: Some(code), ..Default::default() }), replaces)
    }

    /// cbb invite: an invitation for a device on another network.
    pub(super) fn invite(&self, h: &Header) -> Result<Message> {
        let expires_s = u32::try_from(h.expires).unwrap_or_default();
        self.begin(process_open::Kind::Invite(process_open::Invite { expires_s }))
    }

    /// Begins a process, which goes on while somebody asks about it.
    pub(super) fn begin(&self, kind: process_open::Kind) -> Result<Message> {
        self.begins(kind, String::new())
    }

    fn begins(&self, kind: process_open::Kind, replaces: String) -> Result<Message> {
        // Who watches the one before sees its end now, and waits here for this one.
        let mut line = self.followed.line.lock().unwrap();
        if line.last() != Some(&replaces) {
            *line = vec![replaces.clone()];
        }
        let R::ProcessOpen(p) = self.ask(Op::ProcessOpen(ProcessOpen { kind: Some(kind), replaces }))? else {
            return Err(other_answer("process.open"));
        };
        line.push(p.process.clone());
        drop(line);
        if let Err(e) = self.followed.begin(&p.process) {
            let _ = self.close_process(&p.process);
            return Err(e);
        }
        stands(p.process, p.state)
    }

    /// The process `code`, after what `name` says is done with it: `next` waits
    /// a little for a state newer than `seq`, `yes` and `no` answer the
    /// question that `seq` was, `digits` has the device show other digits, and
    /// `close` ends it. `watch` is `next` for a program that does nothing for the
    /// person: the process does not go on for its sake, and it hears of the one that took
    /// the place of this one. With `typed` another process takes its place, by the
    /// code of the other device or, with none, by a new one of this device:
    /// who began this one may do that, so nobody confirms it again.
    pub(super) fn process(&self, h: &Header, typed: &[u8]) -> Result<Message> {
        let process = h.code.clone();
        if h.name == "watch" {
            return self.watches(process, h.seq);
        }
        self.followed.asked(&process);
        let (answer, mut version) = match h.name.as_str() {
            "next" => (None, h.seq),
            "yes" => (Some(Answer::Confirm(true)), h.seq),
            "no" => (Some(Answer::Confirm(false)), h.seq),
            "digits" => (Some(Answer::Digits(true)), h.seq),
            // Without its ID nobody has begun it, and the service would ask nobody.
            "typed" if process.is_empty() => {
                return Err(error(refused("process/unknown", "There is no such process.")));
            }
            "typed" if self.in_group() => return self.add(typed, process),
            "typed" => return self.join_by(typed, process),
            "close" => {
                self.close_process(&process)?;
                return Ok(control::reply(Header::default(), Vec::new()));
            }
            n => return Err(Error::msg(cbb_core::en!("no such answer to a process: {}", format!("{n:?}")))),
        };
        if answer.is_some() {
            self.ask(Op::ProcessAnswer(api::ProcessAnswer { process: process.clone(), answer, version }))?;
            // What the answer changed is there.
            version = 0;
        }
        let s = self.news(&process, version)?;
        self.followed.asked(&process);
        stands(process, Some(s))
    }

    fn news(&self, process: &str, version: u64) -> Result<api::ProcessState> {
        let timeout_ms = u32::try_from(NEWS.as_millis()).unwrap_or_default();
        let next = Op::ProcessNext(api::ProcessNext { process: process.into(), version, timeout_ms });
        let R::ProcessState(s) = self.ask(next)? else { return Err(other_answer("process.next")) };
        Ok(s)
    }

    fn watches(&self, process: String, version: u64) -> Result<Message> {
        let mut now = self.followed.present(&process);
        loop {
            let news = self.news(&now, version);
            let over = !matches!(&news, Ok(s) if !matches!(s.state, Some(State::Closed(_))));
            let next = self.followed.present(&process);
            if !over || next == now {
                return stands(process, Some(news?));
            }
            now = next;
        }
    }

    fn close_process(&self, process: &str) -> Result<()> {
        self.followed.process.lock().unwrap().take_if(|(id, _)| id == process);
        self.ask(Op::ProcessClose(api::ProcessClose { process: process.into() })).map(|_| ())
    }
}

fn text(typed: &[u8]) -> Result<String> {
    let text = std::str::from_utf8(typed).context(cbb_core::en!("the code is not UTF-8 text"))?;
    Ok(text.trim().into())
}

/// Where the process stands, as the socket says it; what ended it is the
/// request's own error.
fn stands(process: String, state: Option<api::ProcessState>) -> Result<Message> {
    let state = state.unwrap_or_default();
    let mut p = Process { version: state.version, ..Default::default() };
    p.state = match state.state {
        Some(State::Starting(_)) => "connecting",
        Some(State::Connecting(c)) => {
            p.name = c.name;
            "connecting"
        }
        Some(State::ShowCode(c)) => {
            (p.qr, p.digits, p.expires_ms, p.strange) = (c.qr, c.digits, c.expires_ms, c.strange);
            p.invite = c.invite;
            if let Some(e) = c.digits_error {
                why(&mut p, &error(e));
            }
            "show"
        }
        Some(State::Confirm(c)) => {
            p.kind = match api::DeviceKind::try_from(c.kind) {
                Ok(api::DeviceKind::Computer) => "computer",
                Ok(api::DeviceKind::Phone) => "phone",
                Ok(api::DeviceKind::Watch) => "watch",
                Ok(api::DeviceKind::Small) => "board",
                _ => "",
            }
            .into();
            p.store = super::group::store(c.key).into();
            (p.name, p.then_alone, p.fingerprint) = (c.name, c.then_alone, c.fingerprint);
            p.by = c.accepted_by.map(|d| d.name).unwrap_or_default();
            "confirm"
        }
        Some(State::NeedCode(_)) => "code",
        Some(State::Carried(c)) => {
            let stage = match c.stage() {
                Stage::Waits => "waits",
                Stage::Asks => "asks",
                Stage::Looks | Stage::Unspecified => "looks",
            };
            (p.name, p.main) = (c.name, c.main.map(|d| d.name).unwrap_or_default());
            stage
        }
        Some(State::SentToRoot(_)) => "asked",
        Some(State::ShowFingerprint(f)) => {
            p.fingerprint = f.fingerprint;
            "fingerprint"
        }
        Some(State::Failed(f)) => {
            let e = error(f.error.unwrap_or_default());
            if !f.retry {
                return Err(e);
            }
            why(&mut p, &e);
            "failed"
        }
        Some(State::Done(d)) => {
            p.name = d.device.map(|d| d.name).unwrap_or_default();
            "done"
        }
        Some(State::Closed(_)) => "closed",
        _ => return Err(other_answer("process.next")),
    }
    .into();
    said(process, &p)
}

fn why(p: &mut Process, e: &Error) {
    e.message().clone_into(&mut p.error);
    p.reason = e.find::<EngineError>().map(|e| e.0.code.clone()).unwrap_or_default();
}

fn said(process: String, p: &Process) -> Result<Message> {
    let payload = serde_json::to_vec(p).context(cbb_core::en!("the state does not encode"))?;
    Ok(control::reply(Header { code: process, ..Default::default() }, payload))
}
