// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A group of four devices on the real bus, on a network and a clock of the
//! test (testdata/bus/README.md).

use std::sync::{Arc, Mutex};

use cbb_core::bus::DeviceId;
use cbb_core::bus::clip::Times;
use cbb_core::bus::error::Error;
use cbb_core::bus::local::{self, Number, Time};
use cbb_core::bus::member::{About, Event, Member};
use cbb_core::bus::memory::{Room, SUITE};
use cbb_core::bus::message::Id;
use cbb_core::bus::message::LocalSecret;
use cbb_core::bus::node::{DeviceKey, Diagnostics, Parts, Signer};
use cbb_core::bus::recognition::{Secret, return_key};
use cbb_core::bus::records::{MemoryRecords, RecordName, Records};
use cbb_core::bus::transport::{Network, To, Transport};
use cpb::codec::{
    Element as Encoded, EncodeError, Group as Epoch, GroupClosure, NextOwnerKey, OWN_MINOR_VERSION, OwnerKeyUpdate,
    Place, RefHashInput, RefHashValue, Sink, label,
};
use cpb::crypto::schedule::ref_hash;
use cpb::crypto::{Signer as Whose, suite_crypto};
use cpb::device::config::{Config, Limits};
use cpb::device::names::{KeyLocation, RecordKind, StoreOperation};
use cpb::device::{Core, Tables};
use cpb::signed::sign_signed;
use zeroize::Zeroizing;

const FILE: &[u8] = include_bytes!("../../../testdata/bus/group-of-four.bin");

pub const HOST: usize = 0;
pub const ONE: usize = 1;
pub const TWO: usize = 2;
pub const OUTSIDE: usize = 3;

const RECORD: u8 = 1;
/// The kinds of records that are secret (cpb_record_kind).
const SECRET_KINDS: [u32; 2] = [1, 2];
/// The byte the key of the device held outside is made from.
const OUTSIDE_KEY: u8 = 0x44;

struct Entry {
    device: usize,
    what: u8,
    kind: u32,
    index: u32,
    bytes: &'static [u8],
}

fn entries() -> Vec<Entry> {
    let mut all = Vec::new();
    let mut rest = FILE;
    while !rest.is_empty() {
        let (head, after) = rest.split_at(12);
        let number = |at: usize| u32::from_be_bytes(head[at..at + 4].try_into().unwrap());
        let (bytes, after) = after.split_at(number(8) as usize);
        let kind = u32::from(u16::from_be_bytes([head[2], head[3]]));
        all.push(Entry { device: head[0].into(), what: head[1], kind, index: number(4), bytes });
        rest = after;
    }
    all
}

/// A device key held outside: signs as a secure element would, from the
/// seed the test group was made with.
struct Element {
    private: Vec<u8>,
    public: Vec<u8>,
    ready: Vec<(u32, Option<Vec<u8>>)>,
}

impl Element {
    fn new(public: &[u8]) -> Element {
        let crypto = suite_crypto(SUITE).unwrap();
        let lengths = crypto.private_lengths().signature(Whose::Device);
        let (mut private, mut made) = (vec![0; lengths.private_key], vec![0; public.len()]);
        crypto
            .signature_key_pair(Whose::Device, &vec![OUTSIDE_KEY; lengths.candidate], &mut private, &mut made)
            .unwrap();
        assert_eq!(made, public, "the key of the test group");
        Element { private, public: made, ready: Vec::new() }
    }
}

impl Signer for Element {
    fn public_key(&self) -> &[u8] {
        &self.public
    }

    fn begin(&mut self, request: u32, purpose: &'static str, content: &[u8]) {
        assert!(!purpose.is_empty());
        let crypto = suite_crypto(SUITE).unwrap();
        let randomness = vec![7; crypto.private_lengths().signature(Whose::Device).randomness];
        let mut signature = vec![0; SUITE.lengths().device_signature];
        crypto.sign(Whose::Device, &self.private, &[content], &randomness, &mut signature).unwrap();
        self.ready.push((request, Some(signature)));
    }

    fn ready(&mut self) -> Option<(u32, Option<Vec<u8>>)> {
        self.ready.pop()
    }
}

/// The epoch of the group.
pub const EPOCH: u16 = 2;

/// The group owner's keys, made as the bus's own tests make them: another
/// one in every epoch, each naming the next.
struct Owner {
    private: Vec<u8>,
    public: Vec<u8>,
}

struct Written(Vec<u8>);

impl Sink for Written {
    fn put(&mut self, bytes: &[u8], _: Place) -> Result<(), EncodeError> {
        self.0.extend_from_slice(bytes);
        Ok(())
    }
}

impl Owner {
    fn of(epoch: u16) -> Owner {
        let crypto = suite_crypto(SUITE).unwrap();
        let lengths = crypto.private_lengths().signature(Whose::Owner);
        let mut candidate = vec![1; lengths.candidate];
        for (byte, epoch) in candidate[1..3].iter_mut().zip((epoch - EPOCH).to_be_bytes()) {
            *byte ^= epoch;
        }
        let (mut private, mut public) = (vec![0; lengths.private_key], vec![0; SUITE.lengths().owner_key]);
        crypto.signature_key_pair(Whose::Owner, &candidate, &mut private, &mut public).unwrap();
        Owner { private, public }
    }

    fn revealed(&self) -> NextOwnerKey<'_> {
        NextOwnerKey { cipher_suite: SUITE, owner_key: &self.public }
    }

    /// The hash by which the epoch before names this key.
    fn named(&self) -> [u8; 32] {
        let mut key = Written(Vec::new());
        Encoded::write(&self.revealed(), SUITE, &mut key).unwrap();
        let input = RefHashInput { label: label::NEXT_OWNER_KEY, value: RefHashValue::Bytes(&key.0) };
        let mut hash = [0; 32];
        ref_hash(suite_crypto(SUITE).unwrap(), &input, &mut hash).unwrap();
        hash
    }

    fn sign(&self, epoch: &Epoch<'_>, content: &[u8]) -> Vec<u8> {
        let crypto = suite_crypto(SUITE).unwrap();
        let randomness = vec![7; crypto.private_lengths().signature(Whose::Owner).randomness];
        let mut signature = vec![0; SUITE.lengths().owner_signature];
        sign_signed(crypto, Whose::Owner, &self.private, epoch, content, &randomness, &mut signature).unwrap();
        signature
    }
}

/// The bus of the host alone, on which the group owner manages the group.
/// It writes the host's records and sends nothing.
struct Managed {
    core: Core<'static>,
    records: MemoryRecords,
    now: u64,
}

impl Managed {
    fn new(mut records: MemoryRecords, now: u64) -> Managed {
        fn slots<T: Default>(n: usize) -> &'static mut [T] {
            Vec::leak(std::iter::repeat_with(T::default).take(n).collect())
        }
        let limits = Limits {
            max_peers: 4,
            max_open_transfers: 1,
            max_queued_packets: 1,
            receive_window: 64,
            max_hosted_members: 4,
            kept_owner_key_updates: 16,
            max_hosted_epochs: 16,
            max_message_part: 4096,
            max_queued_outputs: 32,
            max_log_records: 64,
            max_addresses_per_peer: 1,
            ..Limits::default()
        };
        let config = Config::new(&[SUITE], limits, KeyLocation::InLibrary, 0).unwrap();
        let plan = config.plan().unwrap();
        let tables = Tables {
            store: slots(plan.store_slots),
            events: slots(plan.event_slots),
            log: slots(plan.log_slots),
            peers: slots(plan.peer_slots),
            addresses: slots(plan.address_slots),
            copied: slots(plan.copied_slots),
            taken_sessions: slots(plan.taken_session_slots),
            transfers: slots(plan.transfer_slots),
            queue: slots(plan.queue_slots),
            codes: slots(plan.code_slots),
            exchanges: slots(plan.exchange_slots),
            requests: slots(plan.request_slots),
            bytes: slots(plan.areas.total().unwrap()),
        };
        let mut core = Core::new(config, tables).unwrap();
        core.add_entropy(&[3; 64]).unwrap();
        for (name, bytes) in records.load().unwrap() {
            let RecordName::Bus { kind, index } = name else { continue };
            core.load_record(kind, index, bytes.len() as u64, 0, &bytes).unwrap();
        }
        core.start_session(now).unwrap();
        let mut host = Managed { core, records, now };
        host.pump();
        host
    }

    /// Does what the core asks for until it asks for nothing: writes its
    /// records, signs as the group owner, and drops what it sends.
    fn pump(&mut self) {
        loop {
            let mut moved = false;
            let mut whole = Vec::new();
            while let Some(p) = self.core.poll_store().unwrap() {
                moved = true;
                whole.extend_from_slice(p.part);
                if (whole.len() as u64) < p.record_length {
                    continue;
                }
                let (id, kind) = (p.store_id, p.record_kind);
                let name = RecordName::Bus { kind: kind.value(), index: p.record_index };
                match p.operation {
                    StoreOperation::Delete => self.records.delete(name).unwrap(),
                    // The copy of the group is for another place.
                    StoreOperation::Write if kind == RecordKind::GroupCopy => {}
                    StoreOperation::Write => self.records.write(name, p.secret, &whole).unwrap(),
                }
                whole.clear();
                self.core.confirm_store(id, 0, 0).unwrap();
            }
            while let Some(r) = self.core.poll_signature_request().unwrap() {
                moved = true;
                let epochs = (EPOCH..).map(Owner::of).take(64);
                let owner = epochs.into_iter().find(|o| o.public == r.public_key).unwrap();
                let crypto = suite_crypto(SUITE).unwrap();
                let randomness = vec![7; crypto.private_lengths().signature(Whose::Owner).randomness];
                let mut signature = vec![0; SUITE.lengths().owner_signature];
                crypto.sign(Whose::Owner, &owner.private, &[r.signed_content], &randomness, &mut signature).unwrap();
                let id = r.request_id;
                self.core.supply_signature(id, &signature).unwrap();
            }
            while self.core.poll_transmit().unwrap().is_some() {
                moved = true;
            }
            while self.core.poll_event().unwrap().is_some() {
                moved = true;
            }
            if !moved {
                return;
            }
        }
    }
}

/// The group: its network, its clock, and what each device keeps.
pub struct Group {
    pub net: Network,
    pub now: u64,
    /// How far the clock of each device is ahead of `now`.
    pub ahead: [u64; 4],
    pub ids: [DeviceId; 4],
    pub records: [MemoryRecords; 4],
    pub logs: [Arc<Mutex<Vec<String>>>; 4],
    pub members: [Option<Member<'static>>; 4],
    pub events: [Vec<Event>; 4],
    pub times: Times,
    /// What each device says of itself from its next start.
    pub about: About,
}

impl Group {
    /// The group with every device off.
    pub fn new() -> Group {
        let keys = entries();
        let crypto = suite_crypto(SUITE).unwrap();
        let key = |device: usize| {
            // The public key ends the record of the device key.
            let e = keys.iter().find(|e| e.device == device).unwrap();
            &e.bytes[e.bytes.len() - SUITE.lengths().device_key..]
        };
        let ids = std::array::from_fn(|device| {
            let mut id = [0; 32];
            let input = RefHashInput { label: label::KEY_REFERENCE, value: RefHashValue::Bytes(key(device)) };
            ref_hash(crypto, &input, &mut id).unwrap();
            DeviceId(id)
        });
        let records: [MemoryRecords; 4] = Default::default();
        for e in keys.iter().filter(|e| e.what == RECORD) {
            let name = RecordName::Bus { kind: e.kind, index: e.index };
            records[e.device].clone().write(name, SECRET_KINDS.contains(&e.kind), e.bytes).unwrap();
        }
        Group {
            net: Network::default(),
            now: 1_000,
            ahead: [0; 4],
            ids,
            records,
            logs: Default::default(),
            members: Default::default(),
            events: Default::default(),
            times: Times::default(),
            about: About {
                version: "0.7.0".into(),
                form: "laptop".into(),
                os: "linux".into(),
                os_version: "Debian 13".into(),
                mac: Some([2, 0, 0, 0, 0x0A, 0xFF]),
            },
        }
    }

    /// The group with `devices` on, and exchanging.
    pub fn with(devices: &[usize]) -> Group {
        let mut g = Group::new();
        for d in devices {
            g.start(*d).unwrap();
        }
        g.settle();
        g
    }

    /// What a device runs with.
    pub fn parts(&self, device: usize) -> Parts {
        let key = match device {
            OUTSIDE => DeviceKey::Outside(Box::new(self.element())),
            _ => DeviceKey::InRecords,
        };
        let log = self.logs[device].clone();
        Parts {
            records: Box::new(self.records[device].clone()),
            transport: Box::new(self.net.join(self.ids[device])),
            key,
            log: Box::new(move |line| log.lock().unwrap().push(line.to_owned())),
            diagnostics: Diagnostics::Release,
        }
    }

    /// A key held outside.
    pub fn element(&self) -> impl Signer + use<> {
        let public = entries().into_iter().find(|e| e.device == OUTSIDE && e.what != RECORD).unwrap().bytes;
        Element::new(public)
    }

    /// Turns a device on; one that is on starts again.
    pub fn start(&mut self, device: usize) -> Result<(), Error> {
        self.members[device] = None;
        let parts = self.parts(device);
        self.net.set(self.ids[device], true);
        // A test ends before the memory of its few devices matters.
        let memory = Box::leak(Box::new(parts.memory(Room::group(4))?));
        let about = self.about.clone();
        self.members[device] = Some(Member::start(self.time(device), memory, parts, about, self.times)?);
        Ok(())
    }

    /// The secret the devices of the test recognize each other by on a local
    /// network until the host gives them its own.
    pub fn secret() -> Secret {
        Secret::new([0x5e; 32])
    }

    /// The record of a device that has [`Group::secret`].
    pub fn recognizes(&self, device: usize) -> Zeroizing<Vec<u8>> {
        let return_key = return_key(&Secret::new([0x7e; 32]), self.ids[device]);
        local::first(&LocalSecret { number: Number::default(), secret: Group::secret(), return_key })
    }

    /// What time it is for a device: on the first of January 2030 the test
    /// begins.
    pub fn time(&self, device: usize) -> Time {
        let now = self.now + self.ahead[device];
        Time { now, wall: Some(1_893_456_000_000 + self.now) }
    }

    /// Turns a device off.
    pub fn stop(&mut self, device: usize) {
        self.members[device] = None;
        self.net.set(self.ids[device], false);
    }

    /// The path of a device is there or not, while the device stays on.
    pub fn path(&mut self, device: usize, up: bool) {
        self.net.set(self.ids[device], up);
    }

    /// The group owner closes the group: the message, as the bus takes it
    /// from anybody.
    pub fn closure(&self) -> Vec<u8> {
        let (now, next) = (Owner::of(EPOCH), Owner::of(EPOCH + 1));
        let group = Epoch { owner_key: &now.public, epoch: EPOCH, next_owner_key_hash: &next.named() };
        let unsigned = vec![0; SUITE.lengths().owner_signature];
        let mut m = GroupClosure {
            minor_version: OWN_MINOR_VERSION,
            cipher_suite: SUITE,
            group,
            closing_key: next.revealed(),
            tail: &[],
            owner_signature: &unsigned,
        };
        let mut content = Written(Vec::new());
        m.write_to_be_signed(&mut content).unwrap();
        let signature = next.sign(&group, &content.0);
        m.owner_signature = &signature;
        let mut whole = Written(Vec::new());
        Encoded::write(&m, SUITE, &mut whole).unwrap();
        whole.0
    }

    /// The group owner's next key takes over: the message that begins the
    /// next epoch.
    pub fn next_epoch(&self) -> Vec<u8> {
        let [now, next, after] = [0, 1, 2].map(|n| Owner::of(EPOCH + n));
        let group = Epoch { owner_key: &now.public, epoch: EPOCH, next_owner_key_hash: &next.named() };
        let unsigned = vec![0; SUITE.lengths().owner_signature];
        let named = after.named();
        let mut m = OwnerKeyUpdate {
            minor_version: OWN_MINOR_VERSION,
            cipher_suite: SUITE,
            group,
            new_owner_key: next.revealed(),
            next_owner_key_hash: &named,
            tail: &[],
            owner_signature: &unsigned,
        };
        let mut content = Written(Vec::new());
        m.write_to_be_signed(&mut content).unwrap();
        let signature = next.sign(&group, &content.0);
        m.owner_signature = &signature;
        let mut whole = Written(Vec::new());
        Encoded::write(&m, SUITE, &mut whole).unwrap();
        whole.0
    }

    /// The group owner changes the owner key on the host `times` times, while
    /// the host is off for the others, and approves the same group again in
    /// each epoch.
    pub fn change_owner_key(&mut self, times: u16) {
        self.stop(HOST);
        self.settle();
        let mut host = Managed::new(self.records[HOST].clone(), self.now);
        for epoch in EPOCH..EPOCH + times {
            let [next, after] = [1, 2].map(|n| Owner::of(epoch + n).public);
            host.core.update_owner_key(host.now, &next, &after).unwrap();
            host.pump();
            host.core.draft_begin().unwrap();
            host.core.approve_draft(host.now).unwrap();
            host.pump();
        }
        assert_eq!(host.core.state().epoch, EPOCH + times);
    }

    /// Somebody on the network gives `message` to a device.
    pub fn give(&mut self, device: usize, message: &[u8]) {
        let nobody = DeviceId([9; 32]);
        self.net.join(nobody).send(To::Device(self.ids[device], None), message).unwrap();
        self.net.set(nobody, false);
    }

    /// Drives every device until nothing more goes between them.
    pub fn settle(&mut self) {
        for _ in 0..100 {
            let before = self.net.sent();
            for ((m, events), ahead) in self.members.iter_mut().zip(&mut self.events).zip(self.ahead) {
                if let Some(m) = m {
                    m.drive(self.now + ahead).unwrap();
                    events.extend(std::iter::from_fn(|| m.event()));
                }
            }
            if self.net.sent() == before {
                return;
            }
        }
        panic!("the devices do not come to rest: {:?}", self.logs);
    }

    /// Lets time pass, driving the devices when they asked for it.
    pub fn pass(&mut self, ms: u64) {
        let end = self.now + ms;
        loop {
            self.settle();
            let now = self.now;
            let due = self.members.iter_mut().zip(self.ahead).filter_map(|(m, ahead)| {
                let due = m.as_mut()?.drive(now + ahead).unwrap()?;
                Some(due - ahead)
            });
            let due = due.min();
            match due.filter(|d| *d < end) {
                Some(d) => {
                    assert!(d > now, "a device asks for the time that is");
                    self.now = d;
                }
                None => break,
            }
        }
        self.now = end;
        self.settle();
    }

    pub fn member(&mut self, device: usize) -> &mut Member<'static> {
        self.members[device].as_mut().expect("the device is on")
    }

    /// The person copies `text` on a device; nothing is delivered yet.
    pub fn copy(&mut self, device: usize, text: &str) -> Id {
        let now = self.now + self.ahead[device];
        self.member(device).copy(now, Zeroizing::new(text.into())).unwrap()
    }

    /// The person copies the secret `text` on a device.
    pub fn secret_copy(&mut self, device: usize, text: &str) -> Id {
        let now = self.now + self.ahead[device];
        self.member(device).secret(now, Zeroizing::new(text.into())).unwrap()
    }

    /// The text on the clipboard of a device.
    pub fn shown(&mut self, device: usize) -> Option<String> {
        self.member(device).current().and_then(|h| h.text.as_ref()).map(|t| t.to_string())
    }

    /// The copies that arrived at a device since the last look.
    pub fn arrived(&mut self, device: usize) -> Vec<Id> {
        let events = std::mem::take(&mut self.events[device]);
        events.into_iter().filter_map(|e| if let Event::Arrived(id) = e { Some(id) } else { None }).collect()
    }

    pub fn log(&self, device: usize) -> String {
        self.logs[device].lock().unwrap().join("\n")
    }
}
