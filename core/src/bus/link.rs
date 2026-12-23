// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The rules of the connections between devices on one network, without input
//! or output: what a frame is, how much a stranger may send, whose a
//! connection is, which of two stays, when a silent one ends and when the
//! next is tried. The caller has the sockets and the TLS, tells [`Links`]
//! what happened to them and does what [`Links::act`] says.
//!
//! Neither a name on the network nor TLS says who the other end is. The bus
//! does, in two steps:
//!
//! 1. It took an announcement of a device that came over the connection. The
//!    announcement is signed, but whoever heard it once can send it again. The
//!    connection serves the device while there is no better one, for a short
//!    time and among few.
//! 2. It opened a packet that came over the connection. Only the device
//!    itself makes one, and only once. Now the connection is proven to be its.
//!
//! The end that was dialed says nothing before the first step, so that whoever
//! only looks for open ports learns nothing of the group.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, VecDeque};
use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Reverse;
use core::net::{IpAddr, SocketAddr};

use crate::bus::DeviceId;
use crate::bus::transport::{Address, Path, SendError, To, announces};

/// A connection, by a number of its own. No two have the same one, so an
/// answer never goes to another connection than the question came from.
pub type Conn = u64;

/// Both ends of a connection have the same tag, and no two connections do:
/// the hash of the certificate the dialing end made for it.
pub type Tag = [u8; 32];

/// The length before each message.
const HEAD: usize = 4;
/// The longest message: the way of a host to a device that slept through 16
/// owner keys has less than 180 KiB.
pub const MAX_MESSAGE: usize = 256 << 10;
/// The same from an end nobody knows yet. An announcement with the group
/// state of its device has less than 23 KiB.
pub const MAX_STRANGE_MESSAGE: usize = 32 << 10;
/// The messages an end may send before the bus knows its device.
const MAX_STRANGE_MESSAGES: usize = 8;
/// The connections of ends nobody knows yet that others made to this device,
/// and those of them from one address.
pub const MAX_STRANGERS: usize = 16;
pub const MAX_STRANGERS_OF_ONE: usize = 4;
/// The connections whose device the bus named and nothing proved yet, of
/// those others made and of those this device made, and among them those of
/// one device and those from one address. The next one takes the place of
/// another.
pub const MAX_UNPROVEN: usize = 64;
pub const MAX_UNPROVEN_OF_ONE: usize = 4;
pub const MAX_UNPROVEN_FROM_ONE: usize = 8;
/// What an end may send before the proof: a host may have the whole way for
/// this device, which opens no packet before it has taken that.
const MAX_UNPROVEN_MESSAGES: usize = 64;
const MAX_UNPROVEN_BYTES: usize = 2 * MAX_MESSAGE;
/// All connections, the places on the network to dial, and the dials at once.
const MAX_LINKS: usize = 1024;
const MAX_FOUND: usize = 1024;
const MAX_DIALS: usize = 16;
/// The bytes of one connection the bus did not take yet, after which the
/// caller reads no more of it, and those the network did not take yet, after
/// which what is sent is lost.
const MAX_UNREAD: usize = 1 << 20;
const MAX_UNWRITTEN: usize = 4 << 20;

/// How long an end may be unknown.
const STRANGER_MS: u64 = 10_000;
/// How long the proof may take. A session needs a few messages; with the
/// host away there is no proof, and the end that dialed comes again.
const PROOF_MS: u64 = 60_000;
/// Who wrote nothing for this long writes an empty frame.
const PING_MS: u64 = 5_000;
/// A connection silent for this long is over, and sooner when the same device
/// has made another one.
const SILENT_MS: u64 = 15_000;
const SILENT_BESIDE_MS: u64 = 7_000;
/// A second connection nobody proves ends after this long beside a proven one
/// that is alive.
const DOUBLE_MS: u64 = 10_000;
/// What is on its way over the worse of two connections has this long to
/// come.
const LEAVE_MS: u64 = 2_000;
/// A place that did not answer is dialed again after this long, then after
/// twice the time, up to the second. A connection that held for the third
/// begins anew.
const AGAIN_MS: u64 = 1_000;
const MAX_AGAIN_MS: u64 = 60_000;
const HELD_MS: u64 = 30_000;

/// What the caller has to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// Connects to the first of the addresses that answers, then calls
    /// [`Links::opened`] or [`Links::closed`].
    Dial(Conn, Vec<SocketAddr>),
    /// Writes the bytes, then calls [`Links::written`].
    Write(Conn, Vec<u8>),
    /// Writes what is left and closes the connection, which is over here.
    Close(Conn, Why),
}

/// Why this device closed a connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The other end did not show, or not prove, a device of the group.
    Stranger,
    /// Nothing came for too long.
    Silent,
    /// The device has a better connection.
    Double,
    /// What came is no frame, or longer than one may be.
    Broken,
    /// The device has its ways off, or its group stopped.
    Off,
}

impl Why {
    /// The words for the log.
    pub fn word(self) -> &'static str {
        match self {
            Why::Stranger => "it did not prove to be a device of the group",
            Why::Silent => "it is silent",
            Why::Double => "the device has another connection",
            Why::Broken => "what it sent is no message",
            Why::Off => "this device closes its connections",
        }
    }
}

/// A place on the network where a device may be.
struct Found {
    addrs: Vec<SocketAddr>,
    /// The device that was there last.
    device: Option<DeviceId>,
    conn: Option<Conn>,
    next: u64,
    wait: u64,
}

struct Link {
    /// The place this device dialed; None when the other end did.
    dialed: Option<String>,
    /// Where the other end dialed from.
    from: Option<IpAddr>,
    tag: Option<Tag>,
    /// The device and when the bus first named it.
    device: Option<(DeviceId, u64)>,
    proven: bool,
    /// When it closes, since the device has a better one.
    leaves: Option<u64>,
    opened: u64,
    heard: u64,
    wrote: u64,
    /// The start of the next frame.
    part: Vec<u8>,
    /// What came before the proof.
    messages: usize,
    bytes: usize,
    unread: usize,
    unwritten: usize,
}

impl Link {
    fn new(dialed: Option<String>, from: Option<IpAddr>) -> Link {
        Link {
            dialed,
            from,
            tag: None,
            device: None,
            proven: false,
            leaves: None,
            opened: 0,
            heard: 0,
            wrote: 0,
            part: Vec::new(),
            messages: 0,
            bytes: 0,
            unread: 0,
            unwritten: 0,
        }
    }

    fn is_open(&self) -> bool {
        self.tag.is_some()
    }

    /// Whether the next message, of `length` bytes, is more than an end may
    /// send that proved nothing.
    fn is_too_much(&mut self, length: usize) -> bool {
        if self.proven {
            return length > MAX_MESSAGE;
        }
        let (long, messages, bytes) = match self.device {
            None => (MAX_STRANGE_MESSAGE, MAX_STRANGE_MESSAGES, MAX_UNPROVEN_BYTES),
            Some(_) => (MAX_MESSAGE, MAX_UNPROVEN_MESSAGES, MAX_UNPROVEN_BYTES),
        };
        length > long || self.messages >= messages || self.bytes.saturating_add(length) > bytes
    }

    /// Whether it carries what is sent to `device`.
    fn serves(&self, device: &DeviceId) -> bool {
        self.is_open() && self.leaves.is_none() && self.device.is_some_and(|(d, _)| d == *device)
    }
}

/// The connections of one device.
pub struct Links {
    links: BTreeMap<Conn, Link>,
    found: BTreeMap<String, Found>,
    /// The announcement of this session, for the ends this device dials.
    announced: Option<Vec<u8>>,
    inbox: VecDeque<(Conn, Vec<u8>)>,
    acts: VecDeque<Act>,
    last: Conn,
    on: bool,
}

impl Default for Links {
    fn default() -> Links {
        Links {
            links: BTreeMap::new(),
            found: BTreeMap::new(),
            announced: None,
            inbox: VecDeque::new(),
            acts: VecDeque::new(),
            last: 0,
            on: true,
        }
    }
}

fn address(conn: Conn) -> Option<Address> {
    Address::new(&conn.to_be_bytes())
}

fn conn(address: &Address) -> Option<Conn> {
    address.as_bytes().try_into().ok().map(Conn::from_be_bytes)
}

impl Links {
    /// What to do next.
    pub fn act(&mut self) -> Option<Act> {
        self.acts.pop_front()
    }

    /// The network has a device at `addrs`, under a name of the caller's; the
    /// first address is tried first. Known places come first: past
    /// [`MAX_FOUND`] of them a new one is not taken, and the answer is false.
    pub fn found(&mut self, now: u64, name: &str, addrs: Vec<SocketAddr>) -> bool {
        let full = self.found.len() >= MAX_FOUND;
        match self.found.get_mut(name) {
            Some(f) if f.addrs == addrs => {}
            Some(f) => {
                f.addrs = addrs;
                (f.next, f.wait) = (now, AGAIN_MS);
            }
            None if full => return false,
            None => {
                let f = Found { addrs, device: None, conn: None, next: now, wait: AGAIN_MS };
                self.found.insert(name.to_owned(), f);
            }
        }
        true
    }

    /// The network no longer has the device `name`. Its connection stays as
    /// long as it works.
    pub fn lost(&mut self, name: &str) {
        self.found.remove(name);
    }

    /// Another end connected from `from`. None when the connection is to be
    /// closed at once: too many are unknown, or the device takes none.
    pub fn accepted(&mut self, from: IpAddr) -> Option<Conn> {
        if !self.on || self.links.len() >= MAX_LINKS {
            return None;
        }
        let strangers = || self.links.values().filter(|l| l.dialed.is_none() && l.device.is_none());
        let of_one = strangers().filter(|l| l.from == Some(from)).count();
        // Programs of this computer share one address.
        if strangers().count() >= MAX_STRANGERS || (of_one >= MAX_STRANGERS_OF_ONE && !from.is_loopback()) {
            return None;
        }
        Some(self.add(Link::new(None, Some(from))))
    }

    fn add(&mut self, link: Link) -> Conn {
        self.last = self.last.wrapping_add(1);
        self.links.insert(self.last, link);
        self.last
    }

    /// The TLS of `conn` is up. False when the connection is over here.
    pub fn opened(&mut self, now: u64, conn: Conn, tag: Tag) -> bool {
        let Some(l) = self.links.get_mut(&conn) else { return false };
        l.tag = Some(tag);
        (l.opened, l.heard, l.wrote) = (now, now, now);
        if l.dialed.is_some()
            && let Some(m) = self.announced.clone()
        {
            // The first message of a connection has room.
            let _ = self.write(now, conn, &m);
        }
        true
    }

    /// `conn` ended, or did not come to be. What came over it before counts.
    pub fn closed(&mut self, now: u64, conn: Conn) {
        let Some(l) = self.links.remove(&conn) else { return };
        let held = l.is_open() && l.device.is_some() && l.opened.saturating_add(HELD_MS) <= now;
        for (name, f) in &mut self.found {
            if l.dialed.as_ref() == Some(name) {
                f.conn = None;
                if held {
                    f.wait = AGAIN_MS;
                }
                f.next = now.saturating_add(f.wait);
                f.wait = f.wait.saturating_mul(2).min(MAX_AGAIN_MS);
            } else if l.device.is_some_and(|(d, _)| f.device == Some(d)) {
                // Its other connection ended: this place is worth a try.
                f.wait = AGAIN_MS;
                f.next = f.next.min(now.saturating_add(AGAIN_MS));
            }
        }
    }

    fn close(&mut self, now: u64, conn: Conn, why: Why) {
        if self.links.contains_key(&conn) {
            self.closed(now, conn);
            if matches!(why, Why::Stranger | Why::Broken | Why::Off) {
                self.inbox.retain(|(c, _)| *c != conn);
            }
            self.acts.push_back(Act::Close(conn, why));
        }
    }

    /// Bytes came over `conn`.
    pub fn came(&mut self, now: u64, conn: Conn, bytes: &[u8]) {
        let Some(l) = self.links.get_mut(&conn).filter(|l| l.is_open()) else { return };
        l.heard = now;
        l.part.extend_from_slice(bytes);
        let mut broken = false;
        while let Some((head, _)) = l.part.split_first_chunk::<HEAD>() {
            let length = usize::try_from(u32::from_be_bytes(*head)).unwrap_or(usize::MAX);
            // Before the message is there, so that nobody has it kept.
            if length > 0 && l.is_too_much(length) {
                broken = true;
                break;
            }
            let Some(message) = l.part.get(HEAD..HEAD.saturating_add(length)) else { break };
            if !message.is_empty() {
                l.messages = l.messages.saturating_add(1);
                l.bytes = l.bytes.saturating_add(length);
                l.unread = l.unread.saturating_add(length);
                self.inbox.push_back((conn, message.to_vec()));
            }
            l.part.drain(..HEAD.saturating_add(length));
        }
        if broken {
            self.close(now, conn, Why::Broken);
        }
    }

    /// Whether the caller waits before it reads more of `conn`: the bus has
    /// not taken what came. Before the proof that is little, so that a device
    /// that sends much at once is proven before it sent too much.
    pub fn is_full(&self, conn: Conn) -> bool {
        self.links.get(&conn).is_some_and(|l| l.unread >= if l.proven { MAX_UNREAD } else { MAX_STRANGE_MESSAGE })
    }

    /// The network took `length` bytes of [`Act::Write`].
    pub fn written(&mut self, conn: Conn, length: usize) {
        if let Some(l) = self.links.get_mut(&conn) {
            l.unwritten = l.unwritten.saturating_sub(length);
        }
    }

    fn write(&mut self, now: u64, conn: Conn, message: &[u8]) -> Result<(), SendError> {
        let Some(l) = self.links.get_mut(&conn) else { return Ok(()) };
        let length = u32::try_from(message.len()).ok().filter(|_| message.len() <= MAX_MESSAGE);
        let length = length.filter(|_| l.unwritten < MAX_UNWRITTEN).ok_or(SendError { code: 0 })?;
        let frame = [&length.to_be_bytes(), message].concat();
        l.wrote = now;
        l.unwritten = l.unwritten.saturating_add(frame.len());
        self.acts.push_back(Act::Write(conn, frame));
        Ok(())
    }

    /// The best connection to `device`: a proven one, and of two the one
    /// with the lesser tag, which both ends see alike.
    fn way(&self, device: &DeviceId) -> Option<Conn> {
        let serve = self.links.iter().filter(|(_, l)| l.serves(device));
        serve.min_by_key(|(_, l)| (!l.proven, l.tag)).map(|(c, _)| *c)
    }

    /// Sends a message of the bus ([`crate::bus::transport::Transport::send`]).
    /// A message to everybody goes to the devices and to the ends this one
    /// dialed, never to one that only dialed this device.
    pub fn send(&mut self, now: u64, to: To, message: &[u8]) -> Result<(), SendError> {
        let one = match to {
            To::All => {
                if announces(message) && self.announced.as_deref() != Some(message) {
                    self.announced = Some(message.to_owned());
                    // Who did not know the last session may know this one.
                    self.try_again(now);
                }
                let knows = |l: &Link| l.is_open() && (l.device.is_some() || l.dialed.is_some());
                let all: Vec<Conn> = self.links.iter().filter(|(_, l)| knows(l)).map(|(c, _)| *c).collect();
                // One that fails keeps it from no other.
                let mut sent = Ok(());
                for c in all {
                    sent = sent.and(self.write(now, c, message));
                }
                return sent;
            }
            To::Device(d, _) => match self.way(&d) {
                // Any of them may be somebody else's, who repeats what the
                // device once said, so the message goes over all.
                Some(c) if self.links.get(&c).is_some_and(|l| !l.proven) => {
                    let all: Vec<Conn> = self.links.iter().filter(|(_, l)| l.serves(&d)).map(|(c, _)| *c).collect();
                    let sent: Vec<_> = all.into_iter().map(|c| self.write(now, c, message)).collect();
                    return sent.into_iter().min_by_key(Result::is_err).unwrap_or(Ok(()));
                }
                way => way,
            },
            To::Reply(a) => conn(&a),
        };
        one.map_or(Ok(()), |c| self.write(now, c, message))
    }

    /// The next message that came, and the address of its connection.
    pub fn receive(&mut self) -> Option<(Address, Vec<u8>)> {
        let (conn, message) = self.inbox.pop_front()?;
        if let Some(l) = self.links.get_mut(&conn) {
            l.unread = l.unread.saturating_sub(message.len());
        }
        Some((address(conn)?, message))
    }

    /// The devices there is a connection to.
    pub fn reached(&self) -> Vec<Path> {
        let mut paths: BTreeMap<DeviceId, bool> = BTreeMap::new();
        for l in self.links.values().filter(|l| l.leaves.is_none()) {
            if let Some((d, _)) = l.device {
                *paths.entry(d).or_default() |= l.proven;
            }
        }
        paths.into_iter().map(|(device, proven)| Path { device, proven }).collect()
    }

    /// The device at the other end of `conn`, once the bus named it.
    pub fn device(&self, conn: Conn) -> Option<DeviceId> {
        self.links.get(&conn)?.device.map(|(d, _)| d)
    }

    /// Whether the bus still has to say whose the messages from `from` are.
    pub fn asks(&self, from: &Address) -> bool {
        conn(from).and_then(|c| self.links.get(&c)).is_some_and(|l| !l.proven)
    }

    /// The bus took a message of `device` that came from `from`, `proven`
    /// when nobody but the device can have sent it now. True when the
    /// connection was nobody's before.
    pub fn whose(&mut self, now: u64, from: &Address, device: DeviceId, proven: bool) -> bool {
        let Some(c) = conn(from) else { return false };
        let Some(l) = self.links.get_mut(&c).filter(|l| l.is_open()) else { return false };
        let new = l.device.is_none();
        if new {
            l.device = Some((device, now));
        }
        if l.device.is_none_or(|(d, _)| d != device) {
            // It repeats what another device said.
            return false;
        }
        l.proven |= proven;
        let place = l.dialed.clone();
        if let Some(f) = place.as_ref().and_then(|name| self.found.get_mut(name)) {
            f.device = Some(device);
        }
        if new && !proven {
            self.make_room(now, c);
        }
        let best = self.way(&device);
        for (other, l) in &mut self.links {
            if l.proven && l.serves(&device) && Some(*other) != best {
                l.leaves = Some(now.saturating_add(LEAVE_MS));
            }
        }
        if new
            && place.is_none()
            && let Some(m) = self.announced.clone()
        {
            // The answer goes over this very connection, whichever is the
            // best one: so the end that dialed learns whose place it is.
            let _ = self.write(now, c, &m);
        }
        new
    }

    /// Ends the connections that are too many beside `conn`, which the bus just
    /// gave a device without a proof. The address that has the most of them
    /// loses its oldest one, so that one address takes nobody else's place.
    fn make_room(&mut self, now: u64, conn: Conn) {
        let Some(new) = self.links.get(&conn) else { return };
        let (device, from, dialed) = (new.device.map(|(d, _)| d), new.from, new.dialed.is_some());
        let shared = from.is_none_or(|a| a.is_loopback());
        for most in [MAX_UNPROVEN_OF_ONE, MAX_UNPROVEN_FROM_ONE, MAX_UNPROVEN] {
            let counts = |l: &Link| match most {
                MAX_UNPROVEN_OF_ONE => l.device.is_some_and(|(d, _)| Some(d) == device),
                MAX_UNPROVEN_FROM_ONE => !shared && l.from == from,
                _ => true,
            };
            let unproven = self.links.iter().filter(|(_, l)| !l.proven && l.dialed.is_some() == dialed);
            let among: Vec<(Conn, Option<IpAddr>, u64)> = unproven
                .filter(|(_, l)| counts(l))
                .filter_map(|(c, l)| l.device.map(|(_, since)| (*c, l.from, since)))
                .collect();
            if among.len() <= most {
                continue;
            }
            let share = |a: &Option<IpAddr>| among.iter().filter(|(_, b, _)| a == b).count();
            let out = among.iter().max_by_key(|(c, a, since)| (share(a), Reverse((*since, *c))));
            if let Some((c, _, _)) = out {
                self.close(now, *c, Why::Stranger);
            }
        }
    }

    /// Closes every connection and makes none until [`Links::turn_on`].
    pub fn turn_off(&mut self, now: u64) {
        self.on = false;
        let all: Vec<Conn> = self.links.keys().copied().collect();
        for c in all {
            self.close(now, c, Why::Off);
        }
    }

    /// Makes and takes connections again, at once.
    pub fn turn_on(&mut self, now: u64) {
        if !self.on {
            self.on = true;
            self.try_again(now);
        }
    }

    /// Dials every place at once that has no connection: the network came
    /// back.
    pub fn try_again(&mut self, now: u64) {
        for f in self.found.values_mut() {
            (f.next, f.wait) = (now, AGAIN_MS);
        }
    }

    /// Does what is due and says when to call again at the latest.
    pub fn tick(&mut self, now: u64) -> Option<u64> {
        let due: Vec<(Conn, Why)> =
            self.links.iter().filter_map(|(c, l)| self.ends(l).filter(|e| e.0 <= now).map(|e| (*c, e.1))).collect();
        for (c, why) in due {
            self.close(now, c, why);
        }
        let quiet: Vec<Conn> =
            self.links.iter().filter(|(_, l)| pings(l).is_some_and(|at| at <= now)).map(|(c, _)| *c).collect();
        for c in quiet {
            // What did not go out keeps the connection alive as well.
            let _ = self.write(now, c, &[]);
            if let Some(l) = self.links.get_mut(&c) {
                l.wrote = now;
            }
        }
        if self.on {
            self.dial(now);
        }
        let ends = self.links.values().filter_map(|l| self.ends(l).map(|e| e.0));
        let pings = self.links.values().filter_map(pings);
        let dials = self.waiting().filter(|_| self.may_dial()).map(|(_, f)| f.next);
        ends.chain(pings).chain(dials).min()
    }

    /// When an open connection ends if nothing comes, and why.
    fn ends(&self, l: &Link) -> Option<(u64, Why)> {
        l.tag?;
        let Some((device, since)) = l.device else {
            return Some((l.opened.saturating_add(STRANGER_MS), Why::Stranger));
        };
        if let Some(at) = l.leaves {
            return Some((at, Why::Double));
        }
        let mut beside = self.links.values().filter(|o| o.tag != l.tag && o.serves(&device)).peekable();
        let silent = if beside.peek().is_some() { SILENT_BESIDE_MS } else { SILENT_MS };
        let mut silent = (l.heard.saturating_add(silent), Why::Silent);
        if !l.proven {
            let proof = (since.saturating_add(PROOF_MS), Why::Stranger);
            silent = [silent, proof].into_iter().min_by_key(|e| e.0).unwrap_or(silent);
        }
        // A proven one that said something since is alive, and is the one.
        let given_up = since.saturating_add(DOUBLE_MS);
        let alive = |o: &Link| o.proven && o.heard.saturating_add(SILENT_BESIDE_MS) > given_up;
        if !l.proven && beside.any(alive) {
            return [silent, (given_up, Why::Double)].into_iter().min_by_key(|e| e.0);
        }
        Some(silent)
    }

    /// The places without a connection whose device has proven none either.
    fn waiting(&self) -> impl Iterator<Item = (&String, &Found)> {
        let has = |d: DeviceId| self.links.values().any(|l| l.proven && l.serves(&d));
        self.found.iter().filter(move |(_, f)| f.conn.is_none() && !f.device.is_some_and(has))
    }

    fn may_dial(&self) -> bool {
        let dialed = || self.links.values().filter(|l| l.dialed.is_some());
        let room = dialed().filter(|l| !l.is_open()).count() < MAX_DIALS
            && dialed().filter(|l| !l.proven).count() < MAX_UNPROVEN;
        self.on && room && self.links.len() < MAX_LINKS
    }

    fn dial(&mut self, now: u64) {
        while self.may_dial() {
            // Who waits longest goes first, so that places nobody answers at
            // hold up no other.
            let next = self.waiting().filter(|(_, f)| f.next <= now).min_by_key(|(_, f)| f.next);
            let Some((name, addrs)) = next.map(|(name, f)| (name.clone(), f.addrs.clone())) else { return };
            let c = self.add(Link::new(Some(name.clone()), None));
            if let Some(f) = self.found.get_mut(&name) {
                f.conn = Some(c);
            }
            self.acts.push_back(Act::Dial(c, addrs));
        }
    }
}

/// When a connection is due for a sign of life; a stranger gets none.
fn pings(l: &Link) -> Option<u64> {
    (l.is_open() && l.device.is_some()).then(|| l.wrote.saturating_add(PING_MS))
}

#[cfg(test)]
mod tests;
