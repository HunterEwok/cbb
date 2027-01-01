// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Which way a message of the bus goes: straight to its device, or over the
//! server where that device has its mailbox (docs/bus-exchange.md, "Over a server").
//!
//! The straight way comes first, always. A device without one gets its messages
//! passed on over its server, which keeps nothing of them, and only what the
//! layer above gives with a life lies there.

use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::format;
use alloc::vec::Vec;

use cpb::codec::MessageKind;

use super::far::is_far;
use super::{Happened, Node, in_group, is};
use crate::bus::DeviceId;
use crate::bus::card::Card;
use crate::bus::error::Error;
use crate::bus::limits::{MAILBOX_FIRST_MS, MAX_SAID, SAID_AGAIN_MS};
use crate::bus::mail::{Came, Posted};
use crate::bus::transport::{Address, To};
use crate::bus::unit::{self, Item, Opened, Units};
use crate::gather;
use crate::mailbox;
use crate::mailbox::unit::UNITS_MAX;

/// The first byte of the address of a message that came over a server; the
/// device follows. The addresses of the other ways are shorter.
const OVER: u8 = 0xFF;
/// The things on their way whose fate is asked for, at most.
const TOKENS: usize = 4096;

/// The address of `device` over a server.
fn address(device: DeviceId) -> Address {
    let mut a = [OVER; 33];
    for (to, from) in a.iter_mut().skip(1).zip(device.0) {
        *to = from;
    }
    Address::new(&a).unwrap_or(Address::EMPTY)
}

/// The device whose address over a server `a` is.
pub(super) fn over(a: &Address) -> Option<DeviceId> {
    let (first, device) = a.as_bytes().split_first()?;
    if *first == OVER { DeviceId::from_reference(device) } else { None }
}

/// Which mailbox of a device.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Which {
    /// The one that this device knows.
    Known,
    /// The one that the device itself named without a session.
    Said,
    /// The one at the server that the group has now, as the known card names it
    /// before the device itself says that it is there: it may not have heard of
    /// that server yet.
    Moved,
}

/// Messages for one device that go together.
struct Bundle {
    to: DeviceId,
    at: Which,
    units: u64,
    messages: Vec<Vec<u8>>,
}

/// What came of the own mailbox, for the core.
enum Inside {
    Message(Address, Vec<u8>),
    /// Everything of a unit was given; its number when the server keeps it.
    End(Option<u64>, DeviceId, Option<Box<Card>>),
    /// This device has the unit of this number.
    Took(u64),
    /// Everything that lay there was given.
    All,
}

/// Whether this device uses the way over the internet.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Internet {
    #[default]
    On,
    /// It was turned off. Until then the others hear of that, and nothing new goes.
    Ends(u64),
    Off,
}

/// The ways over servers.
#[derive(Default)]
pub(super) struct Ways {
    internet: Internet,
    /// This device's own mailbox, as the others hear of it.
    mine: Option<Card>,
    open: bool,
    /// Whether it was open since the start: only then can something lie there
    /// that this device can still read.
    was: bool,
    /// The mailboxes of the others.
    cards: BTreeMap<DeviceId, Card>,
    /// The server of the group, and how often that changed.
    server: Option<(mailbox::address::Address, u64)>,
    /// The mailboxes that devices named over a server before a session vouches
    /// for them: a new host, whom this device does not know yet, or one whose
    /// mailbox moved. Whoever can put things into the mailbox of this device can
    /// name one, so what goes to a device goes there beside its known mailbox,
    /// never instead. With when this device last answered.
    said: VecDeque<(DeviceId, Card, u64)>,
    /// The devices that were connected to their servers when something last
    /// went there or came from them.
    near: BTreeSet<(DeviceId, Which)>,
    going: Vec<Bundle>,
    /// To whom the things on their way go, by their tokens.
    tokens: BTreeMap<u64, (DeviceId, Which)>,
    token: u64,
    inside: VecDeque<Inside>,
    units: Units,
    /// The last unit did not open: the log says so once in a row.
    unread: bool,
    /// Until when the straight ways wait for what lies in the mailbox.
    first: Option<u64>,
    /// This device has all that lay in its mailbox when that opened last.
    taken: bool,
}

impl Ways {
    /// Whether the straight ways wait.
    pub fn first(&mut self, now: u64) -> bool {
        self.first = self.first.filter(|until| *until > now);
        self.first.is_some()
    }

    /// Whether something may lie in the mailbox that this device did not take yet;
    /// after it `slept` nobody knows whether the connection still stands.
    pub fn lies(&self, slept: bool) -> bool {
        self.was && (slept || !self.taken)
    }

    /// Whether this device is connected to its own mailbox.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Whether others can answer into that mailbox now.
    pub fn answers(&self) -> bool {
        self.open && self.mine.is_some()
    }

    pub fn my_card(&self) -> Option<&Card> {
        self.mine.as_ref()
    }

    /// A name for the next units on their way.
    pub fn next_token(&mut self) -> u64 {
        self.token = self.token.wrapping_add(1);
        self.token
    }

    /// When they wait no longer.
    pub fn due(&self) -> Option<u64> {
        self.first
    }

    /// The mailbox of `device`.
    fn card(&self, device: DeviceId, at: Which) -> Option<Card> {
        let known = self.cards.get(&device);
        match at {
            Which::Known => known.cloned(),
            Which::Said => self.said.iter().find(|(d, ..)| *d == device).map(|(_, c, _)| c.clone()),
            Which::Moved => {
                let (server, changes) = self.server.as_ref()?;
                known?.at(server, *changes)
            }
        }
    }

    /// Whether a server leads to `device`.
    fn leads_to(&self, device: DeviceId) -> bool {
        self.cards.contains_key(&device) || self.said.iter().any(|(d, ..)| *d == device)
    }

    /// The devices servers lead to.
    fn all(&self) -> BTreeSet<DeviceId> {
        gather::set(self.cards.keys().copied().chain(self.said.iter().map(|(d, ..)| *d)))
    }
}

impl Node<'_> {
    /// This device's own mailbox, as the others hear of it.
    pub fn mailbox(&mut self, card: Option<Card>) {
        self.ways.mine = card;
    }

    /// The mailbox of this device, as the others hear of it.
    pub fn my_card(&self) -> Option<&Card> {
        self.ways.mine.as_ref()
    }

    /// The mailboxes of the others, and no other ones, and the server of the
    /// group with how often that changed.
    pub fn cards(&mut self, cards: BTreeMap<DeviceId, Card>, server: Option<(mailbox::address::Address, u64)>) {
        self.ways.near.retain(|(d, _)| cards.contains_key(d));
        self.ways.said.retain(|(d, c, _)| cards.get(d) != Some(c));
        (self.ways.cards, self.ways.server) = (cards, server);
    }

    /// The servers of the mailboxes of the others.
    pub fn servers(&self) -> impl Iterator<Item = &mailbox::address::Address> {
        self.ways.cards.values().map(|c| &c.address)
    }

    /// This device uses the way over the internet, or not.
    pub fn internet(&mut self, to: Internet) {
        self.ways.internet = to;
    }

    /// Whether something new may go over a server.
    pub fn uses_internet(&self) -> bool {
        self.ways.internet == Internet::On
    }

    /// The mailbox of `device` while this device uses the way over the internet.
    pub fn way_to(&self, device: DeviceId) -> Option<&Card> {
        self.card(device).filter(|_| self.uses_internet())
    }

    /// The mailbox of `device`, also of one at the door that the host lets in.
    pub fn card(&self, device: DeviceId) -> Option<&Card> {
        self.ways.cards.get(&device).or_else(|| self.shown_card(device))
    }

    /// Whether `device` is reached over its server now.
    pub fn over_server(&self, device: DeviceId) -> bool {
        // The last words of a device that turned the internet off came over a server too.
        let leads = |(d, at): &(DeviceId, Which)| *d == device && self.ways.card(device, *at).is_some();
        self.ways.internet != Internet::Off && self.ways.open && self.ways.near.iter().any(leads)
    }

    /// Whether this device is connected to its own mailbox.
    pub fn is_open(&self) -> bool {
        self.ways.open
    }

    /// Announces this session again to the devices that only a server reaches.
    pub fn look_over_servers(&mut self, now: u64) -> Result<(), Error> {
        let straight = self.straight();
        let to: Vec<DeviceId> = self.ways.cards.keys().filter(|d| !straight.contains(d)).copied().collect();
        if let Some((_, m)) = self.announced.clone() {
            to.into_iter().for_each(|d| self.bundle(d, &m));
        }
        self.pump(now)
    }

    /// Gives `messages` to the mailbox of `to`, for `life` seconds. The token
    /// names them in [`Happened::Posted`]; None when there is no such mailbox,
    /// or it does not take so much.
    pub fn post(&mut self, to: DeviceId, messages: &[Vec<u8>], life: u64) -> Option<u64> {
        self.way_to(to)?;
        self.put(to, Which::Known, messages, life)
    }

    /// Asks the server of `device` whether that one is connected: it passes the
    /// announcement of this session on, which a device may hear again, and says so in
    /// [`Happened::Posted`] with this token. None when nothing could be asked.
    pub fn looks_for(&mut self, device: DeviceId) -> Option<u64> {
        self.way_to(device)?;
        let (_, announced) = self.announced.clone()?;
        self.put(device, Which::Known, &[announced], 0)
    }

    fn put(&mut self, to: DeviceId, at: Which, messages: &[Vec<u8>], life: u64) -> Option<u64> {
        let me = self.standing().me?;
        let card = self.ways.card(to, at)?;
        // The other device may not know where this one is. With the messages of
        // a session it always hears it.
        let mine = self.ways.mine.as_ref().filter(|_| !messages.iter().all(|m| is(m, MessageKind::Packet)));
        let units = match unit::wrap(&card, me, mine, messages, life > 0) {
            Ok(units) => units?,
            Err(e) => {
                let line = format!("{e}");
                self.say(&line);
                return None;
            }
        };
        let token = self.ways.next_token();
        while self.ways.tokens.len() >= TOKENS {
            self.ways.tokens.pop_first();
        }
        self.ways.tokens.insert(token, (to, at));
        self.parts.mail.post(token, &card, life, units);
        Some(token)
    }

    /// The devices there is a straight way to.
    pub(super) fn straight(&self) -> BTreeSet<DeviceId> {
        gather::set(self.parts.transport.reached().into_iter().map(|p| p.device))
    }

    /// Sends a message of the bus on its way.
    pub(super) fn go(&mut self, straight: &BTreeSet<DeviceId>, to: To, message: &[u8]) {
        let device = match to {
            To::All => {
                let far = self.ways.all();
                far.into_iter().filter(|d| !straight.contains(d)).for_each(|d| self.bundle(d, message));
                None
            }
            To::Device(d, _) => Some(d),
            To::Reply(a) => over(&a),
        };
        if let Some(d) = device.filter(|d| !straight.contains(d) && self.ways.leads_to(*d)) {
            return self.bundle(d, message);
        }
        if !device.is_some_and(|d| straight.contains(&d))
            && let Some(at) = self.far_to(&to)
        {
            return self.hand_far(at, message);
        }
        if matches!(to, To::Reply(a) if over(&a).is_some() || is_far(&a)) {
            return;
        }
        if let Err(e) = self.parts.transport.send(to, message) {
            self.say(&format!("bus: a message did not go, code {}", e.code));
        }
    }

    /// Puts a message with the others for `to` that leave together.
    fn bundle(&mut self, to: DeviceId, message: &[u8]) {
        for at in [Which::Known, Which::Said, Which::Moved] {
            self.bundle_for(to, at, message);
        }
    }

    fn bundle_for(&mut self, to: DeviceId, at: Which, message: &[u8]) {
        if self.ways.card(to, at).is_none() {
            return;
        }
        let units = unit::units(message.len());
        // One more goes with the card of this device.
        let fits = |b: &Bundle| b.units.saturating_add(units) < UNITS_MAX;
        let held = self.ways.going.iter_mut().rev().find(|b| b.to == to && b.at == at);
        if let Some(b) = held.filter(|b| fits(b)) {
            b.units = b.units.saturating_add(units);
            b.messages.push(message.to_owned());
        } else {
            self.ways.going.push(Bundle { to, at, units, messages: Vec::from([message.to_owned()]) });
        }
    }

    /// Has the servers pass on what was bundled.
    pub(super) fn leave_units(&mut self) {
        self.leave_far();
        let going = core::mem::take(&mut self.ways.going);
        if self.ways.internet == Internet::Off {
            return;
        }
        for b in going {
            if self.put(b.to, b.at, &b.messages, 0).is_none() {
                self.say(&format!("{} messages for {:?} are too long for a server", b.messages.len(), b.to));
            }
        }
    }

    /// Takes what came over the servers. It goes to the core with the next
    /// messages.
    pub(super) fn mail(&mut self, now: u64) {
        if matches!(self.ways.internet, Internet::Ends(at) if at <= now) {
            self.ways.internet = Internet::Off;
        }
        self.ways.units.sweep(now);
        while let Some(came) = self.parts.mail.came() {
            match came {
                Came::Open(address, tier) => {
                    self.ways.open = true;
                    self.far_opens(now);
                    if core::mem::replace(&mut self.ways.was, true) {
                        self.ways.first = Some(now.saturating_add(MAILBOX_FIRST_MS));
                    }
                    self.happened.push_back(Happened::Mailbox(Some((address, tier))));
                }
                Came::Closed => {
                    (self.ways.open, self.ways.taken) = (false, false);
                    self.ways.near.clear();
                    self.far_opens(now);
                    // It may have slept: what it hears first is what lies there.
                    self.ways.first = Some(now.saturating_add(MAILBOX_FIRST_MS));
                    self.happened.push_back(Happened::Mailbox(None));
                }
                Came::All => self.ways.inside.push_back(Inside::All),
                Came::Unit(number, unit) => self.unit(now, number, &unit),
                Came::Posted(token, how) => {
                    if !self.posted_far(now, token, &how) {
                        self.posted(token, how);
                    }
                }
                Came::Door(number, unit) => self.door_unit(now, number, &unit),
                Came::Shut(secret) => self.happened.push_back(Happened::Shut(secret)),
            }
        }
    }

    fn unit(&mut self, now: u64, number: Option<u64>, unit: &[u8]) {
        let key = self.ways.mine.as_ref().map(|c| c.key.clone());
        let opened = key.map_or(Opened::Unread, |k| self.ways.units.open(now, &k, unit));
        let unread = opened == Opened::Unread;
        if unread && !core::mem::replace(&mut self.ways.unread, unread) {
            self.say("a unit of the mailbox does not open: it is for another card of this device, or of nobody");
        }
        self.ways.unread = unread;
        match opened {
            Opened::Item(item) if Some(item.from) != self.standing().me => {
                let Item { from, card, messages } = *item;
                self.came_home(from);
                let at = self.at_the_door(from).unwrap_or_else(|| address(from));
                self.ways.inside.extend(messages.into_iter().map(|m| Inside::Message(at, m)));
                self.ways.inside.push_back(Inside::End(number, from, card.map(Box::new)));
            }
            _ => self.ways.inside.extend(number.map(Inside::Took)),
        }
    }

    fn posted(&mut self, token: u64, how: Posted) {
        let Some(at) = self.ways.tokens.remove(&token) else { return };
        let to = at.0;
        match &how {
            Posted::Taken { connected: true } => drop(self.ways.near.insert(at)),
            Posted::Taken { connected: false } | Posted::Away => drop(self.ways.near.remove(&at)),
            Posted::Refused(code) => {
                self.ways.near.remove(&at);
                self.say(&format!("the mailbox of {to:?} does not take it: {code}"));
            }
            Posted::Failed => {
                self.ways.near.remove(&at);
                self.say(&format!("the server of {to:?} was not reached"));
            }
        }
        self.happened.push_back(Happened::Posted(token, how));
    }

    /// The next message that came over a server.
    pub(super) fn next_inside(&mut self, now: u64) -> Option<(Address, Vec<u8>)> {
        loop {
            match self.ways.inside.pop_front()? {
                Inside::Message(from, m) => return Some((from, m)),
                Inside::End(number, from, card) => {
                    // Only one that is connected has something passed on.
                    if number.is_none() && self.session_of(from).is_some_and(in_group) {
                        self.ways.near.insert((from, Which::Known));
                    }
                    number.into_iter().for_each(|n| self.parts.mail.took(n));
                    self.came_from(now, from, card.map(|c| *c));
                }
                Inside::Took(number) => self.parts.mail.took(number),
                Inside::All => (self.ways.first, self.ways.taken) = (None, true),
            }
        }
    }

    /// Everything of a unit of `from` was given to the core. Whoever is in the
    /// group could have named that device, so its card counts only where no other
    /// is known, or of a new host: a wrong one costs the way to it, no more, until
    /// the settings of the group come.
    ///
    /// A device without a session gets the announcement of this one: a host that
    /// this device does not know yet answers it with the news of itself
    /// (docs/bus-exchange.md, "Over a server").
    fn came_from(&mut self, now: u64, from: DeviceId, card: Option<Card>) {
        let Some(card) = card else { return };
        let known = self.ways.cards.get(&from);
        if let Some(link) = self.session_of(from).filter(|l| in_group(*l)) {
            if known.is_none_or(|k| link.is_host && k.number < card.number) {
                self.ways.cards.insert(from, card);
            }
            self.ways.said.retain(|(d, ..)| *d != from);
            return;
        }
        // A new device speaks to its host at the door.
        if self.is_new() {
            return;
        }
        let lately = |at: u64| now < at.saturating_add(SAID_AGAIN_MS);
        if known == Some(&card) || self.ways.said.iter().any(|(d, c, at)| *d == from && *c == card && lately(*at)) {
            return;
        }
        self.ways.said.retain(|(d, ..)| *d != from);
        if self.ways.said.len() >= MAX_SAID {
            self.ways.said.pop_front();
        }
        self.ways.said.push_back((from, card, now));
        if let Some((_, m)) = self.announced.clone() {
            self.bundle_for(from, Which::Said, &m);
        }
    }
}
