// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Commands between the devices of the group (docs/bus-group.md, "Commands"): the
//! app's as the core sends them, and those of others as the program around
//! the engine carries them out.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::channel;
use std::sync::{Arc, Weak};
use std::time::Duration;

use cbb_api::v1::{self as api, command_send as c, response::Result as R};
use cbb_core::bus::DeviceId;
use cbb_core::bus::command::{self, Order, Outcome, Set, Switch, What};
use cbb_core::bus::member::Member;
use cbb_core::bus::message::Id;
use cbb_core::bus::switch::Off;
use cbb_core::refusal::{self, NO_ANSWER, NO_COMMAND};
use cbb_core::remotepaste::to_paste;
use zeroize::Zeroizing;

use super::{Command, Commander, Inner, args, bus_error, show};
use crate::Answer;
use crate::error::{self, not_written, panic_text};

/// How much longer than the core the engine waits for an outcome: the core
/// always says one, unless the group stops meanwhile.
const GRACE: Duration = Duration::from_secs(5);

/// The app's command as the core sends it.
fn order(command: Command) -> Result<Order, api::Error> {
    let set = |switch, on, for_ms| Ok(Order::Set(Set { switch, on, for_ms }));
    match command {
        Command::Mute(m) => set(Switch::Mute, true, time(m.for_ms)?),
        Command::Unmute(_) => set(Switch::Mute, false, 0),
        Command::SyncOff(m) => set(Switch::Exchange, false, time(m.for_ms)?),
        Command::SyncOn(_) => set(Switch::Exchange, true, 0),
        Command::PasteOff(_) => set(Switch::Paste, false, 0),
        Command::ActionsOff(_) => set(Switch::Actions, false, 0),
        Command::AwayOff(_) => set(Switch::Internet, false, 0),
        Command::Action(a) if (1..=command::MAX_ACTION).contains(&a.id.len()) => Ok(Order::Action(a.id)),
        Command::Action(_) => Err(args("This is no name of a quick action.")),
        Command::Paste(p) => {
            let what = match p.what.ok_or_else(|| args("Say what to paste."))? {
                c::paste::What::Text(t) => What::Text(text(Zeroizing::new(t))?),
                c::paste::What::Copy(id) => {
                    What::Copy(Id(id.try_into().map_err(|_| args("This is no ID of a copy."))?))
                }
            };
            Ok(Order::Paste(command::Paste { what, secret: p.secret, typed: p.r#type, enter: p.enter }))
        }
        Command::Attest(_) => Err(not_written("the proof that a device's key is in its hardware")),
        Command::Relay(r) => set(Switch::Hub, r.on, 0),
    }
}

/// How long a switch stays off, 0 until somebody turns it back.
pub(super) fn time(ms: u64) -> Result<u64, api::Error> {
    if ms > command::MAX_FOR_MS {
        return Err(args("At most 30 days; without a time it lasts until somebody ends it."));
    }
    Ok(ms)
}

fn text(t: Zeroizing<String>) -> Result<Zeroizing<String>, api::Error> {
    let clean = Zeroizing::new(to_paste(&t).map_err(|e| error::refused("command/empty", e.message()))?);
    if clean.len() > command::MAX_PASTE {
        let too_long = cbb_core::bus::error::Error::TooLong { length: clean.len(), limit: command::MAX_PASTE };
        return Err(bus_error(&too_long));
    }
    Ok(clean)
}

/// The command another device sent, as the API names it; None for a switch
/// that only this device's own person turns on.
fn asked(order: Order) -> Option<Command> {
    Some(match order {
        Order::Set(Set { switch: Switch::Paste, on: false, .. }) => Command::PasteOff(c::Empty {}),
        Order::Set(Set { switch: Switch::Actions, on: false, .. }) => Command::ActionsOff(c::Empty {}),
        Order::Set(Set { switch: Switch::Internet, on: false, .. }) => Command::AwayOff(c::Empty {}),
        Order::Set(Set { switch: Switch::Hub, on, .. }) => Command::Relay(c::Relay { on }),
        // The core turns the other two itself.
        Order::Set(_) => return None,
        Order::Action(id) => Command::Action(c::Action { id }),
        Order::Paste(p) => {
            let what = match p.what {
                What::Text(t) => c::paste::What::Text(t.to_string()),
                What::Copy(id) => c::paste::What::Copy(id.0.to_vec()),
            };
            Command::Paste(c::Paste { what: Some(what), secret: p.secret, r#type: p.typed, enter: p.enter })
        }
    })
}

/// How the program around ended it, for the device that asked.
fn ended(r: Result<(), api::Error>) -> Outcome {
    let Err(e) = r else { return Outcome::Done };
    let word = e.code.strip_prefix("command/").filter(|w| refusal::ALL.contains(w)).unwrap_or_default();
    if !word.is_empty() || e.code == "command/refused" {
        return Outcome::Refused { word: word.into(), reason: e.details };
    }
    if e.kind == api::error::Kind::Unavailable as i32 {
        return Outcome::refused(NO_COMMAND);
    }
    Outcome::Refused { word: String::new(), reason: format!("{}: {} ({})", e.code, e.message, e.details) }
}

fn status(o: Outcome) -> (api::CommandStatus, String, String) {
    match o {
        Outcome::Done => (api::CommandStatus::Done, String::new(), String::new()),
        Outcome::Refused { word, reason } if refusal::ALL.contains(&word.as_str()) => {
            (api::CommandStatus::RefusedByTarget, reason, word)
        }
        Outcome::Refused { word, reason } => {
            // A word of a later version says something in the log at least.
            let reason = [word, reason].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(": ");
            (api::CommandStatus::RefusedByTarget, reason, String::new())
        }
        Outcome::Away => (api::CommandStatus::FailedToReach, "the device did not answer".into(), String::new()),
        Outcome::Unknown => (api::CommandStatus::Unknown, "no answer came".into(), NO_ANSWER.into()),
    }
}

impl super::Cpb {
    pub(super) fn command(&self, send: api::CommandSend) -> Answer {
        let s = &self.inner;
        s.group()?;
        let order = order(send.command.ok_or_else(|| args("Say which command to send."))?)?;
        let unknown = || error::refused("devices/unknown", "There is no such device in the group.");
        let to = DeviceId::from_reference(&send.device).ok_or_else(unknown)?;
        let known = s.ask(move |m, _, names| {
            let met = m.devices().iter().find(|d| d.peer.id == to).map(|d| d.near);
            (met, m.standing().me == Some(to), names.device(to))
        })?;
        let (near, me, device) = known;
        let result = |(status, reason, why): (api::CommandStatus, String, String)| {
            Ok(R::CommandSend(api::CommandSendResult { device: Some(device), status: status as i32, reason, why }))
        };
        match near {
            _ if me => {
                s.here(order)?;
                return result(status(Outcome::Done));
            }
            None => return Err(unknown()),
            Some(false) => {
                return result((api::CommandStatus::FailedToReach, "the device is offline".into(), "".into()));
            }
            Some(true) => {}
        }
        let (tell, told) = channel();
        let end = Box::new(move |o| drop(tell.send(o)));
        s.ask(move |m, now, _| m.command(now, to, order, end))?.map_err(|e| bus_error(&e))?;
        let waits = Duration::from_millis(command::WAIT_MS).saturating_add(GRACE);
        // A group that stopped says nothing any more, and may have sent it.
        result(status(told.recv_timeout(waits).unwrap_or(Outcome::Unknown)))
    }
}

impl Inner {
    /// What the person tells this device itself.
    fn here(self: &Arc<Self>, order: Order) -> Result<(), api::Error> {
        let Order::Set(set) = order else { return Err(args("This command is for another device.")) };
        let turned = self.ask(move |m, now, _| {
            let end = |ms: u64| Off {
                until: (ms > 0).then(|| now.saturating_add(ms)),
                wall: if ms > 0 { show::wall_ms().saturating_add(ms) } else { 0 },
                by: None,
            };
            match set.switch {
                Switch::Mute => m.mute(now, set.on.then(|| end(set.for_ms))).map(|()| true),
                Switch::Exchange => m.turn(now, (!set.on).then(|| end(set.for_ms))).map(|()| true),
                _ => Ok(false),
            }
        })?;
        match turned.map_err(|e| bus_error(&e))? {
            true => Ok(()),
            false => Err(args("This command is for another device.")),
        }
    }

    /// Another device asks for something: the program around does it on a
    /// thread of its own, and the device hears how it ended. It runs on the
    /// group's thread.
    pub(super) fn asked(self: &Arc<Self>, m: &Member<'_>, from: DeviceId, id: Id, order: Order) {
        let met = m.devices();
        let met = met.iter().find(|d| d.peer.id == from);
        let from = Commander {
            device: self.names(m).device(from),
            host: met.is_some_and(|d| d.peer.host),
            kind: met.and_then(|d| d.about.as_ref()).map_or(api::DeviceKind::Unspecified, |a| show::kind(&a.form)),
        };
        let engine: Weak<Inner> = Arc::downgrade(self);
        let run = move || {
            let Some(me) = engine.upgrade() else { return };
            let done = match asked(order) {
                None => Outcome::refused(NO_COMMAND),
                Some(c) => ended(
                    catch_unwind(AssertUnwindSafe(|| me.place.command(&from, c)))
                        .unwrap_or_else(|panic| Err(error::bug("engine/panic", panic_text(&panic)))),
                ),
            };
            if let Outcome::Refused { word, reason } = &done {
                let name = &from.device.name;
                (me.setup.log)(&cbb_core::said!("a command of {name} was not carried out: {word}: {reason}"));
            }
            let to = DeviceId::from_reference(&from.device.id);
            if let Some(to) = to {
                // A group that stopped meanwhile answers nobody.
                drop(me.ask(move |m, _, _| m.ordered(to, id, done)));
            }
        };
        if let Err(e) = std::thread::Builder::new().name("cbb-order".into()).spawn(run) {
            // The device that asked hears nothing and says so to its person.
            (self.setup.log)(&cbb_core::said!("a command of another device was not carried out: {e}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Details;

    #[test]
    fn a_command_goes_there_and_comes_out_the_same() {
        let paste = |what| c::Paste { what: Some(what), secret: true, r#type: true, enter: false };
        for command in [
            Command::PasteOff(c::Empty {}),
            Command::ActionsOff(c::Empty {}),
            Command::AwayOff(c::Empty {}),
            Command::Relay(c::Relay { on: true }),
            Command::Relay(c::Relay { on: false }),
            Command::Action(c::Action { id: "lock".into() }),
            Command::Paste(paste(c::paste::What::Text("ls".into()))),
            Command::Paste(paste(c::paste::What::Copy(vec![7; 16]))),
        ] {
            assert_eq!(asked(order(command.clone()).unwrap()), Some(command));
        }
        // Nobody turns something of another device on, but its exchange and the hub.
        assert_eq!(asked(Order::Set(Set { switch: Switch::Paste, on: true, for_ms: 0 })), None);
    }

    #[test]
    fn a_command_that_cannot_go_says_why() {
        let code = |c| order(c).unwrap_err().code;
        let paste = |what| Command::Paste(c::Paste { what, ..Default::default() });
        let text = |t: &str| paste(Some(c::paste::What::Text(t.into())));
        assert_eq!(code(paste(None)), "api/args");
        assert_eq!(code(paste(Some(c::paste::What::Copy(vec![1])))), "api/args");
        assert_eq!(code(text("\u{1b}")), "command/empty");
        assert_eq!(code(text(&"x".repeat(command::MAX_PASTE + 1))), "clip/too_long");
        assert_eq!(code(Command::Mute(c::Mute { for_ms: command::MAX_FOR_MS + 1 })), "api/args");
        assert_eq!(code(Command::Action(c::Action { id: String::new() })), "api/args");
        assert_eq!(code(Command::Attest(c::Empty {})), "engine/not_written");
    }

    #[test]
    fn every_end_has_its_status() {
        use api::CommandStatus as S;
        let refused = |word: &str, reason: &str| Outcome::Refused { word: word.into(), reason: reason.into() };
        assert_eq!(ended(Ok(())), Outcome::Done);
        assert_eq!(ended(Err(error::command_refused("locked", "nobody"))), refused("locked", "nobody"));
        assert_eq!(ended(Err(error::command_refused("", "a reason"))), refused("", "a reason"));
        assert_eq!(ended(Err(error::unavailable("x"))), Outcome::refused(NO_COMMAND));
        let failed = ended(Err(error::failed("a/b", "No.").details("why")));
        assert_eq!(failed, refused("", "a/b: No. (why)"));
        for (o, want, reason, why) in [
            (Outcome::Done, S::Done, "", ""),
            (refused("locked", "nobody"), S::RefusedByTarget, "nobody", "locked"),
            (refused("of_later", "x"), S::RefusedByTarget, "of_later: x", ""),
            (Outcome::Away, S::FailedToReach, "the device did not answer", ""),
            (Outcome::Unknown, S::Unknown, "no answer came", "no_answer"),
        ] {
            assert_eq!(status(o), (want, reason.into(), why.into()));
        }
    }
}
