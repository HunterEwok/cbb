// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The memory the bus works in: it allocates nothing itself and says from
//! its limits how much it needs. The memory lives as long as the core that
//! borrows it, and the core erases it when it ends.

use alloc::string::String;
use alloc::vec::Vec;

use cpb::codec::{CipherSuite, Element as _, FullGroupState, GroupCopy, Reader, RefHashInput, RefHashValue, label};
use cpb::crypto::schedule::ref_hash;
use cpb::crypto::suite_crypto;
use cpb::device::bootstrap_admission::RequestSlot;
use cpb::device::bootstrap_codes::CodeSlot;
use cpb::device::bootstrap_exchange::ExchangeSlot;
use cpb::device::config::{Config, Limits};
use cpb::device::copied::CopiedSlot;
use cpb::device::events::EventSlot;
use cpb::device::group::decode_group_state;
use cpb::device::host::decode_full_group_state;
use cpb::device::log::LogRecord;
use cpb::device::names::{KeyLocation, RecordKind};
use cpb::device::peers::{AddressSlot, PeerSlot};
use cpb::device::store::StoreSlot;
use cpb::device::taken_sessions::TakenSessionSlot;
use cpb::device::transfers::{QueueSlot, TransferSlot};
use cpb::device::{Core, Tables};

use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::bus::records::{RecordName, Stored};

/// The one cipher suite of CBB: ML-DSA-65 for the devices, ML-DSA-87 for the
/// group owner, X-Wing, ChaCha20-Poly1305 and SHA-256.
pub const SUITE: CipherSuite = CipherSuite::MlDsa65MlDsa87XWingChaCha20Poly1305Sha256;

/// The devices of the group a core has room for, and its transfers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Room {
    /// The most devices of the group.
    pub devices: u32,
    /// Transfers open at once, sent and received together.
    pub transfers: u32,
    /// Outgoing data packets waiting for the transport.
    pub packets: u32,
    /// Whether this device may be the host, which holds the whole group
    /// state.
    pub host: bool,
}

impl Room {
    /// Room for the group of a phone or a computer that starts with
    /// `records`, and for as many devices more.
    pub fn of(records: &[Stored]) -> Room {
        Room::for_devices(devices(records))
    }

    /// Room for a group of `devices` on a phone or a computer, and for as many
    /// more.
    pub(crate) const fn for_devices(devices: u32) -> Room {
        let twice = devices.saturating_mul(2);
        Room::group(if twice < LEAST {
            LEAST
        } else if twice > MOST {
            MOST
        } else {
            twice
        })
    }

    /// Room for a group of `devices` on a phone or a computer: four
    /// transfers for each device met at once, 64 at most.
    pub const fn group(devices: u32) -> Room {
        let transfers = devices.saturating_mul(4);
        Room { devices, transfers: if transfers > 64 { 64 } else { transfers }, packets: 32, host: true }
    }
}

/// The least devices a phone or a computer has room for, so that a small group
/// grows without a new start.
const LEAST: u32 = 16;
/// The most devices of a group of the bus.
const MOST: u32 = 65_535;

/// The devices of the group whose state `records` hold, 0 when none of them
/// does: a new device has none, and the bus says what is wrong with one that
/// does not read.
pub fn devices(records: &[Stored]) -> u32 {
    let Ok(Plan { config, .. }) = Plan::new(Room::group(LEAST), KeyLocation::InLibrary) else { return 0 };
    let count = |(name, bytes): &Stored| {
        let RecordName::Bus { kind, .. } = name else { return None };
        // The host holds the whole group, a member its state alone.
        if *kind == RecordKind::FullGroupState.value() {
            decode_full_group_state(bytes, &config).ok().map(|(_, full, _)| full.group_state.line_count)
        } else if *kind == RecordKind::GroupState.value() {
            decode_group_state(bytes, &config).ok().map(|r| r.state.line_count)
        } else {
            None
        }
    };
    records.iter().filter_map(count).max().unwrap_or(0).into()
}

/// The start of the hash by which the group of a device with these `records`
/// names its next owner key ([`crate::bus::group::Recovery::mark`]).
pub(crate) fn next_owner(records: &[Stored]) -> Option<[u8; 16]> {
    let Plan { config, .. } = Plan::new(Room::group(LEAST), KeyLocation::InLibrary).ok()?;
    let start = |(name, bytes): &Stored| {
        let RecordName::Bus { kind, .. } = name else { return None };
        let group = if *kind == RecordKind::FullGroupState.value() {
            decode_full_group_state(bytes, &config).ok()?.1.group_state.group
        } else if *kind == RecordKind::GroupState.value() {
            decode_group_state(bytes, &config).ok()?.state.group
        } else {
            return None;
        };
        group.next_owner_key_hash.first_chunk().copied()
    };
    records.iter().find_map(start)
}

/// The devices of a group in one of its states.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hosted {
    /// The epoch and the number of the state.
    pub state: (u16, u32),
    /// Its devices, the host among them.
    pub devices: Vec<DeviceId>,
    /// The name the group owner gave each of them.
    pub names: Vec<String>,
    /// The place of the host among them.
    pub host: usize,
}

/// The group a host has, from the record of its whole state; None for any
/// other record.
pub(crate) fn hosted(name: RecordName, bytes: &[u8]) -> Option<Hosted> {
    if name != (RecordName::Bus { kind: RecordKind::FullGroupState.value(), index: 0 }) {
        return None;
    }
    let Plan { config, .. } = Plan::new(Room::group(LEAST), KeyLocation::InLibrary).ok()?;
    let (suite, full, _) = decode_full_group_state(bytes, &config).ok()?;
    listed(suite, &full)
}

/// The group in a copy of it, whose signatures nobody checked here; None when
/// it does not read.
pub(crate) fn copied(copy: &[u8]) -> Option<Hosted> {
    let copy = GroupCopy::read(&mut Reader::new(copy), SUITE).ok()?;
    listed(copy.cipher_suite, &copy.full_group_state)
}

/// The owner key of the group in a copy of it, and those that others took the
/// place of on the way there; None when it does not read.
pub(crate) fn owners(copy: &[u8]) -> Option<(Vec<u8>, Vec<Vec<u8>>)> {
    let copy = GroupCopy::read(&mut Reader::new(copy), SUITE).ok()?;
    let past = copy.owner_key_updates.iter().map(|u| Some(u.ok()?.group.owner_key.to_vec())).collect::<Option<_>>()?;
    Some((copy.full_group_state.group_state.group.owner_key.to_vec(), past))
}

fn listed(suite: CipherSuite, full: &FullGroupState<'_>) -> Option<Hosted> {
    let crypto = suite_crypto(suite)?;
    let id = |key: &[u8]| {
        let mut id = [0; 32];
        let input = RefHashInput { label: label::KEY_REFERENCE, value: RefHashValue::Bytes(key) };
        ref_hash(crypto, &input, &mut id).ok()?;
        Some(DeviceId(id))
    };
    let devices = full.lines.iter().map(|l| id(l.ok()?.member_key)).collect::<Option<_>>()?;
    let name = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    let names = full.display_names.member_names.iter().map(|n| Some(name(n.ok()?.name.0))).collect::<Option<_>>()?;
    let state = (full.group_state.group.epoch, full.group_state.group_state_number);
    Some(Hosted { state, devices, names, host: full.group_state.host.into() })
}

/// Packet numbers a core remembers per transfer: a message of any protocol
/// CBB receives whole fits, so that its packets may come in any order.
const RECEIVE_WINDOW: u32 = 256;
/// Events and records waiting at once.
const QUEUED_OUTPUTS: u32 = 32;
/// Log records kept between two polls.
const LOG_RECORDS: u32 = 64;
/// The longest part of a message or record the core lends at once.
const MESSAGE_PART: u32 = 4096;
/// The transport addresses a core remembers of a device.
const ADDRESSES: u32 = 4;
/// Changes of the group's owner key after which its host still brings along a
/// device that slept through them; one that missed more joins again. A move
/// of the host takes two.
pub(crate) const KEPT_EPOCHS: u32 = 16;
/// Changes of the owner key after which the host still tells such a device
/// that it cannot bring it along. One that missed more hears nothing.
const TOLD_EPOCHS: u32 = 64;
/// Copied keys a core keeps the evidence of.
const COPIED_KEYS: u32 = 4;

/// What the core of a device is made with.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    config: Config,
}

impl Plan {
    /// The plan for `room`, with the device key in the records or outside.
    /// A transfer of a protocol CBB does not set a limit for is refused.
    pub fn new(room: Room, key: KeyLocation) -> Result<Plan, Error> {
        let limits = Limits {
            max_peers: room.devices,
            max_open_transfers: room.transfers,
            max_queued_packets: room.packets,
            receive_window: RECEIVE_WINDOW,
            max_hosted_members: if room.host { room.devices } else { 0 },
            max_copied_keys: COPIED_KEYS,
            max_message_part: MESSAGE_PART,
            max_queued_outputs: QUEUED_OUTPUTS,
            max_log_records: LOG_RECORDS,
            max_addresses_per_peer: ADDRESSES,
            // A device that may become the host keeps them before it is.
            kept_owner_key_updates: if room.host { KEPT_EPOCHS } else { 0 },
            max_hosted_epochs: if room.host { TOLD_EPOCHS } else { 0 },
            // One new device at a time; the second place is of one that was
            // refused, until its record is gone.
            max_admission_requests: if room.host { 2 } else { 0 },
            max_bootstrapping_codes: if room.host { 1 } else { 0 },
        };
        Config::new(&[SUITE], limits, key, 0)
            .map(|config| Plan { config })
            .map_err(|f| Error::failure("configure the bus", &f))
    }
}

/// The memory of one core.
pub struct Memory {
    plan: Plan,
    store: Vec<StoreSlot>,
    events: Vec<EventSlot>,
    log: Vec<LogRecord>,
    peers: Vec<PeerSlot>,
    addresses: Vec<AddressSlot>,
    copied: Vec<CopiedSlot>,
    taken_sessions: Vec<TakenSessionSlot>,
    codes: Vec<CodeSlot>,
    exchanges: Vec<ExchangeSlot>,
    requests: Vec<RequestSlot>,
    transfers: Vec<TransferSlot>,
    queue: Vec<QueueSlot>,
    bytes: Vec<u8>,
}

fn slots<T: Default>(n: usize) -> Vec<T> {
    core::iter::repeat_with(T::default).take(n).collect()
}

impl Memory {
    /// Memory for a core of `plan`.
    pub fn new(plan: Plan) -> Result<Memory, Error> {
        let p = plan.config.plan().map_err(|f| Error::failure("size the bus's memory", &f))?;
        let bytes = p.areas.total().map_err(|f| Error::failure("size the bus's memory", &f))?;
        Ok(Memory {
            plan,
            store: slots(p.store_slots),
            events: slots(p.event_slots),
            log: slots(p.log_slots),
            peers: slots(p.peer_slots),
            addresses: slots(p.address_slots),
            copied: slots(p.copied_slots),
            taken_sessions: slots(p.taken_session_slots),
            codes: slots(p.code_slots),
            exchanges: slots(p.exchange_slots),
            requests: slots(p.request_slots),
            transfers: slots(p.transfer_slots),
            queue: slots(p.queue_slots),
            bytes: alloc::vec![0; bytes],
        })
    }

    /// How many bytes it takes.
    pub fn size(&self) -> usize {
        [
            size_of_val(self.store.as_slice()),
            size_of_val(self.events.as_slice()),
            size_of_val(self.log.as_slice()),
            size_of_val(self.peers.as_slice()),
            size_of_val(self.addresses.as_slice()),
            size_of_val(self.copied.as_slice()),
            size_of_val(self.taken_sessions.as_slice()),
            size_of_val(self.codes.as_slice()),
            size_of_val(self.exchanges.as_slice()),
            size_of_val(self.requests.as_slice()),
            size_of_val(self.transfers.as_slice()),
            size_of_val(self.queue.as_slice()),
        ]
        .into_iter()
        .fold(self.bytes.len(), usize::saturating_add)
    }

    /// A new core in this memory.
    pub(crate) fn core(&mut self) -> Result<Core<'_>, Error> {
        let tables = Tables {
            store: &mut self.store,
            events: &mut self.events,
            log: &mut self.log,
            peers: &mut self.peers,
            addresses: &mut self.addresses,
            copied: &mut self.copied,
            taken_sessions: &mut self.taken_sessions,
            codes: &mut self.codes,
            exchanges: &mut self.exchanges,
            requests: &mut self.requests,
            transfers: &mut self.transfers,
            queue: &mut self.queue,
            bytes: &mut self.bytes,
        };
        Core::new(self.plan.config, tables).map_err(|f| Error::failure("make the bus's core", &f))
    }
}
