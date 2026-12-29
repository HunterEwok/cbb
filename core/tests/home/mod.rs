// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A group with its host on a network of the tests, to which new devices come.

use std::sync::{Arc, Mutex};

use cbb_core::bus::DeviceId;
use cbb_core::bus::carried::Carried;
use cbb_core::bus::clip::{Content, Times};
use cbb_core::bus::group::{self, Came, Meet};
use cbb_core::bus::joining::{CODE_S, Step};
use cbb_core::bus::local::Time;
use cbb_core::bus::mail::NoMail;
use cbb_core::bus::mark::KeyPlace;
use cbb_core::bus::member::{About, Event, Member};
use cbb_core::bus::memory::{Memory, Room};
use cbb_core::bus::node::joining::Shown;
use cbb_core::bus::node::{DeviceKey, Diagnostics, Parts, Signer};
use cbb_core::bus::owner::OwnerKey;
use cbb_core::bus::records::MemoryRecords;
use cbb_core::bus::transport::{Network, Nowhere, Transport};
use cpb::codec::MessageKind;
use zeroize::Zeroizing;

pub const WALL: u64 = 1_800_000_000_000;

pub type Lines = Arc<Mutex<Vec<String>>>;

pub fn parts(records: &MemoryRecords, transport: Box<dyn Transport>, log: &Lines, name: &'static str) -> Parts {
    let log = log.clone();
    Parts {
        records: Box::new(records.clone()),
        transport,
        mail: Box::new(NoMail),
        key: DeviceKey::InRecords,
        log: Box::new(move |l| log.lock().unwrap().push(format!("{name}: {l}"))),
        diagnostics: Diagnostics::Release,
    }
}

pub fn time(now: u64) -> Time {
    Time { now, wall: Some(WALL + now) }
}

pub fn phone(key: KeyPlace) -> About {
    About { form: "phone".into(), key, ..About::default() }
}

pub fn laptop() -> About {
    About { form: "laptop".into(), key: KeyPlace::File, ..About::default() }
}

/// A device of the test.
pub struct Device<'m> {
    pub member: Member<'m>,
    pub records: MemoryRecords,
    /// What it said of a joining, and what is not looked at yet.
    pub steps: Vec<Step>,
    /// What it heard of the code it carries, and what is not looked at yet.
    pub carried: Vec<Carried>,
    /// Its disk is full, which it may say.
    pub full: bool,
}

impl<'m> Device<'m> {
    pub fn new(member: Member<'m>, records: MemoryRecords) -> Device<'m> {
        Device { member, records, steps: Vec::new(), carried: Vec::new(), full: false }
    }

    pub fn id(&self) -> DeviceId {
        self.member.standing().me.unwrap()
    }

    pub fn drive(&mut self, now: u64) -> Option<u64> {
        let due = self.member.drive(now).unwrap();
        while let Some(e) = self.member.event() {
            match e {
                Event::Joining(step) => self.steps.push(step),
                Event::Carried(c) => self.carried.push(c),
                Event::Problem(_) if self.full => {}
                Event::Problem(e) => panic!("{e}: {}", e.details()),
                _ => {}
            }
        }
        due
    }

    pub fn steps(&mut self) -> Vec<Step> {
        std::mem::take(&mut self.steps)
    }
}

/// The group of one host, and the network the others come to.
pub struct Home {
    pub net: Network,
    /// What the new devices are.
    pub about: About,
    pub now: u64,
    pub log: Lines,
    pub owner: OwnerKey,
    /// Their memory lives as long as the test.
    pub devices: Vec<Device<'static>>,
    /// The windows for digits that new devices opened, each once, as the
    /// network saw them; None while nobody looks.
    pub windows: Option<Vec<Vec<u8>>>,
    /// The device key of the next new device, when it is held outside.
    pub outside: Option<Box<dyn Signer>>,
}

pub const HOST: usize = 0;

impl Home {
    pub fn new() -> Home {
        let records = MemoryRecords::default();
        let owner = OwnerKey::random().unwrap();
        let signs = Box::new(OwnerKey::of(owner.private(), owner.public_key()).unwrap());
        let parts = parts(&records, Box::new(Nowhere), &Lines::default(), "host");
        group::create(1, parts, signs, "Mac", laptop().says()).unwrap();
        Home::of(&records, owner)
    }

    /// The group whose host has these `records`, and its owner key.
    pub fn of(records: &MemoryRecords, owner: OwnerKey) -> Home {
        let log = Lines::default();
        let mut home = Home {
            net: Network::default(),
            about: phone(KeyPlace::Hardware),
            now: 1_000,
            log,
            owner,
            devices: Vec::new(),
            windows: None,
            outside: None,
        };
        let host = home.start(records, "host");
        home.devices.push(host);
        home.run();
        home
    }

    /// Starts a device of the group from its records.
    pub fn start(&self, records: &MemoryRecords, name: &'static str) -> Device<'static> {
        let room = Room::group(16);
        let id = {
            let mut memory = parts(records, Box::new(Nowhere), &Lines::default(), name).memory(room).unwrap();
            let p = parts(records, Box::new(Nowhere), &Lines::default(), name);
            Member::start(time(self.now), &mut memory, p, laptop(), Times::default()).unwrap().standing().me
        };
        let p = parts(records, Box::new(self.net.join(id.unwrap())), &self.log, name);
        let memory: &'static mut Memory = Box::leak(Box::new(p.memory(room).unwrap()));
        let about = if name == "host" { laptop() } else { self.about.clone() };
        let member = Member::start(time(self.now), memory, p, about, Times::default()).unwrap();
        Device::new(member, records.clone())
    }

    /// A new device that shows its code and digits, or has the host's code.
    pub fn new_device(&mut self, name: &'static str, link: Option<&str>) -> (usize, Shown) {
        let records = MemoryRecords::default();
        let place = self.net.join_new();
        let addrs = place.addrs();
        let mut p = parts(&records, Box::new(place), &self.log, name);
        if let Some(key) = self.outside.take() {
            p.key = DeviceKey::Outside(key);
        }
        let memory: &'static mut Memory = Box::leak(Box::new(p.memory(Room::group(16)).unwrap()));
        let meet = link.map_or(Meet::Show(addrs), Meet::Link);
        let (member, shown) =
            Member::join(time(self.now), memory, p, self.about.clone(), Times::default(), name, meet).unwrap();
        self.devices.push(Device::new(member, records));
        (self.devices.len() - 1, shown)
    }

    pub fn host(&mut self) -> &mut Member<'static> {
        &mut self.devices[HOST].member
    }

    pub fn take(&mut self, code: Came<'_>) {
        self.gets(HOST, code);
        self.run();
    }

    /// The person gives the host `at` a code; nobody does anything yet.
    pub fn gets(&mut self, at: usize, code: Came<'_>) {
        let now = self.now;
        self.devices[at].member.take_code(now, CODE_S, code).unwrap();
    }

    /// Everybody does what there is to do now. The earliest time somebody has
    /// more is the answer.
    pub fn run(&mut self) -> Option<u64> {
        loop {
            let before = self.net.sent();
            let came = self.look();
            let due = self.drive();
            if !came && self.net.sent() == before {
                return due;
            }
        }
    }

    /// Counts the windows for digits from now on.
    pub fn count_windows(&mut self) {
        self.net.hold();
        self.windows = Some(Vec::new());
    }

    /// Looks at every message on its way, and lets it go on. False when there
    /// is none.
    pub fn look(&mut self) -> bool {
        let Some(windows) = &mut self.windows else { return false };
        let held = self.net.take_held();
        for m in &held {
            let opens = m.bytes.starts_with(&[1, 0, MessageKind::ShortCodeAnnouncement.value()]);
            if opens && !windows.contains(&m.bytes) {
                windows.push(m.bytes.clone());
            }
            self.net.deliver(m);
        }
        !held.is_empty()
    }

    /// A device that is in has the local secret: on the network it is one of
    /// the group from then on.
    pub fn drive(&mut self) -> Option<u64> {
        let mut due = None;
        for d in 0..self.devices.len() {
            due = due.into_iter().chain(self.devices[d].drive(self.now)).min();
            self.look();
        }
        for d in &self.devices[1..] {
            if let Some(Step::In(id)) = d.steps.last() {
                self.net.admitted(*id);
            }
        }
        due
    }

    /// Lets the time pass.
    pub fn wait(&mut self, ms: u64) {
        let until = self.now + ms;
        while let Some(due) = self.run().filter(|due| *due <= until) {
            self.now = due.max(self.now + 1);
        }
        self.now = until;
        self.run();
    }

    /// The device that asks the host, by its name.
    pub fn asks(&mut self) -> (DeviceId, String) {
        let steps = self.devices[HOST].steps();
        let [Step::Asks { device, name, says, by: None }] = &steps[..] else { panic!("{steps:?}\n{}", self.said()) };
        assert_eq!(*says, self.about.says(), "what the new device says of itself: {}", self.said());
        (*device, name.clone())
    }

    pub fn owner(&self) -> Box<OwnerKey> {
        Box::new(OwnerKey::of(self.owner.private(), self.owner.public_key()).unwrap())
    }

    pub fn admit(&mut self, device: DeviceId, name: &str) {
        let (now, owner) = (self.now, self.owner());
        self.host().admit(now, owner, device, name).unwrap();
        self.run();
    }

    /// The path between the host and the new device `at` is gone, or there
    /// again.
    pub fn part(&mut self, at: usize, parted: bool) {
        // Until the bus names it, the network has the new device by its place.
        let mut nobody = [0xee; 32];
        nobody[31] = u8::try_from(at).unwrap();
        for id in [DeviceId(nobody), self.devices[at].id()] {
            self.net.part(self.devices[HOST].id(), id, parted);
        }
    }

    pub fn said(&self) -> String {
        self.log.lock().unwrap().join("\n")
    }

    /// The new device `at` is in: it exchanges with the host.
    pub fn is_in(&mut self, at: usize) {
        let id = self.devices[at].id();
        let (new, host) = (self.devices[at].steps(), self.devices[HOST].steps());
        assert_eq!(new.last(), Some(&Step::In(id)), "{new:?}\n{}", self.said());
        assert_eq!(host, [Step::In(id)], "{}", self.said());
        let now = self.now;
        self.host().copy(now, Content { text: Zeroizing::new("hello".into()), ..Content::default() }).unwrap();
        self.run();
        let text = self.devices[at].member.current().and_then(|h| h.text.as_ref().map(|t| t.to_string()));
        assert_eq!(text.as_deref(), Some("hello"), "{}", self.said());
        // Everybody has what the two said of themselves.
        for d in [HOST, at] {
            let settings = self.devices[d].member.settings();
            assert_eq!(settings.says(id), self.about.says(), "{}", self.said());
            assert_eq!(settings.says(self.devices[HOST].id()), laptop().says());
        }
    }
}

pub fn wrong(digits: &str) -> String {
    let first = if digits.starts_with('9') { '0' } else { '9' };
    format!("{first}{}", &digits[1..])
}
