// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A new device and the host of a group at the door ([`crate::bus::joining`]),
//! as the bus needs it: it makes, takes and checks the codes, repeats what got
//! lost, and holds the new device until the group owner decides. Here is who
//! may speak when.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::net::SocketAddr;

use cpb::device::bootstrap_codes::CodeCloseReason;
use cpb::device::events::Event as BusEvent;
use cpb::device::names::{Role, Rule};
use cpb::device::short_code_device::WindowCloseReason;
use cpb::status::Status;
use zeroize::Zeroizing;

use super::far::{Far, is_far};
use super::{Happened, Node, add_entropy};
use crate::bus::DeviceId;
use crate::bus::away::random;
use crate::bus::error::Error;
use crate::bus::joining::{
    CODE_S, Invite, LOST_FAR_MS, LOST_MS, Link, MAX_DIGITS, NO_DIGITS, Over, ROUNDS, SECRET, SECRET_AT, Step, Word,
    clean, hails, is_answer, is_word, split, typed,
};
use crate::bus::mark::Says;
use crate::bus::transport::{Address, Door, Guest, To};
use crate::bytes::sha256;
use crate::mailbox;
use crate::mailbox::ask::Putter;

/// A new session for the sake of a new connection waits this long after the
/// one before.
const RENEW_MS: u64 = 2_000;
/// The host looks this often whether another new device had its turn with the
/// digits.
const SEARCH_MS: u64 = 500;
/// So long after the digits were typed the host looks for their device before it
/// says that they are wrong: the network may not have found it yet, or its first
/// answer was lost.
const LOOK_MS: u64 = 5_000;
/// The digits of a new device were used up by another host, which goes on to the
/// next device now: this one gives it so much of a start. So the first of the
/// hosts that look at once gets to its own device before others use up its
/// digits too.
const START_MS: u64 = 1_000;
/// Of so many guests the host remembers what they said of themselves.
const SAID: usize = 16;

/// A joining that goes on.
pub(super) enum Joining {
    /// Of another device, on the host.
    Host(Host),
    /// Of this one.
    New(New),
}

/// A device that asks to join.
pub(super) struct Request {
    device: DeviceId,
    /// By which the bus names the request.
    number: Vec<u8>,
    says: Says,
}

/// What the host has open.
#[derive(Default)]
pub(super) struct Host {
    /// The number of the open code in the bus.
    code: Option<u32>,
    /// What it says first to a device it went to.
    word: Option<Word>,
    /// When the digits came.
    typed: u64,
    /// The admin that brought it.
    by: Option<DeviceId>,
    /// The code it shows, without the secret, by the SHA-256 of the whole.
    shown: Option<([u8; 32], Vec<u8>)>,
    /// The guests it has seen.
    met: Vec<Address>,
    /// What the last guests said of themselves, also those that are gone: the
    /// bus may still have to look at the request of one.
    said: Vec<(Address, Says)>,
    /// The device that has the code.
    asks: Option<Request>,
    /// The device that is in the group, and until when the host waits for it to
    /// have everything.
    admitted: Option<(DeviceId, u64)>,
    /// The digits did not fit a new device, and there are others: when to look
    /// whether one of them is left.
    wrong: Option<u64>,
    /// The new device whose digits are used up, and until when the host stays
    /// there.
    spent: Option<(Address, u64)>,
}

/// What a new device joins with.
enum By {
    /// The code it shows, and the digits beside it, which the bus keeps.
    Own(Zeroizing<Vec<u8>>),
    /// The host's code: what the QR code had of it, and the whole once the host
    /// told the rest.
    Host { secret: Zeroizing<[u8; SECRET]>, hash: [u8; 32], code: Option<Zeroizing<Vec<u8>>> },
}

/// What a new device has open.
pub(super) struct New {
    name: String,
    /// What it says of itself beside the name.
    says: Says,
    by: By,
    /// The guests it has seen.
    met: Vec<Address>,
    /// The guests that get what the bus says to everybody. Of hosts with digits
    /// it is one at a time: the bus takes one try with the digits, and a host
    /// that began one here in vain could try no other device for a minute.
    hears: Vec<Address>,
    /// The hosts with digits that wait for the one before them.
    waits: Vec<Address>,
    /// Somebody tried the digits, and had others.
    spent: bool,
    /// What it said last, for the next one.
    said: Option<Vec<u8>>,
    /// Its answer to the host, which the host may not have: then it is said
    /// again, and the bus of the host answers it again (format 9.9 of the bus).
    answer: Option<Vec<u8>>,
    /// Whether the window for the digits is open in the bus. Only a person opens
    /// it ([`Node::show_digits`]), so that the bus's count of wrong tries holds.
    window: bool,
    /// The host that knows this device.
    host: Option<DeviceId>,
    /// Until when it looks for the host whose code it has: that code is over
    /// then, whatever became of it. One that shows its own code waits for as
    /// long as its person does.
    until: Option<u64>,
    /// Since when there is no connection to it.
    alone: Option<u64>,
    /// When a new session begins for the sake of a new connection: the answer
    /// said again was of no use.
    renews: Option<u64>,
}

/// What a new device shows.
pub struct Shown {
    /// The line of its QR code.
    pub link: Zeroizing<String>,
    /// Its digits.
    pub digits: Zeroizing<String>,
}

impl New {
    fn begin(now: u64, name: &str, says: Says, by: By) -> New {
        let looks = matches!(by, By::Host { .. });
        New {
            until: looks.then(|| now.saturating_add(u64::from(CODE_S) * 1000)),
            name: name.into(),
            says,
            by,
            met: Vec::new(),
            hears: Vec::new(),
            waits: Vec::new(),
            spent: false,
            said: None,
            answer: None,
            window: false,
            host: None,
            alone: None,
            renews: None,
        }
    }
}

impl Node<'_> {
    fn joins(&mut self) -> Option<&mut New> {
        if let Some(Joining::New(n)) = &mut self.joining { Some(n) } else { None }
    }

    fn lets_in(&mut self) -> Option<&mut Host> {
        if let Some(Joining::Host(h)) = &mut self.joining { Some(h) } else { None }
    }

    fn step(&mut self, step: Step) {
        self.happened.push_back(Happened::Joining(step));
    }

    /// Says a word to an end. A lost one ends the attempt, no more.
    fn tell(&mut self, to: Address, word: &Word) {
        self.hand(to, &word.encode());
    }

    /// Whether the end at `from` is at the door and has no device yet.
    fn is_guest(&self, from: &Address) -> bool {
        self.joining.is_some() && self.guests().iter().any(|g| g.address == *from)
    }

    /// When something of a joining is due.
    pub(super) fn joining_due(&self) -> Option<u64> {
        let far = self.far.as_ref().and_then(Far::due);
        match self.joining.as_ref()? {
            Joining::Host(h) => {
                let until = h.admitted.map(|(_, until)| until);
                [until, h.wrong, h.spent.map(|(_, until)| until), far].into_iter().flatten().min()
            }
            Joining::New(n) => {
                let lost = n.alone.filter(|_| !self.is_far()).map(|since| since.saturating_add(LOST_MS));
                // Nobody hears it before its mailbox is open, which wakes it.
                let far = far.filter(|_| self.ways.answers());
                [lost, n.renews, n.until, far].into_iter().flatten().min()
            }
        }
    }

    /// Begins to join a group as a new device that calls itself `name` and
    /// `says` what it is: with the host's code, or with one of its own, which it
    /// shows with the addresses `addrs` it listens at.
    pub(crate) fn join(
        &mut self,
        now: u64,
        link: Option<Link>,
        name: &str,
        says: Says,
        addrs: Vec<SocketAddr>,
    ) -> Result<Shown, Error> {
        let mut shown = Shown { link: Zeroizing::default(), digits: Zeroizing::default() };
        let (by, door) = match link {
            Some(Link::Host { secret, hash, addrs }) => (By::Host { secret, hash, code: None }, Door::To(addrs)),
            Some(Link::Invite(i)) => {
                self.far = Some(Far::of_new(now, i.card()));
                (By::Host { secret: i.secret, hash: i.hash, code: None }, Door::Closed)
            }
            Some(Link::Joiner { .. }) => {
                let message = "This is the code of a new device. Scan it with a device that is in the group.";
                return Err(Error::Rule { code: "join/own_code", message });
            }
            None => {
                let length = self.core.device_code_length().ok_or(Error::Broken("join/code"))?;
                let mut code = Zeroizing::new(vec![0; length]);
                add_entropy(&mut self.core)?;
                self.make(|bus| bus.issue_device_bootstrapping_code(&mut code).map(drop), "make a code")?;
                shown.link = Link::Joiner { code: code.clone(), addrs }.text();
                (By::Own(code), Door::Open)
            }
        };
        self.joining = Some(Joining::New(New::begin(now, name, says, by)));
        if door == Door::Open {
            shown.digits = self.show_digits(now)?;
        }
        self.parts.transport.door(door);
        Ok(shown)
    }

    /// Makes digits for this new device and takes them for a while. Only a
    /// person asks for it, by opening the screen that shows them or by its
    /// button for other ones: the bus counts the wrong tries of one window, and
    /// somebody has to be there who sees that they were wrong (format 8.6 of
    /// the bus).
    pub(crate) fn show_digits(&mut self, now: u64) -> Result<Zeroizing<String>, Error> {
        let name = match self.joins() {
            Some(n) if n.host.is_none() && matches!(n.by, By::Own(_)) => n.name.clone(),
            _ => return Err(Error::Rule { code: "join/no_digits", message: "This device shows no digits now." }),
        };
        let mut digits = Zeroizing::new([0; MAX_DIGITS]);
        let mut count = 0;
        add_entropy(&mut self.core)?;
        let make = |bus: &mut cpb::device::Core<'_>| {
            count = bus.issue_short_code(ROUNDS, digits.as_mut_slice())?;
            Ok(())
        };
        self.make(make, "make the digits")?;
        add_entropy(&mut self.core)?;
        let opened = self.seeded(|bus| bus.open_short_code_window(now, CODE_S, name.as_bytes()))?;
        self.check("take the digits of this device", opened)?;
        self.pump(now)?;
        if let Some(n) = self.joins() {
            (n.window, n.spent, n.answer) = (true, false, None);
        }
        let text = digits.get(..count).and_then(|d| core::str::from_utf8(d).ok());
        Ok(Zeroizing::new(text.ok_or(Error::Broken("join/digits"))?.into()))
    }

    /// Has the bus make something that takes its seed, which has to be on the
    /// disk before.
    pub(super) fn make(
        &mut self,
        mut make: impl FnMut(&mut cpb::device::Core<'_>) -> Result<(), Status>,
        doing: &'static str,
    ) -> Result<(), Error> {
        let made = self.seeded(&mut make)?;
        self.check(doing, made)?;
        self.store()?;
        self.record_error.take().map_or(Ok(()), Err)
    }

    /// The host makes a code for one new device, good for `seconds`, and shows
    /// it with the addresses `addrs` it listens at.
    pub(crate) fn make_code(
        &mut self,
        now: u64,
        seconds: u32,
        addrs: Vec<SocketAddr>,
    ) -> Result<Zeroizing<String>, Error> {
        let code = self.issue(now, seconds)?;
        let link = Link::host(&code, addrs)?;
        self.parts.transport.door(Door::Open);
        self.pump(now)?;
        Ok(link.text())
    }

    /// The same for a device on another network: it comes to the `door`, a mailbox
    /// at the server that the group has after so many `changes`. `until` is the end
    /// of the time of the code, in seconds since 1970.
    pub(crate) fn make_invite(
        &mut self,
        now: u64,
        (seconds, until): (u32, u32),
        door: &Putter,
        (server, changes): (mailbox::address::Address, u64),
    ) -> Result<Zeroizing<String>, Error> {
        let number = |n: u64| u32::try_from(n).map_err(|_| Error::Broken("join/invite"));
        let packets = u8::try_from(door.packets).unwrap_or(u8::MAX);
        let (changes_there, key) = (number(changes)?, random()?);
        let code = self.issue(now, seconds)?;
        let (secret, hash) = split(&code)?;
        let (name, token) = (door.name, door.token.clone());
        self.far = Some(Far::of_host(key.clone(), server.clone(), changes));
        let invite = Invite { secret, hash, name, token, key, packets, until, server, changes: changes_there };
        self.pump(now)?;
        Ok(Link::Invite(invite).text())
    }

    /// Has the bus make a code for one new device, which the host shows from now on
    /// to whoever asks for it by its hash.
    fn issue(&mut self, now: u64, seconds: u32) -> Result<Zeroizing<Vec<u8>>, Error> {
        self.close_door(now)?;
        self.room_for_code(now)?;
        let length = self.core.issued_code_length(false).ok_or(Error::Broken("join/code"))?;
        let mut code = Zeroizing::new(vec![0; length]);
        add_entropy(&mut self.core)?;
        let mut id = 0;
        let make = |bus: &mut cpb::device::Core<'_>| {
            id = bus.issue_bootstrapping_code(now, seconds, None, &mut code)?.1;
            Ok(())
        };
        self.make(make, "make a code")?;
        let mut rest = code.to_vec();
        rest.get_mut(SECRET_AT).ok_or(Error::Broken("join/code"))?.fill(0);
        let shown = Some((sha256(&code), rest));
        self.joining = Some(Joining::Host(Host { code: Some(id), shown, ..Host::default() }));
        Ok(code)
    }

    /// The host takes the code of a new device, good for `seconds`: the QR code
    /// it shows, which the admin `by` brought, or the person here.
    pub(crate) fn take_link(&mut self, now: u64, seconds: u32, link: Link, by: Option<DeviceId>) -> Result<(), Error> {
        link.is_joiner()?;
        if by.is_some() {
            link.has_place()?;
        }
        let Link::Joiner { code, addrs } = link else { return Ok(()) };
        self.close_door(now)?;
        self.room_for_code(now)?;
        let id = self.seeded(|bus| bus.accept_bootstrapping_code(now, seconds, &code))?;
        let id = self.check("take the code of a new device", id)?;
        let door = if by.is_some() { Door::Named(addrs) } else { Door::To(addrs) };
        self.visits(now, id, Word::Code(sha256(&code)), door, by)
    }

    /// The same for the digits a person typed.
    pub(crate) fn take_digits(
        &mut self,
        now: u64,
        seconds: u32,
        digits: &str,
        by: Option<DeviceId>,
    ) -> Result<(), Error> {
        let digits = typed(digits)?;
        self.close_door(now)?;
        self.room_for_code(now)?;
        let id = match self.seeded(|bus| bus.enter_short_code(now, seconds, &digits))? {
            Err(Status::InvalidArgument) => return Err(NO_DIGITS),
            id => self.check("take the digits", id)?,
        };
        self.visits(now, id, Word::Digits, Door::Search, by)
    }

    fn visits(&mut self, now: u64, id: u32, word: Word, door: Door, by: Option<DeviceId>) -> Result<(), Error> {
        self.joining =
            Some(Joining::Host(Host { code: Some(id), word: Some(word), typed: now, by, ..Host::default() }));
        self.parts.transport.door(door);
        self.pump(now)
    }

    /// Ends a joining, whoever's it is. The host refuses the device that waits
    /// for its owner, and says so.
    pub(crate) fn close_door(&mut self, now: u64) -> Result<(), Error> {
        let joining = self.joining.take();
        self.parts.transport.door(Door::Closed);
        let ended = self.end_joining(now, joining);
        self.shut_far();
        ended
    }

    /// The host has the door at the server no more.
    pub(crate) fn door_is_gone(&mut self, now: u64) -> Result<(), Error> {
        self.close_door(now)?;
        self.step(Step::Over(Over::Closed));
        Ok(())
    }

    fn end_joining(&mut self, now: u64, joining: Option<Joining>) -> Result<(), Error> {
        let Some(Joining::Host(h)) = joining else { return Ok(()) };
        if let Some(id) = h.code {
            match self.core.revoke_bootstrapping_code(now, id) {
                // It is closed already: its time is over now, or a device used
                // it and the disk does not take the request, which the bus
                // tells of later.
                Err(Status::InvalidArgument) => {}
                revoked => self.check("close a code", revoked)?,
            }
        }
        if let Some(r) = h.asks {
            self.refuse(r.device, &r.number)?;
        }
        self.pump(now)
    }

    /// The disk did not take the request of a new device: the person tries
    /// again once it does.
    pub(super) fn request_unsaved(&mut self) {
        if self.lets_in().is_some() {
            self.over(Step::Over(Over::Unsaved));
        }
    }

    /// Makes room for a code when a request of before still waits for the disk:
    /// the bus writes it now, and it is refused then.
    fn room_for_code(&mut self, now: u64) -> Result<(), Error> {
        if self.unsaved {
            self.does_due(now)?;
            self.pump(now)?;
        }
        if self.unsaved { Err(self.record_error.take().unwrap_or(Error::Broken("join/request"))) } else { Ok(()) }
    }

    /// The group is closed: the bus closed the code and deleted the request.
    pub(super) fn nobody_joins(&mut self) {
        self.came = None;
        let Some(h) = self.lets_in() else { return };
        if let Some(r) = h.asks.take() {
            self.send_away(r.device);
        }
        self.over(Step::Over(Over::Ended));
    }

    /// Refuses the device whose request has `number`, and says so to it. One
    /// that the group owner approved already is let in all the same, once the
    /// disk takes the rest of that change.
    fn refuse(&mut self, device: DeviceId, number: &[u8]) -> Result<(), Error> {
        if !self.drop_request(number)? {
            self.say(&format!("{device:?} is let in: the group owner approved it already"));
            return Ok(());
        }
        self.send_away(device);
        Ok(())
    }

    /// Tells the `device` that asked that it is not let in, and ends the
    /// connection to it.
    fn send_away(&mut self, device: DeviceId) {
        let refused = Word::Refused.encode();
        match self.far_to(&To::Device(device, None)) {
            Some(at) => self.hand_far(at, &refused),
            None => drop(self.parts.transport.send(To::Device(device, None), &refused)),
        }
        self.kept.remove(&device);
        self.parts.transport.end(device);
    }

    /// Refuses the devices that asked before this start: the person whom it
    /// was asked is gone, and so is the way to the device. One that the group
    /// owner approved stays.
    pub(super) fn drop_requests(&mut self, now: u64) -> Result<(), Error> {
        let mut stay = 0;
        while let Ok(request) = self.core.admission_request(stay) {
            let number = request.code_number.to_vec();
            if self.drop_request(&number)? {
                self.pump(now)?;
            } else {
                stay = stay.saturating_add(1);
            }
        }
        Ok(())
    }

    /// False for the device of a change that the group owner signed and the bus
    /// still finishes: the bus keeps its request until then.
    fn drop_request(&mut self, number: &[u8]) -> Result<bool, Error> {
        match self.core.drop_admission_request(number) {
            Err(Status::WrongState) => Ok(false),
            dropped => self.check("refuse a new device", dropped).map(|()| true),
        }
    }

    /// The number of the request of `device`, for the draft that admits it.
    pub(crate) fn request_of(&self, device: DeviceId) -> Option<Vec<u8>> {
        let Some(Joining::Host(h)) = &self.joining else { return None };
        h.asks.as_ref().filter(|r| r.device == device).map(|r| r.number.clone())
    }

    /// What the new `device` said of itself at the door.
    pub(crate) fn said_by(&self, device: DeviceId) -> Says {
        let Some(Joining::Host(h)) = &self.joining else { return Says::default() };
        h.asks.as_ref().filter(|r| r.device == device).map(|r| r.says).unwrap_or_default()
    }

    /// The group owner admitted the device that asked.
    pub(crate) fn admitted(&mut self, now: u64) {
        let lost = if self.is_far() { LOST_FAR_MS } else { LOST_MS };
        let Some(h) = self.lets_in() else { return };
        let Some(Request { device, .. }) = h.asks.take() else { return };
        h.admitted = Some((device, now.saturating_add(lost)));
        // The bus told of its session while it was none of the group.
        if self.session_of(device).is_some() {
            self.happened.push_back(Happened::Session(device));
        }
    }

    /// Whether a joining goes on.
    pub(crate) fn lets_or_joins(&self) -> bool {
        self.joining.is_some()
    }

    /// The device the host admitted and still waits for.
    pub(crate) fn waits_for(&self) -> Option<DeviceId> {
        let Some(Joining::Host(h)) = &self.joining else { return None };
        h.admitted.map(|(d, _)| d)
    }

    /// Whether this device joins a group now.
    pub(crate) fn is_new(&self) -> bool {
        matches!(self.joining, Some(Joining::New(_)))
    }

    /// `device` is in the group and has all it needs.
    pub(crate) fn joined(&mut self, device: DeviceId) {
        self.over(Step::In(device));
    }

    /// The joining ends with `step`.
    fn over(&mut self, step: Step) {
        self.joining = None;
        self.parts.transport.door(Door::Closed);
        self.shut_far();
        self.step(step);
    }

    /// Sees to who came to the door and who left it.
    pub(super) fn at_door(&mut self, now: u64) -> Result<(), Error> {
        if self.joining.is_none() {
            return Ok(());
        }
        if self.sweep_far(now) {
            self.over(Step::Over(Over::Closed));
            return Ok(());
        }
        let guests = self.guests();
        let there = |a: &Address| guests.iter().any(|g| g.address == *a);
        let met = match &mut self.joining {
            Some(Joining::Host(h)) => &mut h.met,
            Some(Joining::New(n)) => &mut n.met,
            None => return Ok(()),
        };
        met.retain(there);
        let fresh: Vec<Guest> = guests.iter().filter(|g| !met.contains(&g.address)).copied().collect();
        met.extend(fresh.iter().map(|g| g.address));
        if let Some(h) = self.lets_in() {
            // Another one is where one that is gone was.
            h.said.retain(|(a, _)| fresh.iter().all(|g| g.address != *a));
        }
        let visited: Vec<Address> = fresh.iter().filter(|g| g.visited).map(|g| g.address).collect();
        if let Some(h) = self.lets_in() {
            if h.admitted.is_some_and(|(_, until)| until <= now) {
                self.over(Step::Over(Over::Lost));
                return Ok(());
            }
            if let Some(word) = h.word.clone() {
                visited.iter().for_each(|a| self.tell(*a, &word));
            }
            if let Some((from, _)) = self.lets_in().and_then(|h| h.spent.take_if(|(_, until)| *until <= now)) {
                self.dismiss(&from);
                self.does_not_fit(now);
            }
            self.none_fits(now);
            return Ok(());
        }
        if self.joins().is_some_and(|n| n.until.is_some_and(|until| until <= now)) {
            self.over(Step::Over(Over::Late));
            return Ok(());
        }
        for a in visited {
            let Some(n) = self.joins() else { break };
            match &n.by {
                _ if n.host.is_some() => self.call_host(now, a),
                // What it says there it says again too.
                By::Host { code: None, .. } if is_far(&a) => {}
                By::Host { code: None, hash, .. } => {
                    let ask = Word::Ask(*hash);
                    self.tell(a, &ask);
                }
                _ => self.begin_to_join(now, a)?,
            }
        }
        self.say_again(now);
        self.look_for_host(now);
        self.renew_for_host(now)
    }

    /// A new device at the door at a server says again what the host did not answer:
    /// it may sleep, or it closed the door and this device does not know it.
    fn say_again(&mut self, now: u64) {
        let Some(at) = self.knocks(now) else { return };
        let Some(n) = self.joins() else { return };
        match (&n.host, &n.by, &n.said) {
            (None, By::Host { code: None, hash, .. }, _) => {
                let ask = Word::Ask(*hash);
                self.tell(at, &ask);
            }
            (None, _, Some(said)) => {
                let said = said.clone();
                self.hand(at, &said);
            }
            _ => self.knock(at),
        }
    }

    /// Until when this new device looks for its host.
    pub(crate) fn looks_until(&mut self, until: u64) {
        if let Some(n) = self.joins() {
            n.until = Some(until);
        }
    }

    /// A new device forgets the guests that are gone, once all they said is
    /// taken: the last word of one may be why it left.
    pub(super) fn forget_guests(&mut self) {
        if !self.is_new() {
            return;
        }
        let guests = self.guests();
        let there = |a: &Address| guests.iter().any(|g| g.address == *a);
        if let Some(n) = self.joins() {
            n.hears.retain(there);
            n.waits.retain(there);
        }
        self.next_with_digits();
    }

    /// The next host with digits gets its turn, once the one before is gone.
    fn next_with_digits(&mut self) {
        let Some(n) = self.joins().filter(|n| n.window && n.hears.is_empty() && !n.waits.is_empty()) else { return };
        let next = n.waits.remove(0);
        n.hears.push(next);
        if let Some(said) = n.said.clone() {
            self.hand(next, &said);
        }
    }

    /// The digits of this new device are of no more use to the hosts that wait.
    fn no_more_digits(&mut self) {
        let waits = self.joins().map(|n| core::mem::take(&mut n.waits)).unwrap_or_default();
        waits.into_iter().for_each(|a| self.tell(a, &Word::Spent));
    }

    /// Begins to join with the code, over the connection to `a`.
    fn begin_to_join(&mut self, now: u64, a: Address) -> Result<(), Error> {
        let Some(n) = self.joins() else { return Ok(()) };
        let (By::Own(code) | By::Host { code: Some(code), .. }) = &n.by else { return Ok(()) };
        let (code, name) = (code.clone(), n.name.clone());
        // The one that heard of the try before hears of this one too.
        if !n.hears.contains(&a) {
            n.hears.push(a);
        }
        (n.window, n.answer) = (false, None);
        add_entropy(&mut self.core)?;
        let begun = self.seeded(|bus| bus.start_bootstrapping(now, &code, name.as_bytes()))?;
        self.check("begin to join", begun)?;
        self.no_more_digits();
        self.far_goes_on(now);
        self.pump(now)
    }

    /// Counts how long the host that knows this device is out of reach.
    fn look_for_host(&mut self, now: u64) {
        let Some(host) = self.joins_host() else { return };
        let there = self.reaches(host);
        let Some(n) = self.joins() else { return };
        if there {
            n.alone = None;
            return;
        }
        let since = *n.alone.get_or_insert(now);
        // Over a server the door says when it is over: a phone is often away.
        if since.saturating_add(LOST_MS) <= now && !self.is_far() {
            self.over(Step::Over(Over::Lost));
        }
    }

    fn reaches(&self, device: DeviceId) -> bool {
        self.is_there(device) || self.parts.transport.reached().iter().any(|p| p.device == device)
    }

    /// The host that knows this new device.
    pub(super) fn joins_host(&self) -> Option<DeviceId> {
        if let Some(Joining::New(n)) = &self.joining { n.host } else { None }
    }

    /// The host may be at `a` again. It may lack the last answer of this device,
    /// or have it and take nothing but a new session: the answer goes first, as
    /// a new session would end what it belongs to.
    fn call_host(&mut self, now: u64, a: Address) {
        let Some(host) = self.joins().and_then(|n| n.host) else { return };
        if self.reaches(host) {
            return;
        }
        let Some(n) = self.joins() else { return };
        if !n.hears.contains(&a) {
            n.hears.push(a);
        }
        n.renews.get_or_insert(now.saturating_add(RENEW_MS));
        if let Some(answer) = n.answer.clone() {
            let says = Word::Says(n.says);
            self.tell(a, &says);
            self.hand(a, &answer);
        }
    }

    /// Begins a session for the host when it is time.
    fn renew_for_host(&mut self, now: u64) -> Result<(), Error> {
        let Some(n) = self.joins().filter(|n| n.renews.is_some_and(|at| at <= now)) else { return Ok(()) };
        n.renews = None;
        if n.alone.is_none() || n.hears.is_empty() {
            return Ok(());
        }
        n.answer = None;
        self.renew(now)?;
        self.pump(now)
    }

    /// Whether the message goes to the bus. Only the words of the door do not:
    /// the door limits how much a guest says, and the bus decides what of it
    /// counts.
    pub(super) fn passes(&mut self, now: u64, from: Address, message: &[u8]) -> Result<bool, Error> {
        if !is_word(message) {
            return Ok(true);
        }
        let guest = self.is_guest(&from);
        match Word::decode(message) {
            Some(word) => self.word(now, from, guest, word)?,
            None => self.say("an end at the door says a word that this version does not know"),
        }
        Ok(false)
    }

    fn word(&mut self, now: u64, from: Address, guest: bool, word: Word) -> Result<(), Error> {
        if let Some(h) = self.lets_in() {
            match word {
                Word::Ask(hash) if guest => match &h.shown {
                    Some((of, code)) if *of == hash => {
                        let rest = Word::Rest(code.clone());
                        self.tell(from, &rest);
                    }
                    // Somebody else came with the same invitation before.
                    None if is_far(&from) => self.turns_away(from),
                    // It scanned a code that is over.
                    _ => self.dismiss(&from),
                },
                Word::Says(says) if guest => {
                    h.said.retain(|(a, _)| *a != from);
                    if h.said.len() >= SAID {
                        h.said.remove(0);
                    }
                    h.said.push((from, says));
                }
                // The person has to type other ones, unless they are those of
                // another device nearby.
                Word::Spent if guest && h.word == Some(Word::Digits) && h.asks.is_none() && h.admitted.is_none() => {
                    h.spent = Some((from, now.saturating_add(START_MS)));
                }
                _ => {}
            }
            return Ok(());
        }
        let host_there = self.joins().and_then(|n| n.host).is_some_and(|host| self.reaches(host));
        let Some(n) = self.joins() else { return Ok(()) };
        match (word, n.host) {
            (Word::Refused, Some(host)) => {
                let address = self.core.peer_address(&host.0, 0);
                if address.is_ok_and(|(a, _)| a == from) {
                    self.over(Step::Refused);
                }
            }
            // Its own host is there: this is another one.
            (Word::Digits, Some(_)) if guest && host_there => self.tell(from, &Word::Spent),
            (Word::Code(_) | Word::Digits, Some(_)) if guest => self.call_host(now, from),
            // Whoever does not have the code ends no try with the digits.
            (Word::Code(hash), None) if guest && matches!(&n.by, By::Own(code) if sha256(code) == hash) => {
                self.begin_to_join(now, from)?;
            }
            (Word::Digits, None) if guest && !n.hears.contains(&from) => {
                if !n.window || n.spent {
                    self.tell(from, &Word::Spent);
                } else if !n.waits.contains(&from) {
                    n.waits.push(from);
                    self.next_with_digits();
                }
            }
            (Word::Rest(mut whole), None) if guest => {
                let By::Host { secret, hash, code } = &mut n.by else { return Ok(()) };
                if let Some(place) = whole.get_mut(SECRET_AT) {
                    place.copy_from_slice(secret.as_slice());
                }
                let whole = Zeroizing::new(whole);
                if sha256(&whole) != *hash {
                    self.say("the code that came is not the one the QR code named");
                    return Ok(());
                }
                *code = Some(whole);
                self.begin_to_join(now, from)?;
            }
            (Word::Used, None) if is_far(&from) => self.over(Step::Over(Over::Used)),
            (Word::Wrong, None) if n.window && n.hears.contains(&from) => {
                // Without an answer of this device nobody tried them.
                n.spent |= n.answer.is_some();
                if n.spent {
                    self.no_more_digits();
                }
                self.step(Step::Wrong);
            }
            _ => {}
        }
        Ok(())
    }

    /// The bus discarded a message of `from`. When its digits were the reason,
    /// both ends hear it: the bus tells it nobody.
    pub(super) fn discarded(&mut self, now: u64, from: Address) {
        if is_far(&from) && self.is_guest(&from) && self.lets_in().is_some_and(|h| h.shown.is_none()) {
            return self.turns_away(from);
        }
        let wrong = self.core.last_error().is_some_and(|l| l.rule == Rule::ShortCode);
        if wrong && self.lets_in().is_some() && self.is_guest(&from) {
            self.tell(from, &Word::Wrong);
            self.dismiss(&from);
            self.does_not_fit(now);
        }
    }

    /// Another device used the invitation that this guest has.
    fn turns_away(&mut self, guest: Address) {
        self.tell(guest, &Word::Used);
        self.dismiss(&guest);
    }

    /// The digits are not those of a new device the host went to. The person
    /// hears so once they fit none of those that are there.
    fn does_not_fit(&mut self, now: u64) {
        if let Some(h) = self.lets_in() {
            h.wrong = Some(now);
        }
        self.none_fits(now);
    }

    fn none_fits(&mut self, now: u64) {
        let searches = self.parts.transport.searches();
        let Some(h) = self.lets_in().filter(|h| h.wrong.is_some_and(|at| at <= now)) else { return };
        // Its digits fit once a device asks.
        let looks = searches || now < h.typed.saturating_add(LOOK_MS);
        h.wrong = (looks && h.asks.is_none()).then(|| now.saturating_add(SEARCH_MS));
        if !looks && h.asks.is_none() {
            // They are used up with it: a new device that comes later has others,
            // and would lose its own to these.
            h.word = None;
            self.parts.transport.door(Door::Closed);
            self.step(Step::Wrong);
        }
    }

    /// Gives a message of the bus to everybody to those at the door that it is
    /// for. True when it is for nobody else.
    pub(super) fn tell_guests(&mut self, message: &[u8]) -> bool {
        let Some(n) = self.joins() else { return false };
        let again = n.said.replace(message.to_vec()).is_some_and(|said| said == message);
        for a in n.hears.clone() {
            // The bus says it again, soon and often: at a server this device does
            // so itself, more and more rarely.
            if !(again && is_far(&a)) {
                self.hand(a, message);
            }
        }
        hails(message)
    }

    /// The bus answers `device` at `to` for the first time, while it has no
    /// place for it among its peers yet: whose the connection is comes from it.
    /// A new device says before its answer what it is, so that the host knows it
    /// when it asks its owner.
    pub(super) fn names(&mut self, to: To, message: &[u8]) {
        if let Some(n) = self.joins()
            && is_answer(message)
        {
            n.answer = Some(message.to_vec());
            let says = Word::Says(n.says);
            if let To::Reply(at) | To::Device(_, Some(at)) = to {
                self.tell(at, &says);
            }
        }
        let (To::Device(device, Some(at)), Some((from, packet))) = (to, self.taken) else { return };
        if at == from && self.is_guest(&at) {
            self.whose(&at, device, packet);
        }
    }

    /// What the bus says of a joining.
    pub(super) fn joining_event(&mut self, now: u64, event: BusEvent) -> Result<(), Error> {
        let id = |r: &cpb::device::log::KeyReference| DeviceId::from_reference(r.as_bytes());
        match event {
            BusEvent::AdmissionRequestHeld { device, code_number, name } => {
                let name = clean(&String::from_utf8_lossy(self.core.event_bytes(name)));
                let at = self.core.peer_address(device.as_bytes(), 0).ok().map(|(a, _)| a);
                let said = self.lets_in().and_then(|h| h.said.iter().find(|(a, _)| Some(*a) == at));
                let says = said.map(|(_, says)| *says).unwrap_or_default();
                // Which code it had comes next.
                let number = code_number.as_bytes().to_vec();
                self.came = id(&device).map(|device| (Request { device, number, says }, name));
            }
            BusEvent::BootstrappingCodeClosed { code_id, reason: CodeCloseReason::Used, .. } => {
                let Some((r, name)) = self.came.take() else { return Ok(()) };
                let Some(h) = self.lets_in().filter(|h| h.code == Some(code_id)) else {
                    // The person closed that code before the request was on the
                    // disk.
                    return self.refuse(r.device, &r.number);
                };
                let (device, says) = (r.device, r.says);
                let by = h.by;
                (h.code, h.shown, h.asks) = (None, None, Some(r));
                self.say(&format!("{device:?} asks to join the group"));
                self.step(Step::Asks { device, name, says, by });
            }
            BusEvent::BootstrappingCodeClosed { code_id, reason, .. } => {
                let Some(h) = self.lets_in().filter(|h| h.code == Some(code_id)) else { return Ok(()) };
                (h.code, h.shown) = (None, None);
                match reason {
                    // A new owner key comes with a move, which happens aside, without a code.
                    CodeCloseReason::TimePassed | CodeCloseReason::OwnerKeyUpdated => self.over(Step::Over(Over::Late)),
                    CodeCloseReason::FailedChecks => self.over(Step::Over(Over::Tried)),
                    CodeCloseReason::Used | CodeCloseReason::Revoked => {}
                }
            }
            BusEvent::Bootstrapped { device, .. } => {
                let (Some(host), Some(n)) = (id(&device), self.joins()) else { return Ok(()) };
                (n.host, n.until, n.window) = (Some(host), None, false);
                self.far_goes_on(now);
                self.no_more_digits();
                self.say(&format!("the host {host:?} knows this device"));
                self.step(Step::Waits);
            }
            BusEvent::ShortCodeWindowClosed { reason, .. } => {
                let Some(n) = self.joins().filter(|n| n.window) else { return Ok(()) };
                let over = match reason {
                    WindowCloseReason::Succeeded | WindowCloseReason::ClosedEarly => return Ok(()),
                    WindowCloseReason::TimePassed => Over::Late,
                    WindowCloseReason::FailuresInARow | WindowCloseReason::Spent => Over::Tried,
                };
                n.window = false;
                self.no_more_digits();
                self.step(Step::Digits(over));
            }
            _ => {}
        }
        Ok(())
    }

    /// Whether this device is the host of a group that goes on, which alone
    /// changes the group.
    pub(crate) fn check_host(&self) -> Result<(), Error> {
        match self.standing().role {
            Role::Host => Ok(()),
            Role::HostAfterClosure => Err(Error::Rule { code: "group/closed", message: "The group is closed." }),
            _ => Err(Error::Rule { code: "rights/not_root", message: "Only the main device can do this." }),
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::boxed::Box;

    use super::*;
    use crate::bus::clip::Times;
    use crate::bus::group;
    use crate::bus::local::Time;
    use crate::bus::mail::NoMail;
    use crate::bus::mark::KeyPlace;
    use crate::bus::member::{About, Member};
    use crate::bus::memory::Room;
    use crate::bus::node::{DeviceKey, Diagnostics, Parts};
    use crate::bus::owner::OwnerKey;
    use crate::bus::records::MemoryRecords;
    use crate::bus::transport::{Network, Nowhere, Transport};

    fn parts(records: &MemoryRecords, transport: Box<dyn Transport>) -> Parts {
        Parts {
            records: Box::new(records.clone()),
            transport,
            mail: Box::new(NoMail),
            key: DeviceKey::InRecords,
            log: Box::new(|_| {}),
            diagnostics: Diagnostics::Release,
        }
    }

    /// Whoever comes to the door may say something, so the host keeps the words
    /// of the last ones alone.
    #[test]
    fn the_word_of_a_guest_stays_for_its_request_and_only_the_last_ones_do() {
        let (records, net) = (MemoryRecords::default(), Network::default());
        let about = About { form: "laptop".into(), key: KeyPlace::File, ..About::default() };
        let owner = Box::new(OwnerKey::random().unwrap());
        group::create(1, parts(&records, Box::new(Nowhere)), owner, "Mac", about.says()).unwrap();
        let mut memory = parts(&records, Box::new(Nowhere)).memory(Room::group(16)).unwrap();
        let place = net.join(DeviceId([1; 32]));
        let time = Time { now: 1_000, wall: None };
        let mut host =
            Member::start(time, &mut memory, parts(&records, Box::new(place)), about, Times::default()).unwrap();
        let at = SocketAddr::from(([127, 0, 0, 1], 0));
        host.make_code(1_000, CODE_S, vec![at]).unwrap();
        host.drive(1_000).unwrap();

        let words = |host: &mut Member<'_>| host.node.lets_in().unwrap().said.len();
        // The bus may still have to look at the request of a guest that is gone.
        for (now, words_then) in (1_001..).zip((1..=SAID).chain([SAID, SAID])) {
            let mut guest = net.join_new();
            guest.door(Door::To(vec![at]));
            let there = guest.guests()[0].address;
            guest.send(To::Reply(there), &[0, 7, 1, 4]).unwrap();
            host.drive(now).unwrap();
            guest.door(Door::Closed);
            host.drive(now).unwrap();
            assert_eq!(words(&mut host), words_then);
        }
    }
}
