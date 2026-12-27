// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The way over a server (docs/bus-exchange.md, "Over a server"): this device's own
//! mailbox, and what it gives to those of the others. An implementation speaks
//! to the server ([`crate::mailbox`]) and knows nothing of what a unit holds.

use alloc::vec::Vec;

use crate::bus::card::Card;
use crate::mailbox::address::Address;
use crate::mailbox::names::Token;
use crate::mailbox::tiers::Tier;

/// What came of the units for the mailbox of another device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Posted {
    /// The server has them, or gave them to the device at once: `connected` says
    /// that the device is connected to the server now.
    Taken {
        /// Whether it is.
        connected: bool,
    },
    /// They were only to be passed on, and the device is not connected.
    Away,
    /// The mailbox is there and does not take them: the code of the server.
    Refused(&'static str),
    /// Nobody knows: the server was not reached, or its answer was lost.
    Failed,
}

/// What came of the server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Came {
    /// This device's mailbox is open at this server, and takes so much.
    Open(Address, Tier),
    /// A unit; its number when the server keeps it until [`Mail::took`].
    Unit(Option<u64>, Vec<u8>),
    /// Everything that lay in the mailbox was given.
    All,
    /// This device is no longer connected to its mailbox.
    Closed,
    /// What came of the units with this token.
    Posted(u64, Posted),
    /// A unit of the door ([`crate::bus::away::Away::door`]), as [`Came::Unit`].
    Door(Option<u64>, Vec<u8>),
    /// The server has the door that this secret opened no more.
    Shut(Token),
}

/// Carries units over a server.
pub trait Mail: Send {
    /// Gives units, one after another, to a mailbox, which keeps them `life` seconds
    /// and takes all of them or none; with 0 they are only passed on.
    /// [`Came::Posted`] with `token` says what came of them.
    fn post(&mut self, token: u64, to: &Card, life: u64, units: Vec<u8>);

    /// The next thing that came.
    fn came(&mut self) -> Option<Came>;

    /// This device has what was in the unit of this number in its mailbox, and in all
    /// before it: the server erases them.
    fn took(&mut self, number: u64);

    /// The same for the door.
    fn took_door(&mut self, _number: u64) {}
}

/// A device without a server.
#[derive(Clone, Copy, Debug)]
pub struct NoMail;

impl Mail for NoMail {
    fn post(&mut self, _: u64, _: &Card, _: u64, _: Vec<u8>) {}

    fn came(&mut self) -> Option<Came> {
        None
    }

    fn took(&mut self, _: u64) {}
}

#[cfg(feature = "std")]
pub use in_memory::{Desk, Fails, Office};

#[cfg(feature = "std")]
mod in_memory {
    use std::collections::{BTreeMap, VecDeque};
    use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
    use std::vec::Vec;

    use super::{Came, Card, Mail, Posted};
    use crate::bus::away::Away;
    use crate::mailbox::address::Address;
    use crate::mailbox::ask::Owner;
    use crate::mailbox::names::{Name, Token};
    use crate::mailbox::tiers::{Tier, UNIT_LIFE};
    use crate::mailbox::unit::UNIT;

    type Waker = Arc<dyn Fn() + Send + Sync>;

    struct Lies {
        number: u64,
        until: u64,
        unit: Vec<u8>,
    }

    #[derive(Default)]
    struct Box {
        lies: Vec<Lies>,
        connected: bool,
        /// What the owner did not take yet.
        news: VecDeque<Came>,
        waker: Option<Waker>,
    }

    #[derive(Default)]
    struct State {
        /// Where it is; the project's server without one.
        at: Option<Address>,
        now: u64,
        boxes: BTreeMap<Name, Box>,
        next: u64,
        /// The server answers nobody.
        down: bool,
        tier: Option<Tier>,
        put: usize,
        kept: usize,
        units: usize,
        /// After so many units the next connection of a mailbox breaks.
        breaks: BTreeMap<Name, usize>,
        /// What becomes of the units that are given then, by how often something
        /// was given before.
        fails: BTreeMap<usize, Fails>,
    }

    /// What can go wrong with units on their way to the server.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Fails {
        /// They do not come there.
        Lost,
        /// They come there, and the answer is lost.
        Unsaid,
        /// They come there twice.
        Twice,
    }

    impl Box {
        fn tell(&mut self, came: Came) {
            self.news.push_back(came);
            self.waker.iter().for_each(|w| w());
        }
    }

    /// A server in memory, for tests: it keeps units and passes them on as
    /// docs/mailbox.md says.
    #[derive(Clone, Default)]
    pub struct Office(Arc<Mutex<State>>);

    impl Office {
        fn state(&self) -> MutexGuard<'_, State> {
            self.0.lock().unwrap_or_else(PoisonError::into_inner)
        }

        /// A server at `address`; the default one is the project's.
        pub fn at(address: Address) -> Office {
            let office = Office::default();
            office.state().at = Some(address);
            office
        }

        /// Where it is.
        pub fn place(&self) -> Address {
            self.state().at.clone().unwrap_or_else(Address::project)
        }

        /// The mailbox of the owner of `secret`, not connected yet.
        pub fn desk(&self, secret: Token) -> Desk {
            let name = Owner::new(secret).putter(&Tier::OWN).name;
            self.state().boxes.entry(name).or_default();
            Desk { office: self.clone(), others: Vec::new(), name, posted: VecDeque::new(), door: None }
        }

        /// What its mailboxes take from now on.
        pub fn takes(&self, tier: Tier) {
            self.state().tier = Some(tier);
        }

        /// It is `now` seconds: what outlived its time goes.
        pub fn time(&self, now: u64) {
            let mut s = self.state();
            s.now = now;
            s.boxes.values_mut().for_each(|b| b.lies.retain(|l| l.until > now));
        }

        /// The server is there, or answers nobody.
        pub fn up(&self, up: bool) {
            let names: Vec<Name> = self.state().boxes.keys().copied().collect();
            self.state().down = !up;
            if !up {
                names.into_iter().for_each(|n| self.connect(n, false));
            }
        }

        /// The owner of a mailbox connects to it, or is gone.
        pub fn connect(&self, name: Name, on: bool) {
            let mut s = self.state();
            let (down, tier) = (s.down, s.tier.unwrap_or(Tier::NO_PASS));
            let place = s.at.clone().unwrap_or_else(Address::project);
            let breaks = if on && !down { s.breaks.remove(&name) } else { None };
            let Some(b) = s.boxes.get_mut(&name) else { return };
            if on == b.connected || (on && down) {
                return;
            }
            b.connected = on;
            if !on {
                return b.tell(Came::Closed);
            }
            b.tell(Came::Open(place, tier));
            let lies = b.lies.iter().map(|l| Came::Unit(Some(l.number), l.unit.clone()));
            let lies: Vec<Came> = lies.take(breaks.unwrap_or(usize::MAX)).collect();
            lies.into_iter().for_each(|i| b.tell(i));
            if breaks.is_some() {
                b.connected = false;
                return b.tell(Came::Closed);
            }
            b.tell(Came::All);
        }

        /// The next connection of this mailbox breaks after `units` of what lies there.
        pub fn breaks(&self, name: Name, units: usize) {
            self.state().breaks.insert(name, units);
        }

        /// What becomes of the units that are given after `at` other ones.
        pub fn fails(&self, at: usize, how: Fails) {
            self.state().fails.insert(at, how);
        }

        /// Whether this mailbox is there.
        pub fn has(&self, name: Name) -> bool {
            self.state().boxes.contains_key(&name)
        }

        /// How many units lie in a mailbox.
        pub fn lie(&self, name: Name) -> usize {
            self.state().boxes.get(&name).map_or(0, |b| b.lies.len())
        }

        /// How often something was given so far, and how often to be kept.
        pub fn put(&self) -> (usize, usize) {
            let s = self.state();
            (s.put, s.kept)
        }

        /// The units that were given so far.
        pub fn units(&self) -> usize {
            self.state().units
        }

        fn post(&self, to: &Card, life: u64, units: &[u8]) -> Posted {
            let fails = {
                let mut s = self.state();
                let at = s.put;
                s.fails.remove(&at)
            };
            match fails {
                None => self.puts(to, life, units),
                Some(Fails::Lost) => {
                    let mut s = self.state();
                    s.put = s.put.saturating_add(1);
                    Posted::Failed
                }
                Some(how) => {
                    let _ = self.puts(to, life, units);
                    if how == Fails::Twice { self.puts(to, life, units) } else { Posted::Failed }
                }
            }
        }

        fn took(&self, name: Name, number: u64) {
            if let Some(b) = self.state().boxes.get_mut(&name) {
                b.lies.retain(|l| l.number > number);
            }
        }

        fn puts(&self, to: &Card, life: u64, units: &[u8]) -> Posted {
            let mut s = self.state();
            if s.down {
                return Posted::Failed;
            }
            let tier = s.tier.unwrap_or(Tier::NO_PASS);
            let putter = super::super::card::Card { packets: tier.packets, ..to.clone() }.putter();
            if life > UNIT_LIFE || units.is_empty() || !units.len().is_multiple_of(UNIT) {
                return Posted::Refused("request/malformed");
            }
            let count = units.len() / UNIT;
            if count as u64 > putter.most(life) {
                return Posted::Refused("tier/refused");
            }
            let first = s.next.saturating_add(1);
            s.next = s.next.saturating_add(count as u64);
            s.put = s.put.saturating_add(1);
            s.kept = s.kept.saturating_add(usize::from(life > 0));
            s.units = s.units.saturating_add(count);
            let until = s.now.saturating_add(life);
            let Some(b) = s.boxes.get_mut(&to.name) else { return Posted::Refused("access/refused") };
            let connected = b.connected;
            if life == 0 {
                if !connected {
                    return Posted::Away;
                }
                units.chunks(UNIT).for_each(|u| b.tell(Came::Unit(None, u.to_vec())));
                return Posted::Taken { connected };
            }
            if b.lies.len().saturating_mul(UNIT).saturating_add(units.len())
                > usize::try_from(tier.room).unwrap_or(usize::MAX)
            {
                return Posted::Refused("mailbox/full");
            }
            for (number, unit) in (first..).zip(units.chunks(UNIT)) {
                b.lies.push(Lies { number, until, unit: unit.to_vec() });
                if connected {
                    b.tell(Came::Unit(Some(number), unit.to_vec()));
                }
            }
            Posted::Taken { connected }
        }
    }

    /// The way of one device to an [`Office`].
    pub struct Desk {
        office: Office,
        /// The other servers that there are.
        others: Vec<Office>,
        name: Name,
        posted: VecDeque<Came>,
        /// The door of an invitation.
        door: Option<Name>,
    }

    impl Desk {
        /// The name of its mailbox.
        pub fn name(&self) -> Name {
            self.name
        }

        /// Puts what is for a mailbox at `other` there.
        pub fn reaches(&mut self, other: &Office) {
            self.others.push(other.clone());
        }

        /// Connects its mailbox and its door, or is gone.
        pub fn connect(&self, on: bool) {
            self.office.connect(self.name, on);
            self.door.into_iter().for_each(|d| self.office.connect(d, on));
        }

        /// Opens the door that `away` has, and closes those that it left, while the
        /// device is connected.
        pub fn doors(&mut self, away: &Away) {
            let mut s = self.office.state();
            if s.down || !s.boxes.get(&self.name).is_some_and(|b| b.connected) {
                return;
            }
            let name = |secret: &Token| Owner::new(secret.clone()).putter(&Tier::OWN).name;
            for (_, secret) in away.left() {
                s.boxes.remove(&name(secret));
                self.posted.push_back(Came::Shut(secret.clone()));
            }
            self.door = away.door().map(|(_, secret)| name(secret));
            if let Some(d) = self.door {
                s.boxes.entry(d).or_default();
                drop(s);
                self.office.connect(d, true);
            }
        }

        fn at_door(&self) -> Option<Came> {
            loop {
                let news = self.office.state().boxes.get_mut(&self.door?)?.news.pop_front()?;
                if let Came::Unit(number, unit) = news {
                    return Some(Came::Door(number, unit));
                }
            }
        }

        /// Its device closes its mailbox, with everything in it. A server that
        /// answers nobody does not hear it.
        pub fn close(self) {
            self.connect(false);
            let mut s = self.office.state();
            if !s.down {
                s.boxes.remove(&self.name);
            }
        }

        /// Calls `waker` whenever something comes. It must not call the office.
        pub fn wakes(&self, waker: Waker) {
            if let Some(b) = self.office.state().boxes.get_mut(&self.name) {
                b.waker = Some(waker);
            }
        }
    }

    impl Mail for Desk {
        fn post(&mut self, token: u64, to: &Card, life: u64, units: Vec<u8>) {
            let there = self.others.iter().find(|o| o.place() == to.address).unwrap_or(&self.office);
            let posted = there.post(to, life, &units);
            self.posted.push_back(Came::Posted(token, posted));
        }

        fn came(&mut self) -> Option<Came> {
            let own = || self.office.state().boxes.get_mut(&self.name)?.news.pop_front();
            self.posted.pop_front().or_else(own).or_else(|| self.at_door())
        }

        fn took(&mut self, number: u64) {
            self.office.took(self.name, number);
        }

        fn took_door(&mut self, number: u64) {
            self.door.into_iter().for_each(|d| self.office.took(d, number));
        }
    }
}
