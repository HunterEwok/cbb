// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The way over the internet, as a device keeps it: whether it uses that way,
//! and its mailbox at the server of the group (docs/bus-group.md, "The server of
//! the group"). The connections are the engine's (docs/mailbox-client.md).

use alloc::string::ToString;
use alloc::vec::Vec;

use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::Zeroizing;

use crate::bus::card::{Card, PUSH_MAX};
use crate::bus::error::Error;
use crate::bus::waking::Reached;
use crate::cbor::{self, Value};
use crate::mailbox::address::Address;
use crate::mailbox::ask::Owner;
use crate::mailbox::names::Token;
use crate::mailbox::tiers::Tier;

/// The random bytes from which everything of one mailbox follows. They stay
/// on this device.
type Seed = Zeroizing<[u8; 32]>;

fn follows(seed: &Seed, label: &[u8]) -> Token {
    let mut key = Zeroizing::new([0; 32]);
    // It fails for more than 255 hashes only.
    let _ = Hkdf::<Sha256>::new(None, seed.as_slice()).expand(label, key.as_mut_slice());
    key
}

/// The secret with which this device opens its mailbox at the server that the
/// group has after so many `changes`: that server hears it, and it opens nothing
/// at another one.
fn owner(seed: &Seed, changes: u64) -> Token {
    let mut label = Vec::from(b"cbb mailbox owner".as_slice());
    label.extend(changes.to_be_bytes());
    follows(seed, &label)
}

/// The key under which the others wrap what they put there: the server never
/// hears it.
fn wrapper(seed: &Seed) -> Token {
    follows(seed, b"cbb mailbox card")
}

pub(crate) fn random() -> Result<Seed, Error> {
    let mut t = Zeroizing::new([0; 32]);
    crate::random::fill(t.as_mut_slice()).map_err(|e| Error::Random(e.to_string()))?;
    Ok(t)
}

/// What a person hears who invites without that way.
const NO_WAY: Error = Error::Rule {
    code: "away/off",
    message: "The internet is off on this device. Turn it on in the settings to invite from another network.",
};

/// What a device keeps of the way over the internet.
#[derive(Clone, Default)]
pub struct Away {
    on: bool,
    /// The server of the group; None before this device heard of it.
    server: Option<Address>,
    /// How often the group has changed it.
    changes: u64,
    /// Its mailboxes, one at each server. The others hear of the next one before
    /// anybody knows where that will be ([`Card::at`]).
    seed: Option<Seed>,
    /// Where its mailbox was last, as the others hear of it.
    card: Option<Card>,
    /// Where it gets its push messages.
    push: Option<Reached>,
    /// The mailboxes for invitations that a server may still have, with the
    /// secrets that open them: each goes once its server closed it.
    doors: Vec<(Address, Token)>,
    /// The secrets of those that no invitation names: the server did not answer
    /// when they were made.
    idle: Vec<Token>,
    /// The last of them is open. No record says so: the code of its invitation
    /// does not outlive a restart either.
    lives: bool,
}

/// So many doors of before are remembered, first of all those that an invitation
/// names: a device that waits at one hears that it is over from the server alone. A
/// server closes one by itself in the end (docs/mailbox.md).
const DOORS: usize = 16;

impl Away {
    /// What the record holds.
    pub fn restore(record: &[u8]) -> Result<Away, Error> {
        let v = cbor::decode(record).map_err(|_| Error::Broken("away/cbor"))?;
        let broken = || Error::Broken("away/form");
        if v.get(0).and_then(Value::as_uint) != Some(1) {
            return Err(Error::Broken("away/version"));
        }
        let seed = |s: &Value<'_>| s.as_bytes().and_then(|b| b.try_into().ok()).map(Zeroizing::new);
        let server = |l: &Value<'_>| l.as_text().and_then(Address::from_own_link);
        let card = |c: &Value<'_>| c.as_bytes().and_then(Card::read);
        let door = |d: &Value<'_>| match d.as_array()? {
            [link, secret] => Some((server(link)?, seed(secret)?)),
            _ => None,
        };
        let secrets = |v: &Value<'_>| v.as_array()?.iter().map(seed).collect();
        let push = |p: &Value<'_>| {
            let [address, made_ms, of] = p.as_array()? else { return None };
            let address = Zeroizing::new(address.as_bytes().filter(|a| a.len() <= PUSH_MAX)?.to_vec());
            Some(Reached { address, made_ms: made_ms.as_uint()?, of: of.as_bytes()?.try_into().ok()? })
        };
        Ok(Away {
            on: v.get(1).and_then(Value::as_uint) == Some(1),
            seed: v.get(2).map(|s| seed(s).ok_or_else(broken)).transpose()?,
            server: v.get(3).map(|l| server(l).ok_or_else(broken)).transpose()?,
            card: v.get(4).map(|c| card(c).ok_or_else(broken)).transpose()?,
            changes: v.get(5).map_or(Some(0), Value::as_uint).ok_or_else(broken)?,
            doors: v
                .get(6)
                .map_or(Some(Vec::new()), |d| d.as_array()?.iter().map(door).collect())
                .ok_or_else(broken)?,
            idle: v.get(7).map_or(Some(Vec::new()), secrets).ok_or_else(broken)?,
            push: v.get(8).map(|p| push(p).ok_or_else(broken)).transpose()?,
            lives: false,
        })
    }

    /// What a device keeps that comes into a group: it uses the way, until its person
    /// turns that off. It hears of the server from the group.
    pub(crate) fn joining() -> Result<Away, Error> {
        let mut away = Away::default();
        away.turn(true)?;
        Ok(away)
    }

    /// What a device keeps that was invited to a group with this server.
    pub(crate) fn invited(server: &Address, changes: u64) -> Result<Away, Error> {
        let mut away = Away::joining()?;
        away.at(server, changes)?;
        Ok(away)
    }

    /// The record. It is secret.
    pub fn keep(&self) -> Zeroizing<Vec<u8>> {
        let (link, card) = (self.server.as_ref().map(Address::link), self.card.as_ref().map(Card::encode));
        let mut m = Vec::from([(0, Value::Uint(1)), (1, Value::Uint(self.on.into()))]);
        m.extend(self.seed.as_ref().map(|s| (2, Value::Bytes(s.as_slice()))));
        m.extend(link.as_ref().map(|l| (3, Value::Text(l))));
        m.extend(card.as_ref().map(|c| (4, Value::Bytes(c))));
        m.extend((self.changes > 0).then_some((5, Value::Uint(self.changes))));
        let links: Vec<_> = self.doors.iter().map(|(at, secret)| (Zeroizing::new(at.link()), secret)).collect();
        let doors = links.iter().map(|(l, s)| Value::Array(Vec::from([Value::Text(l), Value::Bytes(s.as_slice())])));
        m.extend((!links.is_empty()).then(|| (6, Value::Array(doors.collect()))));
        let idle = self.idle.iter().map(|s| Value::Bytes(s.as_slice()));
        m.extend((!self.idle.is_empty()).then(|| (7, Value::Array(idle.collect()))));
        m.extend(self.push.as_ref().map(|p| {
            let of = [Value::Bytes(&p.address), Value::Uint(p.made_ms), Value::Bytes(&p.of)];
            (8, Value::Array(Vec::from(of)))
        }));
        Zeroizing::new(Value::Map(m).encode())
    }

    /// Where this device gets its push messages.
    pub fn push(&self) -> Option<&Reached> {
        self.push.as_ref()
    }

    /// This device gets its push messages there from now on, or gets none. False when
    /// the others hear nothing new by that.
    pub(crate) fn reached(&mut self, push: Option<Reached>) -> bool {
        self.push = push;
        let address = self.push.as_ref().map(|p| p.address.clone()).unwrap_or_default();
        let Some(card) = self.card.as_mut().filter(|c| c.push != address) else { return false };
        (card.number, card.push) = (card.number.saturating_add(1), address);
        true
    }

    /// Whether this device uses the way over the internet.
    pub fn on(&self) -> bool {
        self.on
    }

    /// Turns it on or off. The mailbox stays the same when the way is off for a
    /// while.
    pub fn turn(&mut self, on: bool) -> Result<(), Error> {
        self.on = on;
        self.begin()
    }

    /// The server of the group is this one after so many `changes`. False when that
    /// is nothing new.
    pub fn at(&mut self, server: &Address, changes: u64) -> Result<bool, Error> {
        if self.server.as_ref() == Some(server) && self.changes == changes {
            return Ok(false);
        }
        if self.server.is_some() && self.changes >= changes {
            // A new host took the group from an older copy and counts on from that:
            // another server may have heard the secret of this number.
            self.seed = None;
        }
        (self.server, self.changes) = (Some(server.clone()), changes);
        self.begin()?;
        Ok(true)
    }

    /// Makes the mailbox when it is needed for the first time.
    fn begin(&mut self) -> Result<(), Error> {
        if self.on && self.seed.is_none() {
            self.seed = Some(random()?);
        }
        Ok(())
    }

    /// The server with this device's mailbox and the secret that opens it, while
    /// it uses this way.
    pub fn mailbox(&self) -> Option<(&Address, Token)> {
        let seed = self.seed.as_ref().filter(|_| self.on)?;
        Some((self.server.as_ref()?, owner(seed, self.changes)))
    }

    /// Makes a door: a mailbox for one invitation, at the server of the group.
    /// One that was open is left.
    pub fn open_door(&mut self) -> Result<(), Error> {
        let server = self.server.clone().filter(|_| self.on).ok_or(NO_WAY)?;
        if self.doors.len() >= DOORS {
            let idle = self.doors.iter().position(|(_, s)| self.idle.contains(s));
            let (_, gone) = self.doors.remove(idle.unwrap_or(0));
            self.idle.retain(|s| *s != gone);
        }
        let secret = random()?;
        self.idle.push(secret.clone());
        self.doors.push((server, secret));
        self.lives = true;
        Ok(())
    }

    /// The door that is open, with the secret that opens it.
    pub fn door(&self) -> Option<&(Address, Token)> {
        self.doors.last().filter(|_| self.lives)
    }

    /// The doors that nobody may come to any more: they are to be closed.
    pub fn left(&self) -> &[(Address, Token)] {
        let open = usize::from(self.lives);
        self.doors.get(..self.doors.len().saturating_sub(open)).unwrap_or_default()
    }

    /// An invitation names the door that is open.
    pub(crate) fn names_door(&mut self) {
        let named = self.door().map(|(_, secret)| secret.clone());
        self.idle.retain(|s| Some(s) != named.as_ref());
    }

    /// The door is left. False when none was open.
    pub(crate) fn leave_door(&mut self) -> bool {
        core::mem::replace(&mut self.lives, false)
    }

    /// Its server closed this door. False when it is none that was left.
    pub(crate) fn shut(&mut self, secret: &Token) -> bool {
        let Some(at) = self.left().iter().position(|(_, s)| s == secret) else { return false };
        self.doors.remove(at);
        self.idle.retain(|s| s != secret);
        true
    }

    /// The mailbox as the others hear of it, while this device uses this way: at
    /// the server of the group, where it was open last. The others put things there
    /// also while it sleeps.
    pub fn card(&self) -> Option<&Card> {
        let here = |c: &&Card| self.server.as_ref() == Some(&c.address) && self.changes == c.changes;
        self.card.as_ref().filter(here).filter(|_| self.on)
    }

    /// What this device says of its mailbox. While it moves to another server that is the
    /// one before, by which the others know the next one. None says that it uses no server.
    pub(crate) fn says(&self) -> Option<&Card> {
        self.card.as_ref().filter(|_| self.on)
    }

    /// The mailbox is open at `address`, and takes what `tier` says. False when
    /// the card says so already, or when that is not the server any more.
    pub fn opened(&mut self, address: &Address, tier: &Tier) -> bool {
        let Some(seed) = self.seed.as_ref().filter(|_| self.on && self.server.as_ref() == Some(address)) else {
            return false;
        };
        let putter = |changes| Owner::new(owner(seed, changes)).putter(tier);
        let (putter, next) = (putter(self.changes), putter(self.changes.saturating_add(1)));
        let number = self.card.as_ref().map_or(0, |c| c.number);
        let card = Card {
            number,
            address: address.clone(),
            changes: self.changes,
            next: (next.name, next.token),
            name: putter.name,
            token: putter.token,
            packets: putter.packets,
            key: wrapper(seed),
            push: self.push.as_ref().map(|p| p.address.clone()).unwrap_or_default(),
        };
        if self.card.as_ref() == Some(&card) {
            return false;
        }
        self.card = Some(Card { number: number.saturating_add(1), ..card });
        true
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;

    fn own() -> Address {
        Address { key: Some([7; 32]), ..Address::typed("server.example.org:8765").unwrap() }
    }

    #[test]
    fn the_record_keeps_the_switch_and_the_mailbox() {
        let mut a = Away::default();
        let again = |a: &Away| Away::restore(&a.keep()).unwrap();
        assert!(!again(&a).on() && again(&a).mailbox().is_none());
        a.turn(true).unwrap();
        assert!(a.mailbox().is_none(), "nobody said where");
        assert!(a.at(&own(), 3).unwrap() && !a.at(&own(), 3).unwrap());
        assert!(a.opened(&own(), &Tier::NO_PASS) && !a.opened(&own(), &Tier::NO_PASS));
        let b = again(&a);
        assert_eq!((b.on(), b.mailbox(), b.card()), (true, a.mailbox(), a.card()));
        assert!(b.card().is_some());
        // The mailbox stays the same when the way is off for a while.
        a.turn(false).unwrap();
        assert!(a.mailbox().is_none() && a.card().is_none() && again(&a).mailbox().is_none());
        assert!(a.says().is_none());
        a.turn(true).unwrap();
        assert_eq!((a.mailbox(), a.card()), (b.mailbox(), b.card()));
    }

    /// Whoever has the card for one server knows the mailbox at the next one, and
    /// what the one before knows is nothing there. The others hear the newer card.
    #[test]
    fn each_server_has_a_mailbox_that_the_card_before_names() {
        let mut a = Away::default();
        let (first, second) = (Address::project(), own());
        a.at(&first, 0).unwrap();
        a.turn(true).unwrap();
        a.opened(&first, &Tier::NO_PASS);
        let (secret, card) = (a.mailbox().unwrap().1, a.card().unwrap().clone());
        assert!(a.at(&second, 1).unwrap());
        assert_eq!(a.card(), None, "it is not open there yet");
        assert_eq!(a.says(), Some(&card), "the others find the next one by it");
        assert!(!a.opened(&first, &Tier::NO_PASS), "the old one says something late");
        assert!(a.opened(&second, &Tier::NO_PASS));
        let new = a.card().unwrap().clone();
        let known = card.at(&second, 1).unwrap();
        assert_eq!((&known.name, &known.token, &known.key), (&new.name, &new.token, &new.key));
        assert!(new.number > card.number && card.at(&second, 2).is_none() && card.at(&first, 0).is_none());
        // The one before knows the owner of its mailbox, and nothing of this one.
        let (_, owner) = a.mailbox().unwrap();
        assert!(owner != secret && new.name != card.name && new.token != card.token);
        assert!([&secret, &owner, &card.token, &new.token].iter().all(|t| **t != new.key));
        // Back at the first one it is another mailbox again.
        assert!(a.at(&first, 2).unwrap());
        assert_ne!(a.mailbox().unwrap().1, secret);
    }

    /// A group that was taken from an older copy counts its changes anew: no server
    /// gets a secret that another one heard.
    #[test]
    fn a_number_that_comes_again_gives_other_mailboxes() {
        let mut a = Away::default();
        a.turn(true).unwrap();
        a.at(&Address::project(), 1).unwrap();
        let secret = a.mailbox().unwrap().1;
        assert!(a.at(&own(), 1).unwrap());
        assert_ne!(a.mailbox().unwrap().1, secret);
        // Anybody's first server is no such thing: the seed stays.
        let mut b = Away::default();
        b.turn(true).unwrap();
        let seed = b.seed.clone();
        b.at(&own(), 0).unwrap();
        assert_eq!(b.seed, seed);
    }

    /// After a restart nobody can come through a door: it is only to be closed.
    #[test]
    fn a_door_is_left_with_the_restart_and_stays_until_it_is_shut() {
        let mut a = Away::default();
        assert_eq!(a.open_door().err(), Some(NO_WAY));
        a.turn(true).unwrap();
        assert_eq!(a.open_door().err(), Some(NO_WAY), "nobody said where");
        a.at(&own(), 0).unwrap();
        a.open_door().unwrap();
        let first = a.door().unwrap().clone();
        assert!(first.0 == own() && a.left().is_empty() && first.1 != a.mailbox().unwrap().1);
        a.open_door().unwrap();
        let second = a.door().unwrap().clone();
        assert!(second != first && a.left() == [first.clone()]);
        assert!(!a.shut(&second.1), "it is open");
        let mut b = Away::restore(&a.keep()).unwrap();
        assert!(b.door().is_none() && b.left() == [first.clone(), second.clone()]);
        assert!(b.shut(&first.1) && !b.shut(&first.1) && b.left() == [second]);
        assert!(a.leave_door() && !a.leave_door() && a.left().len() == 2);
        for _ in 0..=DOORS {
            a.open_door().unwrap();
        }
        assert_eq!(a.left().len(), DOORS - 1);
    }

    /// Whoever waits at a door that an invitation names hears from the server alone that
    /// it is over: it stays among those to be closed, however often the person tried
    /// in vain after it, also with a restart between.
    #[test]
    fn a_door_of_an_invitation_is_not_forgotten_for_doors_that_nobody_knows() {
        let mut a = Away::default();
        a.turn(true).unwrap();
        a.at(&own(), 0).unwrap();
        let mut named = Vec::new();
        for _ in 0..3 {
            a.open_door().unwrap();
            a.names_door();
            named.push(a.door().unwrap().clone());
            for _ in 0..DOORS {
                a.open_door().unwrap();
            }
            a = Away::restore(&a.keep()).unwrap();
        }
        assert_eq!(a.left().len(), DOORS);
        assert!(named.iter().all(|d| a.left().contains(d)));
        assert_eq!(a.idle.len(), DOORS - named.len());
        a.left().to_vec().iter().for_each(|(_, s)| assert!(a.shut(s)));
        assert!(a.idle.is_empty());
        // Of those that invitations name the first one goes, once there are too many.
        for n in 0..=DOORS {
            a.open_door().unwrap();
            a.names_door();
            named.push(a.door().unwrap().clone());
            assert_eq!(a.left().contains(&named[3]), (1..DOORS).contains(&n), "after {n} others");
        }
    }

    #[test]
    fn a_record_that_does_not_read_says_so() {
        let of = |m: Vec<(u16, Value<'_>)>| Away::restore(&Value::Map(m).encode()).err();
        assert_eq!(Away::restore(b"\xff").err(), Some(Error::Broken("away/cbor")));
        assert_eq!(of(vec![(0, Value::Uint(2))]), Some(Error::Broken("away/version")));
        let form = Some(Error::Broken("away/form"));
        assert_eq!(of(vec![(0, Value::Uint(1))]), None);
        assert_eq!(of(vec![(0, Value::Uint(1)), (2, Value::Bytes(&[1; 31]))]), form);
        assert_eq!(of(vec![(0, Value::Uint(1)), (3, Value::Text("cbb://server?addr=a%3A1"))]), None);
        assert_eq!(of(vec![(0, Value::Uint(1)), (3, Value::Text("cbb://server?addr=a:1"))]), form, "another spelling");
        assert_eq!(of(vec![(0, Value::Uint(1)), (4, Value::Bytes(&[1]))]), form);
        assert_eq!(of(vec![(0, Value::Uint(1)), (6, Value::Array(vec![Value::Uint(1)]))]), form);
    }
}
