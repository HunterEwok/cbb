// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Commands between the devices of the group (docs/bus-group.md, "Commands"): the
//! app's as the core sends them, and those of others as the program around
//! the engine carries them out.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Weak};

use cbb_api::v1::{self as api, command_send as c};
use cbb_core::bus::DeviceId;
use cbb_core::bus::command::{self, End, Order, Outcome, Set, Switch, What};
use cbb_core::bus::error::Error as BusError;
use cbb_core::bus::mark::DeviceKind;
use cbb_core::bus::member::Member;
use cbb_core::bus::message::{Id, Text};
use cbb_core::bus::node::RequestHandle;
use cbb_core::bus::switch::Off;
use cbb_core::refusal::{self, NO_ANSWER, NO_COMMAND};
use cbb_core::remotepaste::to_paste;
use zeroize::Zeroizing;

use super::{Command, Commander, Inner, args, bus_error, done, show};
use crate::Answer;
use crate::error::{self, not_written, panic_text};

/// What the app asks of another device.
enum Asks {
    Order(Order),
    /// To paste the current copy, when it is still this one.
    Copy(Id, c::Paste),
}

/// The app's command as the core sends it.
fn asks(command: Command) -> Result<Asks, api::Error> {
    let set = |switch, on, for_ms| Ok(Asks::Order(Order::Set(Set { switch, on, for_ms })));
    match command {
        Command::Mute(m) => set(Switch::Mute, true, time(m.for_ms)?),
        Command::Unmute(_) => set(Switch::Mute, false, 0),
        Command::SyncOff(m) => set(Switch::Exchange, false, time(m.for_ms)?),
        Command::SyncOn(_) => set(Switch::Exchange, true, 0),
        Command::PasteOff(_) => set(Switch::Paste, false, 0),
        Command::ActionsOff(_) => set(Switch::Actions, false, 0),
        Command::AwayOff(_) => set(Switch::Internet, false, 0),
        Command::Action(a) if (1..=command::MAX_ACTION).contains(&a.id.len()) => Ok(Asks::Order(Order::Action(a.id))),
        Command::Action(_) => Err(args("This is no name of a quick action.")),
        Command::Paste(mut p) => match p.what.take().ok_or_else(|| args("Say what to paste."))? {
            c::paste::What::Text(t) => Ok(Asks::Order(paste(Zeroizing::new(t), &p)?)),
            c::paste::What::Copy(id) => {
                Ok(Asks::Copy(Id(id.try_into().map_err(|_| args("This is no ID of a copy."))?), p))
            }
        },
        Command::Attest(_) => Err(not_written("the proof that a device's key is in its hardware")),
        Command::Relay(r) => set(Switch::Hub, r.on, 0),
    }
}

fn paste(t: Zeroizing<String>, p: &c::Paste) -> Result<Order, api::Error> {
    let what = What::Text(Text::Here(text(t)?));
    Ok(Order::Paste(command::Paste { what, hidden: p.secret, typed: p.r#type, enter: p.enter }))
}

/// Pastes the current copy of this device on another one: a text goes with the
/// command, and images or files before it.
fn paste_copy(m: &mut Member<'_>, now: u64, to: DeviceId, id: Id, mut p: c::Paste, end: End) -> Result<(), api::Error> {
    let gone = || error::refused("clip/gone", "This copy is no longer the group's current copy.");
    let h = m.shown(now).filter(|h| h.id == id).ok_or_else(gone)?;
    if let Some(media) = h.media.clone() {
        let sent = m.paste_files(now, to, &media, p.enter, end).map(drop);
        return sent.map_err(|e| bus_error(&e));
    }
    p.secret |= h.hidden;
    // Of a hidden text that is not here the device only knows that there is one.
    let order = paste(h.text.clone().ok_or_else(gone)?, &p)?;
    m.command(now, to, order, end).map_err(|e| bus_error(&e))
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
                What::Text(Text::Here(t)) => c::paste::What::Text(t.to_string()),
                // The core has every text whole before it gives the order.
                What::Text(Text::Object(_)) => return None,
                What::Offer(id) => c::paste::What::Copy(id.0.to_vec()),
            };
            Command::Paste(c::Paste { what: Some(what), secret: p.hidden, r#type: p.typed, enter: p.enter })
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

/// What the app hears of how its command ended.
pub(super) fn ended_as(o: Outcome) -> Result<(), api::Error> {
    Err(match o {
        Outcome::Done => return Ok(()),
        Outcome::TooLong { length, limit } => bus_error(&BusError::OverLimit { length, limit }),
        Outcome::NoFiles => bus_error(&BusError::NoFiles),
        Outcome::Refused { word, reason } if refusal::ALL.contains(&word.as_str()) => {
            error::command_refused(&word, &reason)
        }
        // A word of a later version says something in the log at least.
        Outcome::Refused { word, reason } => {
            let reason = [word, reason].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(": ");
            error::command_refused("", &reason)
        }
        Outcome::Away => error::command_not_done("the device did not answer"),
        Outcome::Unknown => error::command_refused(NO_ANSWER, "no answer came"),
    })
}

impl super::Cpb {
    pub(super) fn command(&self, send: api::CommandSend) -> Answer {
        let s = &self.inner;
        s.group()?;
        let asks = asks(send.command.ok_or_else(|| args("Say which command to send."))?)?;
        let me = s.ask(|m, _, _| m.standing().me)?;
        if me.is_some() && DeviceId::from_reference(&send.device) == me {
            let Asks::Order(order) = asks else { return Err(args("This command is for another device.")) };
            s.here(order)?;
            return done();
        }
        let to = self.reached(&send.device, true)?;
        self.waits(move |m, now, end| match asks {
            Asks::Order(order) => m.command(now, to, order, end).map_err(|e| bus_error(&e)),
            Asks::Copy(id, p) => paste_copy(m, now, to, id, p, end),
        })?;
        done()
    }

    /// The other device with this ID, when something goes to it now, or with
    /// `waits` into its mailbox.
    pub(super) fn reached(&self, device: &[u8], waits: bool) -> Result<DeviceId, api::Error> {
        let unknown = || error::refused("devices/unknown", "There is no such device in the group.");
        let to = DeviceId::from_reference(device).ok_or_else(unknown)?;
        let (listed, reached) = self.inner.ask(move |m, _, _| {
            let met = m.devices().into_iter().find(|d| d.peer.id == to);
            (m.lists(to), met.is_some_and(|d| d.near || waits && d.mailbox))
        })?;
        match reached {
            true => Ok(to),
            false if listed == Some(false) => Err(unknown()),
            // One that this device did not meet yet is in the group all the same.
            false => Err(error::command_not_done("the device is offline")),
        }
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
    pub(super) fn asked(self: &Arc<Self>, m: &Member<'_>, from: DeviceId, request: RequestHandle, order: Order) {
        let met = m.devices();
        let met = met.iter().find(|d| d.peer.id == from);
        let from = Commander {
            device: self.names(m).device(from),
            host: met.is_some_and(|d| d.peer.host),
            relay: met.is_some_and(|d| d.relay),
            kind: met
                .and_then(|d| d.about.as_ref())
                .map_or(api::DeviceKind::Unspecified, |a| show::kind(DeviceKind::of(&a.form))),
        };
        let engine: Weak<Inner> = Arc::downgrade(self);
        let run = move || {
            let Some(me) = engine.upgrade() else { return };
            let how = match asked(order) {
                None => Outcome::refused(NO_COMMAND),
                Some(c) => ended(
                    catch_unwind(AssertUnwindSafe(|| me.place.command(&from, c)))
                        .unwrap_or_else(|panic| Err(error::bug("engine/panic", panic_text(&panic)))),
                ),
            };
            if let Outcome::Refused { word, reason } = &how {
                let name = &from.device.name;
                (me.setup.log)(&cbb_core::said!("a command of {name} was not carried out: {word}: {reason}"));
            }
            // A group that stopped meanwhile answers nobody.
            drop(me.ask(move |m, now, _| m.ordered(now, request, &how)));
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

    fn order(command: Command) -> Order {
        match asks(command) {
            Ok(Asks::Order(o)) => o,
            _ => panic!("it is an order"),
        }
    }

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
        ] {
            assert_eq!(asked(order(command.clone())), Some(command));
        }
        let Ok(Asks::Copy(Id(id), _)) = asks(Command::Paste(paste(c::paste::What::Copy(vec![7; 16])))) else {
            panic!("a copy of this device goes as what it holds")
        };
        assert_eq!(id, [7; 16]);
        // Nobody turns something of another device on, but its exchange and the hub.
        assert_eq!(asked(Order::Set(Set { switch: Switch::Paste, on: true, for_ms: 0 })), None);
    }

    #[test]
    fn a_command_that_cannot_go_says_why() {
        let code = |c| asks(c).err().expect("it cannot go").code;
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
        let refused = |word: &str, reason: &str| Outcome::Refused { word: word.into(), reason: reason.into() };
        assert_eq!(ended(Ok(())), Outcome::Done);
        assert_eq!(ended(Err(error::command_refused("locked", "nobody"))), refused("locked", "nobody"));
        assert_eq!(ended(Err(error::command_refused("", "a reason"))), refused("", "a reason"));
        assert_eq!(ended(Err(error::unavailable("x"))), Outcome::refused(NO_COMMAND));
        let failed = ended(Err(error::failed("a/b", "No.").details("why")));
        assert_eq!(failed, refused("", "a/b: No. (why)"));
        assert_eq!(ended_as(Outcome::Done), Ok(()));
        for (o, code, details) in [
            (refused("locked", "nobody"), "command/locked", "nobody"),
            (refused("of_later", "x"), "command/refused", "of_later: x"),
            (refused("", "x"), "command/refused", "x"),
            (Outcome::NoFiles, "clip/no_files", "the only way to the device is a server with a limit"),
            (Outcome::Away, "commands/not_done", "the device did not answer"),
            (Outcome::Unknown, "command/no_answer", "no answer came"),
        ] {
            let e = ended_as(o).unwrap_err();
            assert_eq!((e.code.as_str(), e.details.as_str()), (code, details));
        }
    }
}
