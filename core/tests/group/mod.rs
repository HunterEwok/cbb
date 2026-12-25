// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A group of four devices on the real bus, on a network and a clock of the
//! test (testdata/bus/README.md).

pub mod lost;
mod owner;

use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Arc, Mutex};

use cbb_core::bus::DeviceId;
use cbb_core::bus::card::Card;
use cbb_core::bus::clip::{Content, Times};
use cbb_core::bus::error::Error;
use cbb_core::bus::local::{self, Number, Time};
use cbb_core::bus::mail::{self, Came, Mail, Office};
use cbb_core::bus::mark::KeyPlace;
use cbb_core::bus::member::{About, Event, Member};
use cbb_core::bus::memory::{Memory, Room, SUITE};
use cbb_core::bus::message::Id;
use cbb_core::bus::message::LocalSecret;
use cbb_core::bus::node::{DeviceKey, Diagnostics, Parts, Signer};
use cbb_core::bus::recognition::{Secret, return_key};
use cbb_core::bus::records::{MemoryRecords, RecordName, Records};
use cbb_core::bus::transport::{Network, To, Transport};
use cbb_core::mailbox::names::Name;
use cpb::codec::{
    Element as Encoded, GroupClosure, OWN_MINOR_VERSION, OwnerKeyUpdate, RefHashInput, RefHashValue, label,
};
use cpb::crypto::schedule::ref_hash;
use cpb::crypto::{Signer as Whose, suite_crypto};
use cpb::device::names::RecordKind;
use cpb::device::records::{LOCATION_EXTERNAL, RECORD_HEADER_LENGTH};
use owner::Written;
pub use owner::{Change, Desk, Hand, Owner};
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
/// What the bus says of a signature of an answer to another device.
const ANSWER: &str = "answer the session of another device";

/// The record of the device key, and its byte that says where the key is.
const KEY_RECORD: RecordName = RecordName::Bus { kind: RecordKind::DeviceKey.value(), index: 0 };
const LOCATION: usize = RECORD_HEADER_LENGTH + 2;

/// Bytes a device key is made from.
fn candidate_length() -> usize {
    suite_crypto(SUITE).unwrap().private_lengths().signature(Whose::Device).candidate
}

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

/// The public key of a device, which ends the record of its key.
fn public_key(all: &[Entry], device: usize) -> &'static [u8] {
    let of = all.iter().find(|e| e.device == device).unwrap().bytes;
    &of[of.len() - SUITE.lengths().device_key..]
}

/// A device key held outside: signs as a secure element would, from the
/// seed the test group was made with.
struct Element {
    private: Vec<u8>,
    public: Vec<u8>,
    ready: Vec<Asked>,
    says: Arc<Mutex<Says>>,
    owes: Arc<AtomicBool>,
}

/// A request for a signature.
struct Asked {
    request: u32,
    /// For the answer to the session of another device.
    answer: bool,
    signature: Vec<u8>,
}

/// What a device key held outside says to a request.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Says {
    /// It signs.
    #[default]
    Yes,
    /// It signs again, and the platform says so.
    Again,
    /// The person or the system refuses.
    No,
    /// It refuses, and the platform says so: the phone is locked.
    Locked,
    /// Nothing yet: it waits for the person.
    Nothing,
}

impl Element {
    fn new(candidate: &[u8], public: &[u8], says: Arc<Mutex<Says>>, owes: Arc<AtomicBool>) -> Element {
        let crypto = suite_crypto(SUITE).unwrap();
        let lengths = crypto.private_lengths().signature(Whose::Device);
        let (mut private, mut made) = (vec![0; lengths.private_key], vec![0; public.len()]);
        crypto.signature_key_pair(Whose::Device, candidate, &mut private, &mut made).unwrap();
        assert_eq!(made, public, "the key of the test group");
        Element { private, public: made, ready: Vec::new(), says, owes }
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
        let answer = purpose == ANSWER;
        // A new session needs no answer of the one before.
        self.owes.fetch_and(answer, Relaxed);
        self.ready.push(Asked { request, answer, signature });
    }

    fn ready(&mut self) -> Option<(u32, Option<Vec<u8>>)> {
        match *self.says.lock().unwrap() {
            Says::Yes | Says::Again => self.ready.pop().map(|a| {
                self.owes.store(false, Relaxed);
                (a.request, Some(a.signature))
            }),
            Says::No | Says::Locked => self.ready.pop().map(|a| {
                self.owes.fetch_or(a.answer, Relaxed);
                (a.request, None)
            }),
            Says::Nothing => None,
        }
    }

    fn signs(&mut self) -> Option<bool> {
        match *self.says.lock().unwrap() {
            Says::Again => Some(true),
            Says::Locked => Some(false),
            _ => None,
        }
    }
}

/// A text that the person copies.
pub fn plain(text: &str) -> Content {
    Content { text: Zeroizing::new(text.into()), ..Content::default() }
}

/// The epoch of the group.
pub const EPOCH: u16 = 2;

/// The group: its network, its clock, and what each device keeps.
pub struct Group<'m> {
    pub net: Network,
    /// The server that the devices which use the internet have their mailbox at.
    pub office: Office,
    /// Each device's way to it, over its starts.
    posts: [Post; 4],
    pub now: u64,
    /// How far the clock of each device is ahead of `now`.
    pub ahead: [u64; 4],
    pub ids: [DeviceId; 4],
    /// The device that is the host.
    pub host: usize,
    pub records: [MemoryRecords; 4],
    pub logs: [Arc<Mutex<Vec<String>>>; 4],
    pub members: [Option<Member<'m>>; 4],
    pub events: [Vec<Event>; 4],
    pub times: Times,
    /// What the keys of the devices that hold theirs outside are made from.
    outside: [Option<Vec<u8>>; 4],
    /// What the device key held outside says.
    pub element: Arc<Mutex<Says>>,
    /// Whether it refused an answer to another device in this session and
    /// signed nothing since: nothing shows the core that it would sign.
    pub owes: Arc<AtomicBool>,
    /// What each device says of itself from its next start.
    pub about: About,
    /// Where the group owner manages the group: the host, off for the others.
    pub desk: Desk,
    /// Memory for the next starts of each device; without any, a start takes
    /// its own.
    pub spare: [Vec<&'m mut Memory<'m>>; 4],
}

/// The way of a device to the server: none until its mailbox is there.
#[derive(Clone, Default)]
struct Post(Arc<Mutex<Option<mail::Desk>>>);

impl Mail for Post {
    fn post(&mut self, token: u64, to: &Card, life: u64, units: Vec<u8>) {
        self.0.lock().unwrap().as_mut().unwrap().post(token, to, life, units);
    }

    fn came(&mut self) -> Option<Came> {
        self.0.lock().unwrap().as_mut()?.came()
    }

    fn took(&mut self, number: u64) {
        self.0.lock().unwrap().as_mut().unwrap().took(number);
    }
}

impl<'m> Group<'m> {
    /// The group with every device off.
    pub fn new() -> Group<'m> {
        let keys = entries();
        let crypto = suite_crypto(SUITE).unwrap();
        let ids = std::array::from_fn(|device| {
            let mut id = [0; 32];
            let input =
                RefHashInput { label: label::KEY_REFERENCE, value: RefHashValue::Bytes(public_key(&keys, device)) };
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
            office: Office::default(),
            posts: Default::default(),
            now: 1_000,
            ahead: [0; 4],
            ids,
            host: HOST,
            records,
            logs: Default::default(),
            members: Default::default(),
            events: Default::default(),
            times: Times::default(),
            outside: [None, None, None, Some(vec![OUTSIDE_KEY; candidate_length()])],
            element: Arc::default(),
            owes: Arc::default(),
            about: About {
                version: "0.7.0".into(),
                form: "laptop".into(),
                os: "linux".into(),
                os_version: "Debian 13".into(),
                mac: Some([2, 0, 0, 0, 0x0A, 0xFF]),
                key: KeyPlace::Hardware,
            },
            desk: Desk::default(),
            spare: Default::default(),
        }
    }

    /// The group with `devices` on, and exchanging.
    pub fn with(devices: &[usize]) -> Group<'m> {
        let mut g = Group::new();
        for d in devices {
            g.start(*d).unwrap();
        }
        g.settle();
        g
    }

    /// The same in an epoch whose owner key is there: the person changes the
    /// group on its host.
    pub fn managed(devices: &[usize]) -> Group<'m> {
        let mut g = Group::new();
        g.change_owner_key(1);
        for d in devices {
            g.start(*d).unwrap();
        }
        g.settle();
        g
    }

    /// What a device runs with.
    pub fn parts(&self, device: usize) -> Parts {
        let key = match &self.outside[device] {
            Some(candidate) => DeviceKey::Outside(Box::new(self.held(device, candidate))),
            None => DeviceKey::InRecords,
        };
        let log = self.logs[device].clone();
        Parts {
            records: Box::new(self.records[device].clone()),
            transport: Box::new(self.net.join(self.ids[device])),
            mail: Box::new(self.posts[device].clone()),
            key,
            log: Box::new(move |line| log.lock().unwrap().push(line.to_owned())),
            diagnostics: Diagnostics::Release,
        }
    }

    /// A key held outside.
    pub fn element(&self) -> impl Signer + use<> {
        self.held(OUTSIDE, self.outside[OUTSIDE].as_ref().unwrap())
    }

    /// The key of a device, held outside and made from `candidate`.
    fn held(&self, device: usize, candidate: &[u8]) -> Element {
        Element::new(candidate, public_key(&entries(), device), self.element.clone(), self.owes.clone())
    }

    /// A device that is on keeps its key outside from its next start: what the
    /// key is made from leaves its record.
    pub fn hold_outside(&mut self, device: usize) {
        self.stop(device);
        let all = self.records[device].load().unwrap();
        let (_, mut record) = all.into_iter().find(|(name, _)| *name == KEY_RECORD).unwrap();
        let candidate = LOCATION + 1..LOCATION + 1 + candidate_length();
        self.outside[device] = Some(record[candidate.clone()].to_vec());
        record[LOCATION] = LOCATION_EXTERNAL;
        record.drain(candidate);
        // It is no secret one any longer, which is another place.
        self.records[device].delete(KEY_RECORD).unwrap();
        self.records[device].write(KEY_RECORD, false, &record).unwrap();
        self.start(device).unwrap();
    }

    /// Turns a device on; one that is on starts again.
    pub fn start(&mut self, device: usize) -> Result<(), Error> {
        self.members[device] = None;
        let parts = self.parts(device);
        self.net.set(self.ids[device], true);
        let memory = match self.spare[device].pop() {
            Some(m) => m,
            // A test ends before the memory of its few devices matters.
            None => Box::leak(Box::new(parts.memory(Room::group(4))?)),
        };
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

    /// The person turns the way over the internet on at a device: its mailbox is
    /// open.
    pub fn internet(&mut self, device: usize) {
        let now = self.now + self.ahead[device];
        self.member(device).internet(now, true).unwrap();
        let secret = self.member(device).away().secret().unwrap().clone();
        *self.posts[device].0.lock().unwrap() = Some(self.office.desk(secret));
        self.connected(device, true);
    }

    /// The name of the mailbox of a device.
    pub fn mailbox(&self, device: usize) -> Name {
        self.posts[device].0.lock().unwrap().as_ref().expect("it uses the internet").name()
    }

    /// A device is connected to its mailbox, or not. It stays on.
    pub fn connected(&self, device: usize, on: bool) {
        self.office.connect(self.mailbox(device), on);
    }

    /// A device leaves the network of the others: only its server leads to it,
    /// and `on` says whether it is connected there or sleeps.
    pub fn away(&mut self, device: usize, on: bool) {
        self.path(device, false);
        self.connected(device, on);
    }

    /// A new device takes the place of one: it was in no group, and the way
    /// over the internet is on there.
    pub fn new_device(&mut self, device: usize) {
        self.stop(device);
        self.records[device] = MemoryRecords::default();
        self.posts[device] = Post::default();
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

    /// The group owner closes the group in its first epoch: the message, as
    /// the bus takes it from anybody.
    pub fn closure(&self) -> Vec<u8> {
        self.closure_in(EPOCH)
    }

    /// The same in a later epoch.
    pub fn closure_in(&self, epoch: u16) -> Vec<u8> {
        let (now, next) = (Owner::of(epoch), Owner::of(epoch + 1));
        let named = next.named();
        let group = now.group(epoch, &named);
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
        let (first, named) = (next.named(), after.named());
        let group = now.group(EPOCH, &first);
        let unsigned = vec![0; SUITE.lengths().owner_signature];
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
        self.stop(self.host);
        self.settle();
        let epoch = EPOCH + times;
        self.owner(Change::Keys(epoch)).unwrap();
    }

    /// The group owner changes the group on the host, which is off. False
    /// when the power went before it was done.
    pub fn owner(&mut self, change: Change) -> Result<bool, String> {
        self.desk.change(&self.records[self.host], self.now + self.ahead[self.host], change)
    }

    /// The person removes a device on the host, which is on and has an epoch
    /// of [`Group::change_owner_key`]: the first one has no key to sign with.
    pub fn remove(&mut self, device: usize) -> Result<(), Error> {
        let owner = self.hand(false);
        self.remove_by(owner, device)
    }

    /// The owner key of the present epoch.
    pub fn hand(&mut self, refuses: bool) -> Hand {
        Hand::of(self.member(self.host).standing().group.0, refuses)
    }

    /// The same as [`Group::remove`] with this key.
    pub fn remove_by(&mut self, owner: Hand, device: usize) -> Result<(), Error> {
        let (now, device) = (self.now + self.ahead[self.host], self.ids[device]);
        self.member(self.host).remove(now, Box::new(owner), &[device])
    }

    /// The person sets how long a copy and a secret live, on the host.
    pub fn set_lifetimes(&mut self, copy: Option<u64>, secret: Option<u64>) -> Result<(), Error> {
        let (owner, now) = (self.hand(false), self.now + self.ahead[self.host]);
        self.member(self.host).set_lifetimes(now, Box::new(owner), copy, secret)
    }

    /// The person makes a device an admin on the host, or takes that back.
    pub fn set_admin(&mut self, device: usize, on: bool) -> Result<(), Error> {
        let (owner, now, device) = (self.hand(false), self.now + self.ahead[self.host], self.ids[device]);
        self.member(self.host).set_admin(now, Box::new(owner), device, on)
    }

    /// The person lets a device keep a copy of the group, or takes that back.
    pub fn set_copy(&mut self, device: usize, on: bool) -> Result<(), Error> {
        let (owner, now, device) = (self.hand(false), self.now + self.ahead[self.host], self.ids[device]);
        self.member(self.host).set_copy(now, Box::new(owner), device, on)
    }

    /// The person closes the group on the host, which is on.
    pub fn close(&mut self, closure: &[u8]) -> Result<(), Error> {
        let now = self.now + self.ahead[self.host];
        self.member(self.host).close(now, closure)
    }

    /// Whether the group in force on the host, which is on, has `device`.
    pub fn listed(&mut self, device: usize) -> bool {
        let id = self.ids[device];
        self.member(self.host).devices().iter().any(|d| d.peer.id == id)
    }

    /// Somebody on the network gives `message` to a device.
    pub fn give(&mut self, device: usize, message: &[u8]) {
        let nobody = DeviceId([9; 32]);
        let mut way = self.net.join(nobody);
        self.net.set(nobody, true);
        way.send(To::Device(self.ids[device], None), message).unwrap();
        self.net.set(nobody, false);
    }

    /// Drives every device until nothing more goes between them. A connection
    /// that one of them closed is there again before that.
    pub fn settle(&mut self) {
        for _ in 0..100 {
            let before = (self.net.sent(), self.office.put());
            for ((m, events), ahead) in self.members.iter_mut().zip(&mut self.events).zip(self.ahead) {
                if let Some(m) = m {
                    m.drive(self.now + ahead).unwrap();
                    events.extend(std::iter::from_fn(|| m.event()));
                }
            }
            if (self.net.sent(), self.office.put()) == before && !self.net.connect_again() {
                return;
            }
        }
        panic!("the devices do not come to rest: {:?}", self.logs);
    }

    /// Lets time pass, driving the devices when they asked for it.
    pub fn pass(&mut self, ms: u64) {
        let end = self.now + ms;
        loop {
            self.office.time(self.now / 1000);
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
        self.office.time(self.now / 1000);
        self.settle();
    }

    pub fn member(&mut self, device: usize) -> &mut Member<'m> {
        self.members[device].as_mut().expect("the device is on")
    }

    /// The person copies `text` on a device; nothing is delivered yet.
    pub fn copy(&mut self, device: usize, text: &str) -> Id {
        let now = self.now + self.ahead[device];
        self.member(device).copy(now, plain(text)).unwrap()
    }

    /// The person copies `text` on a device and hides it.
    pub fn hidden_copy(&mut self, device: usize, text: &str) -> Id {
        let now = self.now + self.ahead[device];
        self.member(device).copy(now, Content { hidden: true, ..plain(text) }).unwrap()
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

    /// The same, and the other events stay.
    pub fn arrived_now(&mut self, device: usize) -> Vec<Id> {
        let mut ids = Vec::new();
        self.events[device].retain(|e| {
            let Event::Arrived(id) = e else { return true };
            ids.push(*id);
            false
        });
        ids
    }

    pub fn log(&self, device: usize) -> String {
        self.logs[device].lock().unwrap().join("\n")
    }
}
