// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The code of a new device on its way over an admin (docs/bus-joining.md, "An
//! admin carries the code"): a person scans or types it on an admin, the admin
//! gives it to the host once, and asks the host from then on how it stands. The
//! person at the host decides, as about any other new device.
//!
//! The code is a request that the bus gives the host once, and the question how it
//! stands is one that only reads. A code lives in memory alone, and only until it
//! went out: it never lies in a mailbox.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::bus::group::Came;
use crate::bus::joining::{Link, Over, Step, typed};
use crate::bus::limits::COMMAND_MS;
use crate::bus::locks::AdminSecret;
use crate::bus::message::{Bring as Request, Code as Refusal, Id, Made, code};
use crate::bus::node::Answer;
use crate::secret::Redacted;

/// How long an admin holds a code for a host that is away, and how long the host
/// looks for the new device, and then waits for its person, in milliseconds: as
/// long as any code lives ([`CODE_S`](crate::bus::joining::CODE_S)).
const LIVES_MS: u64 = 300_000;
/// How much later than its last moment a code counts as not taken: no two
/// clocks run alike.
const SLACK_MS: u64 = 5_000;
/// The pauses between the questions how a code stands, from the moment that
/// something of it was new; the last one again and again.
const ASKS_MS: [u64; 6] = [0, 1_000, 2_000, 3_000, 5_000, 10_000];

/// The pause after so many questions.
fn asks_after(asked: usize) -> u64 {
    ASKS_MS.get(asked).or(ASKS_MS.last()).copied().unwrap_or(0)
}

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
                link.has_place()?;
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
    const ALL: [(Why, u64); 3] = [(Why::Late, 1), (Why::Unsaved, 2), (Why::Ended, 3)];

    /// Its number in a message.
    pub(crate) fn number(self) -> u64 {
        Why::ALL.iter().find(|(w, _)| *w == self).map_or(0, |(_, n)| *n)
    }

    /// A number of a later version says that the code is over, no more.
    pub(crate) fn of(number: u64) -> Why {
        Why::ALL.iter().find(|(_, n)| *n == number).map_or(Why::Ended, |(w, _)| *w)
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
    fn of(refusal: Refusal, reason: &str) -> NotTaken {
        match refusal {
            Refusal::NOT_ALLOWED => NotTaken::NotAllowed,
            Refusal::BUSY => NotTaken::Busy,
            Refusal::NOT_SUPPORTED => NotTaken::NoCommand,
            code::NOT_CODE => NotTaken::NotCode,
            // It was under way for too long.
            code::LATE => NotTaken::Lost,
            other => {
                let gap = if reason.is_empty() { "" } else { ": " };
                NotTaken::Failed(format!("code {:#06x}{gap}{reason}", other.value()))
            }
        }
    }
}

/// What an admin has to send for a code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Asks {
    /// The code itself.
    Code(Id),
    /// How it stands.
    State(Id),
}

/// The code an admin carries.
pub(crate) struct Carrying {
    /// The code, until it went out, and what opens the lock of this admin.
    code: Option<(Code, Option<AdminSecret>)>,
    /// Its number, by which the admin asks for it.
    number: Id,
    until: u64,
    /// Once it went out: to whom, and when.
    given: Option<(DeviceId, u64)>,
    /// The host said that it has it.
    taken: bool,
    next: u64,
    /// How often it asked since something was new.
    step: usize,
    /// Whether the person looks at it, and whether they saw how it ended.
    watched: bool,
    seen: bool,
    stands: Carried,
}

impl Carrying {
    pub fn new(now: u64, code: Code, secret: Option<AdminSecret>) -> Result<Carrying, Error> {
        let code = Some((code, secret));
        Ok(Carrying { code, ..Carrying::of_number(now, None, Id::random()?) })
    }

    /// One that went out to `to` before, whether this admin gave it or not.
    pub fn of_number(now: u64, to: Option<DeviceId>, number: Id) -> Carrying {
        Carrying {
            code: None,
            number,
            until: now.saturating_add(LIVES_MS),
            given: to.map(|to| (to, now)),
            taken: false,
            next: now,
            step: 0,
            watched: true,
            seen: false,
            stands: if to.is_some() { Carried::Goes } else { Carried::Waits },
        }
    }

    pub fn stands(&self) -> &Carried {
        &self.stands
    }

    /// To whom the code went, and its number.
    pub fn given(&self) -> Option<(DeviceId, Id)> {
        self.given.map(|(to, _)| (to, self.number))
    }

    /// What the host gets, `made` now, while the code `number` did not go out.
    pub fn request(&self, number: Id, made: Made) -> Option<Request> {
        let (code, secret) = self.code.clone().filter(|_| self.number == number)?;
        Some(Request { number, made, code, secret })
    }

    /// The number of a code that waits for the host, and whether the host may take it
    /// without its person.
    pub fn waits(&self) -> Option<(Id, bool)> {
        let (_, secret) = self.code.as_ref().filter(|_| self.goes())?;
        Some((self.number, secret.is_some()))
    }

    /// The code `number` went to `to`: it is here no longer.
    pub fn went(&mut self, now: u64, to: DeviceId, number: Id) {
        if self.number == number && self.code.take().is_some() {
            self.given = Some((to, now));
            (self.step, self.next) = (1, now.saturating_add(asks_after(1)));
        }
    }

    /// Whether the host may have it and it is not over: no other one goes out
    /// before that, unless its digits were wrong. An admin that did not look
    /// did not hear of the end, which comes in any case: the host looks for the
    /// new device as long as a code lives, and its person has as long to answer.
    pub fn is_out(&self, now: u64) -> bool {
        let wrong = self.stands == Carried::Stands(Stands::Open { wrong: true });
        let may_live = |(_, given): (DeviceId, u64)| now < given.saturating_add(2 * LIVES_MS);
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
        if self.given.is_none_or(|(to, _)| to == device) {
            self.anew(now);
        }
    }

    fn goes(&self) -> bool {
        self.watched && !self.stands.is_over()
    }

    /// Whom it talks to: the one that got the code, or else the `host`, if
    /// messages go there now.
    fn to(&self, host: Option<DeviceId>, talks: impl Fn(DeviceId) -> bool) -> Option<DeviceId> {
        self.given.map(|(to, _)| to).or(host).filter(|d| talks(*d))
    }

    /// When to look at it again. `asks` says that something of it is on its way,
    /// whose end is waited for.
    pub fn deadline(&self, host: Option<DeviceId>, talks: impl Fn(DeviceId) -> bool, asks: bool) -> Option<u64> {
        if !self.goes() {
            return None;
        }
        let next = self.to(host, talks).filter(|_| !asks).map(|_| self.next);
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

    /// What there is to send now, and to whom, and whether the state is another
    /// one. `asks` says that something of it is on its way.
    pub fn due(
        &mut self,
        now: u64,
        host: Option<DeviceId>,
        talks: impl Fn(DeviceId) -> bool,
        asks: bool,
    ) -> (bool, Option<(DeviceId, Asks)>) {
        if !self.goes() {
            return (false, None);
        }
        let to = self.to(host, talks);
        let mut new = false;
        if self.given.is_none() {
            if self.until <= now {
                return (self.becomes(now, Carried::NotTaken(NotTaken::Away)), None);
            }
            let goes = if to.is_some() { Carried::Goes } else { Carried::Waits };
            new = self.stands != goes;
            self.stands = goes;
        }
        let Some(to) = to.filter(|_| self.next <= now && !asks) else { return (new, None) };
        self.step = self.step.saturating_add(1);
        self.next = now.saturating_add(asks_after(self.step));
        let what = if self.given.is_none() { Asks::Code(self.number) } else { Asks::State(self.number) };
        (new, Some((to, what)))
    }

    /// What the host answered to the code itself. Whether the state is another one
    /// now.
    pub fn code_came(&mut self, now: u64, number: Id, answer: &Answer) -> bool {
        if self.number != number || self.given.is_none() || self.stands.is_over() || self.taken {
            return false;
        }
        match answer {
            Answer::Body(_) => {
                self.taken = true;
                let new = self.stands == Carried::Goes;
                if new {
                    self.stands = Carried::Stands(Stands::Open { wrong: false });
                }
                self.anew(now);
                new
            }
            // It may have done it: the question how it stands says so.
            Answer::Error { code: Refusal::OUTCOME_UNKNOWN | Refusal::RESPONSE_NOT_KEPT, .. }
            | Answer::Version(_)
            | Answer::Nonsense => false,
            Answer::Error { code, reason } => self.becomes(now, Carried::NotTaken(NotTaken::of(*code, reason))),
        }
    }

    /// How the code `number` stands, as the host answered to a question of the
    /// time `asked`. Whether the state is another one now.
    pub fn state_came(&mut self, now: u64, asked: u64, number: Id, answer: &Answer) -> bool {
        let Some((_, given)) = self.given.filter(|_| self.number == number && !self.stands.is_over()) else {
            return false;
        };
        match answer {
            Answer::Body(b) => {
                let Ok(stands) = Stands::decode(b) else { return false };
                self.taken = true;
                self.becomes(now, Carried::Stands(stands))
            }
            Answer::Error { code: Refusal::NOT_ALLOWED, .. } => {
                self.becomes(now, Carried::NotTaken(NotTaken::NotAllowed))
            }
            Answer::Error { code: code::UNKNOWN, .. } if self.taken => self.becomes(now, Carried::Forgotten),
            // The question may be there before the code: only once the host
            // begins it no more is it sure not to come.
            Answer::Error { code: code::UNKNOWN, .. }
                if asked >= given.saturating_add(COMMAND_MS).saturating_add(SLACK_MS) =>
            {
                self.becomes(now, Carried::NotTaken(NotTaken::Lost))
            }
            Answer::Error { .. } | Answer::Version(_) | Answer::Nonsense => false,
        }
    }
}

/// A code that an admin brought to this host.
struct Bring {
    by: DeviceId,
    /// By which the admin asks for it.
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
            Step::Over(Over::Ended) => self.ends(Stands::Closed(Why::Ended)),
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

    /// However a code ends, the secret that came with it is gone from the memory
    /// of the host at once.
    #[test]
    fn the_secret_goes_with_the_code() {
        let with_secret = || {
            let mut b = Brought::default();
            let secret = AdminSecret::from_bytes(&[0xa7; 32]);
            assert!(secret.is_some());
            b.takes(0, ADMIN, CODE, &Code(Zeroizing::new("12345678".to_string())), secret);
            assert!(b.has_secret(ADMIN));
            b
        };
        let mut refused = with_secret();
        refused.ends(Stands::Closed(Why::Unsaved));
        let mut late = with_secret();
        late.tick(LIVES_MS);
        for b in [refused, late] {
            assert!(b.0.iter().all(|b| !b.is_open() && b.secret.is_none()));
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
