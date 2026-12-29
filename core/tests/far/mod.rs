// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A host and new devices in networks of their own, which meet over a server in
//! memory.

#[path = "../home/mod.rs"]
pub mod home;

use std::sync::{Arc, Mutex};

use cbb_core::bus::DeviceId;
use cbb_core::bus::card::Card;
use cbb_core::bus::clip::{Content, Times};
use cbb_core::bus::error::Error;
use cbb_core::bus::group::{self, Meet};
use cbb_core::bus::joining::{CODE_S, Step};
use cbb_core::bus::mail::{self, Came, Mail, Office};
use cbb_core::bus::mark::KeyPlace;
use cbb_core::bus::member::Member;
use cbb_core::bus::memory::Memory;
use cbb_core::bus::node::Signer as _;
use cbb_core::bus::owner::OwnerKey;
use cbb_core::bus::records::MemoryRecords;
use cbb_core::bus::transport::{Network, Nowhere, Transport};
use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::ask::Owner;
use cbb_core::mailbox::names::Name;
use cbb_core::mailbox::tiers::Tier;
use zeroize::Zeroizing;

use home::{Device, HOST, Lines, laptop, parts, phone, time};

pub const SECOND: u64 = 1_000;

/// The way of a device to the server: none until its mailbox is there.
#[derive(Clone, Default)]
pub struct Post(pub Arc<Mutex<Option<mail::Desk>>>);

impl Mail for Post {
    fn post(&mut self, token: u64, to: &Card, life: u64, units: Vec<u8>) {
        if let Some(desk) = self.0.lock().unwrap().as_mut() {
            desk.post(token, to, life, units);
        }
    }

    fn came(&mut self) -> Option<Came> {
        self.0.lock().unwrap().as_mut()?.came()
    }

    fn took(&mut self, number: u64) {
        self.0.lock().unwrap().as_mut().unwrap().took(number);
    }

    fn took_door(&mut self, number: u64) {
        self.0.lock().unwrap().as_mut().unwrap().took_door(number);
    }
}

/// Devices in networks of their own, and the server between them.
pub struct World<'m> {
    pub office: Office,
    /// The network of the host, for whoever is on it.
    pub net: Network,
    pub now: u64,
    pub log: Lines,
    pub owner: OwnerKey,
    pub devices: Vec<Device<'m>>,
    pub posts: Vec<Post>,
    /// Who is connected to the server.
    pub on: Vec<bool>,
    /// Whose program does nothing: the system has it sleep, or it is off.
    pub still: Vec<bool>,
    /// The memory for one start of a device each.
    memory: Box<dyn FnMut() -> &'m mut Memory<'m> + 'm>,
}

impl<'m> World<'m> {
    /// A group of one host, which uses the internet.
    pub fn at(office: Office, memory: Box<dyn FnMut() -> &'m mut Memory<'m> + 'm>) -> World<'m> {
        let (records, owner) = (MemoryRecords::default(), OwnerKey::random().unwrap());
        let signs = Box::new(OwnerKey::of(owner.private(), owner.public_key()).unwrap());
        let made = parts(&records, Box::new(Nowhere), &Lines::default(), "host");
        group::create(1, made, signs, "Mac", laptop().says()).unwrap();
        let mut w = World {
            office,
            net: Network::default(),
            now: SECOND,
            log: Lines::default(),
            owner,
            devices: Vec::new(),
            posts: Vec::new(),
            on: Vec::new(),
            still: Vec::new(),
            memory,
        };
        w.starts(HOST, &records, Box::new(Nowhere));
        let server = w.office.place();
        if server != Address::project() {
            let (now, owner) = (w.now, w.owner());
            w.host().set_server(now, owner, server).unwrap();
        }
        let now = w.now;
        w.host().internet(now, true).unwrap();
        w.run();
        w
    }

    /// Starts the device `at` from its records.
    pub fn starts(&mut self, at: usize, records: &MemoryRecords, transport: Box<dyn Transport>) {
        let post = Post::default();
        let mut p = parts(records, transport, &self.log, if at == HOST { "host" } else { "new" });
        p.mail = Box::new(post.clone());
        let memory = (self.memory)();
        let about = if at == HOST { laptop() } else { phone(KeyPlace::Hardware) };
        let member = Member::start(time(self.now), memory, p, about, Times::default()).unwrap();
        let device = Device::new(member, records.clone());
        if at == self.devices.len() {
            self.devices.push(device);
            self.posts.push(post);
            self.on.push(true);
            self.still.push(false);
        } else {
            (self.devices[at], self.posts[at]) = (device, post);
        }
    }

    /// The device `at` starts again.
    pub fn restart(&mut self, at: usize) {
        let records = self.devices[at].records.clone();
        if let Some(desk) = self.posts[at].0.lock().unwrap().take() {
            desk.connect(false);
        }
        self.starts(at, &records, Box::new(Nowhere));
    }

    pub fn host(&mut self) -> &mut Member<'m> {
        &mut self.devices[HOST].member
    }

    pub fn owner(&self) -> Box<OwnerKey> {
        Box::new(OwnerKey::of(self.owner.private(), self.owner.public_key()).unwrap())
    }

    /// The person makes an invitation at the host.
    pub fn invite(&mut self, seconds: u32) -> Zeroizing<String> {
        let now = self.now;
        self.host().open_door(now).unwrap();
        self.engine(HOST);
        self.host().invite(now, seconds, &Tier::NO_PASS).unwrap()
    }

    pub fn joins(&mut self, line: &str) -> Result<usize, Error> {
        self.joins_over(line, Box::new(Nowhere))
    }

    pub fn joins_over(&mut self, line: &str, transport: Box<dyn Transport>) -> Result<usize, Error> {
        let (records, post) = (MemoryRecords::default(), Post::default());
        let mut p = parts(&records, transport, &self.log, "new");
        p.mail = Box::new(post.clone());
        let memory = (self.memory)();
        let about = phone(KeyPlace::Hardware);
        let time = time(self.now);
        let (member, _) = Member::join(time, memory, p, about, Times::default(), "Phone", Meet::Link(line))?;
        self.devices.push(Device::new(member, records));
        self.posts.push(post);
        self.on.push(true);
        self.still.push(false);
        Ok(self.devices.len() - 1)
    }

    /// The host is on its network too, from now on.
    pub fn host_is_near(&mut self) {
        let (id, records) = (self.devices[HOST].id(), self.devices[HOST].records.clone());
        if let Some(desk) = self.posts[HOST].0.lock().unwrap().take() {
            desk.connect(false);
        }
        let near = Box::new(self.net.join(id));
        self.starts(HOST, &records, near);
        self.run();
    }

    /// A new device on the network of the host, whose person takes its code: it is
    /// in, and its way over the internet is off.
    pub fn joins_near(&mut self) -> usize {
        let (records, post) = (MemoryRecords::default(), Post::default());
        let place = self.net.join_new();
        let (addrs, memory) = (place.addrs(), (self.memory)());
        let mut p = parts(&records, Box::new(place), &self.log, "new");
        p.mail = Box::new(post.clone());
        let about = phone(KeyPlace::Hardware);
        let (member, shown) =
            Member::join(time(self.now), memory, p, about, Times::default(), "Phone", Meet::Show(addrs)).unwrap();
        self.devices.push(Device::new(member, records));
        self.posts.push(post);
        self.on.push(true);
        self.still.push(false);
        let now = self.now;
        self.host().take_code(now, CODE_S, group::Came::Link(&shown.link)).unwrap();
        self.run();
        let id = self.asks();
        self.admit(id);
        self.run();
        self.net.admitted(id);
        self.wait(10 * SECOND);
        let at = self.devices.len() - 1;
        self.is_in(at);
        at
    }

    /// Does for a device what its engine does: its mailbox is open where the core
    /// wants it, and its door too.
    pub fn engine(&mut self, at: usize) {
        let away = self.devices[at].member.away();
        let mut post = self.posts[at].0.lock().unwrap();
        let Some((_, secret)) = away.mailbox() else {
            if let Some(desk) = post.take() {
                desk.connect(false);
            }
            return;
        };
        let desk = post.get_or_insert_with(|| self.office.desk(secret));
        desk.connect(self.on[at] && !self.still[at]);
        desk.doors(away);
    }

    /// Everybody does what there is to do now. The answer is when somebody has more.
    pub fn run(&mut self) -> Option<u64> {
        loop {
            let before = (self.office.put(), self.net.sent());
            let mut due = None;
            for d in (0..self.devices.len()).filter(|d| !self.still[*d]).collect::<Vec<_>>() {
                due = due.into_iter().chain(self.devices[d].drive(self.now)).min();
                self.engine(d);
                due = due.into_iter().chain(self.devices[d].drive(self.now)).min();
            }
            if (self.office.put(), self.net.sent()) == before {
                return due;
            }
        }
    }

    pub fn wait(&mut self, ms: u64) {
        let until = self.now + ms;
        while let Some(due) = self.run().filter(|due| *due <= until) {
            self.time(due.max(self.now + 1));
        }
        self.time(until);
        self.run();
    }

    pub fn time(&mut self, now: u64) {
        self.now = now;
        self.office.time(now / 1000);
    }

    /// The program of a device does nothing, or goes on.
    pub fn sleeps(&mut self, at: usize, still: bool) {
        self.still[at] = still;
        self.engine(at);
    }

    /// The person turns the internet on at a device.
    pub fn internet(&mut self, at: usize) {
        let now = self.now;
        self.devices[at].member.internet(now, true).unwrap();
    }

    /// Whether the device `at` has met `other`.
    pub fn meets(&self, at: usize, other: usize) -> bool {
        let id = self.devices[other].id();
        self.devices[at].member.devices().iter().any(|d| d.peer.id == id && d.near)
    }

    /// A device loses its connection to the server, or has it again.
    pub fn connects(&mut self, at: usize, on: bool) {
        self.on[at] = on;
        self.engine(at);
    }

    /// The new device that the host asks its person about.
    pub fn asks(&mut self) -> DeviceId {
        let steps = self.devices[HOST].steps();
        let [Step::Asks { device, name, by: None, .. }] = &steps[..] else { panic!("{steps:?}\n{}", self.said()) };
        assert_eq!(name, "Phone");
        *device
    }

    pub fn admit(&mut self, device: DeviceId) {
        let (now, owner) = (self.now, self.owner());
        self.host().admit(now, owner, device, "Phone").unwrap();
    }

    pub fn is_in(&mut self, at: usize) {
        let id = self.devices[at].id();
        let (new, host) = (self.devices[at].steps(), self.devices[HOST].steps());
        assert_eq!(new.last(), Some(&Step::In(id)), "{new:?}\n{}", self.said());
        assert_eq!(host, [Step::In(id)], "{}", self.said());
        let says = phone(KeyPlace::Hardware).says();
        assert_eq!(self.host().settings().says(id), says, "{}", self.said());
        self.copied(HOST, at, "hello");
        self.copied(at, HOST, "and back");
    }

    /// What is copied at one device is at the other a moment later.
    pub fn copied(&mut self, from: usize, to: usize, text: &str) {
        let now = self.now;
        let content = Content { text: Zeroizing::new(text.into()), ..Content::default() };
        self.devices[from].member.copy(now, content).unwrap();
        self.wait(5 * SECOND);
        let there = self.devices[to].member.current().and_then(|h| h.text.as_ref().map(|t| t.to_string()));
        assert_eq!(there.as_deref(), Some(text), "{}", self.said());
    }

    /// How many doors the host has, open or not closed yet.
    pub fn doors(&mut self) -> usize {
        let away = self.host().away();
        away.left().len() + usize::from(away.door().is_some())
    }

    pub fn said(&self) -> String {
        self.log.lock().unwrap().join("\n")
    }

    /// The name of the mailbox that is the door. It is in the invitation, which
    /// nobody reads but its device: this takes it from the record of the host.
    pub fn door(&mut self) -> Option<Name> {
        let (_, secret) = self.host().away().door().cloned()?;
        Some(Owner::new(secret).putter(&Tier::NO_PASS).name)
    }
}
