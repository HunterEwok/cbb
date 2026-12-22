// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A group of four devices on the real bus, on a network and a clock of the
//! test (bus/testdata/README.md).

use std::sync::{Arc, Mutex};

use cbb_bus::DeviceId;
use cbb_bus::clip::Times;
use cbb_bus::error::Error;
use cbb_bus::member::{About, Event, Member};
use cbb_bus::memory::{Room, SUITE};
use cbb_bus::message::Id;
use cbb_bus::node::{DeviceKey, Diagnostics, Parts, Signer};
use cbb_bus::records::{MemoryRecords, RecordName, Records};
use cbb_bus::transport::Network;
use cpb::codec::label;
use cpb::codec::{RefHashInput, RefHashValue};
use cpb::crypto::schedule::ref_hash;
use cpb::crypto::{Signer as Whose, suite_crypto};
use zeroize::Zeroizing;

const FILE: &[u8] = include_bytes!("../../testdata/group-of-four.bin");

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

/// The group: its network, its clock, and what each device keeps.
pub struct Group {
    pub net: Network,
    pub now: u64,
    pub ids: [DeviceId; 4],
    pub records: [MemoryRecords; 4],
    pub logs: [Arc<Mutex<Vec<String>>>; 4],
    pub members: [Option<Member<'static>>; 4],
    pub events: [Vec<Event>; 4],
    pub times: Times,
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
            ids,
            records,
            logs: Default::default(),
            members: Default::default(),
            events: Default::default(),
            times: Times::default(),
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
        let about = About { version: "0.7.0".into(), form: "laptop".into() };
        self.members[device] = Some(Member::start(self.now, memory, parts, about, self.times)?);
        Ok(())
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

    /// Drives every device until nothing more goes between them.
    pub fn settle(&mut self) {
        for _ in 0..100 {
            let before = self.net.sent();
            for (m, events) in self.members.iter_mut().zip(&mut self.events) {
                if let Some(m) = m {
                    m.drive(self.now).unwrap();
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
            let due = self.members.iter_mut().flatten().filter_map(|m| m.drive(now).unwrap()).min();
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
        let now = self.now;
        self.member(device).copy(now, Zeroizing::new(text.into())).unwrap()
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
