// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The code of a new device on its way over an admin (docs/bus-joining.md, "An
//! admin carries the code"): a person scans or types it on an admin, the admin
//! gives it to the host once, and asks the host from then on how it stands. The
//! person at the host decides, as about any other new device.
//!
//! A code lives in memory alone, and only until it went out.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::command::{AGAIN_MS, Order, TICKET_MS, asks_after};
use crate::bus::error::Error;
use crate::bus::group::Came;
use crate::bus::joining::{Link, Over, Step, typed};
use crate::bus::locks::AdminSecret;
use crate::bus::message::{Body, Id, Message, Refused, protocol};
use crate::refusal::{BUSY, NO_COMMAND};
use crate::secret::Redacted;

/// The host takes codes of nobody but its admins.
pub const NOT_ALLOWED: &str = "not_allowed";
/// The host cannot read the code.
pub const NOT_CODE: &str = "not_code";
/// The host knows of no such code. It says so of a code of another admin too.
pub const UNKNOWN: &str = "unknown";

/// A message for a device, and the protocol it goes on.
type Said = (DeviceId, u16, Message);

/// How long an admin holds a code for a host that is away, and how long the host
/// looks for the new device, and then waits for its person, in milliseconds: as
/// long as any code lives ([`CODE_S`](crate::bus::joining::CODE_S)).
const LIVES_MS: u64 = 300_000;
/// How much later than the life of its ticket a code counts as not taken: no
/// two clocks run alike.
const SLACK_MS: u64 = 5_000;
/// The questions an admin waits for the answers of: on a slow path the next one
/// goes before the answer.
const MAX_ASKED: usize = 8;

/// The code of a new device: the line of its QR code, or its digits.
#[derive(Clone, PartialEq, Eq)]
pub struct Code(pub(crate) Zeroizing<String>);

impl fmt::Debug for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Code").field(&Redacted(self.0.len())).finish()
    }
}

impl Code {
    /// The code that a person scanned or typed.
    pub fn of(came: &Came<'_>) -> Result<Code, Error> {
        match came {
            Came::Link(line) => {
                let link = Link::read(line)?;
                link.is_joiner()?;
                Ok(Code(link.text()))
            }
            Came::Digits(digits) => {
                let ascii = typed(digits)?;
                Ok(Code(Zeroizing::new(ascii.iter().map(|b| char::from(*b)).collect())))
            }
        }
    }

    pub(crate) fn came(&self) -> Came<'_> {
        if self.is_link() { Came::Link(&self.0) } else { Came::Digits(&self.0) }
    }

    fn is_link(&self) -> bool {
        self.0.contains(':')
    }
}

/// How a code stands, as the host tells the admin that brought it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stands {
    /// The host looks for the new device.
    Open {
        /// A new device was there whose digits are others. The right one may
        /// come still, and the admin may bring other digits.
        wrong: bool,
    },
    /// The person at the host decides about the new device.
    Asks {
        /// Its own name for itself.
        name: String,
    },
    /// The person let it in.
    In {
        /// Its name in the group.
        name: String,
        /// The device.
        device: DeviceId,
    },
    /// The person did not.
    Refused,
    /// The code is over.
    Closed(Why),
}

/// Why a code is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Its time passed. It is all the host says when it did not reach the new
    /// device, and only then: an admin learns of no address that it named
    /// whether somebody answers there.
    Late,
    /// The host could not save the request of the new device.
    Unsaved,
    /// Its person closed it, or adds a device themselves.
    Ended,
}

impl Why {
    const ALL: [(Why, &'static str); 3] = [(Why::Late, "late"), (Why::Unsaved, "not_saved"), (Why::Ended, "ended")];

    /// Its word in a message.
    pub(crate) fn word(self) -> &'static str {
        Why::ALL.iter().find(|(w, _)| *w == self).map_or("", |(_, word)| word)
    }

    /// A word of a later version says that the code is over, no more.
    pub(crate) fn of(word: &str) -> Why {
        Why::ALL.iter().find(|(_, w)| *w == word).map_or(Why::Ended, |(w, _)| *w)
    }
}

/// How far a code is that this admin carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Carried {
    /// There is no path to the host: the code waits here.
    Waits,
    /// It goes to the host, which did not say yet that it has it.
    Goes,
    /// What the host says of it.
    Stands(Stands),
    /// The end: the host did not take it, and nothing happens there. The
    /// person may begin again.
    NotTaken(NotTaken),
    /// The end: the host took it and knows nothing of it now, since it began
    /// again. Whether the device is in shows there.
    Forgotten,
}

impl Carried {
    /// Whether nothing more comes of it.
    pub fn is_over(&self) -> bool {
        match self {
            Carried::Waits | Carried::Goes | Carried::Stands(Stands::Open { .. } | Stands::Asks { .. }) => false,
            Carried::Stands(_) | Carried::NotTaken(_) | Carried::Forgotten => true,
        }
    }
}

/// Why the host did not take a code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotTaken {
    /// This device is no admin for the host, or that one is no host.
    NotAllowed,
    /// Somebody adds a device already.
    Busy,
    /// Its version of CBB takes no codes of admins.
    NoCommand,
    /// It cannot read the code.
    NotCode,
    /// It was away all the time the code lived.
    Away,
    /// It has no answer, and it says that it has no such code.
    Lost,
    /// It could not; the reason is for the log.
    Failed(String),
}

impl NotTaken {
    fn of(r: &Refused) -> NotTaken {
        match r.code.as_str() {
            NOT_ALLOWED => NotTaken::NotAllowed,
            BUSY => NotTaken::Busy,
            NO_COMMAND | "unsupported" => NotTaken::NoCommand,
            NOT_CODE => NotTaken::NotCode,
            _ => NotTaken::Failed(r.reason.clone()),
        }
    }
}

/// The code an admin carries.
pub(crate) struct Carrying {
    /// The code, until it went out, and what opens the lock of this admin.
    code: Option<(Code, Option<AdminSecret>)>,
    until: u64,
    /// Once it went out: to whom, its number and when.
    given: Option<(DeviceId, Id, u64)>,
    /// The host said that it has it.
    taken: bool,
    /// The questions that wait for an answer, and when each was asked.
    asked: Vec<(Id, u64)>,
    next: u64,
    /// How often it asked since something was new.
    step: usize,
    /// Whether the person looks at it, and whether they saw how it ended.
    watched: bool,
    seen: bool,
    stands: Carried,
}

impl Carrying {
    pub fn new(now: u64, code: Code, secret: Option<AdminSecret>) -> Carrying {
        Carrying {
            code: Some((code, secret)),
            until: now.saturating_add(LIVES_MS),
            given: None,
            taken: false,
            asked: Vec::new(),
            next: now,
            step: 0,
            watched: true,
            seen: false,
            stands: Carried::Waits,
        }
    }

    pub fn stands(&self) -> &Carried {
        &self.stands
    }

    /// To whom the code went, and its number.
    pub fn given(&self) -> Option<(DeviceId, Id)> {
        self.given.map(|(to, number, _)| (to, number))
    }

    /// One that went out before, whether this admin gave it or not.
    pub fn of_number(now: u64, to: DeviceId, number: Id) -> Carrying {
        let code = Code(Zeroizing::default());
        Carrying { code: None, given: Some((to, number, now)), stands: Carried::Goes, ..Carrying::new(now, code, None) }
    }

    /// Whether the host may have it and it is not over: no other one goes out
    /// before that, unless its digits were wrong. An admin that did not look
    /// did not hear of the end, which comes in any case: the host looks for the
    /// new device as long as a code lives, and its person has as long to answer.
    pub fn is_out(&self, now: u64) -> bool {
        let wrong = self.stands == Carried::Stands(Stands::Open { wrong: true });
        let may_live = |(_, _, given): (DeviceId, Id, u64)| now < given.saturating_add(2 * LIVES_MS);
        self.given.is_some_and(may_live) && !self.stands.is_over() && !wrong
    }

    /// The person looks at it, or no longer. False when nothing is left of it: a
    /// code that did not go out is gone with the screen, and so is an end that
    /// they saw.
    pub fn watch(&mut self, now: u64, on: bool) -> bool {
        let stays = self.given.is_some() && !(self.seen && !on);
        self.watched = on;
        self.seen |= on && self.stands.is_over();
        self.anew(now);
        stays
    }

    /// Asks at once, and often at first.
    fn anew(&mut self, now: u64) {
        (self.next, self.step) = (now, 0);
    }

    /// A session with `device` began, which may be the host.
    pub fn met(&mut self, now: u64, device: DeviceId) {
        if self.given.is_none_or(|(to, _, _)| to == device) {
            self.anew(now);
        }
    }

    fn goes(&self) -> bool {
        self.watched && !self.stands.is_over()
    }

    /// Whom it talks to: the one that got the code, or else the `host`, if
    /// messages go there now.
    fn to(&self, host: Option<DeviceId>, talks: impl Fn(DeviceId) -> bool) -> Option<DeviceId> {
        self.given.map(|(to, _, _)| to).or(host).filter(|d| talks(*d))
    }

    pub fn deadline(&self, host: Option<DeviceId>, talks: impl Fn(DeviceId) -> bool) -> Option<u64> {
        if !self.goes() {
            return None;
        }
        let next = self.to(host, talks).map(|_| self.next);
        next.into_iter().chain(self.given.is_none().then_some(self.until)).min()
    }

    /// Another state: true when the person has to see it.
    fn becomes(&mut self, now: u64, to: Carried) -> bool {
        if self.stands == to {
            return false;
        }
        if to.is_over() {
            self.code = None;
            self.seen = self.watched;
        }
        self.stands = to;
        // It has just heard: the first pause goes before the next question.
        (self.step, self.next) = (1, now.saturating_add(asks_after(1)));
        true
    }

    /// What there is to say now, to whom and on which protocol, and whether the
    /// state is another one.
    pub fn due(
        &mut self,
        now: u64,
        host: Option<DeviceId>,
        talks: impl Fn(DeviceId) -> bool,
    ) -> Result<(bool, Option<Said>), Error> {
        if !self.goes() {
            return Ok((false, None));
        }
        let to = self.to(host, talks);
        if self.given.is_none() {
            if self.until <= now {
                let seen = if !self.asked.is_empty() { NotTaken::Lost } else { NotTaken::Away };
                return Ok((self.becomes(now, Carried::NotTaken(seen)), None));
            }
            let goes = if to.is_some() { Carried::Goes } else { Carried::Waits };
            let new = self.stands != goes;
            self.stands = goes;
            let Some(to) = to.filter(|_| self.next <= now) else { return Ok((new, None)) };
            // The question for a ticket changes nothing on the host: the same one
            // again.
            let id = self.asked.first().map_or_else(Id::random, |(id, _)| Ok(*id))?;
            self.asked = Vec::from([(id, now)]);
            self.next = now.saturating_add(AGAIN_MS);
            return Ok((new, Some((to, protocol::COMMAND, Message { id, re: None, body: Body::Open }))));
        }
        let (Some(to), Some((_, number, _)), true) = (to, self.given, self.next <= now) else {
            return Ok((false, None));
        };
        let id = Id::random()?;
        if self.asked.len() >= MAX_ASKED {
            self.asked.remove(0);
        }
        self.asked.push((id, now));
        self.step = self.step.saturating_add(1);
        self.next = now.saturating_add(asks_after(self.step));
        Ok((false, Some((to, protocol::CONTROL, Message { id, re: None, body: Body::CodeState(number) }))))
    }

    fn waits(&self, re: Id) -> bool {
        self.asked.iter().any(|(id, _)| *id == re)
    }

    /// A ticket came: the message that gives the code away, once.
    pub fn ticket_came(&mut self, now: u64, from: DeviceId, re: Id, ticket: Id) -> Result<Option<Message>, Error> {
        if !self.waits(re) || self.given.is_some() || !self.goes() {
            return Ok(None);
        }
        let number = Id::random()?;
        let Some((code, secret)) = self.code.take() else { return Ok(None) };
        (self.given, self.asked) = (Some((from, number, now)), Vec::new());
        (self.step, self.next) = (1, now.saturating_add(asks_after(1)));
        Ok(Some(Message { id: number, re: None, body: Body::Order(ticket, Order::Admit(code, secret)) }))
    }

    /// The host answered: whether the state is another one now.
    pub fn answered(&mut self, now: u64, from: DeviceId, re: Id, body: &Body) -> bool {
        if self.stands.is_over() {
            return false;
        }
        match self.given {
            // It gives no ticket.
            None if self.waits(re) => match body {
                Body::Refused(r) => self.becomes(now, Carried::NotTaken(NotTaken::of(r))),
                _ => false,
            },
            Some((to, number, _)) if (to, number) == (from, re) => match body {
                Body::Ok => {
                    self.taken = true;
                    let new = matches!(self.stands, Carried::Goes) && {
                        self.stands = Carried::Stands(Stands::Open { wrong: false });
                        true
                    };
                    self.anew(now);
                    new
                }
                Body::Refused(r) if !self.taken => self.becomes(now, Carried::NotTaken(NotTaken::of(r))),
                _ => false,
            },
            Some((to, _, given)) if to == from => {
                let Some(at) = self.asked.iter().position(|(id, _)| *id == re) else { return false };
                // An older answer that comes later says nothing new.
                let Some((_, asked)) = self.asked.drain(..=at).next_back() else { return false };
                match body {
                    Body::Code(stands) => {
                        self.taken = true;
                        self.becomes(now, Carried::Stands(stands.clone()))
                    }
                    Body::Refused(r) if r.code == NOT_ALLOWED => {
                        self.becomes(now, Carried::NotTaken(NotTaken::NotAllowed))
                    }
                    Body::Refused(r) if r.code == UNKNOWN && self.taken => self.becomes(now, Carried::Forgotten),
                    // The question may be there before the code: only once no
                    // ticket is good any more is it sure not to come.
                    Body::Refused(r)
                        if r.code == UNKNOWN && asked >= given.saturating_add(TICKET_MS).saturating_add(SLACK_MS) =>
                    {
                        self.becomes(now, Carried::NotTaken(NotTaken::Lost))
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }
}

/// A code that an admin brought to this host.
struct Bring {
    by: DeviceId,
    /// The ID of the message it came in.
    number: Id,
    /// Digits, which no device may have now.
    digits: bool,
    stands: Stands,
    until: u64,
    /// What opens the lock of the admin, until the device that came is in or the
    /// code is over.
    secret: Option<AdminSecret>,
}

impl Bring {
    fn is_open(&self) -> bool {
        matches!(self.stands, Stands::Open { .. } | Stands::Asks { .. })
    }
}

/// The codes admins brought to this host, the last one of each; at most one is
/// open. What a code was is not here.
#[derive(Default)]
pub(crate) struct Brought(Vec<Bring>);

impl Brought {
    fn open(&mut self) -> Option<&mut Bring> {
        self.0.iter_mut().find(|b| b.is_open())
    }

    /// Who brought the code that is open.
    pub fn by(&self) -> Option<DeviceId> {
        self.0.iter().find(|b| b.is_open()).map(|b| b.by)
    }

    /// Whether a code of `by` can come now, while a joining goes on or not
    /// (`joins`). Its digits that were wrong make room for other ones.
    pub fn has_room(&self, by: DeviceId, joins: bool) -> bool {
        match self.0.iter().find(|b| b.is_open()) {
            Some(b) => b.by == by && b.stands == Stands::Open { wrong: true },
            None => !joins,
        }
    }

    /// The host took a code.
    pub fn takes(&mut self, now: u64, by: DeviceId, number: Id, code: &Code, secret: Option<AdminSecret>) {
        self.0.retain(|b| b.by != by);
        let until = now.saturating_add(LIVES_MS);
        let (digits, stands) = (!code.is_link(), Stands::Open { wrong: false });
        self.0.push(Bring { by, number, digits, stands, until, secret });
    }

    /// Whether a secret came with the code of `by`, which is open.
    pub fn has_secret(&self, by: DeviceId) -> bool {
        self.0.iter().any(|b| b.by == by && b.is_open() && b.secret.is_some())
    }

    /// Gives away the secret that came with the code of `by`, which is open.
    pub fn secret(&mut self, by: DeviceId) -> Option<AdminSecret> {
        self.open().filter(|b| b.by == by).and_then(|b| b.secret.take())
    }

    /// How the code `number` stands, for the device that asks. None for one that
    /// it did not bring.
    pub fn stands(&self, asks: DeviceId, number: Id) -> Option<&Stands> {
        self.0.iter().find(|b| (b.by, b.number) == (asks, number)).map(|b| &b.stands)
    }

    /// The open code ends as `stands` says.
    pub fn ends(&mut self, stands: Stands) {
        if let Some(b) = self.open() {
            (b.stands, b.secret) = (stands, None);
        }
    }

    /// The joining got to `step`.
    pub fn went(&mut self, now: u64, step: &Step) {
        match step {
            Step::Asks { name, by: Some(by), .. } => {
                // It may come at the end of its time.
                if let Some(b) = self.0.iter_mut().find(|b| b.by == *by) {
                    (b.stands, b.until) = (Stands::Asks { name: name.clone() }, now.saturating_add(LIVES_MS));
                }
            }
            // Of an address in a QR code nobody hears that a device is there.
            Step::Wrong => {
                if let Some(Bring { digits: true, stands: Stands::Open { wrong }, .. }) = self.open() {
                    *wrong = true;
                }
            }
            Step::Over(Over::Unsaved) => self.ends(Stands::Closed(Why::Unsaved)),
            // Whatever failed on the way, the admin hears of it when the time
            // is up, not when it happened.
            _ => {}
        }
    }

    /// When the time of the open code is up.
    pub fn deadline(&self) -> Option<u64> {
        self.0.iter().filter(|b| b.is_open()).map(|b| b.until).min()
    }

    /// The time of the open code may be up. True when a device waits for the
    /// person because of it: nobody answered.
    pub fn tick(&mut self, now: u64) -> bool {
        let Some(b) = self.open().filter(|b| b.until <= now) else { return false };
        let asked = matches!(b.stands, Stands::Asks { .. });
        (b.stands, b.secret) = (Stands::Closed(Why::Late), None);
        asked
    }

    /// Forgets what `by` brought.
    pub fn forget(&mut self, by: DeviceId) {
        self.0.retain(|b| b.by != by);
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use super::*;

    const ADMIN: DeviceId = DeviceId([1; 32]);
    const CODE: Id = Id([2; 16]);

    /// The host took this code of the admin at the time 0.
    fn brought(code: &str) -> Brought {
        let mut b = Brought::default();
        b.takes(0, ADMIN, CODE, &Code(Zeroizing::new(code.to_string())), None);
        b
    }

    /// Whatever ends the joining on the way, the admin hears of it when the
    /// time is up and no sooner, and always the same.
    #[test]
    fn what_ends_on_the_way_shows_at_the_end_of_the_time() {
        for over in [Over::Lost, Over::Tried, Over::Late] {
            for code in ["cbb://joiner?AAAA", "12345678"] {
                let mut b = brought(code);
                b.went(1_000, &Step::Over(over));
                assert!(!b.tick(LIVES_MS - 1));
                assert_eq!(b.stands(ADMIN, CODE), Some(&Stands::Open { wrong: false }), "{over:?} of {code}");
                b.tick(LIVES_MS);
                assert_eq!(b.stands(ADMIN, CODE), Some(&Stands::Closed(Why::Late)), "{over:?} of {code}");
            }
        }
    }

    /// That digits are wrong shows. That something is at the address of a QR
    /// code does not.
    #[test]
    fn only_digits_are_said_to_be_wrong() {
        for (code, wrong) in [("cbb://joiner?AAAA", false), ("12345678", true)] {
            let mut b = brought(code);
            b.went(1_000, &Step::Wrong);
            assert_eq!(b.stands(ADMIN, CODE), Some(&Stands::Open { wrong }), "{code}");
        }
    }
}
