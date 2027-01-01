// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The memory the bus works in: it allocates nothing itself and says from
//! its limits how much it needs. The memory lives as long as the core that
//! borrows it, and the core erases it when it ends.

use alloc::string::String;
use alloc::vec::Vec;

use cpb::codec::{CipherSuite, Number};
use cpb::device::bootstrap_admission::RequestSlot;
use cpb::device::bootstrap_codes::CodeSlot;
use cpb::device::bootstrap_exchange::ExchangeSlot;
use cpb::device::config::{Config, Limits};
use cpb::device::copied::CopiedSlot;
use cpb::device::events::EventSlot;
use cpb::device::log::LogRecord;
use cpb::device::names::{GroupStateSource, KeyLocation};
use cpb::device::peers::{AddressSlot, PeerSlot};
use cpb::device::store::StoreSlot;
use cpb::device::taken_sessions::TakenSessionSlot;
use cpb::device::transfers::{QueueSlot, TransferSlot};
use cpb::device::{Core, Tables};
use cpb::status::Status;
use cpb_application_protocols as protocols;
use cpb_application_protocols::{
    ApplicationProtocols, DescriptionTexts, MAX_DESCRIPTION_TEXT_LENGTH, MAX_OS_NAME_LENGTH, MAX_OS_VERSION_LENGTH,
};

use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::bus::limits::{COMMANDS, MESSAGE, STATE, WINDOW};
use crate::bus::mark::DeviceKind;
use crate::bus::member::About;
use crate::bus::message::ONCE;
use crate::bus::records::{RecordName, Stored};
use crate::bus::settings::Settings;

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

/// How many devices the group has that `records` are of, as its settings say,
/// 0 when none do: a new device has none, and the bus says what is wrong with a
/// record that does not read. The settings of a change that is not in force yet
/// count too.
pub fn devices(records: &[Stored]) -> u32 {
    let settings = [RecordName::Settings, RecordName::NextSettings];
    let of = records.iter().filter(|(name, _)| settings.contains(name));
    of.filter_map(|(_, bytes)| Settings::restore(bytes).ok()).map(|s| s.devices).max().unwrap_or(0)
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
    /// The hash of the settings that belong to it ([`Settings::hash`]
    /// (super::settings::Settings::hash)); zeros when it has none.
    pub settings: [u8; 32],
}

impl Hosted {
    /// The name the group owner gave `device`.
    pub fn name(&self, device: DeviceId) -> Option<&String> {
        self.devices.iter().zip(&self.names).find(|(d, _)| **d == device).map(|(_, name)| name)
    }
}

/// A number of the bus, which counts from 1, where CBB writes 0 for none.
pub(crate) fn value(number: Option<Number>) -> u32 {
    number.map_or(0, Number::get)
}

/// The whole group that `source` has, as the bus tells it. It tells nothing of a
/// group before the first session: the records are not checked until then.
pub(crate) fn whole(core: &Core<'_>, source: GroupStateSource) -> Result<Hosted, Status> {
    let g = core.whole_group_state(source)?;
    let settings = g.application_data_hash.as_bytes().try_into().map_err(|_| Status::Internal)?;
    let mut all = Hosted { state: (g.epoch, value(g.group_state_number)), settings, ..Hosted::default() };
    for place in 0..g.line_count {
        let line = core.whole_group_state_line(source, place)?;
        all.devices.push(DeviceId::from_reference(line.device.as_bytes()).ok_or(Status::Internal)?);
        all.names.push(String::from_utf8_lossy(line.display_name).into_owned());
        if line.is_host {
            all.host = place.into();
        }
    }
    Ok(all)
}

/// Packet numbers a core remembers per transfer: whatever of a message or a
/// content is on its way at once fits, so that its packets may come in any order.
const RECEIVE_WINDOW: u32 = WINDOW;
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
/// of the host takes one.
pub(crate) const KEPT_EPOCHS: u32 = 16;
/// Groups of earlier epochs that the host remembers besides those that the
/// [`KEPT_EPOCHS`] updates name. To a device that missed no more changes of the
/// owner key than both together it still says that it cannot bring it along;
/// one that missed more hears nothing.
const TOLD_EPOCHS: u32 = 64;
/// Copied keys a core keeps the evidence of.
const COPIED_KEYS: u32 = 4;

/// What the application protocols of a device have room for in a group of
/// `devices`. The bus passes over what must not be done twice of a device that it
/// has no place to remember, so there is one for every device.
///
/// The longest messages take the most of it: 128 KiB for each exchange that this
/// device begins and for each message that comes, and the bus writes to all of it
/// at the start, so a small group gets fewer of them. [`COMMANDS`] may wait for a
/// person, and copies need places beside them; what finds none waits a moment.
fn protocols_of(devices: u32) -> protocols::Limits {
    let devices = usize::try_from(devices).unwrap_or(usize::MAX);
    protocols::Limits {
        max_exchanges: (devices / 2).clamp(COMMANDS + 4, 16),
        longest_request_sent: MESSAGE,
        max_outgoing_messages: 48,
        longest_message_sent: STATE,
        max_incoming_messages: devices.clamp(2 * COMMANDS, 24),
        longest_message_taken: MESSAGE,
        max_messages_per_sender: 12,
        max_request_records: 256,
        max_request_sources: devices.saturating_mul(ONCE),
        max_remembered_transfers: 0,
        max_protocols: 8,
        max_exceptions: 0,
        max_log_records: 32,
    }
}

/// What the core of a device is made with.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    config: Config,
}

impl Plan {
    /// The plan for `room`, with the device key in the records or outside.
    /// A transfer of a protocol CBB does not set a limit for is refused.
    pub fn new(room: Room, key: KeyLocation) -> Result<Plan, Error> {
        let mut limits = Limits::default();
        limits.max_peers = room.devices;
        limits.max_open_transfers = room.transfers;
        limits.max_queued_packets = room.packets;
        limits.receive_window = RECEIVE_WINDOW;
        limits.max_hosted_members = if room.host { room.devices } else { 0 };
        limits.max_copied_keys = COPIED_KEYS;
        limits.max_message_part = MESSAGE_PART;
        limits.max_queued_outputs = QUEUED_OUTPUTS;
        limits.max_log_records = LOG_RECORDS;
        limits.max_addresses_per_peer = ADDRESSES;
        // A device that may become the host keeps them before it is.
        limits.kept_owner_key_updates = if room.host { KEPT_EPOCHS } else { 0 };
        limits.max_hosted_epochs = if room.host { TOLD_EPOCHS } else { 0 };
        // One new device at a time; the second place is of one that was
        // refused, until its record is gone.
        limits.max_admission_requests = if room.host { 2 } else { 0 };
        limits.max_bootstrapping_codes = if room.host { 1 } else { 0 };
        Config::new(&[SUITE], limits, key, 0)
            .map(|config| Plan { config })
            .map_err(|f| Error::failure("configure the bus", &f))
    }
}

/// The memory of one core. It serves one alone: the names of the application
/// protocols, which lie in it, live as long.
pub struct Memory<'m> {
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
    protocols: ProtocolMemory<'m>,
    /// What the bus tells who asks what this device is.
    described: Described,
}

/// What a device says of itself in the words of the bus. It is for people:
/// nobody gives a device a right for it.
#[derive(Default)]
struct Described {
    version: String,
    kind: DeviceKind,
    os: String,
    os_version: String,
}

/// The start of `text` that has at most `most` bytes.
fn start(text: &str, most: usize) -> String {
    text.get(..text.floor_char_boundary(most)).unwrap_or_default().into()
}

/// The memory of the application protocols.
struct ProtocolMemory<'m> {
    exchanges: Vec<Option<protocols::Exchange>>,
    outgoing: Vec<Option<protocols::Outgoing>>,
    incoming: Vec<Option<protocols::Incoming>>,
    records: Vec<Option<protocols::RequestRecord>>,
    sources: Vec<Option<protocols::Source>>,
    transfers: Vec<Option<protocols::IncomingTransfer>>,
    protocols: Vec<Option<protocols::ProtocolDefinition<'m>>>,
    exceptions: Vec<Option<protocols::Exception>>,
    log: Vec<Option<protocols::LogRecord>>,
    requests: Vec<u8>,
    outgoing_messages: Vec<u8>,
    incoming_messages: Vec<u8>,
    windows: Vec<u8>,
}

impl ProtocolMemory<'_> {
    fn new(limits: protocols::Limits, transfers: u32) -> Option<Self> {
        let p = limits.plan(transfers, RECEIVE_WINDOW)?;
        Some(ProtocolMemory {
            exchanges: slots(p.exchanges),
            outgoing: slots(p.outgoing),
            incoming: slots(p.incoming),
            records: slots(p.records),
            sources: slots(p.sources),
            transfers: slots(p.transfers),
            protocols: slots(p.protocols),
            exceptions: slots(p.exceptions),
            log: slots(p.log),
            requests: alloc::vec![0; p.request_bytes],
            outgoing_messages: alloc::vec![0; p.outgoing_bytes],
            incoming_messages: alloc::vec![0; p.incoming_bytes],
            windows: alloc::vec![0; p.window_bytes],
        })
    }

    fn size(&self) -> usize {
        [
            size_of_val(self.exchanges.as_slice()),
            size_of_val(self.outgoing.as_slice()),
            size_of_val(self.incoming.as_slice()),
            size_of_val(self.records.as_slice()),
            size_of_val(self.sources.as_slice()),
            size_of_val(self.transfers.as_slice()),
            size_of_val(self.protocols.as_slice()),
            size_of_val(self.exceptions.as_slice()),
            size_of_val(self.log.as_slice()),
            self.requests.len(),
            self.outgoing_messages.len(),
            self.incoming_messages.len(),
            self.windows.len(),
        ]
        .into_iter()
        .fold(0, usize::saturating_add)
    }
}

fn slots<T: Default>(n: usize) -> Vec<T> {
    core::iter::repeat_with(T::default).take(n).collect()
}

impl<'m> Memory<'m> {
    /// Memory for a core of `plan`.
    pub fn new(plan: Plan) -> Result<Memory<'m>, Error> {
        let p = plan.config.plan().map_err(|f| Error::failure("size the bus's memory", &f))?;
        let bytes = p.areas.total().map_err(|f| Error::failure("size the bus's memory", &f))?;
        let room = plan.config.limits();
        let protocols = ProtocolMemory::new(protocols_of(room.max_peers), room.max_open_transfers)
            .ok_or(Error::Broken("memory/protocols"))?;
        Ok(Memory {
            protocols,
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
            described: Described::default(),
        })
    }

    /// What the device says of itself.
    pub(crate) fn says(&mut self, about: &About) {
        // The bus takes the name as `ID` in the file os-release has it.
        let named = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | '-');
        let os: String = about.os.to_ascii_lowercase().chars().filter(|c| named(*c)).collect();
        self.described = Described {
            version: start(&about.version, MAX_DESCRIPTION_TEXT_LENGTH),
            kind: about.says().kind,
            os: start(&os, MAX_OS_NAME_LENGTH),
            os_version: start(&about.os_version, MAX_OS_VERSION_LENGTH),
        };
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
        .fold(self.bytes.len().saturating_add(self.protocols.size()), usize::saturating_add)
    }

    /// The transfers it holds at once.
    pub(crate) fn places(&self) -> usize {
        self.transfers.len()
    }

    /// A new core in this memory, and the application protocols above it.
    pub(crate) fn core(&'m mut self) -> Result<(Core<'m>, ApplicationProtocols<'m>), Error> {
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
        let core = Core::new(self.plan.config, tables).map_err(|f| Error::failure("make the bus's core", &f))?;
        let p = &mut self.protocols;
        let tables = protocols::Tables {
            exchanges: &mut p.exchanges,
            outgoing: &mut p.outgoing,
            incoming: &mut p.incoming,
            records: &mut p.records,
            sources: &mut p.sources,
            transfers: &mut p.transfers,
            protocols: &mut p.protocols,
            exceptions: &mut p.exceptions,
            log: &mut p.log,
            requests: &mut p.requests,
            outgoing_messages: &mut p.outgoing_messages,
            incoming_messages: &mut p.incoming_messages,
            windows: &mut p.windows,
        };
        let limits = protocols_of(self.plan.config.limits().max_peers);
        let refused = |refusal| Error::Protocols { doing: "make the application protocols", refusal };
        let mut protocols = ApplicationProtocols::new(limits, tables, &core).map_err(refused)?;
        let d = &self.described;
        let texts = DescriptionTexts { manufacturer: "", model: "", software_version: &d.version };
        protocols.set_description_texts(texts).map_err(refused)?;
        let kind = protocols::DeviceKind { appearance: d.kind.appearance(), os_name: &d.os, os_version: &d.os_version };
        protocols.set_device_kind(kind).map_err(refused)?;
        Ok((core, protocols))
    }
}
