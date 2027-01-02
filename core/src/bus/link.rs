// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The rules of the connections between devices on one network, without input
//! or output: what a frame is, how much a stranger may send, whose a
//! connection is, which of two stays, when a silent one ends and when the
//! next is tried. The caller has the sockets and the TLS, tells [`Links`]
//! what happened to them and does what [`Links::act`] says.
//!
//! Neither a name on the network nor TLS says who the other end is. Before
//! either end says who it is, both prove over the new connection that they
//! know a secret of the group ([`crate::bus::recognition`]); a place whose
//! announcement carries no mark of the group is not dialed at all. Who the
//! other end is then says the bus, in two steps:
//!
//! 1. It took an announcement of a device that came over the connection. The
//!    announcement is signed, but whoever heard it once can send it again. The
//!    connection serves the device while there is no better one, for a short
//!    time and among few.
//! 2. It opened a packet that came over the connection. Only the device
//!    itself makes one, and only once. Now the connection is proven to be its.
//!
//! The end that goes second says nothing before the first step, and to who
//! proves nothing neither end says anything: whoever only looks for open ports
//! or announces a place of their own learns nothing of the group.
//!
//! A new device knows no secret of the group. It and the host meet over a
//! connection of the [`Way::Door`], which either end takes only while its
//! person has a code open. Whoever is there is a guest: it says little, for a
//! short time, and the bus takes from it only what the code allows. Once the bus
//! names the device, the connection is one like any other.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, VecDeque};
use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Reverse;
use core::net::{IpAddr, SocketAddr};

use cpb::codec::{MESSAGE_HEADER_LENGTH, MessageKind};

use crate::bus::DeviceId;
use crate::bus::recognition::{DIAL, Exported, First, Marks, PROOF, Place, STEP_S, Shared, Waited, step};
use crate::bus::transport::{Address, Door, Guest, Path, SendError, To, announces};

/// A connection, by a number of its own. No two have the same one, so an
/// answer never goes to another connection than the question came from.
pub type Conn = u64;

/// Both ends of a connection have the same tag, and no two connections do:
/// the hash of the certificate the dialing end made for it.
pub type Tag = [u8; 32];

/// The length before each message.
const HEAD: usize = 4;
/// The longest message: the way of a host to a device that slept through 16
/// owner keys has less than 180 KiB. A former host gets it from a device that it
/// does not know yet.
pub const MAX_MESSAGE: usize = 256 << 10;
/// The same from a guest at the door. An announcement with the group state of its
/// device has less than 23 KiB.
pub const MAX_STRANGE_MESSAGE: usize = 32 << 10;
/// The messages an end may send before the bus knows its device, or as a guest at the
/// door.
pub(crate) const MAX_STRANGE_MESSAGES: usize = 16;
/// The packets that the bus gets of an end that knows a secret of the group and that
/// it has not named: they tell it nothing. What comes after them is thrown away and
/// ends no connection, for a device that was removed sends first what it had for this
/// one, and only then hears that it was.
const MAX_STRANGE_PACKETS: usize = 64;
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

/// The return keys a host tries on one end that proves nothing else. The next
/// one goes on where this one stopped: so a device of a large group is found
/// after a few tries, and a stranger costs little more than its TLS did.
const MAX_TRIED: usize = 1024;
/// The places in one step that are looked at for a clock that is off.
const MAX_CLOCKS: usize = 16;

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
/// The same after the network of this device changed: an end that lives says
/// something every [`PING_MS`]. Changes within the second time are one.
const SILENT_CHANGED_MS: u64 = 7_000;
const CHANGES_MS: u64 = 1_000;
/// An end that lives says something every [`PING_MS`]. One silent for this long is no
/// way to its device any more: nobody sees it as connected, and it is dialed anew
/// beside the silent connection, which may still come back.
const QUIET_MS: u64 = 7_000;
/// A device that was busy or asleep and looks this much later than it should has
/// first to read what came meanwhile.
const LATE_MS: u64 = 1_000;
const READ_MS: u64 = 2_000;
/// Beside another connection of its device one has this often a sign of life,
/// so that both ends soon know which of them is alive.
const PING_BESIDE_MS: u64 = 1_000;
/// What is on its way over the worse of two connections has this long to
/// come. So long lives the worse one that nobody proves as well, beside a proven
/// one that is alive: that one said something in the last half of it.
const LEAVE_MS: u64 = 2_000;
/// The better of the two that nobody proves lives this long beside a proven one:
/// its proof may be on its way over a slow network, and the other end has begun
/// to end the proven one by then.
const DOUBLE_MS: u64 = 10_000;
/// A place that did not answer is dialed again after this long, then after
/// twice the time, up to the second. A connection that held for the third
/// begins anew.
const AGAIN_MS: u64 = 1_000;
/// How long a host waits for the other new devices when one has just come: mDNS
/// answers a question within half a second.
const GATHER_MS: u64 = 1_000;
const MAX_AGAIN_MS: u64 = 60_000;
const HELD_MS: u64 = 30_000;
/// The same for a place this device goes to for a joining: a person waits.
const MAX_VISIT_MS: u64 = 8_000;

/// What a connection is for. The two have names of their own in the TLS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Between two devices of a group.
    Group,
    /// Between a new device and the host.
    Door,
}

/// What the caller has to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// Connects to the first of the addresses that answers, says which one that is
    /// ([`Links::answered`]), then calls [`Links::opened`] or [`Links::closed`].
    Dial(Conn, Vec<SocketAddr>, Way),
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
    /// The end this device dialed answered what no device of the group does.
    NoProof,
    /// Nothing came for too long.
    Silent,
    /// The device has a better connection.
    Double,
    /// What came is no frame, or longer than one may be.
    Broken,
    /// The device was removed from the group.
    Removed,
    /// The device has its ways off, or its group stopped.
    Off,
    /// The joining it was for is over, or another one.
    Door,
}

impl Why {
    /// The words for the log.
    pub fn word(self) -> &'static str {
        match self {
            Why::Stranger => "it did not prove to be a device of the group",
            Why::NoProof => "what it answered proves nothing",
            Why::Silent => "it is silent",
            Why::Double => "the device has another connection",
            Why::Broken => "what it sent is no message",
            Why::Removed => "the device was removed from the group",
            Why::Off => "this device closes its connections",
            Why::Door => "no device joins over it",
        }
    }
}

/// By what this device takes a place for one of its group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fit {
    /// The marks of the local secret, or a person named the place.
    Group,
    /// The third mark: of this device, by its return key.
    Return(Waited),
}

/// The marks of a place, and when they were looked at.
struct Marked {
    place: Place,
    marks: Marks,
    /// By how many minutes its clock is ahead, where that keeps its marks from
    /// fitting.
    clock_off: Option<i64>,
}

/// The addresses of one place, and where it is dialed next. Not every address leads
/// to its device: the same one may be on several computers, as those of virtual
/// networks are, or an old one, or somebody announced it.
struct Addrs {
    /// All of them, in the order of the caller.
    all: Vec<SocketAddr>,
    /// Those that answered in this round, and nobody there proved to be a device of
    /// the group: the others come first.
    failed: Vec<SocketAddr>,
}

impl Addrs {
    fn new(all: Vec<SocketAddr>) -> Addrs {
        Addrs { all, failed: Vec::new() }
    }

    /// In the order they are tried now.
    fn in_turn(&self) -> impl Iterator<Item = SocketAddr> {
        self.all.iter().filter(|a| !self.failed.contains(a)).chain(&self.failed).copied()
    }

    /// `at` answered and led to nobody. True when there is another one to try in this
    /// round; otherwise the next round begins.
    fn fails(&mut self, at: SocketAddr) -> bool {
        let first = self.all.contains(&at) && !self.failed.contains(&at);
        if first {
            self.failed.push(at);
        }
        let goes_on = first && self.failed.len() < self.all.len();
        if !goes_on {
            self.failed.clear();
        }
        goes_on
    }
}

/// A place on the network where a device may be.
struct Found {
    addrs: Addrs,
    /// None for a place a person or the app named.
    marked: Option<Marked>,
    /// None for a place of somebody else: it is not dialed.
    fit: Option<Fit>,
    /// The last connection there proved nothing.
    unproven: bool,
    /// The device that was there last.
    device: Option<DeviceId>,
    conn: Option<Conn>,
    next: u64,
    wait: u64,
}

/// A place this device goes to for a joining.
struct Visit {
    /// When it was found, wherever the door stood.
    since: u64,
    addrs: Addrs,
    /// It was the wrong one.
    over: bool,
    /// The device that the bus named there.
    device: Option<DeviceId>,
    conn: Option<Conn>,
    next: u64,
    wait: u64,
}

impl Visit {
    fn new(now: u64, addrs: Vec<SocketAddr>) -> Visit {
        Visit { since: now, addrs: Addrs::new(addrs), over: false, device: None, conn: None, next: now, wait: AGAIN_MS }
    }
}

/// How far the proof at the start of a connection is.
enum Stage {
    /// The TLS is not up.
    Closed,
    /// This end dialed and waits for the answer.
    Dialed(Exported, Option<Waited>),
    /// The other end dialed, and its proof has to come.
    Called(Exported),
    /// It proved nothing, and hears nothing until its time is over.
    Strange,
    /// Both know a secret of the group; one of them goes first.
    Proved(First),
    /// It is for a joining, and only the bus tells who is there.
    Door,
}

struct Link {
    stage: Stage,
    way: Way,
    /// The place this device dialed; None when the other end did.
    dialed: Option<String>,
    /// The addresses of that place, the one it is dialed at, and whether somebody
    /// answered there.
    place: Vec<SocketAddr>,
    at: Option<SocketAddr>,
    answered: bool,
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
    /// When its last bytes came, also those of a record that is not whole yet: over
    /// a slow line one takes seconds.
    fed: u64,
    /// Nothing came for [`QUIET_MS`].
    quiet: bool,
    /// When the network changed last: nothing says yet that the line is still
    /// there.
    changed: Option<u64>,
    /// The start of the next frame.
    part: Vec<u8>,
    /// What came before the proof.
    messages: usize,
    bytes: usize,
    /// The packets among it, while nobody knows whose they are.
    packets: usize,
    unread: usize,
    /// The messages the bus is not done with.
    undone: usize,
    /// The next message is too much unless one of those proves the device.
    held: bool,
    unwritten: usize,
}

impl Link {
    fn new(dialed: Option<String>, from: Option<IpAddr>) -> Link {
        Link {
            stage: Stage::Closed,
            way: Way::Group,
            dialed,
            place: Vec::new(),
            at: None,
            answered: false,
            from,
            tag: None,
            device: None,
            proven: false,
            leaves: None,
            opened: 0,
            heard: 0,
            wrote: 0,
            fed: 0,
            quiet: false,
            changed: None,
            part: Vec::new(),
            messages: 0,
            bytes: 0,
            packets: 0,
            unread: 0,
            undone: 0,
            held: false,
            unwritten: 0,
        }
    }

    fn is_open(&self) -> bool {
        self.tag.is_some()
    }

    /// Whether the next message, of `length` bytes, is more than an end may
    /// send that proved nothing.
    fn is_too_much(&mut self, length: usize) -> bool {
        match self.stage {
            Stage::Dialed(..) => return length != PROOF,
            Stage::Called(_) => return length != DIAL,
            Stage::Closed | Stage::Strange => return true,
            Stage::Proved(_) | Stage::Door => {}
        }
        if self.proven {
            return length > MAX_MESSAGE;
        }
        let (long, messages, bytes) = match self.device {
            None if self.is_at_door() => (MAX_STRANGE_MESSAGE, MAX_STRANGE_MESSAGES, MAX_UNPROVEN_BYTES),
            None => (MAX_MESSAGE, MAX_STRANGE_MESSAGES, MAX_UNPROVEN_BYTES),
            Some(_) => (MAX_MESSAGE, MAX_UNPROVEN_MESSAGES, MAX_UNPROVEN_BYTES),
        };
        length > long || self.messages >= messages || self.bytes.saturating_add(length) > bytes
    }

    /// Whether the next message, of `length` bytes, is a packet of an end that the bus
    /// has not named. None while its header is on its way.
    fn is_strange_packet(&self, length: usize) -> Option<bool> {
        if !matches!(self.stage, Stage::Proved(_)) || self.device.is_some() || length > MAX_MESSAGE {
            return Some(false);
        }
        let header = self.part.get(HEAD..HEAD.saturating_add(length.min(MESSAGE_HEADER_LENGTH)))?;
        Some(MessageKind::of_message(header) == Some(MessageKind::Packet))
    }

    fn is_at_door(&self) -> bool {
        matches!(self.stage, Stage::Door)
    }

    /// Whether it ends with the joining it was made for.
    fn is_waited_for(&self) -> bool {
        self.way == Way::Door && self.device.is_none()
    }

    /// Whether nobody named the device of this connection of the door.
    fn is_guest(&self) -> bool {
        self.is_at_door() && self.device.is_none() && self.leaves.is_none()
    }

    /// Whether this end says first who it is, and may do so now.
    fn goes_first(&self) -> bool {
        matches!(self.stage, Stage::Proved(First::This))
    }

    /// Whether it is dialed or open in the group's name, and not silent.
    fn is_busy(&self) -> bool {
        self.way == Way::Group && self.dialed.is_some() && !self.quiet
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
    door: Door,
    /// Since when.
    door_at: u64,
    /// The new devices that announce themselves, by their names on the network,
    /// and where [`Door::To`] leads.
    new: BTreeMap<String, Visit>,
    named: Option<Visit>,
    /// The announcement of this session, for the ends this device dials.
    announced: Option<Vec<u8>>,
    inbox: VecDeque<(Conn, Vec<u8>)>,
    /// Where the message came from that the bus has now.
    given: Option<Conn>,
    acts: VecDeque<Act>,
    last: Conn,
    on: bool,
    /// When [`Links::tick`] is due, and when it last came late.
    due: Option<u64>,
    woke: Option<u64>,
    /// [`Links::reached`] gives something else than before since a connection fell
    /// silent or was heard again.
    turned: bool,
    /// What the group is recognized by.
    by: Shared,
    /// The time of day in seconds since 1970, and when it was said.
    wall: Option<(u64, u64)>,
    /// The step and the version of `by` the marks were looked at with.
    looked: Option<(u64, u64)>,
    clocks: usize,
    /// The search for the devices that are not up to date: the last one
    /// tried, and how many are left in this round; and the last one tried on
    /// an end that dialed.
    searched: Option<Waited>,
    left: usize,
    tried: Option<Waited>,
}

impl Default for Links {
    fn default() -> Links {
        Links {
            links: BTreeMap::new(),
            found: BTreeMap::new(),
            door: Door::Closed,
            door_at: 0,
            new: BTreeMap::new(),
            named: None,
            announced: None,
            inbox: VecDeque::new(),
            given: None,
            acts: VecDeque::new(),
            last: 0,
            on: true,
            due: None,
            woke: None,
            turned: false,
            by: Shared::default(),
            wall: None,
            looked: None,
            clocks: 0,
            searched: None,
            left: 0,
            tried: None,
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

    /// What the group is recognized by from now on. Call it after each change.
    pub fn recognize(&mut self, by: &Shared) {
        self.by = by.clone();
    }

    /// Says what time it is in seconds since 1970, or that nobody knows; call
    /// it before [`Links::tick`]. Without it no mark is made or read.
    pub fn time_of_day(&mut self, now: u64, unix: Option<u64>) {
        self.wall = unix.map(|unix| (now, unix));
    }

    /// The step now, and the seconds of it that are over.
    fn step(&self, now: u64) -> Option<(u64, u64)> {
        let (at, unix) = self.wall?;
        let unix = unix.saturating_add(now.saturating_sub(at) / 1000);
        Some((step(unix), unix % STEP_S))
    }

    /// The marks of this device at `place`, and what they are of: with
    /// another step or another secret there are others. None as long as they
    /// would tell nobody anything.
    pub fn marks(&self, now: u64, place: &Place) -> Option<((u64, u64), Marks)> {
        let (step, _) = self.step(now)?;
        let by = self.by.lock();
        by.is_known().then(|| ((step, by.version()), by.marks(place, step)))
    }

    /// Whether this device is in no group yet and waits for a host to find it.
    pub fn is_new(&self) -> bool {
        self.on && self.door == Door::Open && !self.by.lock().is_known()
    }

    /// What [`Links::marks`] would say its marks are of.
    pub fn marks_of(&self, now: u64) -> Option<(u64, u64)> {
        Some((self.step(now)?.0, self.by.lock().version()))
    }

    /// The network has a device at `addrs`, under a name of the caller's; the
    /// first address is tried first. `marked` is what it announced; a place a
    /// person or the app named has none and is dialed as it is. Known places
    /// come first: past [`MAX_FOUND`] of them a new one is not taken, and the
    /// answer is false.
    pub fn found(&mut self, now: u64, name: &str, addrs: Vec<SocketAddr>, marked: Option<(Place, Marks)>) -> bool {
        let full = self.found.len() >= MAX_FOUND;
        let marked = marked.map(|(place, marks)| Marked { place, marks, clock_off: None });
        let fit = if marked.is_none() { Some(Fit::Group) } else { None };
        match self.found.get_mut(name) {
            Some(f) => {
                if f.addrs.all != addrs {
                    f.addrs = Addrs::new(addrs);
                    (f.next, f.wait) = (now, AGAIN_MS);
                }
                let same = |a: &Marked, b: &Marked| a.place == b.place && a.marks == b.marks;
                match (&f.marked, &marked) {
                    (Some(a), Some(b)) if same(a, b) => return true,
                    (None, None) => return true,
                    _ => f.marked = marked,
                }
                if f.marked.is_none() {
                    f.fit = fit;
                }
            }
            None if full => return false,
            None => {
                let f = Found {
                    addrs: Addrs::new(addrs),
                    marked,
                    fit,
                    unproven: false,
                    device: None,
                    conn: None,
                    next: now,
                    wait: AGAIN_MS,
                };
                self.found.insert(name.to_owned(), f);
            }
        }
        self.look_at(now, name);
        true
    }

    /// Looks whether the marks of the place `name` are of this group now.
    fn look_at(&mut self, now: u64, name: &str) {
        let step = self.step(now).map(|(s, _)| s);
        let meets = self.links.values().any(|l| l.proven);
        let Some(f) = self.found.get_mut(name) else { return };
        let Some(m) = &mut f.marked else { return };
        let by = self.by.lock();
        let calls = |fit: &Fit| match (*fit, step) {
            (Fit::Return(d), Some(s)) => by.key(d).is_some_and(|k| k.calls(&m.place, &m.marks, s)),
            _ => false,
        };
        let fits = step.is_some_and(|s| by.fits(&m.place, &m.marks, s));
        let fit = if fits { Some(Fit::Group) } else { f.fit.filter(calls) };
        if fit.is_some() && f.fit.is_none() {
            (f.next, f.wait) = (now, AGAIN_MS);
        }
        f.fit = fit;
        m.clock_off = None;
        if fit.is_none() {
            // The devices that are not up to date are all tried on it.
            self.left = by.away();
            if !meets && self.clocks < MAX_CLOCKS {
                self.clocks = self.clocks.saturating_add(1);
                m.clock_off = step.and_then(|s| by.clock_off(&m.place, &m.marks, s));
            }
        }
    }

    /// Looks at all places again when the step or a secret is another one.
    fn look(&mut self, now: u64) {
        let of = self.marks_of(now);
        if of == self.looked {
            return;
        }
        (self.looked, self.clocks) = (of, 0);
        let marked = self.found.iter().filter(|(_, f)| f.marked.is_some());
        let names: Vec<String> = marked.map(|(name, _)| name.clone()).collect();
        for name in names {
            self.look_at(now, &name);
        }
    }

    /// Tries the return keys of the devices that are not up to date on the
    /// places nobody knows, for as long as `goes_on` says so; it is asked
    /// after each device. True when there is more to do: the caller goes on
    /// later, in this step or in the next.
    pub fn search(&mut self, now: u64, goes_on: &mut dyn FnMut() -> bool) -> bool {
        let Some((step, _)) = self.step(now) else { return false };
        let by = self.by.lock();
        self.left = self.left.min(by.away());
        let unknown = self.found.values_mut().filter(|f| f.fit.is_none());
        let mut unknown: Vec<&mut Found> = unknown.collect();
        while self.left > 0 && !unknown.is_empty() {
            let Some((device, keys)) = by.next_away(self.searched) else { break };
            (self.searched, self.left) = (Some(device), self.left.saturating_sub(1));
            unknown.retain_mut(|f| {
                let Some(m) = &f.marked else { return false };
                let calls = keys.calls(&m.place, &m.marks, step);
                if calls {
                    f.fit = Some(Fit::Return(device));
                    (f.next, f.wait) = (now, AGAIN_MS);
                }
                !calls
            });
            if !goes_on() {
                return self.left > 0 && !unknown.is_empty();
            }
        }
        self.left = 0;
        false
    }

    /// How many places have marks of no secret this device knows.
    pub fn strange(&self) -> usize {
        self.found.values().filter(|f| f.fit.is_none()).count()
    }

    /// A place whose marks would fit if its clock were not off, and by how
    /// many minutes it is ahead of the one here.
    pub fn clock_off(&self) -> Option<(&str, i64)> {
        let off = |f: &Found| f.marked.as_ref()?.clock_off;
        self.found.iter().find_map(|(name, f)| Some((name.as_str(), off(f)?)))
    }

    /// The places a person or the app named that were reached and did not
    /// prove to be of the group.
    pub fn unproven(&self) -> Vec<String> {
        let failed = self.found.iter().filter(|(_, f)| f.marked.is_none() && f.unproven);
        failed.map(|(name, _)| name.clone()).collect()
    }

    /// The places this device knows of whatever group they are of, by the addresses each
    /// may be at, and where its connections go. One that came in is not from the port
    /// that the other end has open: it most often has the same one as this device, `port`.
    pub fn places(&self, port: Option<u16>) -> Vec<Vec<SocketAddr>> {
        let place = |l: &Link| match l.dialed {
            Some(_) if l.at.is_some() => l.at.into_iter().collect(),
            Some(_) => l.place.clone(),
            None => l.from.zip(port).map(|at| at.into()).into_iter().collect(),
        };
        let all = self.links.values().map(place).chain(self.found.values().map(|f| f.addrs.all.clone()));
        all.filter(|p| !p.is_empty()).collect()
    }

    /// A new device announces itself on the network as `name`, at `addrs`. This
    /// device goes there only when a person typed digits. False when there are
    /// too many of them.
    pub fn found_new(&mut self, now: u64, name: &str, addrs: Vec<SocketAddr>) -> bool {
        let full = self.new.len() >= MAX_FOUND;
        match self.new.get_mut(name) {
            Some(v) if v.addrs.all == addrs => {}
            // Another address makes no other device of it: the bus of one whose
            // digits did not fit takes no second try.
            // Nor does it lose its place in the order.
            Some(v) => {
                let (since, next) = (v.since, v.next.min(now));
                *v = Visit { since, conn: v.conn, over: v.over, next, ..Visit::new(now, addrs) };
            }
            None if full => return false,
            None => drop(self.new.insert(name.to_owned(), Visit::new(now, addrs))),
        }
        true
    }

    /// The network no longer has the device `name`. Its connection stays as
    /// long as it works.
    pub fn lost(&mut self, name: &str) {
        self.found.remove(name);
        self.new.remove(name);
    }

    /// Opens or closes the door ([`crate::bus::transport::Transport::door`]).
    pub fn set_door(&mut self, now: u64, door: Door) {
        if self.door == door {
            return;
        }
        let guests: Vec<Conn> = self.links.iter().filter(|(_, l)| l.is_waited_for()).map(|(c, _)| *c).collect();
        for c in guests {
            self.close(now, c, Why::Door);
        }
        for v in self.new.values_mut() {
            *v = Visit { since: v.since, ..Visit::new(now, core::mem::take(&mut v.addrs.all)) };
        }
        self.named = match &door {
            // The app carries the connection to one without an address.
            Door::To(addrs) | Door::Named(addrs) if addrs.is_empty() => None,
            Door::To(addrs) | Door::Named(addrs) => Some(Visit::new(now, addrs.clone())),
            Door::Closed | Door::Open | Door::Search => None,
        };
        (self.door, self.door_at) = (door, now);
    }

    /// Who is at the door ([`crate::bus::transport::Transport::guests`]).
    pub fn guests(&self) -> Vec<Guest> {
        let guests = self.links.iter().filter(|(_, l)| l.is_guest());
        guests.filter_map(|(c, l)| Some(Guest { address: address(*c)?, visited: l.dialed.is_some() })).collect()
    }

    /// Whether a new device did not have its turn yet
    /// ([`crate::bus::transport::Transport::searches`]). One that does not answer
    /// had it.
    pub fn searches(&self) -> bool {
        let waits = |v: &Visit| !v.over && (v.conn.is_some() || v.wait == AGAIN_MS);
        self.door == Door::Search && self.new.values().any(waits)
    }

    /// Ends the connection of a guest
    /// ([`crate::bus::transport::Transport::dismiss`]).
    pub fn dismiss(&mut self, now: u64, guest: &Address) {
        let Some(c) = conn(guest).filter(|c| self.links.get(c).is_some_and(Link::is_guest)) else { return };
        if let Some(v) = self.visit_of(c) {
            v.over = true;
        }
        self.close(now, c, Why::Door);
    }

    /// The place that `conn` of the door was made to.
    fn visit_of(&mut self, conn: Conn) -> Option<&mut Visit> {
        self.new.values_mut().chain(&mut self.named).find(|v| v.conn == Some(conn))
    }

    /// Another end connected from `from`. None when the connection is to be
    /// closed at once: too many are unknown, or the device takes none.
    pub fn accepted(&mut self, from: IpAddr) -> Option<Conn> {
        self.comes(Some(from))
    }

    /// The app carries a connection between this device and another one. `dials` says
    /// what for, when this end is the one that dials; the other end does otherwise.
    /// It has no address, and this device does not make it anew when it ends. None
    /// when the connection is to be closed at once, as in [`Links::accepted`]: also
    /// one to the door when this device goes to nobody for a joining.
    pub fn carried(&mut self, dials: Option<Way>) -> Option<Conn> {
        let Some(way) = dials else { return self.comes(None) };
        let goes = way == Way::Group || matches!(self.door, Door::To(_) | Door::Named(_));
        // No place on the network has an empty name.
        let link = Link { way, ..Link::new(Some(String::new()), None) };
        (goes && self.may_dial()).then(|| self.add(link))
    }

    /// One more connection that another end made; those that the app carries have no
    /// address and count as from one.
    fn comes(&mut self, from: Option<IpAddr>) -> Option<Conn> {
        if !self.on || self.links.len() >= MAX_LINKS {
            return None;
        }
        let strangers = || self.links.values().filter(|l| l.dialed.is_none() && l.device.is_none());
        let of_one = strangers().filter(|l| l.from == from).count();
        // Programs of this computer share one address.
        let shared = from.is_some_and(|a| a.is_loopback());
        if strangers().count() >= MAX_STRANGERS || (of_one >= MAX_STRANGERS_OF_ONE && !shared) {
            return None;
        }
        Some(self.add(Link::new(None, from)))
    }

    fn add(&mut self, link: Link) -> Conn {
        self.last = self.last.wrapping_add(1);
        self.links.insert(self.last, link);
        self.last
    }

    /// Somebody takes the connection `conn` that this device makes at the address `at`.
    pub fn answered(&mut self, conn: Conn, at: SocketAddr) {
        if let Some(l) = self.links.get_mut(&conn) {
            (l.at, l.answered) = (Some(at), true);
        }
    }

    /// The TLS of `conn` is up for the `way`, and gave `exported`. The proof
    /// begins, or a guest is at the door. False when the connection is over
    /// here: also when nobody may come to the door, and the caller closes it.
    pub fn opened(&mut self, now: u64, conn: Conn, tag: Tag, exported: Exported, way: Way) -> bool {
        let Some(l) = self.links.get_mut(&conn) else { return false };
        let comes = way == Way::Door && l.dialed.is_none();
        if comes && self.door != Door::Open || l.dialed.is_some() && l.way != way {
            self.closed(now, conn);
            return false;
        }
        l.tag = Some(tag);
        (l.opened, l.heard, l.wrote, l.fed) = (now, now, now, now);
        if way == Way::Door {
            (l.way, l.stage) = (way, Stage::Door);
            return true;
        }
        let Some(name) = &l.dialed else {
            l.stage = Stage::Called(exported);
            return true;
        };
        let returns = match self.found.get(name).and_then(|f| f.fit) {
            Some(Fit::Return(d)) => Some(d),
            _ => None,
        };
        let dial = self.by.lock().dial(&exported, returns);
        l.stage = Stage::Dialed(exported, returns);
        // The first message of a connection has room.
        let _ = self.write(now, conn, &dial);
        true
    }

    /// What came at the start of `conn`, of the length it has to have.
    fn prove(&mut self, now: u64, conn: Conn, message: &[u8]) -> Result<(), Why> {
        let Some(l) = self.links.get_mut(&conn) else { return Ok(()) };
        match core::mem::replace(&mut l.stage, Stage::Strange) {
            Stage::Dialed(exported, returns) => {
                let answer = message.try_into().map_err(|_| Why::Broken)?;
                let first = self.by.lock().answered(answer, &exported, returns).ok_or(Why::NoProof)?;
                l.stage = Stage::Proved(first);
                if let Some(f) = l.dialed.as_ref().and_then(|name| self.found.get_mut(name)) {
                    f.unproven = false;
                }
            }
            Stage::Called(exported) => {
                let dial = message.try_into().map_err(|_| Why::Broken)?;
                let by = self.by.lock();
                let fits = by.answer(dial, &exported).or_else(|| {
                    // Only now the return keys, so that the rest of the group
                    // never waits for them.
                    for _ in 0..by.away().min(MAX_TRIED) {
                        let (device, _) = by.next_away(self.tried)?;
                        self.tried = Some(device);
                        if let Some(answer) = by.finds(dial, &exported, device) {
                            return Some((answer, First::Other));
                        }
                    }
                    None
                });
                drop(by);
                // Who proved nothing hears nothing, and ends as a stranger.
                let Some((answer, first)) = fits else { return Ok(()) };
                l.stage = Stage::Proved(first);
                let _ = self.write(now, conn, &answer);
            }
            stage => l.stage = stage,
        }
        if self.links.get(&conn).is_some_and(Link::goes_first)
            && let Some(m) = self.announced.clone()
        {
            let _ = self.write(now, conn, &m);
        }
        Ok(())
    }

    /// `conn` ended, or did not come to be. What came over it before counts.
    pub fn closed(&mut self, now: u64, conn: Conn) {
        let Some(l) = self.links.remove(&conn) else { return };
        let unproven = l.is_open() && !matches!(l.stage, Stage::Proved(_));
        let held = l.is_open() && l.device.is_some() && l.opened.saturating_add(HELD_MS) <= now;
        // One that ends beside a proven one was only too many.
        let too_many = l.device.is_some_and(|(d, _)| self.links.values().any(|o| o.proven && o.serves(&d)));
        let failed = l.at.filter(|_| l.answered && !l.proven && !too_many);
        if let Some(v) = self.visit_of(conn) {
            v.conn = None;
            if held {
                v.wait = AGAIN_MS;
            }
            let goes_on = failed.is_some_and(|at| v.addrs.fails(at));
            v.next = now.saturating_add(if goes_on { AGAIN_MS } else { v.wait });
            if !goes_on {
                v.wait = v.wait.saturating_mul(2).min(MAX_VISIT_MS);
            }
        }
        for (name, f) in &mut self.found {
            let same = l.way == Way::Group && l.dialed.is_some() && f.addrs.all == l.place;
            // A silent one has another beside it already.
            if l.way == Way::Group && l.dialed.as_ref() == Some(name) && f.conn.is_none_or(|c| c == conn) {
                f.conn = None;
                f.unproven |= unproven;
                if held {
                    f.wait = AGAIN_MS;
                }
                let goes_on = same && failed.is_some_and(|at| f.addrs.fails(at));
                f.next = now.saturating_add(if goes_on { AGAIN_MS } else { f.wait });
                if !goes_on {
                    f.wait = f.wait.saturating_mul(2).min(MAX_AGAIN_MS);
                }
            } else if let Some(at) = failed.filter(|_| same) {
                // Another name of the same place goes on where this one stopped.
                f.addrs.fails(at);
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
            if matches!(why, Why::Stranger | Why::NoProof | Why::Broken | Why::Removed | Why::Off | Why::Door) {
                self.inbox.retain(|(c, _)| *c != conn);
            }
            self.acts.push_back(Act::Close(conn, why));
        }
    }

    /// Bytes came over `conn`, whole or not: its other end lives.
    pub fn feeds(&mut self, now: u64, conn: Conn) {
        if let Some(l) = self.links.get_mut(&conn).filter(|l| l.is_open()) {
            l.fed = now;
            self.turned |= core::mem::take(&mut l.quiet);
        }
    }

    /// Bytes came over `conn`.
    pub fn came(&mut self, now: u64, conn: Conn, bytes: &[u8]) {
        self.feeds(now, conn);
        let Some(l) = self.links.get_mut(&conn).filter(|l| l.is_open()) else { return };
        l.heard = now;
        l.part.extend_from_slice(bytes);
        let (held, device) = (l.held, l.device.filter(|_| l.proven));
        if !held {
            self.split(now, conn);
        }
        if let Some((device, _)) = device {
            self.leave_worse(now, &device);
        }
    }

    /// Takes the messages that are whole out of what came over `conn`.
    fn split(&mut self, now: u64, conn: Conn) {
        while let Some(l) = self.links.get_mut(&conn)
            && let Some((head, _)) = l.part.split_first_chunk::<HEAD>()
        {
            let length = usize::try_from(u32::from_be_bytes(*head)).unwrap_or(usize::MAX);
            // Before the message is there, so that nobody has it kept.
            let Some(packet) = l.is_strange_packet(length) else { return };
            if length > 0 && !packet && l.is_too_much(length) {
                // A device that sends much at once may have proven itself
                // with what the bus has still to look at.
                if l.undone > 0 {
                    l.held = true;
                    return;
                }
                return self.close(now, conn, Why::Broken);
            }
            let end = HEAD.saturating_add(length);
            let Some(message) = l.part.get(HEAD..end).map(<[u8]>::to_vec) else { return };
            l.part.drain(..end);
            if message.is_empty() {
                continue;
            }
            if !matches!(l.stage, Stage::Proved(_) | Stage::Door) {
                if let Err(why) = self.prove(now, conn, &message) {
                    return self.close(now, conn, why);
                }
                continue;
            }
            if packet {
                l.packets = l.packets.saturating_add(1);
                if l.packets > MAX_STRANGE_PACKETS {
                    continue;
                }
            } else {
                l.messages = l.messages.saturating_add(1);
                l.bytes = l.bytes.saturating_add(length);
            }
            l.unread = l.unread.saturating_add(length);
            l.undone = l.undone.saturating_add(1);
            self.inbox.push_back((conn, message));
        }
    }

    /// Whether the caller waits before it reads more of `conn`: the bus has
    /// not taken what came. Before the proof that is little, so that a device
    /// that sends much at once is proven before it sent too much.
    pub fn is_full(&self, conn: Conn) -> bool {
        let most = |l: &Link| if l.proven { MAX_UNREAD } else { MAX_STRANGE_MESSAGE };
        self.links.get(&conn).is_some_and(|l| l.held || l.unread >= most(l))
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
    pub fn way(&self, device: &DeviceId) -> Option<Conn> {
        let serve = self.links.iter().filter(|(_, l)| l.serves(device));
        serve.min_by_key(|(_, l)| (!l.proven, l.tag)).map(|(c, _)| *c)
    }

    /// Whether the proven connection `best` to `device` said something since the
    /// last of the others was there. Until then it may be dead: the device has a new
    /// address, or its network came back.
    fn lives(&self, best: &Link, device: &DeviceId) -> bool {
        let named = self.links.values().filter(|l| l.serves(device)).filter_map(|l| l.device);
        named.map(|(_, since)| since).max().is_none_or(|last| best.heard >= last)
    }

    /// Whether what goes to `device` goes over its best connection alone: it is
    /// proven and lives, and no new one takes its place once that is proven too.
    fn is_chosen(&self, now: u64, best: &Link, device: &DeviceId) -> bool {
        let new = |l: &Link| l.device.is_some_and(|(_, since)| now < since.saturating_add(LEAVE_MS));
        let better = |l: &Link| l.serves(device) && l.tag < best.tag && new(l);
        best.proven && self.lives(best, device) && !self.links.values().any(better)
    }

    /// Whether what goes to `device` goes over one connection
    /// ([`crate::bus::transport::Transport::is_settled`]).
    pub fn is_settled(&self, now: u64, device: &DeviceId) -> bool {
        let several = self.links.values().filter(|l| l.serves(device)).count() > 1;
        let best = self.way(device).and_then(|c| self.links.get(&c));
        !several || best.is_some_and(|l| self.is_chosen(now, l, device))
    }

    /// Of the proven connections to `device` the best one stays, once it is known
    /// to be alive.
    fn leave_worse(&mut self, now: u64, device: &DeviceId) {
        let Some(best) = self.way(device) else { return };
        if !self.links.get(&best).is_some_and(|b| b.proven && self.lives(b, device)) {
            return;
        }
        for (other, l) in &mut self.links {
            if l.proven && l.serves(device) && *other != best {
                l.leaves = Some(now.saturating_add(LEAVE_MS));
            }
        }
    }

    /// Sends a message of the bus ([`crate::bus::transport::Transport::send`]).
    /// A message to everybody goes to the devices and to the ends this one says
    /// first who it is, never to another one that is still to show itself.
    pub fn send(&mut self, now: u64, to: To, message: &[u8]) -> Result<(), SendError> {
        let one = match to {
            To::All => {
                if announces(message) && self.announced.as_deref() != Some(message) {
                    self.announced = Some(message.to_owned());
                    // Who did not know the last session may know this one.
                    self.try_again(now);
                }
                let knows = |l: &Link| l.is_open() && (l.device.is_some() || l.goes_first());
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
                // device once said, or the best one is dead, so the message goes
                // over all. The bus takes it once. One that is to take the place
                // of the proven one gets it first, and so its proof at the other
                // end, which then answers over it. Later than that it gets nothing more:
                // it may be nobody's.
                Some(c) if self.links.get(&c).is_some_and(|l| !self.is_chosen(now, l, &d)) => {
                    let mut all: Vec<(Option<Tag>, Conn)> =
                        self.links.iter().filter(|(_, l)| l.serves(&d)).map(|(c, l)| (l.tag, *c)).collect();
                    all.sort_unstable();
                    let sent: Vec<_> = all.into_iter().map(|(_, c)| self.write(now, c, message)).collect();
                    return sent.into_iter().min_by_key(Result::is_err).unwrap_or(Ok(()));
                }
                way => way,
            },
            To::Reply(a) => conn(&a),
        };
        one.map_or(Ok(()), |c| self.write(now, c, message))
    }

    /// The next message that came, and the address of its connection. The
    /// bus is done with the one before, and has said whose it was
    /// ([`Links::whose`]).
    pub fn receive(&mut self, now: u64) -> Option<(Address, Vec<u8>)> {
        if let Some(conn) = self.given.take()
            && let Some(l) = self.links.get_mut(&conn)
        {
            l.undone = l.undone.saturating_sub(1);
            if l.undone == 0 && core::mem::take(&mut l.held) {
                self.split(now, conn);
            }
        }
        let (conn, message) = self.inbox.pop_front()?;
        self.given = Some(conn);
        if let Some(l) = self.links.get_mut(&conn) {
            l.unread = l.unread.saturating_sub(message.len());
        }
        Some((address(conn)?, message))
    }

    /// Whether [`Links::reached`] is to be asked again, though no connection came or
    /// ended.
    pub fn turned(&mut self) -> bool {
        core::mem::take(&mut self.turned)
    }

    /// The devices there is a connection to that is not silent.
    pub fn reached(&self) -> Vec<Path> {
        let mut paths: BTreeMap<DeviceId, bool> = BTreeMap::new();
        for l in self.links.values().filter(|l| l.leaves.is_none() && !l.quiet) {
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
        let place = l.dialed.clone().filter(|_| l.way == Way::Group);
        let addrs = l.place.clone();
        // Who proves itself at the door has a session with this device.
        let knows = l.goes_first() || l.is_at_door() && proven;
        if let Some(v) = self.visit_of(c) {
            v.device = Some(device);
        }
        if place.is_some() {
            // The names a device had before lead there too, until the network forgets
            // them.
            let is = |(name, f): &(&String, &mut Found)| place.as_ref() == Some(*name) || f.addrs.all == addrs;
            self.found.iter_mut().filter(is).for_each(|(_, f)| f.device = Some(device));
        }
        if new && !proven {
            self.make_room(now, c);
        }
        self.leave_worse(now, &device);
        if new
            && !knows
            && let Some(m) = self.announced.clone()
        {
            // The answer goes over this very connection, whichever is the
            // best one: so the other end learns whose it is.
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

    /// Closes the connections to `device`, which was removed from the group.
    /// What it said there and nobody read is gone: an answer to it would have
    /// no way, and the bus gives one only once.
    pub fn end(&mut self, now: u64, device: DeviceId) {
        let of = |l: &Link| l.device.is_some_and(|(d, _)| d == device);
        let its: Vec<Conn> = self.links.iter().filter(|(_, l)| of(l)).map(|(c, _)| *c).collect();
        for c in its {
            self.close(now, c, Why::Removed);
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
        for v in self.new.values_mut().chain(&mut self.named) {
            (v.next, v.wait) = (now, AGAIN_MS);
        }
    }

    /// The network of this device is another one, or the device slept: every
    /// place is dialed at once, and what is connected has to show that it lives. The
    /// other end learns by the frame that goes there now whether its own end does.
    pub fn network_changed(&mut self, now: u64) {
        self.try_again(now);
        let news = |l: &Link| l.changed.is_none_or(|c| now >= c.saturating_add(CHANGES_MS));
        let known = |l: &Link| l.is_open() && l.device.is_some();
        let open: Vec<Conn> = self.links.iter().filter(|(_, l)| known(l) && news(l)).map(|(c, _)| *c).collect();
        for c in open {
            self.speaks(now, c);
            if let Some(l) = self.links.get_mut(&c) {
                l.changed = Some(now);
            }
        }
    }

    /// Says nothing over a connection but that this end lives.
    fn speaks(&mut self, now: u64, c: Conn) {
        // What did not go out keeps the connection alive as well.
        let _ = self.write(now, c, &[]);
        if let Some(l) = self.links.get_mut(&c) {
            l.wrote = now;
        }
    }

    /// Does what is due and says when to call again at the latest.
    pub fn tick(&mut self, now: u64) -> Option<u64> {
        if self.due.is_some_and(|due| now > due.saturating_add(LATE_MS)) {
            self.woke = Some(now);
        }
        self.look(now);
        self.listen(now);
        let due: Vec<(Conn, Why)> =
            self.links.iter().filter_map(|(c, l)| self.ends(l).filter(|e| e.0 <= now).map(|e| (*c, e.1))).collect();
        for (c, why) in due {
            self.close(now, c, why);
        }
        let quiet: Vec<Conn> =
            self.links.iter().filter(|(_, l)| self.pings(l).is_some_and(|at| at <= now)).map(|(c, _)| *c).collect();
        for c in quiet {
            self.speaks(now, c);
        }
        if self.on {
            self.dial(now);
        }
        let ends = self.links.values().filter_map(|l| self.ends(l).map(|e| e.0));
        let pings = self.links.values().filter_map(|l| self.pings(l));
        let may_dial = self.may_dial();
        let dials = self.free(may_dial).into_iter().map(|(_, f, _)| f.next);
        let visit = self.next_visit().map(|(_, next)| next);
        let marks = self.found.values().any(|f| f.marked.is_some());
        let over = self.step(now).filter(|_| marks).map(|(_, over)| STEP_S.saturating_sub(over));
        let step = over.map(|left| now.saturating_add(left.saturating_mul(1000)));
        let silent = self.links.values().filter_map(|l| self.falls_silent(l));
        self.due = ends.chain(pings).chain(silent).chain(dials).chain(visit).chain(step).min();
        self.due
    }

    /// When a connection counts as silent if nothing comes.
    fn falls_silent(&self, l: &Link) -> Option<u64> {
        l.device.filter(|_| l.is_open() && !l.quiet)?;
        let at = l.fed.saturating_add(QUIET_MS);
        Some(self.woke.map_or(at, |w| at.max(w.saturating_add(READ_MS))))
    }

    /// Notes the connections that fell silent, and dials their devices anew.
    fn listen(&mut self, now: u64) {
        let silent = |(c, l): (&Conn, &Link)| self.falls_silent(l).filter(|at| *at <= now).map(|_| *c);
        let silent: Vec<Conn> = self.links.iter().filter_map(silent).collect();
        for c in silent {
            let Some(l) = self.links.get_mut(&c) else { continue };
            l.quiet = true;
            self.turned = true;
            let device = l.device.map(|(d, _)| d);
            for f in self.found.values_mut().filter(|f| f.device.is_some() && f.device == device) {
                (f.next, f.wait) = (now, AGAIN_MS);
            }
        }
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
        let unheard = l.changed.filter(|c| *c >= l.heard).map(|c| c.saturating_add(SILENT_CHANGED_MS));
        let end = l.heard.saturating_add(silent);
        let mut silent = (unheard.map_or(end, |u| u.min(end)), Why::Silent);
        if !l.proven {
            let proof = (since.saturating_add(PROOF_MS), Why::Stranger);
            silent = [silent, proof].into_iter().min_by_key(|e| e.0).unwrap_or(silent);
        }
        // What came right behind the new one may have been on its way when the
        // proven one broke off, so only what came later says that it is alive.
        let given_up = |o: &Link| {
            let lives = if o.tag < l.tag { LEAVE_MS } else { DOUBLE_MS };
            (o.proven && o.heard > since.saturating_add(lives / 2)).then(|| since.saturating_add(lives))
        };
        if !l.proven
            && let Some(at) = beside.filter_map(given_up).min()
        {
            return [silent, (at, Why::Double)].into_iter().min_by_key(|e| e.0);
        }
        Some(silent)
    }

    /// When a connection is due for a sign of life; a stranger gets none.
    fn pings(&self, l: &Link) -> Option<u64> {
        let (device, _) = l.device.filter(|_| l.is_open())?;
        let beside = self.links.values().any(|o| o.tag != l.tag && o.serves(&device));
        Some(l.wrote.saturating_add(if beside { PING_BESIDE_MS } else { PING_MS }))
    }

    /// The places of the group without a connection whose device has proven
    /// none either. A silent one does not count.
    fn waiting(&self) -> impl Iterator<Item = (&String, &Found)> {
        let has = |d: DeviceId| self.links.values().any(|l| l.proven && !l.quiet && l.serves(&d));
        let silent = |c: Conn| self.links.get(&c).is_some_and(|l| l.quiet);
        let free = move |f: &Found| f.conn.is_none_or(silent) && !f.device.is_some_and(has);
        self.found.iter().filter(move |(_, f)| f.fit.is_some() && free(f))
    }

    /// Those of them to dial, when this device `may`, and at which addresses. A device
    /// that started again has another name there, and the network keeps those it had
    /// for more than an hour: they all lead to one place, which gets one connection.
    fn free(&self, may: bool) -> Vec<(&String, &Found, Vec<SocketAddr>)> {
        if !may {
            return Vec::new();
        }
        let busy: Vec<&Link> = self.links.values().filter(|l| l.is_busy()).collect();
        let free = self.waiting().filter(|(_, f)| !busy.iter().any(|l| l.place == f.addrs.all));
        let at = |f: &Found| -> Vec<SocketAddr> {
            f.addrs.in_turn().filter(|a| !busy.iter().any(|l| l.at == Some(*a))).collect()
        };
        free.map(|(name, f)| (name, f, at(f))).filter(|(.., addrs)| !addrs.is_empty()).collect()
    }

    fn may_dial(&self) -> bool {
        let dialed = || self.links.values().filter(|l| l.dialed.is_some());
        let room = dialed().filter(|l| !l.is_open()).count() < MAX_DIALS
            && dialed().filter(|l| !l.proven).count() < MAX_UNPROVEN;
        self.on && room && self.links.len() < MAX_LINKS
    }

    /// The new device to go to next, by its name, or None for the place the
    /// person named; and when. There is one at a time: whoever has other digits
    /// than the person typed keeps the host from the right one.
    fn next_visit(&self) -> Option<(Option<&String>, u64)> {
        // One that an earlier joining let in keeps its connection.
        let visits = |c: &Conn| self.new.values().chain(&self.named).any(|v| v.conn == Some(*c));
        let busy = |(c, l): (&Conn, &Link)| l.dialed.is_some() && (l.is_waited_for() || visits(c));
        if !self.on || self.links.len() >= MAX_LINKS || self.links.iter().any(busy) {
            return None;
        }
        let named = self.named.iter().map(|v| (None, v));
        let new = self.new.iter().filter(|_| self.door == Door::Search).map(|(name, v)| (Some(name), v));
        let all = named.chain(new).filter(|(_, v)| !v.over);
        // Where the device was is where it is looked for. Two that are due at one
        // time go by their names, which every host sees the same.
        let begins = self.search_begins();
        let due = |name: Option<&String>, v: &Visit| if name.is_some() { v.next.max(begins) } else { v.next };
        let next = all.min_by_key(|(name, v)| (v.device.is_none(), due(*name, v)));
        next.map(|(name, v)| (name, due(name, v)))
    }

    /// When the host goes to the first new device. The network may tell two hosts
    /// of the same devices in another order: when one of them has just come, it
    /// waits for the others, so that both begin at the same place. Otherwise each
    /// could use up the digits of the other.
    fn search_begins(&self) -> u64 {
        let latest = self.new.values().map(|v| v.since).max().unwrap_or_default();
        latest.min(self.door_at).saturating_add(GATHER_MS)
    }

    fn visit(&mut self, now: u64) {
        let Some((name, _)) = self.next_visit().filter(|(_, next)| *next <= now) else { return };
        let name = name.cloned();
        let c = self.add(Link { way: Way::Door, ..Link::new(Some(name.clone().unwrap_or_default()), None) });
        let visit = match name {
            Some(name) => self.new.get_mut(&name),
            None => self.named.as_mut(),
        };
        if let Some(v) = visit {
            v.conn = Some(c);
            self.acts.push_back(Act::Dial(c, v.addrs.in_turn().collect(), Way::Door));
        }
    }

    fn dial(&mut self, now: u64) {
        self.visit(now);
        while self.may_dial() {
            // Who waits longest goes first, so that places nobody answers at
            // hold up no other.
            let next = self.free(true).into_iter().filter(|(_, f, _)| f.next <= now).min_by_key(|(_, f, _)| f.next);
            let Some((name, place, addrs)) = next.map(|(name, f, to)| (name.clone(), f.addrs.all.clone(), to)) else {
                return;
            };
            let c = self.add(Link { place, at: addrs.first().copied(), ..Link::new(Some(name.clone()), None) });
            if let Some(f) = self.found.get_mut(&name) {
                f.conn = Some(c);
            }
            self.acts.push_back(Act::Dial(c, addrs, Way::Group));
        }
    }
}

#[cfg(test)]
mod tests;
