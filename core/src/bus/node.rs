// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Drives the core of the bus on one device: gives it what it asks for
//! after every input (records first, then messages, events, signatures and
//! the log), and turns transfers into whole messages.
//!
//! A message is one transfer: its bytes in packets of 1,024, the last one
//! marked. The bus confirms nothing and ends every transfer when the group
//! changes or a side starts again, so a message can be lost; what has to
//! arrive is sent again by the layer above ([`crate::bus::member`]). The same
//! holds for the messages of the bus itself, those that begin a session and
//! those of the host: the core makes each of them once, so they are kept
//! here until the device they are for proves to have them.

use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::collections::{BTreeMap, VecDeque};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use cpb::codec::{MAX_PAYLOAD_LENGTH, MessageKind};
use cpb::device::Core;
use cpb::device::events::Event as BusEvent;
use cpb::device::names::{DiagnosticsMode, KeyLocation, LogLevel, StoreOperation};
pub use cpb::device::names::{Role, StopReason};
use cpb::device::transfers::{Direction, TransferId};
use cpb::device::transmit::Destination;
use cpb::status::Status;
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::error::{Error, cause};
use crate::bus::memory::{Hosted, Memory, Plan, Room, SUITE, hosted};
use crate::bus::recognition::Shared;
use crate::bus::records::{RecordName, Records};
use crate::bus::transport::{Address, Path, To, Transport, announces};

/// Random bytes given to the bus at a start; it needs 48 for its first seed.
const ENTROPY: usize = 64;
/// A message whose packets stopped coming is given up after this long.
const STALLED_MS: u64 = 30_000;
/// The messages of the bus itself kept for one device beside the answer to
/// its session: the host has two for it at a time, a certificate and the way
/// to a new group state.
const MAX_KEPT: usize = 8;

/// Signs with a device key held outside the bus: in a secure element, a TPM
/// or an Android Keystore. A signature may wait for a person, so asking and
/// answering are apart.
pub trait Signer: Send {
    /// The public key.
    fn public_key(&self) -> &[u8];
    /// Asks for a signature over `content`; `purpose` says in English what
    /// it is for.
    fn begin(&mut self, request: u32, purpose: &'static str, content: &[u8]);
    /// The next signature that is ready, or None in its place when the
    /// person or the system refused.
    fn ready(&mut self) -> Option<(u32, Option<Vec<u8>>)>;
}

/// Where the private key of this device is.
pub enum DeviceKey {
    /// In the records, sealed by the store; the bus signs itself.
    InRecords,
    /// Outside.
    Outside(Box<dyn Signer>),
}

/// Whether the log and the messages say the cause (docs/reference/errors.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diagnostics {
    /// The cause in the log, and every step of the bus.
    Debug,
    /// Errors, warnings and discarded messages in the log, no steps.
    Release,
}

/// Gets each line of the log. A line holds no key, no text of a copy and no
/// name of a device.
pub type Log = Box<dyn FnMut(&str) + Send>;

/// What a device is given to run with.
pub struct Parts {
    /// Its records.
    pub records: Box<dyn Records>,
    /// Its way to the other devices.
    pub transport: Box<dyn Transport>,
    /// Its key.
    pub key: DeviceKey,
    /// Its log.
    pub log: Log,
    /// How much the log says.
    pub diagnostics: Diagnostics,
}

impl Parts {
    /// The memory a core with these parts needs in a group of `room`.
    pub fn memory(&self, room: Room) -> Result<Memory, Error> {
        let location = match self.key {
            DeviceKey::InRecords => KeyLocation::InLibrary,
            DeviceKey::Outside(_) => KeyLocation::External,
        };
        Memory::new(Plan::new(room, location)?)
    }
}

/// What happened on the bus, for the layer above.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Happened {
    /// The host's certificate came: this device may exchange with everybody.
    Ready,
    /// This device began a session, its first or a new one: it has no keys
    /// with anybody and waits for the host.
    Began,
    /// A session with `device` began, its first or a new one.
    Session(DeviceId),
    /// The group owner's name of `device` came.
    Name(DeviceId, String),
    /// The group changed: who is in it, what they may do, its host, or its
    /// epoch; or it ended, and this host only tells the others.
    Group,
    /// The host suspended this device, or let it go on.
    Suspended(bool),
    /// A whole message came.
    Message {
        /// The device that sent it, as the bus proves.
        from: DeviceId,
        /// Its application protocol.
        protocol: u16,
        /// Its bytes.
        bytes: Zeroizing<Vec<u8>>,
    },
    /// A message did not go whole; its token, and why.
    Unsent(u64, Error),
    /// The device takes no further step in its group.
    Stopped(StopReason),
}

struct Outgoing {
    token: u64,
    to: DeviceId,
    protocol: u16,
    bytes: Zeroizing<Vec<u8>>,
    /// The number of its transfer once it is open, and the packets given.
    transfer: Option<u32>,
    given: usize,
}

impl Outgoing {
    fn packets(&self) -> usize {
        self.bytes.len().div_ceil(MAX_PAYLOAD_LENGTH).max(1)
    }
}

struct Incoming {
    id: TransferId,
    from: DeviceId,
    protocol: u16,
    /// The packets it may have: the smaller of what the sender declared and
    /// what this device takes.
    limit: usize,
    /// False for a message longer than this device takes: it is held only
    /// to give its place back when its packets stop.
    taken: bool,
    bytes: Zeroizing<Vec<u8>>,
    got: Vec<bool>,
    last: Option<usize>,
    heard: u64,
}

impl Incoming {
    /// Puts packet `number` in its place. False when the packets do not make
    /// a message: one before the last is short.
    fn put(&mut self, number: usize, end: bool, payload: &[u8]) -> bool {
        let Some(place) = number.checked_sub(1).filter(|p| *p < self.limit) else { return false };
        if end {
            self.last = Some(number);
        } else if payload.len() != MAX_PAYLOAD_LENGTH {
            return false;
        }
        let start = place.saturating_mul(MAX_PAYLOAD_LENGTH);
        let stop = start.saturating_add(payload.len());
        if self.bytes.len() < stop {
            self.bytes.resize(stop, 0);
        }
        if self.got.len() < number {
            self.got.resize(number, false);
        }
        let (Some(to), Some(got)) = (self.bytes.get_mut(start..stop), self.got.get_mut(place)) else { return false };
        to.copy_from_slice(payload);
        *got = true;
        true
    }

    fn whole(&self) -> bool {
        self.last.is_some_and(|n| self.got.len() == n && self.got.iter().all(|g| *g))
    }
}

/// What the bus says of this device now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Standing {
    /// This device; None while it has no key.
    pub me: Option<DeviceId>,
    /// What it is in its group.
    pub role: Role,
    /// Whether it has the host's certificate in this session.
    pub ready: bool,
    /// Whether the host suspended it.
    pub suspended: bool,
    /// Whether it slept through more changes of the owner key than the host
    /// keeps: only those bring it along, or joining again as a new device.
    pub behind: bool,
    /// The epoch and the number of the group state it holds.
    pub group: (u16, u32),
    /// Its starts, which the bus counts.
    pub boots: u32,
}

/// A device whose session this one holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Peer {
    /// The device.
    pub id: DeviceId,
    /// The name the group owner gave it; empty until it came.
    pub name: String,
    /// Whether it is the host.
    pub host: bool,
    /// When a message of it last came.
    pub heard: u64,
    /// The number of its session, which grows with each.
    pub boots: u32,
}

/// The messages of the bus itself that a device may not have.
#[derive(Default)]
struct Kept {
    /// Its answer to the session of the device.
    answer: Option<Vec<u8>>,
    /// What came after it, mostly packets under the keys it made.
    rest: VecDeque<Vec<u8>>,
}

/// The core of the bus on this device, driven.
pub struct Node<'m> {
    core: Core<'m>,
    parts: Parts,
    outgoing: VecDeque<Outgoing>,
    incoming: Vec<Incoming>,
    happened: VecDeque<Happened>,
    next_token: u64,
    /// The first record that failed to be written since the last call.
    record_error: Option<Error>,
    /// The announcement of this session to everybody.
    announced: Option<Vec<u8>>,
    kept: BTreeMap<DeviceId, Kept>,
    /// Whether the core was given packets since it had nothing to send.
    fed: bool,
    /// On the host, the group as its record has it.
    hosted: Option<Hosted>,
}

impl<'m> Node<'m> {
    /// Gives the records of the device back to a new core and starts its
    /// session. The error of a record that could not be written comes back
    /// here: without it the device announces nothing.
    pub fn start(
        now: u64,
        memory: &'m mut Memory,
        mut parts: Parts,
        records: &[(RecordName, Zeroizing<Vec<u8>>)],
        limits: &[(u16, u32)],
    ) -> Result<Node<'m>, Error> {
        let mut core = memory.core()?;
        let mode = match parts.diagnostics {
            Diagnostics::Debug => DiagnosticsMode::Debug,
            Diagnostics::Release => DiagnosticsMode::Release,
        };
        core.set_diagnostics_mode(mode.value()).map_err(|s| Error::bus("set the diagnostics", s, None))?;
        let mut entropy = Zeroizing::new([0u8; ENTROPY]);
        getrandom::fill(entropy.as_mut_slice()).map_err(|e| Error::Random(format!("{e}")))?;
        core.add_entropy(entropy.as_slice()).map_err(|s| Error::bus("give random bytes", s, None))?;
        for (name, bytes) in records {
            let RecordName::Bus { kind, index } = *name else { continue };
            let length = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
            if let Err(s) = core.load_record(kind, index, length, 0, bytes) {
                let e = Error::bus("give a record back", s, core.last_error());
                (parts.log)(&format!("bus: {name}: {}", e.details()));
                return Err(e);
            }
        }
        for (protocol, packets) in limits {
            core.set_receive_limit(*protocol, *packets)
                .map_err(|s| Error::bus("set a receive limit", s, core.last_error()))?;
        }
        let mut node = Node {
            core,
            parts,
            outgoing: VecDeque::new(),
            incoming: Vec::new(),
            happened: VecDeque::new(),
            next_token: 0,
            record_error: None,
            announced: None,
            kept: BTreeMap::new(),
            fed: false,
            hosted: records.iter().find_map(|(name, bytes)| hosted(*name, bytes)),
        };
        node.name_outside_key()?;
        let started = node.core.start_session(now);
        node.check("start a session", started)?;
        node.pump(now)?;
        match node.record_error.take() {
            Some(e) => Err(e),
            None => Ok(node),
        }
    }

    /// Names a key held outside to the bus on the first start, and has the
    /// bus's record of it written; later the record names it.
    fn name_outside_key(&mut self) -> Result<(), Error> {
        let DeviceKey::Outside(signer) = &self.parts.key else { return Ok(()) };
        match self.core.device_public_key() {
            Some(key) if key == signer.public_key() => return Ok(()),
            Some(_) => return Err(Error::Broken("device/key")),
            None => {}
        }
        let set = self.core.set_external_device_key(u32::from(SUITE.value()), signer.public_key());
        self.check("name the device key", set)?;
        self.store()?;
        self.record_error.take().map_or(Ok(()), Err)
    }

    fn check<T>(&self, doing: &'static str, r: Result<T, Status>) -> Result<T, Error> {
        r.map_err(|s| Error::bus(doing, s, self.core.last_error()))
    }

    fn say(&mut self, line: &str) {
        (self.parts.log)(line);
    }

    /// What the bus says of this device now.
    pub fn standing(&self) -> Standing {
        let s = self.core.state();
        Standing {
            me: DeviceId::from_reference(s.device.as_bytes()),
            role: s.role,
            ready: s.ready,
            suspended: s.suspended,
            behind: s.waits_for_owner_key_updates,
            group: (s.epoch, s.group_state_number),
            boots: s.boot_count,
        }
    }

    /// The devices whose sessions this one holds.
    pub fn peers(&self) -> Vec<Peer> {
        (0..self.core.peer_count())
            .filter_map(|i| {
                let p = self.core.peer(i).ok()?;
                Some(Peer {
                    id: DeviceId::from_reference(p.device.as_bytes())?,
                    name: String::from_utf8_lossy(p.display_name).into_owned(),
                    host: p.link.is_host,
                    heard: p.last_received,
                    boots: p.boot_count,
                })
            })
            .collect()
    }

    /// The whole group in the state in force, on its host.
    pub fn hosted(&self) -> Option<&Hosted> {
        let s = self.core.state();
        let current = |h: &&Hosted| h.state == (s.epoch, s.group_state_number);
        self.hosted.as_ref().filter(|_| s.role == Role::Host).filter(current)
    }

    /// What the ways of this device recognize the group by changed.
    pub fn recognizes(&mut self, by: &Shared) {
        self.parts.transport.recognizes(by);
    }

    /// The other devices there is a path to now.
    pub fn reached(&self) -> Vec<Path> {
        self.parts.transport.reached()
    }

    /// Closes every way: the device takes no further step in its group.
    pub fn turn_off(&mut self) {
        self.parts.transport.turn_off();
    }

    /// Sends `device` once more what the bus had for it: the announcement of
    /// this session, the answer to its own, and the packets of the host. The
    /// bus takes each of them once, however often it comes.
    pub fn repeat(&mut self, device: DeviceId) {
        let kept = self.kept.get(&device);
        let answer = kept.and_then(|k| k.answer.as_ref());
        let rest = kept.into_iter().flat_map(|k| &k.rest);
        for m in self.announced.iter().chain(answer).chain(rest) {
            // The next repetition is the answer to a failure.
            let _ = self.parts.transport.send(To::Device(device, None), m);
        }
    }

    /// `device` answered under the keys of both sessions, so it has what
    /// was kept for it.
    pub fn settled(&mut self, device: &DeviceId) {
        self.kept.remove(device);
    }

    /// Keeps a message of the bus itself for [`Node::repeat`].
    fn keep(&mut self, to: To, message: &[u8]) {
        let kind = message.get(2).copied();
        let is = |k: MessageKind| kind == Some(k.value());
        match to {
            To::All if announces(message) => {
                self.announced = Some(message.to_owned());
                self.kept.clear();
            }
            To::Device(d, _)
                if is(MessageKind::AddressedSessionAnnouncement)
                    || is(MessageKind::AnnouncementWithLine)
                    || is(MessageKind::AnnouncementWithState) =>
            {
                let kept = self.kept.entry(d).or_default();
                // Another answer makes other keys; the packets go with them.
                if kept.answer.as_deref() != Some(message) {
                    *kept = Kept { answer: Some(message.to_owned()), rest: VecDeque::new() };
                }
            }
            // What the layer above sends it repeats itself.
            To::Device(..) if is(MessageKind::Packet) && self.fed => {}
            To::Device(d, _) => {
                let rest = &mut self.kept.entry(d).or_default().rest;
                if rest.len() >= MAX_KEPT {
                    rest.pop_front();
                }
                rest.push_back(message.to_owned());
            }
            // Anything else is on its own and answers what comes again.
            To::All | To::Reply(_) => {}
        }
    }

    /// The records of the device, for the layer above to keep its own.
    pub fn records(&mut self) -> &mut dyn Records {
        self.parts.records.as_mut()
    }

    /// Writes a line of the layer above to the log.
    pub fn log(&mut self, line: &str) {
        self.say(line);
    }

    /// Queues a message for `to`; its token names it in
    /// [`Happened::Unsent`].
    pub fn send(&mut self, to: DeviceId, protocol: u16, bytes: Zeroizing<Vec<u8>>) -> u64 {
        self.next_token = self.next_token.wrapping_add(1);
        let token = self.next_token;
        self.outgoing.push_back(Outgoing { token, to, protocol, bytes, transfer: None, given: 0 });
        token
    }

    /// When a packet of a message of `from` on `protocol` came last, while
    /// that message is not whole.
    pub fn coming(&self, from: DeviceId, protocol: u16) -> Option<u64> {
        let of = self.incoming.iter().filter(|i| i.from == from && i.protocol == protocol);
        of.map(|i| i.heard).max()
    }

    /// Whether the message with this token did not go whole yet.
    pub fn waits(&self, token: u64) -> bool {
        self.outgoing.iter().any(|o| o.token == token)
    }

    /// The next thing that happened.
    pub fn happened(&mut self) -> Option<Happened> {
        self.happened.pop_front()
    }

    /// The error of a record that failed to be written since the last call.
    pub fn record_error(&mut self) -> Option<Error> {
        self.record_error.take()
    }

    /// Takes what came, does what is due and gives everything out. It stops
    /// when something happened, so that the layer above knows it before the
    /// next message changes the sessions: call it again after
    /// [`Node::happened`] gave all. Returns when to call again at the latest;
    /// a message that comes or a call of [`Node::send`] is a reason to call
    /// sooner.
    pub fn drive(&mut self, now: u64) -> Result<Option<u64>, Error> {
        while self.happened.is_empty()
            && let Some((from, message)) = self.parts.transport.receive()
        {
            let length = u64::try_from(message.len()).unwrap_or(u64::MAX);
            match self.core.receive(now, &from, length, 0, &message) {
                // A message the bus discards is normal on a network anybody
                // may write to; the log says why.
                Ok(()) => self.say_whose(now, &from, message.get(2).copied()),
                Err(Status::Discarded) => {}
                Err(s) => {
                    let e = Error::bus("take a message", s, self.core.last_error());
                    self.pump(now)?;
                    return Err(e);
                }
            }
            self.pump(now)?;
        }
        if self.core.poll_deadline().ok().flatten().is_some_and(|d| d <= now) {
            let r = self.core.handle_timeout(now);
            self.check("do what is due", r)?;
        }
        self.pump(now)?;
        self.give_up_stalled(now);
        let bus = self.core.poll_deadline();
        let bus = self.check("ask for the next deadline", bus)?;
        let stalled = self.incoming.iter().map(|i| i.heard.saturating_add(STALLED_MS)).min();
        Ok(bus.into_iter().chain(stalled).min())
    }

    /// Tells the transport whose the message of `kind` was that the core
    /// just took, if it wants to know. A packet opens once and only with the
    /// keys of its session, so its sender sent it now.
    fn say_whose(&mut self, now: u64, from: &Address, kind: Option<u8>) {
        if !self.parts.transport.asks(from) {
            return;
        }
        let sent = |device: &DeviceId| self.core.peer_address(&device.0, 0).is_ok_and(|(a, _)| a == *from);
        let peers = (0..self.core.peer_count()).filter_map(|i| self.core.peer(i).ok());
        let device = peers
            .filter(|p| p.last_received == now)
            .filter_map(|p| DeviceId::from_reference(p.device.as_bytes()))
            .find(sent);
        let Some(d) = device else { return };
        let beside = self.parts.transport.reached().iter().any(|p| p.device == d && !p.proven);
        self.parts.transport.whose(from, d, kind == Some(MessageKind::Packet.value()));
        if beside {
            // What went out before may have gone to somebody else only, who
            // repeats what the device once said.
            self.repeat(d);
        }
    }

    /// Asks the core for everything it has, until it has nothing.
    fn pump(&mut self, now: u64) -> Result<(), Error> {
        loop {
            let mut moved = self.store()?;
            moved |= self.transmit()?;
            moved |= self.events(now)?;
            moved |= self.sign()?;
            // The packets of the layer above go last, so that the messages
            // of the bus itself are told from them.
            if !moved && !self.feed(now) {
                break;
            }
        }
        while let Ok(Some(l)) = self.core.poll_log() {
            // A step of the bus is told in debug mode only.
            if l.level != LogLevel::Debug || self.parts.diagnostics == Diagnostics::Debug {
                let line =
                    format!("bus: {}: {} ({}), {}", l.level.name(), l.status.name(), l.status.value(), cause(&l));
                self.say(&line);
            }
        }
        Ok(())
    }

    fn store(&mut self) -> Result<bool, Error> {
        let mut moved = false;
        let mut whole: Zeroizing<Vec<u8>> = Zeroizing::default();
        loop {
            let polled = self.core.poll_store();
            let Some(p) = polled.map_err(|s| Error::bus("take a record", s, None))? else { return Ok(moved) };
            moved = true;
            if p.offset == 0 {
                whole = Zeroizing::new(Vec::with_capacity(usize::try_from(p.record_length).unwrap_or(0)));
            }
            whole.extend_from_slice(p.part);
            if u64::try_from(whole.len()).unwrap_or(u64::MAX) < p.record_length {
                continue;
            }
            let (id, secret, operation) = (p.store_id, p.secret, p.operation);
            let name = RecordName::Bus { kind: p.record_kind.value(), index: p.record_index };
            let done = match operation {
                StoreOperation::Write => self.parts.records.write(name, secret, &whole),
                StoreOperation::Delete => self.parts.records.delete(name),
            };
            if done.is_ok()
                && operation == StoreOperation::Write
                && let Some(h) = hosted(name, &whole)
            {
                self.hosted = Some(h);
            }
            let confirmed = match done {
                Ok(()) => self.core.confirm_store(id, Status::Ok.value(), 0),
                Err(e) => {
                    let error = Error::Record { name, error: e };
                    self.say(&format!("{error}"));
                    self.record_error.get_or_insert(error);
                    self.core.confirm_store(id, Status::StorageFailed.value(), e.code)
                }
            };
            self.check("confirm a record", confirmed)?;
        }
    }

    fn transmit(&mut self) -> Result<bool, Error> {
        let mut moved = false;
        let mut whole = Vec::new();
        loop {
            let polled = self.core.poll_transmit();
            let Some(p) = polled.map_err(|s| Error::bus("take a message to send", s, None))? else {
                self.fed = false;
                return Ok(moved);
            };
            moved = true;
            if p.offset == 0 {
                whole.clear();
            }
            whole.extend_from_slice(p.part);
            if u64::try_from(whole.len()).unwrap_or(u64::MAX) < p.message_length {
                continue;
            }
            let to = match p.destination {
                Destination::AllDevices => To::All,
                Destination::Reply { address } => To::Reply(address),
                Destination::Device { device, address } => match DeviceId::from_reference(device.as_bytes()) {
                    Some(d) => To::Device(d, Some(address).filter(|a| a.length() > 0)),
                    None => continue,
                },
                // Only a call this core does not make has such an answer.
                Destination::Application => {
                    self.say("bus: a message for the application that nothing here asked for");
                    continue;
                }
            };
            self.keep(to, &whole);
            if let Err(e) = self.parts.transport.send(to, &whole) {
                self.say(&format!("bus: a message did not go, code {}", e.code));
            }
        }
    }

    fn events(&mut self, now: u64) -> Result<bool, Error> {
        let mut moved = false;
        loop {
            let polled = self.core.poll_event();
            let Some((event, _)) = self.check("take an event", polled)? else { return Ok(moved) };
            moved = true;
            self.event(now, event);
        }
    }

    fn event(&mut self, now: u64, event: BusEvent) {
        let id = |r: &cpb::device::log::KeyReference| DeviceId::from_reference(r.as_bytes());
        match event {
            BusEvent::Ready => self.happened.push_back(Happened::Ready),
            BusEvent::SessionStarted => self.happened.push_back(Happened::Began),
            BusEvent::PeerSessionStarted { device } => {
                self.happened.extend(id(&device).map(Happened::Session));
            }
            BusEvent::PeerDisplayName { device, name } => {
                let name = String::from_utf8_lossy(self.core.event_bytes(name)).into_owned();
                self.happened.extend(id(&device).map(|d| Happened::Name(d, name)));
            }
            // What it is in the group now is in the standing, also after the
            // next start.
            BusEvent::GroupStateAccepted { .. }
            | BusEvent::EpochChanged { .. }
            | BusEvent::HostLost
            | BusEvent::GroupClosed => self.happened.push_back(Happened::Group),
            BusEvent::SuspensionChanged { device, suspended } => {
                if id(&device) == self.standing().me {
                    self.happened.push_back(Happened::Suspended(suspended));
                }
            }
            BusEvent::Stopped { reason } => self.happened.push_back(Happened::Stopped(reason)),
            BusEvent::TransferOpened { transfer, max_transfer_length, receive_limit, application_protocol } => {
                let limit = max_transfer_length.min(receive_limit);
                let (Some(from), Ok(limit)) = (id(&transfer.device), usize::try_from(limit)) else { return };
                let taken = max_transfer_length <= receive_limit;
                if !taken {
                    self.say(&format!(
                        "bus: {from:?} sent {max_transfer_length} packets of protocol {application_protocol:#06x}, \
                         this device takes {receive_limit}"
                    ));
                }
                self.incoming.push(Incoming {
                    id: transfer,
                    from,
                    protocol: application_protocol,
                    limit,
                    taken,
                    bytes: Zeroizing::default(),
                    got: Vec::new(),
                    last: None,
                    heard: now,
                });
            }
            BusEvent::PacketAccepted { transfer, packet_number, end_of_transfer, payload } => {
                let Some(place) = self.incoming.iter().position(|i| i.id == transfer) else { return };
                let payload = self.core.event_bytes(payload);
                let Some(i) = self.incoming.get_mut(place) else { return };
                i.heard = now;
                if !i.taken {
                    return;
                }
                let fits = i.put(usize::try_from(packet_number).unwrap_or(usize::MAX), end_of_transfer, payload);
                if fits && !i.whole() {
                    return;
                }
                let i = self.incoming.swap_remove(place);
                if fits {
                    self.happened.push_back(Happened::Message { from: i.from, protocol: i.protocol, bytes: i.bytes });
                } else {
                    self.say(&format!("bus: the packets of {:?} make no message", i.from));
                }
            }
            BusEvent::TransferEnded { transfer, reason } => {
                self.incoming.retain(|i| i.id != transfer);
                if transfer.direction != Direction::Outgoing {
                    return;
                }
                let to = id(&transfer.device);
                let number = Some(transfer.transfer_number);
                if let Some(at) = self.outgoing.iter().position(|o| o.transfer == number && Some(o.to) == to) {
                    let token = self.outgoing.remove(at).map(|o| o.token);
                    let e = Error::bus("send a message", Status::UnknownTransfer, None);
                    self.say(&format!("bus: a transfer ended, reason {}", reason.value()));
                    self.happened.extend(token.map(|t| Happened::Unsent(t, e)));
                }
            }
            // The standing says it too, until the next start.
            BusEvent::UpdateUnavailable => {
                self.say(
                    "bus: the host no longer keeps the changes of the owner key that this device slept through; \
                     it waits for them",
                );
            }
            // Nothing here admits a device or asks to be admitted, and the
            // plan has room for no code and no request (crate::bus::group).
            BusEvent::Bootstrapped { .. }
            | BusEvent::AdmissionRequestHeld { .. }
            | BusEvent::BootstrappingCodeClosed { .. }
            | BusEvent::ShortCodeAttemptFailed { .. }
            | BusEvent::ShortCodeWindowClosed { .. } => {
                self.say(&format!("bus: event {} that nothing here asked for", event.kind()));
            }
            // The feed after the events sees the room itself; the rest is in
            // the standing and the log.
            BusEvent::TransferWritable { .. }
            | BusEvent::KeyRevocationChanged { .. }
            | BusEvent::CopiedKeyEvidence { .. }
            | BusEvent::KeyDropped { .. } => {}
        }
    }

    fn sign(&mut self) -> Result<bool, Error> {
        let DeviceKey::Outside(signer) = &mut self.parts.key else { return Ok(false) };
        let mut moved = false;
        while let Some(r) =
            self.core.poll_signature_request().map_err(|s| Error::bus("take a signature request", s, None))?
        {
            moved = true;
            signer.begin(r.request_id, r.purpose.to_str().unwrap_or(""), r.signed_content);
        }
        while let Some((request, signature)) = signer.ready() {
            moved = true;
            let r = match &signature {
                Some(s) => self.core.supply_signature(request, s),
                None => self.core.cancel_signature_request(request),
            };
            r.map_err(|s| Error::bus("give a signature", s, self.core.last_error()))?;
        }
        Ok(moved)
    }

    /// Opens transfers for the messages that wait and gives their packets,
    /// as far as the core has room. A message that cannot go now comes back
    /// as [`Happened::Unsent`]; one that only waits for room stays.
    fn feed(&mut self, now: u64) -> bool {
        let mut moved = false;
        let mut at = 0usize;
        while let Some(o) = self.outgoing.get_mut(at) {
            let packets = o.packets();
            let result = match o.transfer {
                Some(n) => Ok(n),
                None => self.core.open_transfer(now, &o.to.0, u32::try_from(packets).unwrap_or(u32::MAX), o.protocol),
            };
            let number = match result {
                Ok(n) => {
                    moved |= o.transfer.is_none();
                    o.transfer = Some(n);
                    n
                }
                // No place for another transfer: the rest waits too.
                Err(Status::Capacity) => return moved,
                Err(s) => {
                    let e = Error::bus("open a transfer", s, self.core.last_error());
                    self.drop_outgoing(at, e);
                    moved = true;
                    continue;
                }
            };
            let mut failed = None;
            for (i, chunk) in packets_of(&o.bytes).enumerate().skip(o.given) {
                let packet = i.saturating_add(1);
                let end = packet == packets;
                let packet = u32::try_from(packet).unwrap_or(u32::MAX);
                match self.core.send_data(now, &o.to.0, number, packet, end, chunk) {
                    Ok(()) => {
                        moved = true;
                        self.fed = true;
                        o.given = o.given.saturating_add(1);
                    }
                    Err(Status::Blocked) => return moved,
                    Err(s) => {
                        failed = Some(s);
                        break;
                    }
                }
            }
            match failed {
                Some(s) => {
                    let e = Error::bus("send a packet", s, self.core.last_error());
                    self.drop_outgoing(at, e);
                    moved = true;
                }
                None if o.given == packets => {
                    self.outgoing.remove(at);
                }
                None => at = at.saturating_add(1),
            }
        }
        moved
    }

    fn drop_outgoing(&mut self, at: usize, e: Error) {
        if let Some(o) = self.outgoing.remove(at) {
            self.happened.push_back(Happened::Unsent(o.token, e));
        }
    }

    /// Forgets the messages whose packets stopped coming, so that they give
    /// their places back. The bus forgets every transfer of a sender up to
    /// a number, so an older one that still moves is waited for.
    fn give_up_stalled(&mut self, now: u64) {
        let stalled = |i: &Incoming| i.heard.saturating_add(STALLED_MS) <= now;
        while let Some(at) = self.incoming.iter().position(|i| {
            stalled(i)
                && !self
                    .incoming
                    .iter()
                    .any(|o| o.from == i.from && o.id.transfer_number < i.id.transfer_number && !stalled(o))
        }) {
            let i = self.incoming.swap_remove(at);
            let forgotten = self.core.forget_transfers(&i.from.0, i.id.transfer_number);
            let said = match forgotten {
                Ok(()) => "its packets stopped coming".to_owned(),
                Err(s) => format!("its packets stopped coming; {}", s.name()),
            };
            self.say(&format!("bus: a message of {:?} is given up: {said}", i.from));
        }
    }
}

/// The payloads of a message: at least one, empty for an empty message.
fn packets_of(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    let empty: Option<&[u8]> = bytes.is_empty().then_some(&[]);
    empty.into_iter().chain(bytes.chunks(MAX_PAYLOAD_LENGTH))
}
