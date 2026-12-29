// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Drives the core of the bus on one device: gives it what it asks for
//! after every input (records first, then messages, events, signatures and
//! the log), and has the library of the application protocols turn transfers
//! into requests and answers.
//!
//! The bus confirms nothing and ends every transfer when the group changes or
//! a side starts again, so a request can be lost; the layer above
//! ([`crate::bus::member`]) says when it goes again. The same holds for the
//! messages of the bus itself, those that begin a session and those of the
//! host: the core makes each of them once, so they are kept here until the
//! device they are for proves to have them. Its answer to a session the core
//! sends again when that one is announced again. A new device announces none
//! before it is in the group, so both ends keep the answers too.
//! What tells a removed device of its removal goes again from [`notice`].

use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::collections::{BTreeMap, VecDeque};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::num::NonZeroU16;

use cpb::codec::MessageKind;
use cpb::device::Core;
use cpb::device::events::Event as BusEvent;
use cpb::device::log::KeyReference;
use cpb::device::names::{DiagnosticsMode, GroupStateSource, KeyLocation, LogLevel, RecordKind, Rule, StoreOperation};
pub use cpb::device::names::{Role, StopReason};
use cpb::device::peers::PeerLink;
use cpb::device::session::SIGNING_KEY_DEVICE;
use cpb::device::transmit::Destination;
use cpb::status::Status;
use cpb_application_protocols::{ApplicationProtocols, Handled, Outcome, ProtocolDefinition, ProtocolEvent, Refusal};
pub use cpb_application_protocols::{ErrorCode, ExchangeId, RequestHandle};
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::error::{Error, cause};
use crate::bus::group_copy::Edition;
use crate::bus::joining::Step;
use crate::bus::mail::{Mail, Posted};
use crate::bus::memory::{Hosted, KEPT_EPOCHS, Memory, Plan, Room, SUITE, whole};
use crate::bus::message::DESCRIPTION;
use crate::bus::moving::refused;
use crate::bus::recognition::Shared;
use crate::bus::records::{RecordName, Records};
use crate::bus::transport::{Address, Path, To, Transport, announces};
use crate::mailbox::{self, names::Token, tiers::Tier};

pub mod data;
mod early;
mod far;
pub mod joining;
mod notice;
mod unfinished;
mod ways;

/// Random bytes given to the bus at a time; it needs 48 for its first seed and
/// for a key of the group owner.
const ENTROPY: usize = 64;
/// A session begins again after this long, and after twice the time when the
/// try before came to nothing. The first one for the sake of an answer waits
/// for nothing: the key may sign for some seconds only. A message whose record
/// was not written is taken again after it too.
const BEGIN_AGAIN_MS: u64 = 60_000;
/// How many such messages wait at most.
const MAX_AGAIN: usize = 8;
/// The longest such time of a device without a session.
const UNBEGUN_MS: u64 = 10 * 60_000;
/// The longest for the sake of an answer: a new session ends the pipes of the
/// one there is.
const UNANSWERED_MS: u64 = 60 * 60_000;
/// The messages of the bus itself kept for one device beside the answer to
/// its session: the host has two for it at a time, a certificate and the way
/// to a new group state. The host of a closed group has the closure and each
/// change of the owner key that the device missed, all apart.
const MAX_KEPT: usize = KEPT_EPOCHS as usize + 4;
/// How many packets of one length above [`LONG`] are kept among them. A
/// device that cannot store the group state asks for it again and again, and
/// each answer brings all of it: the last one is enough. The one before it
/// stays too, since the requests may come in another order.
const MAX_LONG: usize = 2;
/// A longer packet carries a signature of the owner key or a device key and
/// what it signs; the bus makes few of them.
const LONG: usize = 4627;

/// Signs with a key held outside the bus: a device key in a secure element, a
/// TPM or an Android Keystore, or a key of the group owner. A signature may
/// wait for a person, so asking and answering are apart.
pub trait Signer: Send {
    /// The public key.
    fn public_key(&self) -> &[u8];
    /// Asks for a signature over `content`; `purpose` says in English what
    /// it is for.
    fn begin(&mut self, request: u32, purpose: &'static str, content: &[u8]);
    /// The next signature that is ready, or None in its place when the
    /// person or the system refused.
    fn ready(&mut self) -> Option<(u32, Option<Vec<u8>>)>;
    /// Whether the key signs now, where the platform says so: the phone is
    /// unlocked, the chip is free. [`Node::drive`] asks a key that refused;
    /// who holds the key calls it when that changes.
    fn signs(&mut self) -> Option<bool> {
        None
    }
    /// Of a key of the group owner: whether its signature comes later, by
    /// [`Member::owner_signs`](crate::bus::member::Member::owner_signs), because a chip
    /// asks the person for it. The group goes on meanwhile.
    fn is_away(&self) -> bool {
        false
    }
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
    /// Its way over a server.
    pub mail: Box<dyn Mail>,
    /// Its key.
    pub key: DeviceKey,
    /// Its log.
    pub log: Log,
    /// How much the log says.
    pub diagnostics: Diagnostics,
}

impl Parts {
    /// The memory a core with these parts needs in a group of `room`.
    pub fn memory<'m>(&self, room: Room) -> Result<Memory<'m>, Error> {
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
    /// `device` announced a session of a later epoch, which the bus cannot
    /// take. Only an answer to an announcement of this device brings it there.
    Later(DeviceId),
    /// `device` has a second connection beside the one that the bus proved.
    Beside(DeviceId),
    /// The group owner's name of `device` came.
    Name(DeviceId, String),
    /// The key of this device is copied, or a new host does not hold it for
    /// one any more.
    Copied(DeviceId, bool),
    /// There is another group state than the one this device holds, with the
    /// same epoch and number and signed by the same owner key.
    Conflict(Edition),
    /// The group changed: who is in it, what they may do, its host, or its
    /// epoch; or it ended, and this host only tells the others.
    Group,
    /// The host suspended this device, or let it go on.
    Suspended(bool),
    /// Another device asks for something. The layer above answers with
    /// [`Node::reply`] or [`Node::fail`]; until then the request keeps its
    /// place.
    Request {
        /// The device that sent it, as the bus proves.
        from: DeviceId,
        /// By which it is answered.
        request: RequestHandle,
        /// Which of its exchanges: a later one has a greater number.
        exchange: ExchangeId,
        /// Its application protocol.
        protocol: u16,
        /// Its body.
        body: Zeroizing<Vec<u8>>,
    },
    /// Another device says something that needs no answer.
    Notice {
        /// The device that sent it, as the bus proves.
        from: DeviceId,
        /// Its body.
        body: Zeroizing<Vec<u8>>,
    },
    /// A transfer that carried a content ended before its last packet: one that
    /// this device sends when it is `mine`.
    ContentOver {
        /// The device at its other end.
        with: DeviceId,
        /// Its number.
        transfer: u32,
        /// Who sent it.
        mine: bool,
    },
    /// What this device asked for ended.
    Answered {
        /// The device that was asked.
        from: DeviceId,
        /// What [`Node::ask`] gave.
        exchange: ExchangeId,
        /// How it ended.
        answer: Answer,
    },
    /// What came of the units with this token for the mailbox of another device.
    Posted(u64, Posted),
    /// This device is connected to its own mailbox, at this server, which takes
    /// so much; None when it is no longer.
    Mailbox(Option<(mailbox::address::Address, Tier)>),
    /// The server has the door that this secret opened no more.
    Shut(Token),
    /// The device takes no further step in its group.
    Stopped(StopReason),
    /// A new device joins, this one or another.
    Joining(Step),
}

/// The answer to a request.
#[derive(Clone, PartialEq, Eq)]
pub enum Answer {
    /// It was done; what it gave.
    Body(Zeroizing<Vec<u8>>),
    /// It was not.
    Error {
        /// Why.
        code: ErrorCode,
        /// The words of the other device, for the log only; mostly empty.
        reason: String,
    },
    /// What the device says that its app is.
    Version(String),
    /// The answer is none of the protocol: the device may have done it.
    Nonsense,
}

impl core::fmt::Debug for Answer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Answer::Body(b) => f.debug_tuple("Body").field(&b.len()).finish(),
            Answer::Error { code, .. } => f.debug_tuple("Error").field(code).finish(),
            Answer::Version(v) => f.debug_tuple("Version").field(v).finish(),
            Answer::Nonsense => f.write_str("Nonsense"),
        }
    }
}

/// Which way a request goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// As any message of the bus: straight, or passed on by a server.
    Now,
    /// Nowhere yet: its messages come back, for a mailbox.
    Held,
}

/// The messages of the bus of one request, as they are sealed.
struct Caught {
    to: DeviceId,
    way: Way,
    messages: Vec<Vec<u8>>,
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

/// Another device of the group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Peer {
    /// The device.
    pub id: DeviceId,
    /// The name the group owner gave it; empty until it came.
    pub name: String,
    /// Whether it is the host.
    pub host: bool,
    /// When a message of it last came; None when none did since the start.
    pub heard: Option<u64>,
    /// The number of its session, which grows with each; 0 before one came.
    pub boots: u32,
    /// Another device uses its key too: the bus lets nothing through to it or
    /// from it.
    pub copied: bool,
}

/// The messages of the bus itself that a device may not have.
#[derive(Default)]
struct Kept {
    /// What brings the device into the group state of this host. It goes
    /// before the answer, which the device takes only then.
    line: Option<Vec<u8>>,
    /// Its answer to the session of the device.
    answer: Option<Vec<u8>>,
    /// What came after it, mostly packets under the keys it made.
    rest: VecDeque<Vec<u8>>,
}

impl Kept {
    /// Keeps what came after the answer, and gives up what is of no use any more.
    fn later(&mut self, message: &[u8]) {
        let rest = &mut self.rest;
        rest.retain(|m| m != message);
        let same = |m: &Vec<u8>| m.len() == message.len() && is(m, MessageKind::Packet);
        if message.len() > LONG && rest.iter().filter(|m| same(m)).count() >= MAX_LONG {
            let first = rest.iter().position(same);
            first.and_then(|i| rest.remove(i));
        }
        if rest.len() >= MAX_KEPT {
            rest.pop_front();
        }
        rest.push_back(message.to_owned());
    }
}

/// Whether `message` is one of `kind`.
fn is(message: &[u8], kind: MessageKind) -> bool {
    MessageKind::of_message(message) == Some(kind)
}

fn reference(device: DeviceId) -> KeyReference {
    KeyReference::new(&device.0).unwrap_or(KeyReference::NONE)
}

/// Random bytes, enough for what the bus draws from them at once.
pub(crate) fn entropy() -> Result<Zeroizing<[u8; ENTROPY]>, Error> {
    let mut entropy = Zeroizing::new([0u8; ENTROPY]);
    crate::random::fill(entropy.as_mut_slice()).map_err(|e| Error::Random(format!("{e}")))?;
    Ok(entropy)
}

/// Whether a device the bus has a session of is in the group. A group of `cbb`
/// lets every device exchange with every other one, and only a device that asks
/// to join has no such permission.
fn in_group(link: PeerLink) -> bool {
    link.is_host || link.may_send_to || link.may_receive_from
}

/// Gives the core the random bytes a start needs.
fn add_entropy(core: &mut Core<'_>) -> Result<(), Error> {
    core.add_entropy(entropy()?.as_slice()).map_err(|s| Error::bus("give random bytes", s, None))
}

/// The messages the core gets once more, each with the time for it.
#[derive(Default)]
struct Again(VecDeque<(u64, Address, Vec<u8>)>);

impl Again {
    /// Keeps one more. One that waits already waits once, from where it came last:
    /// a host gives the same answer each time that this device asks. When too many
    /// wait, the oldest is given up: its kind is returned.
    fn keep(&mut self, at: u64, from: Address, message: Vec<u8>) -> Option<u8> {
        self.0.retain(|(_, _, m)| *m != message);
        let oldest = if self.0.len() < MAX_AGAIN { None } else { self.0.pop_front() };
        self.0.push_back((at, from, message));
        oldest.map(|(_, _, m)| m.get(2).copied().unwrap_or_default())
    }
}

/// What the bus leaves unfinished.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Left {
    /// A record was not written. The bus writes it again with the next thing
    /// that is due, which may be a day away.
    records: bool,
    /// One of them is to be deleted.
    deletion: bool,
    /// The last certificate of the host's group state was not made: its record
    /// was not written, or the device key did not sign it.
    certificate: bool,
}

/// The core of the bus on this device, driven.
pub struct Node<'m> {
    core: Core<'m>,
    protocols: ApplicationProtocols<'m>,
    parts: Parts,
    ways: ways::Ways,
    /// The transfers that did not all come yet, and the places there are.
    unfinished: unfinished::Unfinished,
    places: usize,
    /// The messages of the request that is given to the bus now.
    caught: Option<Caught>,
    happened: VecDeque<Happened>,
    /// The packets of contents that came.
    data: VecDeque<data::Data>,
    /// The first record that failed to be written since the last call.
    record_error: Option<Error>,
    /// The announcement of this session to everybody.
    announced: Option<(u32, Vec<u8>)>,
    /// The request for the signature of the next one.
    announcing: Option<u32>,
    /// The device has no session: its record was not written, or its
    /// announcement not signed. The bus begins none itself then.
    unbegun: bool,
    /// The bus wrote its copy of the group since somebody last asked.
    copied: bool,
    /// A device did not get the answer to its session, which the device key
    /// did not sign. The bus makes no other one before the next session.
    unanswered: bool,
    /// The device key signed something in this call of [`Node::drive`].
    signed: bool,
    /// The platform said since the last refusal that the key does not sign.
    locked: bool,
    /// When this core begins the session it does not have.
    begin_again: Option<u64>,
    /// When it began one last, or will, and how long the next has to wait
    /// after that.
    tried: Option<(u64, u64)>,
    /// What the bus did not finish.
    left: Left,
    /// When this core has it finished, and how long it waits for that.
    finish: Option<u64>,
    finish_wait: u64,
    /// The request for the signature of the last certificate of the group
    /// state.
    certifying: Option<u32>,
    /// The records that failed to be written. The bus tries some of them anew
    /// with everything it does.
    failed: Vec<RecordName>,
    /// Whether one more failed since the last message was taken: that one
    /// needs it.
    unwritten: bool,
    /// The messages whose records could not be written, and when the core
    /// gets each once more: its sender may say it once in a session only.
    again: Again,
    /// The announcements that came before the group state they are of.
    early: early::Early,
    kept: BTreeMap<DeviceId, Kept>,
    /// What tells removed devices so.
    notice: notice::Notice,
    /// The device whose earlier announcement the bus just discarded: it sends
    /// that device its own later one back.
    sends_back: Option<DeviceId>,
    /// Whether the packets that the core has to send are those of the layer
    /// above: it has nothing else to say.
    fed: bool,
    /// On the host, the group in force, as the bus tells it.
    hosted: Option<Hosted>,
    /// The keys of the group owner that sign now.
    owners: Vec<Box<dyn Signer>>,
    /// The signatures the bus waits for from them.
    asked: Vec<u32>,
    /// One of them did not sign, so the bus undid what it was asked for.
    unsigned: bool,
    /// The signature of a key that is away: the request and what is to be signed.
    away: Option<(u32, Vec<u8>)>,
    /// What the bus made for the group owner to keep.
    made: Option<Zeroizing<Vec<u8>>>,
    /// The joining that goes on.
    joining: Option<joining::Joining>,
    /// The door at the server of the group that goes with it.
    far: Option<far::Far>,
    /// The device that used a code and its name, until the bus says which code
    /// that was.
    came: Option<(joining::Request, String)>,
    /// The request of a new device that the disk did not take: its record, and
    /// whether that is secret. The bus writes it again when a session begins
    /// (format 8.5) and has no room for another code until then.
    unsaved: Option<(RecordName, bool, Zeroizing<Vec<u8>>)>,
    /// Where the message the bus took last came from, and whether it was a
    /// packet, which nobody but its device can have sent now.
    taken: Option<(Address, bool)>,
}

impl<'m> Node<'m> {
    /// Gives the records of the device back to a new core and starts its
    /// session. The error of a record that could not be written comes back
    /// here: without it the device announces nothing.
    pub fn start(
        now: u64,
        memory: &'m mut Memory<'m>,
        parts: Parts,
        records: &[(RecordName, Zeroizing<Vec<u8>>)],
        protocols: &[ProtocolDefinition<'static>],
    ) -> Result<Node<'m>, Error> {
        let mut node = Node::load(memory, parts, records, protocols)?;
        node.name_outside_key()?;
        node.begin(now)?;
        node.pump(now)?;
        node.drop_requests(now)?;
        match node.record_error.take() {
            Some(e) => Err(e),
            None => Ok(node),
        }
    }

    /// A device that is in no group: it has no record and gets its key.
    pub(crate) fn fresh(
        memory: &'m mut Memory<'m>,
        parts: Parts,
        protocols: &[ProtocolDefinition<'static>],
    ) -> Result<Node<'m>, Error> {
        let mut node = Node::load(memory, parts, &[], protocols)?;
        if matches!(node.parts.key, DeviceKey::Outside(_)) {
            node.name_outside_key()?;
            return Ok(node);
        }
        node.make(|bus| bus.generate_device_key(SUITE.value().into()), "make the device key")?;
        Ok(node)
    }

    /// A new core with the records of the device, which does nothing yet.
    fn load(
        memory: &'m mut Memory<'m>,
        mut parts: Parts,
        records: &[(RecordName, Zeroizing<Vec<u8>>)],
        protocols: &[ProtocolDefinition<'static>],
    ) -> Result<Node<'m>, Error> {
        let places = memory.places();
        let (mut core, mut library) = memory.core()?;
        let mode = match parts.diagnostics {
            Diagnostics::Debug => DiagnosticsMode::Debug,
            Diagnostics::Release => DiagnosticsMode::Release,
        };
        core.set_diagnostics_mode(mode.value()).map_err(|s| Error::bus("set the diagnostics", s, None))?;
        library.set_diagnostics_mode(mode);
        add_entropy(&mut core)?;
        for (name, bytes) in records {
            let RecordName::Bus { kind, index } = *name else { continue };
            let length = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
            if let Err(s) = core.load_record(kind, index, length, 0, bytes) {
                let e = Error::bus("give a record back", s, core.last_error());
                (parts.log)(&format!("bus: {name}: {}", e.details()));
                return Err(e);
            }
        }
        for definition in protocols {
            library
                .define_protocol(&mut core, *definition)
                .map_err(|refusal| Error::Protocols { doing: "define a protocol", refusal })?;
        }
        Ok(Node {
            core,
            protocols: library,
            parts,
            ways: ways::Ways::default(),
            unfinished: unfinished::Unfinished::default(),
            places,
            caught: None,
            happened: VecDeque::new(),
            data: VecDeque::new(),
            record_error: None,
            announced: None,
            announcing: None,
            unbegun: false,
            copied: false,
            unanswered: false,
            signed: false,
            locked: false,
            begin_again: None,
            tried: None,
            left: Left::default(),
            finish: None,
            finish_wait: 0,
            certifying: None,
            failed: Vec::new(),
            unwritten: false,
            again: Again::default(),
            early: early::Early::default(),
            kept: BTreeMap::new(),
            notice: notice::Notice::default(),
            sends_back: None,
            fed: false,
            hosted: None,
            owners: Vec::new(),
            asked: Vec::new(),
            unsigned: false,
            away: None,
            made: None,
            joining: None,
            far: None,
            came: None,
            unsaved: None,
            taken: None,
        })
    }

    /// Does what the group owner decided: `change` calls the bus, which asks
    /// `owners` for its signatures. It is over with this call, so a key signs in
    /// [`Signer::begin`]; for one that is away ([`Signer::is_away`]) it ends with
    /// [`Error::Awaits`], and [`Node::owner_gives`] goes on. Any other error leaves the group as it was, unless the
    /// power or the disk failed after the change was approved: then the next
    /// start goes on with it.
    pub(crate) fn owner_does(
        &mut self,
        now: u64,
        owners: &mut Vec<Box<dyn Signer>>,
        doing: &'static str,
        change: impl FnOnce(&mut Core<'_>) -> Result<(), Status>,
    ) -> Result<(), Error> {
        self.owner_acts(now, owners, doing, |node| Ok(change(&mut node.core)))
    }

    /// The group owner approves the next group state, which `draft` puts together:
    /// [`Node::owner_does`] with `key`, the public owner key. The names in it
    /// get random values, for which the bus may wait for the disk; the draft stays
    /// then, and only its approval is asked for again.
    pub(crate) fn owner_approves(
        &mut self,
        now: u64,
        owners: &mut Vec<Box<dyn Signer>>,
        doing: &'static str,
        key: &[u8],
        draft: impl FnOnce(&mut Core<'_>) -> Result<(), Status>,
    ) -> Result<(), Error> {
        self.owner_acts(now, owners, doing, |node| match draft(&mut node.core) {
            Ok(()) => node.seeded(|bus| bus.approve_draft(now, key)),
            refused => Ok(refused),
        })
    }

    fn owner_acts(
        &mut self,
        now: u64,
        owners: &mut Vec<Box<dyn Signer>>,
        doing: &'static str,
        change: impl FnOnce(&mut Self) -> Result<Result<(), Status>, Error>,
    ) -> Result<(), Error> {
        (self.owners, self.unsigned) = (core::mem::take(owners), false);
        let done = change(self).and_then(|done| self.check(doing, done));
        let mut done = done.and_then(|()| self.pump(now));
        *owners = core::mem::take(&mut self.owners);
        self.asked.retain(|r| self.away.as_ref().is_none_or(|(away, _)| away != r));
        if done.is_ok() && self.away.is_some() {
            return Err(Error::Awaits);
        }
        if let Some((request, _)) = self.away.take() {
            self.asked.push(request);
        }
        // The bus takes no other change while it waits for a signature.
        while let Some(request) = self.asked.pop() {
            done = done.and_then(|()| self.unsigned(request)).and_then(|()| self.pump(now));
        }
        done?;
        self.record_error.take().map_or(Ok(()), Err)?;
        if self.unsigned { Err(Error::Unsigned) } else { Ok(()) }
    }

    /// What the owner key that is away is to sign, while the bus waits for it.
    pub(crate) fn to_sign(&self) -> Option<&[u8]> {
        self.away.as_ref().map(|(_, content)| content.as_slice())
    }

    /// The signature of the owner key that is away, or None when there is none:
    /// the bus undoes the change then, as after one that does not hold.
    pub(crate) fn owner_gives(&mut self, now: u64, signature: Option<&[u8]>) -> Result<(), Error> {
        let Some((request, _)) = self.away.take() else { return Err(Error::Unsigned) };
        self.unsigned = false;
        self.supply_owner(request, signature)?;
        self.pump(now)?;
        self.record_error.take().map_or(Ok(()), Err)?;
        // The person may take days, and the group may end or get another host
        // meanwhile.
        if self.unsigned { Err(self.check_host().err().unwrap_or(Error::Unsigned)) } else { Ok(()) }
    }

    /// Goes on with a change of the group that is approved, and whose records
    /// were not all written.
    pub(crate) fn finish_change(&mut self, now: u64) -> Result<(), Error> {
        if !self.left.records {
            return Ok(());
        }
        self.finish_left(now)?;
        self.pump(now)?;
        self.record_error.take().map_or(Ok(()), Err)
    }

    /// Gives the bus the copy of a group that this device is to host, with
    /// `key`, the public recovery key.
    pub(crate) fn take_copy(&mut self, now: u64, copy: &[u8], key: &[u8]) -> Result<(), Error> {
        let length = u64::try_from(copy.len()).unwrap_or(u64::MAX);
        let taken = self.core.take_group_copy(now, length, 0, copy, key);
        taken.map_err(|s| refused(s, self.core.last_error()))?;
        self.pump(now)?;
        self.record_error.take().map_or(Ok(()), Err)
    }

    /// Whether a record that the bus has no use for is still to be deleted.
    /// Until then it takes the group owner's next change only into memory, where a
    /// power cut ends it, so nobody signs one.
    pub(crate) fn cleans_up(&self) -> bool {
        self.left.deletion
    }

    /// What the bus made for the group owner to keep, once.
    pub(crate) fn made(&mut self) -> Option<Zeroizing<Vec<u8>>> {
        self.made.take()
    }

    /// Begins a session. A device whose group is over for it begins none: the
    /// bus gives the reason as an event ([`Happened::Stopped`]).
    fn begin(&mut self, now: u64) -> Result<(), Error> {
        match self.core.start_session(now) {
            Err(Status::Stopped) => Ok(()),
            r => self.check("start a session", r),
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

    /// Has the bus do something that takes random values. It gives none before
    /// the seed they come from is on the disk; `call` is made once more then. The
    /// disk that does not take the seed is the error, and not that it is missing.
    fn seeded<T>(
        &mut self,
        mut call: impl FnMut(&mut Core<'_>) -> Result<T, Status>,
    ) -> Result<Result<T, Status>, Error> {
        let done = call(&mut self.core);
        if !matches!(done, Err(Status::SeedNotStored)) {
            return Ok(done);
        }
        self.store()?;
        match call(&mut self.core) {
            Err(Status::SeedNotStored) => self.record_error.take().map_or(Ok(Err(Status::SeedNotStored)), Err),
            done => Ok(done),
        }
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

    /// The devices whose sessions this one holds. One that only asks to join is
    /// none of them.
    pub fn peers(&self) -> Vec<Peer> {
        (0..self.core.peer_count()).filter_map(|i| self.peer_at(i, None)).collect()
    }

    /// The device `id`, if this one holds a session of it.
    pub fn peer(&self, id: DeviceId) -> Option<Peer> {
        (0..self.core.peer_count()).find_map(|i| self.peer_at(i, Some(id)))
    }

    /// The peer at the place `i` of the bus's table, when it is in the group
    /// and is `only`.
    fn peer_at(&self, i: u32, only: Option<DeviceId>) -> Option<Peer> {
        // The bus names a device once it checked the name in the session it has.
        // On the host the group state says it before.
        let named = |id: DeviceId| self.hosted()?.name(id).cloned();
        let p = self.core.peer(i).ok().filter(|p| in_group(p.link))?;
        let id = DeviceId::from_reference(p.device.as_bytes()).filter(|id| only.is_none_or(|d| d == *id))?;
        Some(Peer {
            id,
            name: match p.display_name {
                [] => named(id).unwrap_or_default(),
                name => String::from_utf8_lossy(name).into_owned(),
            },
            host: p.link.is_host,
            // The bus says 0 of one whose key is copied.
            heard: Some(p.last_received).filter(|at| *at > 0),
            boots: p.boot_count,
            // The host revokes a key only when it is copied.
            copied: p.marks.key_copied || p.marks.key_revoked,
        })
    }

    /// What the group in force says of `device`, when the bus has a session of
    /// it.
    pub(super) fn session_of(&self, device: DeviceId) -> Option<PeerLink> {
        let mut peers = (0..self.core.peer_count()).filter_map(|i| self.core.peer(i).ok());
        peers.find(|p| DeviceId::from_reference(p.device.as_bytes()) == Some(device)).map(|p| p.link)
    }

    /// The whole group in the state in force, on its host.
    pub fn hosted(&self) -> Option<&Hosted> {
        let s = self.core.state();
        let current = |h: &&Hosted| h.state == (s.epoch, s.group_state_number);
        self.hosted.as_ref().filter(|_| s.role == Role::Host).filter(current)
    }

    /// The whole group that the copy given last has, whose signatures the bus
    /// checked.
    pub(crate) fn taken(&self) -> Result<Hosted, Error> {
        self.check("read the copy of the group", whole(&self.core, GroupStateSource::Copy))
    }

    /// Asks the bus for the group of this host whenever another state of it is in
    /// force. The bus tells it from the first session on, and nothing asks before.
    fn learn_group(&mut self) -> Result<(), Error> {
        let s = self.core.state();
        let known = |h: &Hosted| h.state == (s.epoch, s.group_state_number);
        if s.role == Role::Host && !self.hosted.as_ref().is_some_and(known) {
            self.hosted = Some(self.check("read the group", whole(&self.core, GroupStateSource::Hosted))?);
        }
        Ok(())
    }

    /// Whether the bus wrote its copy of the group since the last call.
    pub(super) fn copied(&mut self) -> bool {
        core::mem::take(&mut self.copied)
    }

    /// The hash of the settings that belong to the group state this device has;
    /// zeros when they are the first ones, and in no group.
    pub fn settings_hash(&self) -> [u8; 32] {
        self.core.state().application_data_hash.as_bytes().try_into().unwrap_or_default()
    }

    /// Whether the group in force on this host has `device`.
    pub fn has(&self, device: DeviceId) -> bool {
        self.hosted().is_some_and(|h| h.devices.contains(&device))
    }

    /// What the ways of this device recognize the group by changed.
    pub fn recognizes(&mut self, by: &Shared) {
        self.parts.transport.recognizes(by);
    }

    /// The other devices there is a path to now.
    pub fn reached(&self) -> Vec<Path> {
        self.parts.transport.reached()
    }

    /// Whether it is known which connection to `device` stays
    /// ([`Transport::is_settled`]).
    pub fn is_settled(&self, device: &DeviceId) -> bool {
        self.parts.transport.is_settled(device)
    }

    /// The connection that carries what goes to `device`
    /// ([`Transport::connection`]).
    pub fn connection(&self, device: &DeviceId) -> Option<u64> {
        self.parts.transport.connection(device)
    }

    /// Ends the connections to a device that was removed, or whose key is copied
    /// ([`Transport::end`]).
    pub fn end(&mut self, device: DeviceId) {
        self.parts.transport.end(device);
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
        let first = kept.into_iter().flat_map(|k| k.line.iter().chain(&k.answer));
        let rest = kept.into_iter().flat_map(|k| &k.rest);
        let all = self.announced.iter().map(|(_, m)| m).chain(first).chain(rest);
        let all: Vec<Vec<u8>> = all.cloned().collect();
        let straight = self.straight();
        for m in all {
            // The next repetition is the answer to a failure.
            self.go(&straight, To::Device(device, None), &m);
        }
        self.leave_units();
    }

    /// `device` answered under the keys of both sessions, so it has what
    /// was kept for it.
    pub fn settled(&mut self, device: &DeviceId) {
        self.kept.remove(device);
    }

    /// Keeps a message of the bus itself for [`Node::repeat`].
    fn keep(&mut self, to: To, message: &[u8]) {
        let is = |k: MessageKind| is(message, k);
        // The device's own announcement, which it gets back, answers nothing.
        let announcement = is(MessageKind::SessionAnnouncement) || is(MessageKind::AddressedSessionAnnouncement);
        if let To::Device(d, _) = to
            && announcement
            && self.sends_back.take_if(|s| *s == d).is_some()
        {
            return;
        }
        match to {
            To::All if announces(message) => {
                // The same session is announced again with a new line when the
                // group changes. Its answers and its keys stay.
                let session = self.standing().boots;
                if self.announced.as_ref().is_none_or(|(of, _)| *of != session) {
                    // What brings a device into this group state belongs to its
                    // own session, for which the bus makes it once.
                    self.kept.retain(|_, k| k.line.is_some());
                    self.kept.values_mut().for_each(|k| (k.answer, k.rest) = (None, VecDeque::new()));
                }
                self.announced = Some((session, message.to_owned()));
            }
            To::Device(d, _)
                if is(MessageKind::AddressedSessionAnnouncement)
                    || is(MessageKind::AnnouncementWithLine)
                    || is(MessageKind::AnnouncementWithState) =>
            {
                let kept = self.kept.entry(d).or_default();
                // Another answer makes other keys; the packets go with them.
                // What is in the clear may come before the answer, which
                // waits for a key outside the bus.
                if kept.answer.as_deref() != Some(message) {
                    kept.answer = Some(message.to_owned());
                    kept.rest.retain(|m| !self::is(m, MessageKind::Packet));
                }
            }
            To::Device(d, _) if is(MessageKind::HostLine) => {
                self.kept.entry(d).or_default().line = Some(message.to_owned());
            }
            // What the layer above sends it repeats itself.
            To::Device(..) if is(MessageKind::Packet) && self.fed => {}
            To::Device(d, _) => self.kept.entry(d).or_default().later(message),
            To::Reply(a) => {
                self.notice.within(self.core.state().boot_count);
                self.notice.keep(a, message);
            }
            // Anything else is on its own.
            To::All => {}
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

    /// Asks `to` for something on `protocol`; the answer has at most `answer`
    /// packets. [`Happened::Answered`] names what this gives. The messages of the
    /// bus that carry it come back too, and with [`Way::Held`] they went nowhere.
    /// An error that [`Error::may_pass`] says to pass is one of this moment.
    pub fn ask(
        &mut self,
        now: u64,
        to: DeviceId,
        (protocol, answer): (u16, u32),
        body: &[u8],
        way: Way,
    ) -> Result<(ExchangeId, Vec<Vec<u8>>), Error> {
        self.catch(now, to, way, |library, core| {
            library.send_request(core, now, &reference(to), protocol, answer, body)
        })
    }

    /// Asks `to` what it is, in the words of the bus.
    pub fn describe(&mut self, now: u64, to: DeviceId) -> Result<(ExchangeId, Vec<Vec<u8>>), Error> {
        self.catch(now, to, Way::Now, |library, core| {
            library.request_description(core, now, &reference(to), DESCRIPTION, &[])
        })
    }

    /// Sends what `exchange` asks `to` for once more: the same request in a new
    /// transfer.
    pub fn again(&mut self, now: u64, to: DeviceId, exchange: ExchangeId, way: Way) -> Result<Vec<Vec<u8>>, Error> {
        let sent = self.catch(now, to, way, |library, core| library.repeat_request(core, now, exchange))?;
        Ok(sent.1)
    }

    /// Gives `exchange` to the bus, and catches the messages that come of it.
    fn catch<T>(
        &mut self,
        now: u64,
        to: DeviceId,
        way: Way,
        send: impl FnOnce(&mut ApplicationProtocols<'m>, &mut Core<'m>) -> Result<T, Refusal>,
    ) -> Result<(T, Vec<Vec<u8>>), Error> {
        self.pump(now)?;
        self.caught = Some(Caught { to, way, messages: Vec::new() });
        self.fed = true;
        let sent = send(&mut self.protocols, &mut self.core);
        let pumped = self.pump(now);
        let messages = self.caught.take().map(|c| c.messages).unwrap_or_default();
        pumped?;
        let sent = sent.map_err(|refusal| Error::Protocols { doing: "ask a device", refusal })?;
        Ok((sent, messages))
    }

    /// Nobody waits for the answer to `exchange` any longer.
    pub fn stop(&mut self, now: u64, exchange: ExchangeId) {
        // One that ended by itself is as good.
        let _ = self.protocols.stop_waiting(&mut self.core, now, exchange);
    }

    /// Answers a request with `body`. The next [`Node::drive`] sends it.
    pub fn reply(&mut self, now: u64, request: RequestHandle, body: &[u8]) {
        self.above("an answer", |library, core| library.send_response(core, now, request, body).map(drop));
    }

    /// Answers a request with an error. The other device gets `cause` in debug
    /// mode only, and nobody decides by it.
    pub fn fail(&mut self, now: u64, request: RequestHandle, code: ErrorCode, cause: &str) {
        self.above("an error", |library, core| library.send_error(core, now, request, code, cause));
    }

    /// Sends something of the layer above that nobody waits for here.
    fn above(
        &mut self,
        what: &str,
        send: impl FnOnce(&mut ApplicationProtocols<'m>, &mut Core<'m>) -> Result<(), Refusal>,
    ) {
        // What the bus itself has to say goes first, to be told from it.
        let own = self.transmit();
        let sent = send(&mut self.protocols, &mut self.core);
        let taken = own.and_then(|_| self.transmit_fed());
        if let Err(refusal) = sent {
            self.say(&format!("bus: {what} did not go: {refusal:?}"));
        }
        if let Err(e) = taken {
            // The next drive meets it too.
            self.say(&format!("{e}"));
        }
    }

    /// Gives out the packets of the layer above and of the library. They are not
    /// kept for [`Node::repeat`], where they would take the places of what the bus
    /// says once: whoever misses one asks again.
    pub(super) fn transmit_fed(&mut self) -> Result<bool, Error> {
        let fed = core::mem::replace(&mut self.fed, true);
        let sent = self.transmit();
        self.fed = fed;
        sent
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
    /// a message that comes or an answer is a reason to call sooner.
    pub fn drive(&mut self, now: u64) -> Result<Option<u64>, Error> {
        self.signed = false;
        if self.begin_again.is_some_and(|t| t <= now) {
            self.renew(now)?;
        }
        if self.finish.is_some_and(|t| t <= now) {
            self.finish_left(now)?;
        }
        self.at_door(now)?;
        self.mail(now);
        while self.happened.is_empty()
            && self.data.len() < data::TOGETHER
            && let Some((from, message)) = self.next_message(now)
        {
            if !self.passes(now, from, &message)? {
                continue;
            }
            match self.receive(now, &from, &message) {
                // A message the bus discards is normal on a network anybody
                // may write to; the log says why.
                Ok(()) => {
                    let packet = is(&message, MessageKind::Packet);
                    self.taken = Some((from, packet));
                    self.say_whose(now, &from, packet);
                }
                Err(Status::Discarded) => {
                    if self.joining.is_some() {
                        self.discarded(now, from);
                    }
                    self.keep_early(from, &message);
                    self.old_or_later();
                    self.notice_again(now, from, &message);
                }
                Err(s) => {
                    let e = Error::bus("take a message", s, self.core.last_error());
                    self.pump(now)?;
                    return Err(e);
                }
            }
            self.receive_again(now, from, message)?;
        }
        if self.happened.is_empty() {
            self.forget_guests();
        }
        if self.core.poll_deadline().ok().flatten().is_some_and(|d| d <= now) {
            let r = self.core.handle_timeout(now);
            self.check("do what is due", r)?;
        }
        self.pump(now)?;
        let answer = self.make_up(now)?;
        if self.finish.is_none() && self.left != Left::default() {
            self.finish_wait = self.finish_wait.saturating_mul(2).clamp(BEGIN_AGAIN_MS, UNBEGUN_MS);
            self.finish = Some(now.saturating_add(self.finish_wait));
        }
        let bus = self.core.poll_deadline();
        let bus = self.check("ask for the next deadline", bus)?;
        let again = self.again.0.front().map(|(at, ..)| *at);
        let due = bus.into_iter().chain(self.ways.due()).chain(self.begin_again).chain(answer);
        let early = self.has_early().then_some(now);
        Ok(due.chain(early).chain(again).chain(self.finish).chain(self.joining_due()).min())
    }

    fn receive(&mut self, now: u64, from: &Address, message: &[u8]) -> Result<(), Status> {
        (self.unwritten, self.sends_back) = (false, None);
        let length = u64::try_from(message.len()).unwrap_or(u64::MAX);
        self.core.receive(now, from, length, 0, message)?;
        self.notice.within(self.core.state().boot_count);
        self.notice.took(now, *from, message);
        Ok(())
    }

    /// Sees to an announcement that the bus just discarded, as its log says: one
    /// of an earlier session gets the later one back (format 7.3 of the bus), and
    /// one that says of a device more than this one knows is a reason to meet
    /// that device again. Anybody may have written it.
    fn old_or_later(&mut self) {
        let Some(l) = self.core.last_error() else { return };
        let of = |kind: MessageKind| l.message_kind == u32::from(kind.value());
        let bare = of(MessageKind::SessionAnnouncement);
        let device = DeviceId::from_reference(l.device.as_bytes());
        match l.rule {
            Rule::Session => self.sends_back = device,
            // Only a host announces itself without a line: it is one of another
            // epoch, or one that this device does not know as its host.
            Rule::Epoch | Rule::LineNotHeld if bare => self.happened.extend(device.map(Happened::Later)),
            _ => {}
        }
    }

    /// Does what follows from a message, and keeps it when its record could
    /// not be written.
    fn receive_again(&mut self, now: u64, from: Address, message: Vec<u8>) -> Result<(), Error> {
        self.pump(now)?;
        if self.unwritten
            && let Some(kind) = self.again.keep(now.saturating_add(BEGIN_AGAIN_MS), from, message)
        {
            self.say(&format!("a message of the kind {kind} is given up: too many wait for their records"));
        }
        Ok(())
    }

    /// Takes a message that a person gives, and not the network. When its
    /// record could not be written, the error says so, and it is taken again.
    pub(crate) fn take(&mut self, now: u64, doing: &'static str, message: &[u8]) -> Result<(), Error> {
        let taken = self.receive(now, &Address::EMPTY, message);
        self.check(doing, taken)?;
        self.receive_again(now, Address::EMPTY, message.to_vec())?;
        self.record_error.take().map_or(Ok(()), Err)
    }

    /// Has the bus write again what failed, and make the certificate of the
    /// group state that is missing. What fails anew is left again.
    fn finish_left(&mut self, now: u64) -> Result<(), Error> {
        self.finish = None;
        let left = core::mem::take(&mut self.left);
        if left.records {
            match self.core.handle_timeout(now) {
                Err(Status::Stopped) => {}
                r => self.check("write the records that failed", r)?,
            }
        }
        if left.certificate {
            match self.core.certify_group_state(now) {
                Ok(()) => {}
                // A session has to begin before.
                Err(Status::WrongState) => self.left.certificate = true,
                // It is no host any longer, or its group is closed.
                Err(s) => self.say(&format!("bus: no certificate of the group: {}", s.name())),
            }
        }
        Ok(())
    }

    /// The next message for the core: one whose record could not be written,
    /// when its time has come, or what the transport has.
    fn next_message(&mut self, now: u64) -> Option<(Address, Vec<u8>)> {
        match self.again.0.pop_front_if(|(at, ..)| *at <= now) {
            Some((_, from, message)) => {
                // Whatever fails now, it is still needed.
                self.failed.clear();
                Some((from, message))
            }
            None => match self.next_early().or_else(|| self.next_inside(now)) {
                None => match self.next_far() {
                    None if self.ways.first(now) => None,
                    None => self.parts.transport.receive(),
                    came => came,
                },
                came => came,
            },
        }
    }

    /// Ends the session there is, and begins one.
    fn renew(&mut self, now: u64) -> Result<(), Error> {
        (self.unbegun, self.unanswered, self.begin_again) = (false, false, None);
        if self.standing().role == Role::Stopped {
            return Ok(());
        }
        add_entropy(&mut self.core)?;
        self.begin(now)
    }

    /// Sees to a session that did not begin, and to an answer the device key
    /// did not sign, which only a new session makes up for. A new session
    /// that the key refuses to announce would cost the device all others, so
    /// one begins for an answer only while the key signs. Returns when to ask
    /// the key next.
    fn make_up(&mut self, now: u64) -> Result<Option<u64>, Error> {
        if !self.unbegun && !self.unanswered {
            return Ok(None);
        }
        let says = match &mut self.parts.key {
            DeviceKey::Outside(signer) => signer.signs(),
            DeviceKey::InRecords => None,
        };
        let back = self.locked && says == Some(true);
        self.locked = says == Some(false) || self.locked && !back;
        let lately = |(at, wait): &(u64, u64)| now < at.saturating_add(wait.saturating_mul(2));
        let wait = self.tried.filter(lately).map(|(_, wait)| wait);
        let longer = |wait: u64, most: u64| wait.saturating_mul(2).min(most);
        if self.unbegun {
            if self.begin_again.is_none() {
                // What was said in the session before says nothing any more.
                self.announced = None;
                self.kept.clear();
                let wait = wait.unwrap_or(BEGIN_AGAIN_MS).min(UNBEGUN_MS);
                let at = now.saturating_add(wait);
                (self.begin_again, self.tried) = (Some(at), Some((at, longer(wait, UNBEGUN_MS))));
            }
            if back {
                self.renew(now)?;
                self.pump(now)?;
            }
            return Ok(None);
        }
        let open = self.tried.map_or(now, |(at, wait)| at.saturating_add(wait));
        if open > now {
            return Ok(Some(open));
        }
        if says.unwrap_or(self.signed) {
            self.tried = Some((now, wait.map_or(BEGIN_AGAIN_MS, |w| longer(w, UNANSWERED_MS))));
            self.renew(now)?;
            self.pump(now)?;
        }
        Ok(None)
    }

    /// Tells the transport whose the message was that the core just took, a
    /// `packet` or another one, if it wants to know. A packet opens once and only with the
    /// keys of its session, so its sender sent it now.
    fn say_whose(&mut self, now: u64, from: &Address, packet: bool) {
        if !self.asks(from) {
            return;
        }
        let sent = |device: &DeviceId| self.core.peer_address(&device.0, 0).is_ok_and(|(a, _)| a == *from);
        let peers = (0..self.core.peer_count()).filter_map(|i| self.core.peer(i).ok());
        let device = peers
            .filter(|p| p.last_received == now)
            .filter_map(|p| DeviceId::from_reference(p.device.as_bytes()))
            .find(sent);
        let Some(d) = device else { return };
        let beside = self.parts.transport.reached().iter().find(|p| p.device == d).map(|p| p.proven);
        let new = self.whose(from, d, packet);
        if new && beside == Some(true) && !packet {
            // Only a packet proves the new one, and the two may have nothing to
            // say to each other for long.
            self.happened.push_back(Happened::Beside(d));
        }
        if new && beside == Some(false) {
            // What went out before may have gone to somebody else only, who
            // repeats what the device once said. Once for each connection:
            // the other end does the same, and two that answer everything
            // never end.
            self.repeat(d);
        }
    }

    /// Asks the core for everything it has, until it has nothing.
    fn pump(&mut self, now: u64) -> Result<(), Error> {
        loop {
            loop {
                let mut moved = self.store()?;
                moved |= self.transmit()?;
                moved |= self.sign()?;
                if !moved {
                    break;
                }
            }
            // The packets of the layer above go last, so that the messages of the
            // bus itself are told from them.
            let mut moved = self.events(now)?;
            self.protocols.advance(&mut self.core, now);
            moved |= self.transmit_fed()?;
            self.fed = false;
            moved |= self.protocol_events();
            // Once the bus has nothing more to say: the numbers begin anew with a
            // session, and one of the session before would shut out all of this one.
            if !moved && !self.forget_unfinished(now)? && !self.name_notice(now)? {
                break;
            }
        }
        self.leave_units();
        let session = self.standing().boots;
        if self.announced.as_ref().is_some_and(|(of, _)| *of == session) {
            self.notice.announced();
        }
        while let Some(l) = self.protocols.poll_log() {
            self.say(&format!("bus: {l}"));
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
            let Some(p) = polled.map_err(|s| Error::bus("take a record", s, None))? else {
                self.learn_group()?;
                return Ok(moved);
            };
            moved = true;
            if p.offset == 0 {
                whole = Zeroizing::new(Vec::with_capacity(usize::try_from(p.record_length).unwrap_or(0)));
            }
            whole.extend_from_slice(p.part);
            if u64::try_from(whole.len()).unwrap_or(u64::MAX) < p.record_length {
                continue;
            }
            let (id, secret, operation) = (p.store_id, p.secret, p.operation);
            let begins = p.record_kind == RecordKind::BootCountAndSeed;
            let name = match p.record_kind {
                RecordKind::GroupCopy => RecordName::GroupCopy,
                kind => RecordName::Bus { kind: kind.value(), index: p.record_index },
            };
            let certifies = p.record_kind == RecordKind::GroupStateCertificate;
            let asks = p.record_kind == RecordKind::AdmissionRequest;
            let done = match operation {
                StoreOperation::Write => self.parts.records.write(name, secret, &whole),
                StoreOperation::Delete => self.parts.records.delete(name),
            };
            self.copied |= done.is_ok() && operation == StoreOperation::Write && name == RecordName::GroupCopy;
            if done.is_ok() {
                self.finish_wait = 0;
                self.failed.retain(|f| *f != name);
            }
            if certifies && operation == StoreOperation::Write {
                self.left.certificate = done.is_err();
            } else if !begins {
                self.left.records |= done.is_err();
                self.left.deletion |= done.is_err() && operation == StoreOperation::Delete;
            }
            if asks {
                let failed = done.is_err() && operation == StoreOperation::Write;
                self.unsaved = failed.then(|| (name, secret, core::mem::take(&mut whole)));
                if failed {
                    self.request_unsaved();
                }
            }
            let confirmed = match done {
                Ok(()) => self.core.confirm_store(id, Status::Ok.value(), 0),
                Err(e) => {
                    let error = Error::Record { name, error: e };
                    self.say(&format!("{error}"));
                    self.record_error.get_or_insert(error);
                    self.unbegun |= begins;
                    if !begins && !self.failed.contains(&name) {
                        self.unwritten = true;
                        self.failed.push(name);
                    }
                    self.core.confirm_store(id, Status::StorageFailed.value(), e.code)
                }
            };
            self.check("confirm a record", confirmed)?;
        }
    }

    fn transmit(&mut self) -> Result<bool, Error> {
        let mut moved = false;
        let mut whole = Vec::new();
        let straight = self.straight();
        loop {
            let polled = self.core.poll_transmit();
            let Some(p) = polled.map_err(|s| Error::bus("take a message to send", s, None))? else {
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
                Destination::Application => {
                    self.made = Some(Zeroizing::new(whole.clone()));
                    continue;
                }
            };
            if to == To::All && self.tell_guests(&whole) {
                continue;
            }
            self.names(to, &whole);
            self.keep(to, &whole);
            if self.fed
                && is(&whole, MessageKind::Packet)
                && let Some(c) = self.caught.as_mut().filter(|c| matches!(to, To::Device(d, _) if d == c.to))
            {
                c.messages.push(whole.clone());
                if c.way == Way::Held {
                    continue;
                }
            }
            self.go(&straight, to, &whole);
        }
    }

    fn events(&mut self, now: u64) -> Result<bool, Error> {
        let mut moved = false;
        loop {
            let polled = self.core.poll_event();
            let Some((event, version)) = self.check("take an event", polled)? else { return Ok(moved) };
            moved = true;
            // The core lends it until its next call.
            let name = match event {
                BusEvent::PeerDisplayName { name, .. } => {
                    String::from_utf8_lossy(self.core.event_bytes(name)).into_owned()
                }
                _ => String::new(),
            };
            let payload = match event {
                BusEvent::PacketAccepted { payload, .. } => Zeroizing::new(self.core.event_bytes(payload).to_vec()),
                _ => Zeroizing::default(),
            };
            self.unfinished.event(now, &event);
            match self.protocols.handle_event(&mut self.core, now, &event, version) {
                // The library may have answered, or given the next packets of the
                // request that is caught: the bus takes 32 at a time.
                Handled::Taken => drop(self.transmit_fed()?),
                Handled::ForApplication => {
                    self.content_event(&event, payload);
                    self.event(now, event, name)?;
                }
            }
        }
    }

    fn event(&mut self, now: u64, event: BusEvent, name: String) -> Result<(), Error> {
        let id = |r: &KeyReference| DeviceId::from_reference(r.as_bytes());
        match event {
            BusEvent::Ready => self.happened.push_back(Happened::Ready),
            BusEvent::SessionStarted => {
                (self.unbegun, self.unanswered, self.begin_again) = (false, false, None);
                self.happened.push_back(Happened::Began);
            }
            BusEvent::PeerSessionStarted { device } => {
                let device = id(&device).filter(|d| self.session_of(*d).is_some_and(in_group));
                self.happened.extend(device.map(Happened::Session));
            }
            BusEvent::PeerDisplayName { device, .. } => {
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
            // The standing says it too, until the next start.
            BusEvent::UpdateUnavailable => {
                self.say(
                    "bus: the host no longer keeps the changes of the owner key that this device slept through; \
                     it waits for them",
                );
            }
            BusEvent::Bootstrapped { .. }
            | BusEvent::AdmissionRequestHeld { .. }
            | BusEvent::BootstrappingCodeClosed { .. }
            | BusEvent::ShortCodeWindowClosed { .. } => return self.joining_event(now, event),
            // The window it was in says how it ended.
            BusEvent::ShortCodeAttemptFailed { .. } => {}
            BusEvent::KeyRevocationChanged { device, revoked } => self.key_copied(&device, revoked),
            BusEvent::CopiedKeyEvidence { device } => self.key_copied(&device, true),
            BusEvent::ConflictingGroupState { epoch, group_state_number: state, .. } => {
                self.say(&format!(
                    "bus: the owner key signed two group states {epoch}.{state}: it is stolen, or its owner made a \
                     mistake; this device keeps the one it had"
                ));
                self.happened.push_back(Happened::Conflict(Edition { epoch, state }));
            }
            // The transfers were seen to before. The log of the bus says which key
            // it dropped, and the devices make another.
            BusEvent::TransferOpened { .. }
            | BusEvent::PacketAccepted { .. }
            | BusEvent::TransferEnded { .. }
            | BusEvent::TransferWritable { .. }
            | BusEvent::KeyDropped { .. } => {}
            // A later version of the bus may tell more than this device knows of.
            other => self.say(&format!("bus: an event of the kind {} means nothing here", other.kind())),
        }
        Ok(())
    }

    fn key_copied(&mut self, device: &KeyReference, copied: bool) {
        let Some(device) = DeviceId::from_reference(device.as_bytes()) else { return };
        self.say(&match copied {
            true => format!("bus: another device uses the key of {device:?} too: nothing goes to it or comes from it"),
            false => format!("bus: the host no longer says that the key of {device:?} is copied"),
        });
        self.happened.push_back(Happened::Copied(device, copied));
    }

    fn sign(&mut self) -> Result<bool, Error> {
        let mut moved = false;
        let mut nobody = Vec::new();
        while let Some(r) =
            self.core.poll_signature_request().map_err(|s| Error::bus("take a signature request", s, None))?
        {
            moved = true;
            let signer = match &mut self.parts.key {
                DeviceKey::Outside(s) if r.signing_key == SIGNING_KEY_DEVICE => {
                    if r.message_kind == MessageKind::SessionAnnouncement {
                        self.announcing = Some(r.request_id);
                    }
                    if r.message_kind == MessageKind::GroupStateCertificate {
                        self.certifying = Some(r.request_id);
                    }
                    Some(s)
                }
                _ => {
                    let owner = self.owners.iter_mut().find(|o| o.public_key() == r.public_key);
                    self.asked.extend(owner.as_ref().map(|_| r.request_id));
                    if owner.as_ref().is_some_and(|o| o.is_away()) {
                        self.away = Some((r.request_id, r.signed_content.to_vec()));
                    }
                    owner
                }
            };
            match signer {
                Some(s) => s.begin(r.request_id, r.purpose.to_str().unwrap_or(""), r.signed_content),
                None => nobody.push(r.request_id),
            }
        }
        for request in nobody {
            self.unsigned(request)?;
        }
        moved |= self.owners_signed()?;
        moved |= self.device_signed()?;
        Ok(moved)
    }

    /// Gives the bus what the keys of the group owner signed. The bus checks
    /// each signature before it uses it.
    fn owners_signed(&mut self) -> Result<bool, Error> {
        let mut moved = false;
        while let Some((request, signature)) = self.owners.iter_mut().find_map(|o| o.ready()) {
            moved = true;
            self.asked.retain(|r| *r != request);
            self.supply_owner(request, signature.as_deref())?;
        }
        Ok(moved)
    }

    fn supply_owner(&mut self, request: u32, signature: Option<&[u8]>) -> Result<(), Error> {
        match signature.map(|s| self.core.supply_signature(request, s)) {
            Some(Ok(())) => return Ok(()),
            Some(Err(s)) => {
                let e = Error::bus("give a signature of the owner key", s, self.core.last_error());
                self.say(&format!("bus: {}", e.details()));
            }
            None => {}
        }
        self.unsigned(request)
    }

    /// Tells the bus that a signature will not come: it undoes what it was
    /// for.
    fn unsigned(&mut self, request: u32) -> Result<(), Error> {
        self.unsigned = true;
        match self.core.cancel_signature_request(request) {
            // The group ended or got another host while the person thought, and
            // the change went with it. The bus does not say so.
            Err(Status::InvalidArgument) if self.core.last_error().is_some_and(|l| l.rule == Rule::None) => {
                self.say("bus: the change that waited for the owner key is gone already");
                Ok(())
            }
            cancelled => self.check("go without a signature", cancelled),
        }
    }

    /// Gives the bus what a device key outside signed.
    fn device_signed(&mut self) -> Result<bool, Error> {
        let DeviceKey::Outside(signer) = &mut self.parts.key else { return Ok(false) };
        let mut moved = false;
        let mut late = false;
        while let Some((request, signature)) = signer.ready() {
            moved = true;
            let whole = signature.as_ref().is_none_or(|s| s.len() == SUITE.lengths().device_signature);
            let r = match &signature {
                Some(s) => self.core.supply_signature(request, s),
                None => self.core.cancel_signature_request(request),
            };
            if r.is_ok() {
                self.signed = signature.is_some();
                self.locked &= self.signed;
            }
            match r {
                Ok(()) if signature.is_none() && self.announcing == Some(request) => self.unbegun = true,
                Ok(()) if signature.is_none() && self.certifying == Some(request) => self.left.certificate = true,
                Ok(()) if signature.is_none() => self.unanswered = true,
                Ok(()) => {}
                // The person took their time, and the session or the group it
                // was for is over. The bus does not say so.
                Err(Status::InvalidArgument)
                    if whole && self.core.last_error().is_some_and(|l| l.rule == Rule::None) =>
                {
                    late = true;
                }
                Err(s) => return Err(Error::bus("give a signature", s, self.core.last_error())),
            }
        }
        if late {
            self.say("bus: a signature of the device key came too late");
        }
        Ok(moved)
    }

    /// Takes what the library of the protocols has for this device.
    fn protocol_events(&mut self) -> bool {
        let mut moved = false;
        let mut told = Vec::new();
        while let Some(event) = self.protocols.poll_event() {
            moved = true;
            let id = |r: &KeyReference| DeviceId::from_reference(r.as_bytes());
            let happened = match event {
                ProtocolEvent::Request { request, device, protocol, exchange, body, .. } => id(&device).map(|from| {
                    let body = Zeroizing::new(body.to_vec());
                    Happened::Request { from, request, exchange, protocol, body }
                }),
                ProtocolEvent::ExchangeEnded { exchange, device, outcome, .. } => id(&device).map(|from| {
                    let answer = match outcome {
                        Outcome::Response(body) => Answer::Body(Zeroizing::new(body.to_vec())),
                        Outcome::Description(d) => {
                            let (what, os) = (d.kind.appearance.map_or(0, NonZeroU16::get), d.kind.os_name);
                            told.push(format!(
                                "bus: {from:?} says that it is {what:#06x}, its system {os:?} {:?}",
                                d.kind.os_version
                            ));
                            Answer::Version(d.texts.software_version.into())
                        }
                        Outcome::Error { code, diagnostic, .. } => Answer::Error { code, reason: diagnostic.into() },
                        _ => Answer::Nonsense,
                    };
                    Happened::Answered { from, exchange, answer }
                }),
                ProtocolEvent::Notification { device, body, .. } => {
                    id(&device).map(|from| Happened::Notice { from, body: Zeroizing::new(body.to_vec()) })
                }
                // No device says it without being asked.
                ProtocolEvent::Description { .. } => None,
            };
            self.happened.extend(happened);
        }
        told.iter().for_each(|line| self.say(line));
        moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same long answer over and over leaves the last two of itself and
    /// everything else; short packets and what is no packet are not counted so.
    #[test]
    fn a_device_that_asks_again_and_again_costs_two_answers() {
        let message = |kind: MessageKind, length: usize, n: usize| {
            let mut m = vec![0; length];
            (m[0], m[2]) = (1, kind.value());
            m[length - 1] = u8::try_from(n).unwrap();
            m
        };
        let packet = |length, n| message(MessageKind::Packet, length, n);
        assert!(is(&packet(40, 0), MessageKind::Packet));
        let other = [packet(LONG, 0), packet(LONG + 2, 0), message(MessageKind::OwnerKeyUpdate, LONG + 1, 0)];
        let mut kept = Kept::default();
        other.iter().for_each(|m| kept.later(m));
        (0..3 * MAX_KEPT).for_each(|n| kept.later(&packet(LONG + 1, n)));
        let last = [3 * MAX_KEPT - 2, 3 * MAX_KEPT - 1].map(|n| packet(LONG + 1, n));
        assert!(kept.rest.iter().eq(other.iter().chain(&last)));
        // The same packet once more is no other one.
        kept.later(&last[0]);
        assert_eq!(kept.rest.len(), other.len() + 2);
        (0..MAX_KEPT).for_each(|n| kept.later(&packet(LONG, n)));
        assert_eq!(kept.rest.len(), MAX_KEPT);
    }

    /// One more message than may wait: the oldest goes, and it is said which.
    #[test]
    fn the_oldest_message_is_given_up_when_too_many_wait() {
        let from = Address::new(&[1]).unwrap();
        let message = |n: usize| vec![0, 0, u8::try_from(n).unwrap()];
        let mut again = Again::default();
        for n in 0..MAX_AGAIN {
            assert_eq!(again.keep(0, from, message(n)), None);
        }
        assert_eq!(again.keep(0, from, message(MAX_AGAIN)), Some(0));
        let kept: Vec<Vec<u8>> = again.0.into_iter().map(|(_, _, m)| m).collect();
        assert_eq!(kept, (1..=MAX_AGAIN).map(message).collect::<Vec<_>>());
    }

    /// While the disk is full a device asks again and again, and gets the same answer.
    /// It waits once, and pushes nothing else out.
    #[test]
    fn a_message_that_comes_again_waits_once() {
        let (from, later) = (Address::new(&[1]).unwrap(), Address::new(&[2]).unwrap());
        let mut again = Again::default();
        assert_eq!(again.keep(0, from, vec![0, 0, 1]), None);
        for at in 1..100 {
            assert_eq!(again.keep(at, later, vec![0, 0, 2]), None);
        }
        assert_eq!(again.0, [(0, from, vec![0, 0, 1]), (99, later, vec![0, 0, 2])]);
    }
}
