// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! When a device that is not there is woken by a push message, and how
//! (docs/bus-exchange.md, "Waking a device"). This is the one place that decides it.
//!
//! Whoever needs the device asks for the push: first it looks for a straight way, then
//! the server says whether the device is connected there, and only then a push goes. One
//! need gets one loud push at most, whatever became of it, and a copy for everybody gets
//! none.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::limits::{ACTS_MS, ADDRESS_MS, ANSWER_MS, LOUD_MS, TAKES_MS};
use crate::bus::mail::Posted;

/// What a device is needed for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Need {
    /// Files or a switch for this very device: its person sees to it.
    Person,
    /// The host signs with the owner key. `asks` says that its person has to confirm it;
    /// else the host does it alone.
    OwnerKey {
        /// Whether it has to.
        asks: bool,
    },
    /// The host lets this device into its session: before that it exchanges nothing.
    Host,
}

impl Need {
    /// What goes first.
    fn first(self) -> Push {
        match self {
            Need::Person | Need::OwnerKey { asks: true } => Push::Loud,
            Need::OwnerKey { asks: false } | Need::Host => Push::Silent,
        }
    }

    /// Whether the device may ring: for what this device needs by itself only while a
    /// person waits here, or the host would ring at night for a server in a cupboard.
    fn may_ring(self, acts: bool) -> bool {
        self != Need::Host || acts
    }
}

/// A push message. It says nothing of what it is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Push {
    /// The system starts the app for a moment, and the person notices nothing.
    Silent,
    /// The person sees and hears a notification.
    Loud,
}

/// Whether a person acts at this device now. They do while the app is on the screen, and
/// for [`ACTS_MS`] after they copied something here or told the app to do something: the
/// app and the terminal say so. What the system or the app does by itself is no such
/// thing: a start, a change of the network, a timer, a question how things stand.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Person {
    on_screen: bool,
    last: Option<u64>,
}

impl Person {
    /// The person did something here.
    pub fn did(&mut self, now: u64) {
        self.last = Some(now);
    }

    /// The app came to the screen, or left it.
    pub fn on_screen(&mut self, now: u64, on: bool) {
        if core::mem::replace(&mut self.on_screen, on) || on {
            self.did(now);
        }
    }

    pub fn acts(&self, now: u64) -> bool {
        self.on_screen || self.last.is_some_and(|at| now < at.saturating_add(ACTS_MS))
    }
}

/// What the server said about the device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    /// It was not asked.
    Not,
    /// It is being asked, by this token, since then.
    Asks(u64, u64),
    /// Asked at that time, it said that the device is connected (true) or is not.
    Said(u64, bool),
    /// Asked at that time, it did not say.
    Unknown(u64),
    /// The device was heard at that time.
    Heard(u64),
}

/// What is to be done now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// Nothing before this time, if there is one.
    Wait(Option<u64>),
    /// To ask the server whether the device is connected.
    Look,
    /// To send this push.
    Push(Push),
}

/// One need of a device that is not there.
#[derive(Clone, Debug)]
pub(crate) struct Call {
    need: Need,
    since: u64,
    /// When the silent push went.
    silent: Option<u64>,
    /// No more pushes go.
    over: bool,
    look: Look,
}

impl Call {
    pub fn new(now: u64, need: Need) -> Call {
        Call { need, since: now, silent: None, over: false, look: Look::Not }
    }

    pub fn since(&self) -> u64 {
        self.since
    }

    /// The next push, the time before which it does not go, and since when the word of
    /// the server counts for it.
    fn next(&self) -> Option<(Push, u64, u64)> {
        if self.over {
            return None;
        }
        Some(match self.silent {
            None => (self.need.first(), self.since.saturating_add(ANSWER_MS), self.since),
            Some(at) => (Push::Loud, at.saturating_add(LOUD_MS), at.saturating_add(LOUD_MS)),
        })
    }

    /// What is to be done while the device has no straight way here. `open` says that this
    /// device is connected to its own server, `acts` that a person acts here.
    pub fn step(&self, now: u64, open: bool, acts: bool) -> Step {
        let Some((push, at, fresh)) = self.next() else { return Step::Wait(None) };
        if !open || push == Push::Loud && !self.need.may_ring(acts) {
            return Step::Wait(None);
        }
        let later = |then: u64, step: Step| if now >= then { step } else { Step::Wait(Some(then)) };
        match self.look {
            // No answer came at all: that server is asked anew.
            Look::Asks(_, asked) => later(asked.saturating_add(LOUD_MS), Step::Look),
            Look::Said(asked, false) if asked >= fresh => later(at, Step::Push(push)),
            // It may be gone without a word.
            Look::Said(asked, true) if asked >= fresh => later(asked.saturating_add(LOUD_MS), Step::Look),
            Look::Unknown(asked) if asked >= fresh => later(asked.saturating_add(TAKES_MS), Step::Look),
            // By then one that comes is connected, and one that was closed is not.
            Look::Heard(heard) if heard >= fresh => later(heard.saturating_add(ANSWER_MS), Step::Look),
            _ => later(fresh, Step::Look),
        }
    }

    /// The push that [`Call::step`] named is on its way: it does not go again, whatever
    /// becomes of it.
    pub fn went(&mut self, now: u64, push: Push) {
        match push {
            Push::Silent => self.silent = Some(now),
            Push::Loud => self.over = true,
        }
    }

    /// The server is asked now, by this token; None when nothing could be asked.
    pub fn asks(&mut self, now: u64, token: Option<u64>) {
        self.look = token.map_or(Look::Unknown(now), |t| Look::Asks(t, now));
    }

    /// What the server said. False when this was not asked here.
    pub fn said(&mut self, token: u64, how: &Posted) -> bool {
        let Look::Asks(t, asked) = self.look else { return false };
        if t != token {
            return false;
        }
        self.look = match how {
            Posted::Taken { connected } => Look::Said(asked, *connected),
            // A mailbox that is gone is that of a device that was not there for long.
            Posted::Away | Posted::Refused(_) => Look::Said(asked, false),
            Posted::Failed => Look::Unknown(asked),
        };
        true
    }

    /// The device was heard at `at`. True when that is newer than what is known of it.
    pub fn heard(&mut self, at: u64) -> bool {
        let known = match self.look {
            Look::Not => self.since,
            Look::Asks(_, at) | Look::Said(at, _) | Look::Unknown(at) | Look::Heard(at) => at,
        };
        let newer = at > known;
        if newer {
            self.look = Look::Heard(at);
        }
        newer
    }

    /// Whether the device is connected: its server said so, or a push went and it was
    /// heard then. A word that comes before any push may be the last one of a device that
    /// was closed a moment ago, so its server is asked first.
    pub fn is_connected(&self) -> bool {
        let woken = self.over || self.silent.is_some();
        matches!(self.look, Look::Said(_, true)) || woken && matches!(self.look, Look::Heard(_))
    }
}

/// Where this device gets its push messages, as the others hear of it.
#[derive(Clone, PartialEq, Eq)]
pub struct Reached {
    /// The address, which only the push service reads.
    pub address: Zeroizing<Vec<u8>>,
    /// When the service made it, in milliseconds since 1970.
    pub made_ms: u64,
    /// For which token of the system and which group: [`of`].
    pub of: [u8; 32],
}

/// What an address is for: the `token` of the system, and the devices that hear of it.
pub(crate) fn of(token: &[u8], devices: &BTreeSet<DeviceId>) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(Sha256::digest(token));
    devices.iter().for_each(|d| h.update(d.0));
    h.finalize().into()
}

/// Whether this device needs another address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Renew {
    /// It has the right one.
    No,
    /// The one it has gets old.
    Again,
    /// The one it has is for another token, or a device heard of it that is in the group
    /// no more: the service forgets all addresses of before.
    Voids,
}

impl Reached {
    /// Whether another one is needed at `wall`, in milliseconds since 1970.
    pub fn renew(here: Option<&Reached>, wall: u64, of: &[u8; 32]) -> Renew {
        match here {
            Some(r) if r.of != *of => Renew::Voids,
            // A clock that went back says nothing of its age.
            Some(r) if wall.checked_sub(r.made_ms).is_some_and(|age| age < ADDRESS_MS) => Renew::No,
            Some(_) => Renew::Again,
            None => Renew::Voids,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AWAY: Posted = Posted::Away;
    const THERE: Posted = Posted::Taken { connected: true };

    /// Runs `c` by the clock, the server always says `how`; gives the pushes with their times.
    fn runs(c: &mut Call, from: u64, to: u64, acts: impl Fn(u64) -> bool, how: &Posted) -> Vec<(u64, Push)> {
        let mut pushes = Vec::new();
        let mut now = from;
        while now < to {
            loop {
                match c.step(now, true, acts(now)) {
                    Step::Wait(until) => break assert!(until.is_none_or(|t| t > now)),
                    Step::Look => {
                        c.asks(now, Some(7));
                        assert!(!c.said(8, how) && c.said(7, how) && !c.said(7, how));
                    }
                    Step::Push(p) => {
                        c.went(now, p);
                        pushes.push((now, p));
                    }
                }
            }
            now += 1;
        }
        pushes
    }

    const HOUR: u64 = 3_600_000;
    const NIGHT: fn(u64) -> bool = |_| false;
    const DAY: fn(u64) -> bool = |_| true;

    #[test]
    fn every_need_rings_as_the_table_says() {
        let first = 1_000 + ANSWER_MS;
        let loud = [(first, Push::Loud)];
        let both = [(first, Push::Silent), (first + LOUD_MS, Push::Loud)];
        for acts in [NIGHT, DAY] {
            for (need, goes) in [
                (Need::Person, loud.as_slice()),
                (Need::OwnerKey { asks: true }, &loud),
                (Need::OwnerKey { asks: false }, &both),
                (Need::Host, if acts(0) { &both } else { &both[..1] }),
            ] {
                let mut c = Call::new(1_000, need);
                assert_eq!(runs(&mut c, 1_000, HOUR, acts, &AWAY), goes, "{need:?}");
            }
        }
    }

    /// The host rings once the person comes, and not again.
    #[test]
    fn a_host_that_nobody_waits_for_rings_when_a_person_comes() {
        let mut c = Call::new(0, Need::Host);
        let comes = 20 * 60_000;
        let goes = runs(&mut c, 0, HOUR, |now| now >= comes, &AWAY);
        assert_eq!(goes, [(ANSWER_MS, Push::Silent), (comes, Push::Loud)]);
    }

    #[test]
    fn a_device_that_is_connected_gets_no_push() {
        for need in [Need::Person, Need::OwnerKey { asks: true }, Need::Host] {
            let mut c = Call::new(0, need);
            assert_eq!(runs(&mut c, 0, 300_000, DAY, &THERE), [], "{need:?}");
            assert!(c.is_connected());
            // It went away, and the server says so at the next look.
            assert_eq!(runs(&mut c, 300_000, HOUR, DAY, &AWAY).len(), if need == Need::Host { 2 } else { 1 });
        }
    }

    /// The silent push brought the host: what the server said before it counts no more.
    #[test]
    fn a_host_that_a_silent_push_brought_does_not_ring() {
        let mut c = Call::new(0, Need::Host);
        assert_eq!(runs(&mut c, 0, LOUD_MS, DAY, &AWAY), [(ANSWER_MS, Push::Silent)]);
        assert_eq!(runs(&mut c, LOUD_MS, 2 * LOUD_MS, DAY, &THERE), []);
    }

    /// The last word of a phone may come after the server said that it is gone.
    #[test]
    fn a_word_that_comes_late_holds_a_push_up_for_a_moment_only() {
        let mut c = Call::new(0, Need::Person);
        assert_eq!(runs(&mut c, 0, 1_000, DAY, &AWAY), []);
        assert!(c.heard(1_000) && !c.heard(1_000) && !c.is_connected());
        assert_eq!(c.step(1_000, true, true), Step::Wait(Some(1_000 + ANSWER_MS)));
        assert_eq!(runs(&mut c, 1_000, HOUR, DAY, &AWAY), [(1_000 + ANSWER_MS, Push::Loud)]);
        // After the push a word is that of a device that comes.
        assert!(!c.is_connected() && c.heard(HOUR) && c.is_connected());
    }

    #[test]
    fn without_a_word_of_the_server_nothing_goes() {
        let mut c = Call::new(0, Need::Person);
        assert_eq!(runs(&mut c, 0, HOUR, DAY, &Posted::Failed), []);
        assert_eq!(c.step(HOUR, false, true), Step::Wait(None), "this device is not connected itself");
        let mut c = Call::new(0, Need::Person);
        c.asks(0, None);
        assert_eq!(c.step(0, true, true), Step::Wait(Some(TAKES_MS)));
        // A mailbox that the server closed is one of a device that was away for long.
        assert_eq!(runs(&mut c, TAKES_MS, HOUR, DAY, &Posted::Refused("access/refused")).len(), 1);
    }

    #[test]
    fn a_person_acts_on_the_screen_and_for_a_while_after() {
        let mut p = Person::default();
        assert!(!p.acts(0));
        p.did(5);
        assert!(p.acts(5) && p.acts(4 + ACTS_MS) && !p.acts(5 + ACTS_MS));
        p.on_screen(HOUR, true);
        assert!(p.acts(HOUR) && p.acts(9 * HOUR));
        p.on_screen(9 * HOUR, false);
        assert!(p.acts(9 * HOUR + ACTS_MS - 1) && !p.acts(9 * HOUR + ACTS_MS));
        // That it is still off the screen is nothing a person did.
        p.on_screen(10 * HOUR, false);
        assert!(!p.acts(10 * HOUR));
        const { assert!(ACTS_MS > ANSWER_MS + LOUD_MS, "who opened the app and waits still counts") };
    }

    #[test]
    fn an_address_is_renewed_by_age_token_and_group() {
        let d = |n: u8| DeviceId([n; 32]);
        let for_two = of(b"token", &BTreeSet::from([d(1), d(2)]));
        assert_eq!(for_two, of(b"token", &BTreeSet::from([d(2), d(1)])));
        let r = Reached { address: Zeroizing::default(), made_ms: 1_000, of: for_two };
        let renew = |wall, of| Reached::renew(Some(&r), wall, &of);
        assert_eq!(renew(1_000, for_two), Renew::No);
        assert_eq!(renew(999 + ADDRESS_MS, for_two), Renew::No);
        assert_eq!(renew(1_000 + ADDRESS_MS, for_two), Renew::Again);
        assert_eq!(renew(0, for_two), Renew::Again, "the clock went back");
        assert_eq!(renew(1_000, of(b"token", &BTreeSet::from([d(1)]))), Renew::Voids);
        assert_eq!(renew(1_000, of(b"other", &BTreeSet::from([d(1), d(2)]))), Renew::Voids);
        assert_eq!(Reached::renew(None, 1_000, &for_two), Renew::Voids);
    }
}
