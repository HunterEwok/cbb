// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What one device tells another to do (docs/bus-group.md, "Commands"): to turn
//! something off or on, which may be said twice, and a remote paste or a
//! quick action, which must not happen twice.
//!
//! For the second sort the device asks for a ticket first. The ticket is
//! random, good once and for a short while, so a command that the network
//! held back arrives with a dead one, and no two clocks are compared. Such a
//! command goes out once: without an answer nobody knows whether it was
//! carried out, and the person hears that.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::carried::Code;
use crate::bus::error::Error;
use crate::bus::locks::AdminSecret;
use crate::bus::message::{Body, Id, Message, Refused, protocol};
use crate::refusal::{BUSY, NO_COMMAND};
use crate::secret::Redacted;

/// How long a ticket is good, by the clock of the device that gave it.
pub const TICKET_MS: u64 = 30_000;
/// How long a device waits for the outcome.
pub const WAIT_MS: u64 = 30_000;
/// The first wait before the same thing is said again; each next one is
/// twice as long.
pub(crate) const AGAIN_MS: u64 = 3_000;
/// The pauses before the questions of an admin how a code stands that it gave to
/// the host, in milliseconds; the last one goes on. They begin anew when
/// something is new.
const ASKS_MS: [u64; 6] = [0, 1_000, 2_000, 3_000, 5_000, 10_000];
/// The tickets a device has out at once, for one device and in all.
const TICKETS_EACH: usize = 2;
const TICKETS: usize = 32;
/// The commands of others a device carries out at once.
const MAX_TAKEN: usize = 8;
/// The longest while something is turned off for from another device: 30
/// days.
pub const MAX_FOR_MS: u64 = 2_592_000_000;
/// The longest text of a paste, in bytes.
pub const MAX_PASTE: usize = 1 << 20;
/// The longest name of a quick action, in bytes.
pub const MAX_ACTION: usize = 64;
/// The longest reason of a refusal, in bytes.
pub const MAX_REASON: usize = 512;

/// The pause before the question number `n`, the first of which is 0.
pub(crate) fn asks_after(n: usize) -> u64 {
    ASKS_MS.get(n).or(ASKS_MS.last()).copied().unwrap_or_default()
}

/// What another device can turn off or on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch {
    /// The device gives no copies of its own.
    Mute,
    /// It exchanges copies.
    Exchange,
    /// It takes remote pastes.
    Paste,
    /// It runs quick actions.
    Actions,
    /// It exchanges over the internet.
    Internet,
    /// It serves the group as its hub.
    Hub,
}

impl Switch {
    const ALL: [(Switch, u64); 6] = [
        (Switch::Mute, 1),
        (Switch::Exchange, 2),
        (Switch::Paste, 3),
        (Switch::Actions, 4),
        (Switch::Internet, 5),
        (Switch::Hub, 6),
    ];

    /// Its number in a message.
    pub fn number(self) -> u64 {
        Switch::ALL.iter().find(|(s, _)| *s == self).map_or(0, |(_, n)| *n)
    }

    /// The switch with this number, if this version knows it.
    pub fn from_number(number: u64) -> Option<Switch> {
        Switch::ALL.iter().find(|(_, n)| *n == number).map(|(s, _)| *s)
    }
}

/// `set`: turns something of a device off or on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Set {
    /// What.
    pub switch: Switch,
    /// On or off.
    pub on: bool,
    /// For how long, in milliseconds; 0 until somebody turns it back.
    pub for_ms: u64,
}

/// What a remote paste pastes.
#[derive(Clone, PartialEq, Eq)]
pub enum What {
    /// This text.
    Text(Zeroizing<String>),
    /// The group's copy with this ID.
    Copy(Id),
}

/// A remote paste.
#[derive(Clone, PartialEq, Eq)]
pub struct Paste {
    /// What to paste.
    pub what: What,
    /// It is a secret.
    pub secret: bool,
    /// Typed key by key, not pasted.
    pub typed: bool,
    /// Enter after it.
    pub enter: bool,
}

impl fmt::Debug for Paste {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut s = f.debug_struct("Paste");
        match &self.what {
            What::Text(t) => s.field("text", &Redacted(t.len())),
            What::Copy(id) => s.field("copy", id),
        };
        s.field("secret", &self.secret).field("typed", &self.typed).field("enter", &self.enter).finish()
    }
}

/// What a device tells another to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// To turn something off or on.
    Set(Set),
    /// To paste.
    Paste(Paste),
    /// To run the quick action of this name.
    Action(String),
    /// To let the new device with this code in, once the person there says so.
    /// The host alone does that ([`crate::bus::carried`]).
    /// With the secret of the admin the host may do it alone
    /// ([`crate::bus::locks`]).
    Admit(Code, Option<AdminSecret>),
}

/// How it ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The device did it.
    Done,
    /// The device did not. The word is one of [`crate::refusal`] or empty,
    /// the reason is for the log.
    Refused {
        /// The word.
        word: String,
        /// The reason.
        reason: String,
    },
    /// The device was not reached: nothing happened there.
    Away,
    /// No answer came, and the device may have done it.
    Unknown,
}

impl Outcome {
    /// The refusal of this device with a word of [`crate::refusal`].
    pub fn refused(word: &str) -> Outcome {
        Outcome::Refused { word: word.into(), reason: String::new() }
    }

    /// As the answer of a message.
    pub(crate) fn body(&self) -> Body {
        match self {
            Outcome::Done => Body::Ok,
            Outcome::Refused { word, reason } => {
                let end = (0..=MAX_REASON.min(reason.len())).rev().find(|i| reason.is_char_boundary(*i));
                let reason = reason.get(..end.unwrap_or(0)).unwrap_or_default().into();
                Body::Refused(Refused { code: word.clone(), reason })
            }
            Outcome::Away | Outcome::Unknown => Body::Refused(Refused { code: BUSY.into(), reason: String::new() }),
        }
    }

    /// What the answer `r` of another device means.
    fn of(r: Refused) -> Outcome {
        // The device has no such kind of message.
        let word = if r.code == "unsupported" { NO_COMMAND.into() } else { r.code };
        Outcome::Refused { word, reason: r.reason }
    }
}

/// Who waits for the outcome.
pub type End = Box<dyn FnOnce(Outcome) + Send>;

/// What goes out.
enum Goes {
    /// A message that changes nothing twice: again until the answer comes.
    Again(Box<Body>),
    /// A command, once, with a ticket.
    Once(Order),
}

struct Sent {
    to: DeviceId,
    goes: Goes,
    /// The message that waits for an answer.
    message: Id,
    /// The ticket came and the command went out: it goes no second time.
    ordered: bool,
    /// Whether anything went out yet.
    said: bool,
    until: u64,
    next: u64,
    wait: u64,
    end: End,
}

struct Ticket {
    to: DeviceId,
    ticket: Id,
    until: u64,
}

/// The commands on their way, both ways.
#[derive(Default)]
pub(crate) struct Commands {
    sent: Vec<Sent>,
    tickets: Vec<Ticket>,
    /// What this device carries out for others: who asked, the message, and
    /// the protocol it came on.
    taken: Vec<(DeviceId, Id, u16)>,
}

impl Commands {
    /// Tells `to` to do `order`; `end` hears the outcome.
    pub fn send(&mut self, now: u64, to: DeviceId, order: Order, end: End) -> Result<(), Error> {
        let goes = match order {
            Order::Set(set) => Goes::Again(Box::new(Body::Set(set))),
            Order::Paste(_) | Order::Action(_) | Order::Admit(..) => Goes::Once(order),
        };
        self.put(now, to, goes, end)
    }

    /// Tells `to` that this device leaves the group; `end` hears when `to`
    /// knows it.
    pub fn leave(&mut self, now: u64, to: DeviceId, end: End) -> Result<(), Error> {
        self.put(now, to, Goes::Again(Box::new(Body::Leave)), end)
    }

    fn put(&mut self, now: u64, to: DeviceId, goes: Goes, end: End) -> Result<(), Error> {
        let message = Id::random()?;
        let until = now.saturating_add(WAIT_MS);
        self.sent.push(Sent { to, goes, message, ordered: false, said: false, until, next: now, wait: AGAIN_MS, end });
        Ok(())
    }

    /// When something is due, of the devices messages go to.
    pub fn deadline(&self, talks: impl Fn(DeviceId) -> bool) -> Option<u64> {
        let due = |s: &Sent| if s.ordered || !talks(s.to) { s.until } else { s.next.min(s.until) };
        self.sent.iter().map(due).min()
    }

    /// The next message that is due, to whom, and on which protocol. `talks`
    /// says whether messages go to a device now.
    pub fn due(&mut self, now: u64, talks: impl Fn(DeviceId) -> bool) -> Option<(DeviceId, u16, Message)> {
        // Whether a command that went out was carried out nobody will say
        // once the path is gone: the answer goes out once.
        let over = |s: &mut Sent| s.until <= now || (s.ordered && !talks(s.to));
        while let Some(i) = self.sent.iter_mut().position(over) {
            let s = self.sent.swap_remove(i);
            let may_be = s.ordered || (s.said && matches!(s.goes, Goes::Again(_)));
            (s.end)(if may_be { Outcome::Unknown } else { Outcome::Away });
        }
        let s = self.sent.iter_mut().find(|s| !s.ordered && s.next <= now && talks(s.to))?;
        s.said = true;
        s.next = now.saturating_add(s.wait);
        s.wait = s.wait.saturating_mul(2);
        let (on, body) = match &s.goes {
            Goes::Again(body) => (protocol::CONTROL, (**body).clone()),
            Goes::Once(_) => (protocol::COMMAND, Body::Open),
        };
        Some((s.to, on, Message { id: s.message, re: None, body }))
    }

    fn waits(&mut self, from: DeviceId, re: Id) -> Option<usize> {
        self.sent.iter().position(|s| s.to == from && s.message == re)
    }

    /// The answer to a message came.
    pub fn answered(&mut self, from: DeviceId, re: Id, refused: Option<&Refused>) {
        let Some(i) = self.waits(from, re) else { return };
        let s = self.sent.swap_remove(i);
        let done = matches!(s.goes, Goes::Again(_)) || s.ordered;
        (s.end)(match refused {
            Some(r) => Outcome::of(r.clone()),
            None if done => Outcome::Done,
            // A device that says yes instead of giving a ticket.
            None => Outcome::refused(NO_COMMAND),
        });
    }

    /// A ticket came: the command that goes out with it.
    pub fn ticket_came(&mut self, from: DeviceId, re: Id, ticket: Id) -> Result<Option<Message>, Error> {
        let Some(s) = self.waits(from, re).and_then(|i| self.sent.get_mut(i)) else { return Ok(None) };
        let Goes::Once(order) = &s.goes else { return Ok(None) };
        if s.ordered {
            return Ok(None);
        }
        s.message = Id::random()?;
        s.ordered = true;
        Ok(Some(Message { id: s.message, re: None, body: Body::Order(ticket, order.clone()) }))
    }

    /// A ticket for `to`, which asks for one.
    pub fn ticket(&mut self, now: u64, to: DeviceId) -> Result<Id, Error> {
        self.tickets.retain(|t| t.until > now);
        let ticket = Id::random()?;
        let theirs = self.tickets.iter().filter(|t| t.to == to).count();
        if theirs >= TICKETS_EACH
            && let Some(i) = self.tickets.iter().position(|t| t.to == to)
        {
            self.tickets.remove(i);
        }
        if self.tickets.len() >= TICKETS {
            self.tickets.remove(0);
        }
        self.tickets.push(Ticket { to, ticket, until: now.saturating_add(TICKET_MS) });
        Ok(ticket)
    }

    /// Takes the message `id` of `from` that asks for something, to be
    /// answered with [`Commands::done`]. False when too much is under way.
    pub fn take(&mut self, from: DeviceId, id: Id, on: u16) -> bool {
        let takes = self.taken.len() < MAX_TAKEN;
        if takes {
            self.taken.push((from, id, on));
        }
        takes
    }

    /// Whether `from` holds `ticket`, which is good no second time.
    pub fn punch(&mut self, now: u64, from: DeviceId, ticket: Id) -> bool {
        let held = self.tickets.iter().position(|t| t.to == from && t.ticket == ticket);
        held.is_some_and(|i| self.tickets.remove(i).until > now)
    }

    /// What `from` asked for in the message `id` is over: the protocol of
    /// the answer. None when nobody asked for it.
    pub fn done(&mut self, from: DeviceId, id: Id) -> Option<u16> {
        let taken = self.taken.iter().position(|(d, m, _)| (*d, *m) == (from, id))?;
        Some(self.taken.swap_remove(taken).2)
    }
}

#[cfg(test)]
mod tests {
    use alloc::sync::Arc;
    use core::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    const YOU: DeviceId = DeviceId([1; 32]);
    const OTHER: DeviceId = DeviceId([2; 32]);

    #[test]
    fn a_switch_has_one_number() {
        for (s, n) in Switch::ALL {
            assert_eq!((s.number(), Switch::from_number(n)), (n, Some(s)));
        }
        assert_eq!(Switch::from_number(7), None);
    }

    #[test]
    fn a_ticket_is_good_once_for_one_device_and_a_short_while() {
        let mut c = Commands::default();
        let first = c.ticket(0, YOU).unwrap();
        assert!(!c.punch(1, OTHER, first), "it is another device's");
        assert!(c.punch(1, YOU, first));
        assert!(!c.punch(1, YOU, first), "it was used");
        let late = c.ticket(0, YOU).unwrap();
        assert!(!c.punch(TICKET_MS, YOU, late));
        let three = [0; 3].map(|now| c.ticket(now, YOU).unwrap());
        assert_eq!(three.map(|t| c.punch(1, YOU, t)), [false, true, true], "two at once");
        let mine = c.ticket(0, YOU).unwrap();
        for n in 0..u8::try_from(TICKETS).unwrap() {
            c.ticket(0, DeviceId([n | 0x80; 32])).unwrap();
        }
        assert!(!c.punch(1, YOU, mine), "the oldest gives way");
    }

    #[test]
    fn a_device_carries_out_a_few_things_at_once() {
        let mut c = Commands::default();
        let ids: Vec<Id> = (0..=u8::try_from(MAX_TAKEN).unwrap()).map(|n| Id([n; 16])).collect();
        let taken: Vec<bool> = ids.iter().map(|id| c.take(YOU, *id, protocol::COMMAND)).collect();
        assert_eq!(taken.iter().filter(|t| **t).count(), MAX_TAKEN);
        let done = [OTHER, YOU, YOU].map(|d| c.done(d, ids[0]));
        assert_eq!(done, [None, Some(protocol::COMMAND), None]);
        assert!(c.take(YOU, ids[0], protocol::CONTROL));
    }

    #[test]
    fn a_reason_is_cut_at_a_letter() {
        let long = Outcome::Refused { word: BUSY.into(), reason: "ü".repeat(MAX_REASON) };
        let Body::Refused(r) = long.body() else { panic!("a refusal") };
        assert_eq!(r.reason.len(), MAX_REASON);
        let odd = Outcome::Refused { word: BUSY.into(), reason: alloc::format!("x{}", "ü".repeat(MAX_REASON)) };
        let Body::Refused(r) = odd.body() else { panic!("a refusal") };
        assert_eq!(r.reason.len(), MAX_REASON - 1);
    }

    #[test]
    fn an_answer_nobody_waits_for_ends_nothing() {
        let ended = Arc::new(AtomicUsize::new(0));
        let mut c = Commands::default();
        let count = ended.clone();
        let end = Box::new(move |_| {
            count.fetch_add(1, Ordering::Relaxed);
        });
        c.send(0, YOU, Order::Action("lock".into()), end).unwrap();
        let (_, on, m) = c.due(0, |_| true).unwrap();
        assert_eq!((on, &m.body), (protocol::COMMAND, &Body::Open));
        assert_eq!(c.ticket_came(OTHER, m.id, Id([3; 16])), Ok(None));
        c.answered(OTHER, m.id, None);
        let order = c.ticket_came(YOU, m.id, Id([3; 16])).unwrap().unwrap();
        assert_eq!(c.ticket_came(YOU, order.id, Id([4; 16])), Ok(None), "it goes out once");
        assert!(c.due(20_000, |_| true).is_none());
        c.answered(OTHER, order.id, None);
        assert_eq!(ended.load(Ordering::Relaxed), 0, "only the device it went to ends it");
        c.answered(YOU, order.id, None);
        assert_eq!((ended.load(Ordering::Relaxed), c.deadline(|_| true)), (1, None));
    }
}
