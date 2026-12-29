// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The door at the server of the group (docs/bus-joining.md, "From another
//! network"): a new device with an invitation and the host meet there, and the
//! bus speaks between them as it does at the door on the local network.
//!
//! The host gets what the new device puts into the door, a mailbox opened for
//! this invitation alone. The new device names its own mailbox with everything
//! it says there, and gets the answers in that. So the host knows an end by its
//! mailbox. Whoever has the invitation can write to the door, so an end says
//! little before the bus knows its device.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeSet, VecDeque};
use alloc::format;
use alloc::vec::Vec;

use cpb::codec::MessageKind;

use super::{Node, is};
use crate::bus::DeviceId;
use crate::bus::card::Card;
use crate::bus::mail::Posted;
use crate::bus::transport::{Address, Guest, To};
use crate::bus::unit::{self, Opened, Units};
use crate::mailbox;
use crate::mailbox::names::{Name, Token};
use crate::mailbox::tiers::UNIT_LIFE;
use crate::mailbox::unit::UNITS_MAX;

/// The first byte of the address of an end at such a door; the name of a
/// mailbox follows.
const FAR: u8 = 0xFE;
/// At most so many ends are at the door of the host.
const GUESTS: usize = 16;
/// An end that the bus does not know says so many messages at most, none of
/// them longer than this, and is forgotten so long after the first one.
const MESSAGES: usize = 16;
const LONGEST: usize = 32 << 10;
const UNKNOWN_MS: u64 = 120_000;
/// All of them together say so many bytes in a minute.
const MINUTE_MS: u64 = 60_000;
const IN_A_MINUTE: usize = 256 << 10;
/// The new device says again what nobody answered, first after this long, and
/// each time after twice the pause, up to the longest one: the server keeps a
/// message as long as that.
const FIRST_MS: u64 = 5_000;
const LAST_MS: u64 = UNIT_LIFE * 1000;
/// The door is gone while the host knows this device: what the host said last
/// may still be on its way.
const GONE_MS: u64 = 10_000;

/// Whether `a` is an end at such a door.
pub(super) fn is_far(a: &Address) -> bool {
    a.as_bytes().first() == Some(&FAR)
}

fn address(name: &Name) -> Address {
    let mut a = [FAR; 33];
    for (to, from) in a.iter_mut().skip(1).zip(name.0) {
        *to = from;
    }
    Address::new(&a).unwrap_or(Address::EMPTY)
}

/// One at the other side.
struct End {
    /// Where it gets what it is told.
    card: Card,
    /// The device, once the bus named it.
    device: Option<DeviceId>,
    /// When it came, and how many messages it has said since.
    since: u64,
    said: usize,
    /// It is nobody's concern any more.
    deaf: bool,
}

impl End {
    fn new(card: Card, now: u64) -> End {
        End { card, device: None, since: now, said: 0, deaf: false }
    }

    fn at(&self) -> Address {
        address(&self.card.name)
    }
}

/// Whose side this is.
enum Side {
    /// The host's: the key of what comes into the door, and the server of the
    /// group with how often that changed, where a guest has its mailbox too.
    Host { key: Token, server: mailbox::address::Address, changes: u64 },
    /// The new device's: when it says again what nobody answered, the pause
    /// after that, and until when it waits for what the host said last.
    New { again: u64, pause: u64, gone: Option<u64> },
}

/// Messages for one end that leave together, and for how long they lie there.
struct Going {
    to: Address,
    life: u64,
    units: u64,
    messages: Vec<Vec<u8>>,
}

/// What came through the door, for the core.
enum Inside {
    Message(Address, Vec<u8>),
    /// The host has everything up to the unit of this number.
    Took(u64),
}

/// The door.
pub(super) struct Far {
    side: Side,
    ends: Vec<End>,
    units: Units,
    inside: VecDeque<Inside>,
    going: Vec<Going>,
    /// What is on its way to the servers.
    tokens: BTreeSet<u64>,
    /// When the minute began, and how much the unknown ends have said since.
    minute: (u64, usize),
    /// The devices from which something came into the host's own mailbox.
    home: BTreeSet<DeviceId>,
}

impl Far {
    fn new(side: Side, ends: Vec<End>) -> Far {
        Far {
            side,
            ends,
            units: Units::default(),
            inside: VecDeque::new(),
            going: Vec::new(),
            tokens: BTreeSet::new(),
            minute: (0, 0),
            home: BTreeSet::new(),
        }
    }

    /// The door of the host, at the server that its group has after so many
    /// `changes`; `key` opens what comes into it.
    pub fn of_host(key: Token, server: mailbox::address::Address, changes: u64) -> Far {
        Far::new(Side::Host { key, server, changes }, Vec::new())
    }

    /// The same door for the new device: `card` says how to put things there.
    pub fn of_new(now: u64, card: Card) -> Far {
        Far::new(Side::New { again: now, pause: FIRST_MS, gone: None }, Vec::from([End::new(card, now)]))
    }

    fn is_new(&self) -> bool {
        matches!(self.side, Side::New { .. })
    }

    fn end(&mut self, at: &Address) -> Option<&mut End> {
        self.ends.iter_mut().find(|e| e.at() == *at && !e.deaf)
    }

    /// The end that a guest with this mailbox is, for `messages` of it: None when
    /// it may not say them.
    fn guest(&mut self, now: u64, card: Card, messages: &[Vec<u8>]) -> Option<Address> {
        let Side::Host { server, changes, .. } = &self.side else { return None };
        // This device goes to no other server for a guest.
        if card.address != *server || card.changes != *changes {
            return None;
        }
        let at = address(&card.name);
        if !self.ends.iter().any(|e| e.at() == at) {
            if self.ends.len() >= GUESTS {
                let first = self.ends.iter().position(|e| e.device.is_none())?;
                self.ends.remove(first);
            }
            self.ends.push(End::new(card, now));
        }
        if now >= self.minute.0.saturating_add(MINUTE_MS) {
            self.minute = (now, 0);
        }
        let all = self.minute.1.saturating_add(messages.iter().map(Vec::len).sum());
        let end = self.ends.iter_mut().find(|e| e.at() == at && !e.deaf)?;
        if end.device.is_none() {
            end.said = end.said.saturating_add(messages.len());
            if end.said > MESSAGES || all > IN_A_MINUTE || messages.iter().any(|m| m.len() > LONGEST) {
                return None;
            }
            self.minute.1 = all;
        }
        Some(at)
    }

    /// Whether the new device looks at once whether the door is still there.
    fn hurry(&mut self, now: u64) {
        if let Side::New { again, pause, .. } = &mut self.side {
            (*again, *pause) = (now, FIRST_MS);
        }
    }

    /// When something of it is due.
    pub fn due(&self) -> Option<u64> {
        match &self.side {
            Side::Host { .. } => {
                let unknown = self.ends.iter().filter(|e| e.device.is_none());
                unknown.map(|e| e.since.saturating_add(UNKNOWN_MS)).min()
            }
            Side::New { again, gone, .. } => gone.iter().chain([again]).min().copied(),
        }
    }
}

impl Node<'_> {
    /// Whether a door at a server is open here.
    pub(crate) fn is_far(&self) -> bool {
        self.far.is_some()
    }

    /// Whether that is one where this device is the host.
    pub(crate) fn has_door(&self) -> bool {
        self.far.as_ref().is_some_and(|f| !f.is_new())
    }

    /// Whoever is at the door and has no device yet, on every way.
    pub(super) fn guests(&self) -> Vec<Guest> {
        let mut all = self.parts.transport.guests();
        if let Some(far) = &self.far {
            let visited = far.is_new();
            // The host answers into the mailbox of this device, which it names.
            let there = !visited || self.ways.answers();
            let unknown = far.ends.iter().filter(|e| there && e.device.is_none() && !e.deaf);
            all.extend(unknown.map(|e| Guest { address: e.at(), visited }));
        }
        all
    }

    /// Says something to an end at the door. When it is lost it is said again,
    /// or it ends the attempt, no more.
    pub(super) fn hand(&mut self, to: Address, message: &[u8]) {
        if is_far(&to) {
            self.hand_far(to, message);
        } else {
            let _ = self.parts.transport.send(To::Reply(to), message);
        }
    }

    /// Whether whose the messages from `from` are is still to be told.
    pub(super) fn asks(&self, from: &Address) -> bool {
        let far = |f: &Far| f.ends.iter().any(|e| e.at() == *from && e.device.is_none() && !e.deaf);
        if is_far(from) { self.far.as_ref().is_some_and(far) } else { self.parts.transport.asks(from) }
    }

    /// `from` is `device`: [`Transport::whose`](crate::bus::transport::Transport::whose).
    pub(super) fn whose(&mut self, from: &Address, device: DeviceId, proven: bool) -> bool {
        if !is_far(from) {
            return self.parts.transport.whose(from, device, proven);
        }
        let end = self.far.as_mut().and_then(|f| f.end(from)).filter(|e| e.device.is_none());
        end.map(|e| e.device = Some(device)).is_some()
    }

    /// Hears nothing more of a guest.
    pub(super) fn dismiss(&mut self, guest: &Address) {
        if !is_far(guest) {
            return self.parts.transport.dismiss(guest);
        }
        self.leave_far();
        if let Some(e) = self.far.as_mut().and_then(|f| f.end(guest)) {
            e.deaf = true;
        }
    }

    /// Whether `device` is at the door at a server, and can be told something.
    pub(super) fn is_there(&self, device: DeviceId) -> bool {
        self.ways.is_open() && self.far.as_ref().is_some_and(|f| f.ends.iter().any(|e| e.device == Some(device)))
    }

    /// The card that the new `device` showed at the door.
    pub(super) fn shown_card(&self, device: DeviceId) -> Option<&Card> {
        let far = self.far.as_ref().filter(|f| !f.is_new())?;
        far.ends.iter().find(|e| e.device == Some(device)).map(|e| &e.card)
    }

    /// Whether the new `device` has found the way that it keeps: nobody needs the
    /// door any more then.
    pub(crate) fn has_come(&self, device: DeviceId) -> bool {
        self.far.as_ref().is_none_or(|f| f.home.contains(&device)) || self.straight().contains(&device)
    }

    pub(super) fn came_home(&mut self, device: DeviceId) {
        if let Some(f) = &mut self.far {
            f.home.insert(device);
        }
    }

    /// Where a message goes that is for nobody the ways know.
    pub(super) fn far_to(&self, to: &To) -> Option<Address> {
        let far = self.far.as_ref()?;
        match to {
            To::All => None,
            To::Reply(a) | To::Device(_, Some(a)) if is_far(a) => Some(*a),
            To::Reply(_) => None,
            To::Device(d, _) => far.ends.iter().find(|e| e.device == Some(*d)).map(End::at),
        }
    }

    /// The end that a unit of `from` in the own mailbox of this new device is from:
    /// nobody but the host knows that mailbox.
    pub(super) fn at_the_door(&self, from: DeviceId) -> Option<Address> {
        let far = self.far.as_ref().filter(|f| f.is_new())?;
        let host = self.joins_host();
        far.ends.first().filter(|_| host.is_none_or(|h| h == from)).map(End::at)
    }

    /// Puts a message with the others for `to` that leave together. The server keeps
    /// what the bus says once; a packet is said again.
    pub(super) fn hand_far(&mut self, to: Address, message: &[u8]) {
        let Some(far) = &mut self.far else { return };
        let Some(end) = far.end(&to) else { return };
        let life = if is(message, MessageKind::Packet) { 0 } else { UNIT_LIFE };
        // One more unit goes with the card of this device.
        let most = if life > 0 { end.card.packets.min(UNITS_MAX) } else { UNITS_MAX }.saturating_sub(1);
        let units = unit::units(message.len());
        match far.going.last_mut() {
            Some(g) if g.to == to && g.life == life && g.units.saturating_add(units) <= most => {
                g.units = g.units.saturating_add(units);
                g.messages.push(message.to_owned());
            }
            _ => far.going.push(Going { to, life, units, messages: Vec::from([message.to_owned()]) }),
        }
    }

    /// Has the servers take what was put together.
    pub(super) fn leave_far(&mut self) {
        let going = self.far.as_mut().map(|f| core::mem::take(&mut f.going)).unwrap_or_default();
        going.into_iter().for_each(|g| self.put_far(g));
    }

    fn put_far(&mut self, g: Going) {
        let (Some(me), Some(far)) = (self.standing().me, &mut self.far) else { return };
        // The host names its own mailbox only to a device of the group.
        let mine = self.ways.my_card().filter(|_| far.is_new());
        let Some(card) = far.end(&g.to).map(|e| e.card.clone()) else { return };
        let line = match unit::wrap(&card, me, mine, &g.messages, g.life > 0) {
            Ok(Some(units)) => {
                let token = self.ways.next_token();
                far.tokens.insert(token);
                return self.parts.mail.post(token, &card, g.life, units);
            }
            Ok(None) => format!("{} messages at the door are too long for a server", g.messages.len()),
            Err(e) => format!("{e}"),
        };
        self.say(&line);
    }

    /// Whether these units were for an end at the door, and what follows from it.
    pub(super) fn posted_far(&mut self, now: u64, token: u64, how: &Posted) -> bool {
        let Some(far) = &mut self.far else { return false };
        if !far.tokens.remove(&token) {
            return false;
        }
        match how {
            // The server says so of a mailbox that is not there: the host closed
            // the door. What it said before that comes first.
            Posted::Refused("access/refused") if far.is_new() => {
                let known = self.joins_host().is_some();
                if let Some(Far { side: Side::New { gone, .. }, .. }) = &mut self.far {
                    gone.get_or_insert(if known { now.saturating_add(GONE_MS) } else { now });
                }
            }
            Posted::Refused(code) => self.say(&format!("the server takes nothing for the other end: {code}")),
            Posted::Failed => self.say("the server of the invitation was not reached"),
            Posted::Taken { .. } | Posted::Away => {}
        }
        true
    }

    /// A unit came into the door of the host.
    pub(super) fn door_unit(&mut self, now: u64, number: Option<u64>, unit: &[u8]) {
        let me = self.standing().me;
        let Some(Far { side: Side::Host { key, .. }, units, .. }) = &mut self.far else {
            return number.into_iter().for_each(|n| self.parts.mail.took_door(n));
        };
        units.sweep(now);
        let opened = units.open(now, key, unit);
        let Some(far) = &mut self.far else { return };
        if let Opened::Item(item) = opened
            && Some(item.from) != me
            && let Some(card) = item.card
            && let Some(at) = far.guest(now, card, &item.messages)
        {
            far.inside.extend(item.messages.into_iter().map(|m| Inside::Message(at, m)));
        }
        far.inside.extend(number.map(Inside::Took));
    }

    /// The next message that came through the door.
    pub(super) fn next_far(&mut self) -> Option<(Address, Vec<u8>)> {
        loop {
            match self.far.as_mut()?.inside.pop_front()? {
                Inside::Message(from, m) => return Some((from, m)),
                Inside::Took(number) => self.parts.mail.took_door(number),
            }
        }
    }

    /// The new device has its mailbox open again, or no longer. Its host is looked
    /// for anew: what was said before may be lost.
    pub(super) fn far_opens(&mut self, now: u64) {
        if let Some(far) = self.far.as_mut().filter(|f| f.is_new()) {
            far.ends.iter_mut().for_each(|e| e.device = None);
            far.hurry(now);
        }
    }

    /// The host answered, or this device said something new: the pauses begin anew.
    pub(super) fn far_goes_on(&mut self, now: u64) {
        if let Some(far) = &mut self.far {
            far.hurry(now.saturating_add(FIRST_MS));
        }
    }

    /// Forgets the ends that the bus never named. True when the door is closed for
    /// good for this new device.
    pub(super) fn sweep_far(&mut self, now: u64) -> bool {
        let Some(far) = &mut self.far else { return false };
        match &far.side {
            Side::Host { .. } => {
                far.ends.retain(|e| e.device.is_some() || now < e.since.saturating_add(UNKNOWN_MS));
                false
            }
            Side::New { gone, .. } => gone.is_some_and(|at| at <= now),
        }
    }

    /// The end of the host, when this new device has to say something there again.
    pub(super) fn knocks(&mut self, now: u64) -> Option<Address> {
        if !self.ways.answers() {
            return None;
        }
        let far = self.far.as_mut()?;
        let Side::New { again, pause, .. } = &mut far.side else { return None };
        if *again > now {
            return None;
        }
        *again = now.saturating_add(*pause);
        *pause = pause.saturating_mul(2).min(LAST_MS);
        far.ends.first().map(End::at)
    }

    /// Looks whether the door is still there. The host hears nothing by it.
    pub(super) fn knock(&mut self, at: Address) {
        self.put_far(Going { to: at, life: 0, units: 1, messages: Vec::new() });
    }

    /// Closes the door, once what was said there is on its way.
    pub(super) fn shut_far(&mut self) {
        self.leave_far();
        self.far = None;
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;
    use crate::bus::card::tests::card;

    fn door() -> Far {
        Far::of_host(card(0, 1).key, card(0, 1).address, 0)
    }

    fn guest(n: u8) -> Card {
        card(n, 64)
    }

    /// Whoever has the invitation can say anything there. It says little, and holds
    /// nobody's place for long.
    #[test]
    fn an_unknown_end_says_little() {
        let mut d = door();
        let word = vec![vec![1; 10]];
        for _ in 0..MESSAGES {
            assert!(d.guest(0, guest(1), &word).is_some());
        }
        assert_eq!(d.guest(0, guest(1), &word), None, "one too many");
        assert_eq!(d.guest(0, guest(2), &[vec![0; LONGEST + 1]]), None);
        // The bus knows this one: it says what the bus takes.
        let at = d.guest(0, guest(3), &word).unwrap();
        d.end(&at).unwrap().device = Some(DeviceId([3; 32]));
        assert!((0..100).all(|_| d.guest(0, guest(3), &[vec![0; LONGEST + 1]]).is_some()));
        // One at another server, or of another time of the group, is no guest.
        let other = Card { address: mailbox::address::Address::project(), ..guest(4) };
        assert_eq!(d.guest(0, other, &word), None);
        assert_eq!(d.guest(0, Card { changes: 1, ..guest(4) }, &word), None);
    }

    #[test]
    fn all_unknown_ends_say_so_much_in_a_minute() {
        let mut d = door();
        let long = vec![vec![0; LONGEST]];
        let said = (0..GUESTS as u8).filter(|n| d.guest(5, guest(*n), &long).is_some()).count();
        assert_eq!(said, IN_A_MINUTE / LONGEST);
        assert!(d.guest(5 + MINUTE_MS, guest(20), &long).is_some());
    }

    #[test]
    fn a_new_end_takes_the_place_of_one_that_nobody_knows() {
        let mut d = door();
        let known = d.guest(0, guest(0), &[]).unwrap();
        d.end(&known).unwrap().device = Some(DeviceId([1; 32]));
        let first = d.guest(0, guest(1), &[]).unwrap();
        for n in 2..=GUESTS as u8 {
            assert!(d.guest(0, guest(n), &[]).is_some());
        }
        assert_eq!(d.ends.len(), GUESTS);
        assert!(d.end(&first).is_none() && d.end(&known).is_some());
    }
}
