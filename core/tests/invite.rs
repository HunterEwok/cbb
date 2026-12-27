// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A new device joins from another network, over the server of the group
//! (docs/bus-joining.md, "From another network"), on the real bus and a server
//! in memory.

#[allow(dead_code, reason = "the tests of joining.rs use the rest of it")]
mod home;

use std::sync::{Arc, Mutex};

use cbb_core::bus::DeviceId;
use cbb_core::bus::card::Card;
use cbb_core::bus::clip::{Content, Times};
use cbb_core::bus::error::Error;
use cbb_core::bus::group::{self, Meet};
use cbb_core::bus::joining::{INVITE_MAX_S, INVITE_S, Invite, Link, Over, Step};
use cbb_core::bus::mail::{self, Came, Fails, Mail, Office};
use cbb_core::bus::mark::KeyPlace;
use cbb_core::bus::member::Member;
use cbb_core::bus::memory::{Memory, Room};
use cbb_core::bus::node::Signer as _;
use cbb_core::bus::owner::OwnerKey;
use cbb_core::bus::records::MemoryRecords;
use cbb_core::bus::transport::{Network, Nowhere, Transport};
use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::names::Name;
use cbb_core::mailbox::tiers::Tier;
use home::{Device, Lines, laptop, parts, phone, time};
use zeroize::Zeroizing;

const HOST: usize = 0;
const SECOND: u64 = 1_000;
const MINUTE: u64 = 60 * SECOND;
const HOUR: u64 = 60 * MINUTE;

/// The way of a device to the server: none until its mailbox is there.
#[derive(Clone, Default)]
struct Post(Arc<Mutex<Option<mail::Desk>>>);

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
struct World {
    office: Office,
    now: u64,
    log: Lines,
    owner: OwnerKey,
    devices: Vec<Device>,
    posts: Vec<Post>,
    /// Who is connected to the server.
    on: Vec<bool>,
}

impl World {
    /// A group of one host, which uses the internet.
    fn new() -> World {
        World::at(Office::default())
    }

    fn at(office: Office) -> World {
        let (records, owner) = (MemoryRecords::default(), OwnerKey::random().unwrap());
        let signs = Box::new(OwnerKey::of(owner.private(), owner.public_key()).unwrap());
        let made = parts(&records, Box::new(Nowhere), &Lines::default(), "host");
        group::create(1, made, signs, "Mac", laptop().says()).unwrap();
        let mut w = World {
            office,
            now: SECOND,
            log: Lines::default(),
            owner,
            devices: Vec::new(),
            posts: Vec::new(),
            on: Vec::new(),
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
    fn starts(&mut self, at: usize, records: &MemoryRecords, transport: Box<dyn Transport>) {
        let post = Post::default();
        let mut p = parts(records, transport, &self.log, if at == HOST { "host" } else { "new" });
        p.mail = Box::new(post.clone());
        let memory: &'static mut Memory = Box::leak(Box::new(p.memory(Room::group(16)).unwrap()));
        let about = if at == HOST { laptop() } else { phone(KeyPlace::Hardware) };
        let member = Member::start(time(self.now), memory, p, about, Times::default()).unwrap();
        let device = Device::new(member, records.clone());
        if at == self.devices.len() {
            self.devices.push(device);
            self.posts.push(post);
            self.on.push(true);
        } else {
            (self.devices[at], self.posts[at]) = (device, post);
        }
    }

    /// The device `at` starts again.
    fn restart(&mut self, at: usize) {
        let records = self.devices[at].records.clone();
        if let Some(desk) = self.posts[at].0.lock().unwrap().take() {
            desk.connect(false);
        }
        self.starts(at, &records, Box::new(Nowhere));
    }

    fn host(&mut self) -> &mut Member<'static> {
        &mut self.devices[HOST].member
    }

    fn owner(&self) -> Box<OwnerKey> {
        Box::new(OwnerKey::of(self.owner.private(), self.owner.public_key()).unwrap())
    }

    /// The person makes an invitation at the host.
    fn invite(&mut self, seconds: u32) -> Zeroizing<String> {
        let now = self.now;
        self.host().open_door(now).unwrap();
        self.engine(HOST);
        self.host().invite(now, seconds, &Tier::NO_PASS).unwrap()
    }

    fn joins(&mut self, line: &str) -> Result<usize, Error> {
        self.joins_over(line, Box::new(Nowhere))
    }

    fn joins_over(&mut self, line: &str, transport: Box<dyn Transport>) -> Result<usize, Error> {
        let (records, post) = (MemoryRecords::default(), Post::default());
        let mut p = parts(&records, transport, &self.log, "new");
        p.mail = Box::new(post.clone());
        let memory: &'static mut Memory = Box::leak(Box::new(p.memory(Room::group(16)).unwrap()));
        let about = phone(KeyPlace::Hardware);
        let time = time(self.now);
        let (member, _) = Member::join(time, memory, p, about, Times::default(), "Phone", Meet::Link(line))?;
        self.devices.push(Device::new(member, records));
        self.posts.push(post);
        self.on.push(true);
        Ok(self.devices.len() - 1)
    }

    /// Does for a device what its engine does: its mailbox is open where the core
    /// wants it, and its door too.
    fn engine(&mut self, at: usize) {
        let away = self.devices[at].member.away();
        let mut post = self.posts[at].0.lock().unwrap();
        let Some((_, secret)) = away.mailbox() else {
            if let Some(desk) = post.take() {
                desk.connect(false);
            }
            return;
        };
        let desk = post.get_or_insert_with(|| self.office.desk(secret));
        desk.connect(self.on[at]);
        desk.doors(away);
    }

    /// Everybody does what there is to do now. The answer is when somebody has more.
    fn run(&mut self) -> Option<u64> {
        loop {
            let before = self.office.put();
            let mut due = None;
            for d in 0..self.devices.len() {
                due = due.into_iter().chain(self.devices[d].drive(self.now)).min();
                self.engine(d);
                due = due.into_iter().chain(self.devices[d].drive(self.now)).min();
            }
            if self.office.put() == before {
                return due;
            }
        }
    }

    fn wait(&mut self, ms: u64) {
        let until = self.now + ms;
        while let Some(due) = self.run().filter(|due| *due <= until) {
            self.time(due.max(self.now + 1));
        }
        self.time(until);
        self.run();
    }

    fn time(&mut self, now: u64) {
        self.now = now;
        self.office.time(now / 1000);
    }

    /// A device loses its connection to the server, or has it again.
    fn connects(&mut self, at: usize, on: bool) {
        self.on[at] = on;
        self.engine(at);
    }

    /// The new device that the host asks its person about.
    fn asks(&mut self) -> DeviceId {
        let steps = self.devices[HOST].steps();
        let [Step::Asks { device, name, by: None, .. }] = &steps[..] else { panic!("{steps:?}\n{}", self.said()) };
        assert_eq!(name, "Phone");
        *device
    }

    fn admit(&mut self, device: DeviceId) {
        let (now, owner) = (self.now, self.owner());
        self.host().admit(now, owner, device, "Phone").unwrap();
    }

    fn is_in(&mut self, at: usize) {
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
    fn copied(&mut self, from: usize, to: usize, text: &str) {
        let now = self.now;
        let content = Content { text: Zeroizing::new(text.into()), ..Content::default() };
        self.devices[from].member.copy(now, content).unwrap();
        self.wait(5 * SECOND);
        let there = self.devices[to].member.current().and_then(|h| h.text.as_ref().map(|t| t.to_string()));
        assert_eq!(there.as_deref(), Some(text), "{}", self.said());
    }

    /// How many doors the host has, open or not closed yet.
    fn doors(&mut self) -> usize {
        let away = self.host().away();
        away.left().len() + usize::from(away.door().is_some())
    }

    fn said(&self) -> String {
        self.log.lock().unwrap().join("\n")
    }
}

/// The name of the mailbox of a door is in its invitation, which nobody reads but
/// its device: the test takes it from the record of the host.
fn door(w: &mut World) -> Name {
    let (_, secret) = w.host().away().door().cloned().expect("a door is open");
    cbb_core::mailbox::ask::Owner::new(secret).putter(&Tier::NO_PASS).name
}

#[test]
fn a_device_joins_from_another_network() {
    let mut w = World::new();
    let line = w.invite(INVITE_S);
    assert!(line.starts_with("cbb://join#") && line.len() < 1024, "{}", line.len());
    let new = w.joins(&line).unwrap();
    w.run();
    let id = w.asks();
    assert_eq!(id, w.devices[new].id());
    assert_eq!(w.devices[new].steps(), [Step::Waits]);
    assert_eq!(w.doors(), 1, "the person did not decide yet");
    w.admit(id);
    w.wait(5 * SECOND);
    w.is_in(new);
    assert_eq!(w.doors(), 0);
    // Its mailbox is in the settings that the owner signed once, with the device.
    let settings = w.host().settings().clone();
    assert!(settings.cards.iter().any(|(d, _)| *d == id), "{}", w.said());
}

/// Its own server lies in the invitation with its path.
#[test]
fn a_device_joins_over_the_server_of_the_person() {
    let link = "cbb://server?addr=server.example.org:8765&path=0123456789abcdefghijklmnopqrstuvwxyz";
    let Ok(server) = Address::from_link(link) else { panic!("no such link") };
    let mut w = World::at(Office::at(server.clone()));
    let line = w.invite(INVITE_S);
    let Ok(Link::Invite(i)) = Link::read(&line) else { panic!("no invitation") };
    assert_eq!(i.server, server);
    let new = w.joins(&line).unwrap();
    w.run();
    let id = w.asks();
    w.admit(id);
    w.wait(5 * SECOND);
    w.is_in(new);
    // The log says nothing of what opens the server or the group.
    let said = w.said();
    for secret in ["0123456789abcdef", "cbb://", &line["cbb://join#".len()..][..20]] {
        assert!(!said.contains(secret), "{secret}: {said}");
    }
}

/// The host hears the new device whenever it comes back to the server, as long as
/// the invitation is good.
#[test]
fn an_invitation_waits_for_a_host_that_sleeps() {
    let mut w = World::new();
    let line = w.invite(INVITE_MAX_S);
    w.connects(HOST, false);
    let new = w.joins(&line).unwrap();
    w.wait(20 * HOUR);
    assert_eq!(w.devices[new].steps(), []);
    let name = door(&mut w);
    let (put, _) = w.office.put();
    assert!(put < 40, "it says the same {put} times in 20 hours");
    assert!((1..=4).contains(&w.office.lie(name)), "{} units lie there", w.office.lie(name));
    w.connects(HOST, true);
    w.wait(5 * SECOND);
    let id = w.asks();
    w.admit(id);
    w.wait(5 * SECOND);
    w.is_in(new);
}

/// A phone is away from the screen while the person decides.
#[test]
fn a_new_device_may_sleep_while_it_waits() {
    let mut w = World::new();
    let line = w.invite(INVITE_S);
    let new = w.joins(&line).unwrap();
    w.run();
    let id = w.asks();
    w.connects(new, false);
    w.wait(30 * MINUTE);
    w.admit(id);
    w.wait(30 * MINUTE);
    assert_eq!(w.devices[new].steps(), [Step::Waits]);
    w.connects(new, true);
    w.wait(5 * SECOND);
    w.is_in(new);
}

#[test]
fn a_refused_device_hears_it_and_the_door_closes() {
    let mut w = World::new();
    let line = w.invite(INVITE_S);
    let new = w.joins(&line).unwrap();
    w.run();
    w.asks();
    let now = w.now;
    w.host().refuse(now).unwrap();
    w.run();
    assert_eq!(w.devices[new].steps(), [Step::Waits, Step::Refused], "{}", w.said());
    assert_eq!(w.doors(), 0);
    // The invitation is over whole: the one it was for needs another.
    let right = w.joins(&line).unwrap();
    w.wait(SECOND);
    assert_eq!(w.devices[right].steps(), [Step::Over(Over::Closed)]);
    assert_eq!(w.devices[HOST].steps(), []);
}

/// Whoever comes second learns that somebody else has it.
#[test]
fn an_invitation_serves_one_device() {
    let mut w = World::new();
    let line = w.invite(INVITE_S);
    let first = w.joins(&line).unwrap();
    w.run();
    let id = w.asks();
    let second = w.joins(&line).unwrap();
    w.run();
    assert_eq!(w.devices[second].steps(), [Step::Over(Over::Used)], "{}", w.said());
    assert_eq!(w.devices[HOST].steps(), []);
    w.admit(id);
    w.wait(5 * SECOND);
    w.is_in(first);
}

/// The owner signs something else while an invitation waits, and the owner key changes
/// with it: the invitation is as good as before.
#[test]
fn an_invitation_outlives_another_change_of_the_group() {
    let mut w = World::new();
    let line = w.invite(INVITE_S);
    let first = w.joins(&line).unwrap();
    w.run();
    let gone = w.asks();
    w.admit(gone);
    w.wait(5 * SECOND);
    w.is_in(first);
    let line = w.invite(INVITE_S);
    let (now, owner) = (w.now, w.owner());
    w.host().set_alone(now, owner, true).unwrap();
    w.wait(5 * SECOND);
    let (now, owner) = (w.now, w.owner());
    w.host().remove(now, owner, &[gone]).unwrap();
    w.wait(5 * SECOND);
    let _ = w.devices[HOST].steps();
    let new = w.joins(&line).unwrap();
    w.run();
    let id = w.asks();
    w.admit(id);
    w.wait(5 * SECOND);
    w.is_in(new);
    assert_eq!(w.doors(), 0);
}

/// Two come at the same moment: one of them asks, the other one hears why not.
#[test]
fn two_that_come_at_once_are_told_apart() {
    let mut w = World::new();
    let line = w.invite(INVITE_S);
    w.connects(HOST, false);
    let (a, b) = (w.joins(&line).unwrap(), w.joins(&line).unwrap());
    w.run();
    w.connects(HOST, true);
    w.wait(MINUTE);
    let id = w.asks();
    let (first, second) = if w.devices[a].id() == id { (a, b) } else { (b, a) };
    assert_eq!(w.devices[second].steps(), [Step::Over(Over::Used)], "{}", w.said());
    w.admit(id);
    w.wait(5 * SECOND);
    w.is_in(first);
}

#[test]
fn an_invitation_ends_with_its_time() {
    let mut w = World::new();
    let line = w.invite(60);
    w.wait(61 * SECOND);
    assert_eq!(w.devices[HOST].steps(), [Step::Over(Over::Late)]);
    assert_eq!(w.doors(), 0);
    // The clock of the new device may be a little behind: the server says it.
    let new = w.joins(&line).unwrap();
    w.wait(SECOND);
    assert_eq!(w.devices[new].steps(), [Step::Over(Over::Closed)]);
    w.wait(HOUR);
    let late = w.joins(&line).unwrap_err();
    assert!(matches!(late, Error::Rule { code: "join/invite_late", .. }), "{late}");
}

/// A server that nobody reaches is no closed door.
#[test]
fn a_new_device_waits_for_a_server_that_does_not_answer() {
    let mut w = World::new();
    let line = w.invite(INVITE_S);
    w.office.up(false);
    let new = w.joins(&line).unwrap();
    w.wait(30 * MINUTE);
    assert_eq!(w.devices[new].steps(), []);
    w.office.up(true);
    w.wait(5 * SECOND);
    let id = w.asks();
    w.admit(id);
    w.wait(5 * SECOND);
    w.is_in(new);

    // Nor does it wait for longer than the invitation is good.
    let line = w.invite(INVITE_S);
    w.office.up(false);
    let new = w.joins(&line).unwrap();
    w.wait(2 * HOUR);
    assert_eq!(w.devices[new].steps(), [Step::Over(Over::Late)]);
}

#[test]
fn the_person_ends_an_invitation() {
    let mut w = World::new();
    let line = w.invite(INVITE_S);
    let new = w.joins(&line).unwrap();
    w.run();
    w.asks();
    let now = w.now;
    w.host().stop_joining(now).unwrap();
    w.wait(20 * SECOND);
    assert_eq!(w.devices[new].steps(), [Step::Waits, Step::Refused]);
    assert_eq!(w.doors(), 0);
    // So does another one.
    let first = w.invite(INVITE_S);
    let new = w.joins(&first).unwrap();
    w.connects(new, false);
    w.invite(INVITE_S);
    w.connects(new, true);
    w.wait(20 * SECOND);
    assert_eq!(w.devices[new].steps(), [Step::Over(Over::Closed)]);
}

/// The code does not outlive a restart: the door closes as soon as the host is
/// back, and the new device hears it.
#[test]
fn a_restart_of_the_host_ends_the_invitation() {
    for asked in [false, true] {
        let mut w = World::new();
        let line = w.invite(INVITE_S);
        let mut new = None;
        if asked {
            new = Some(w.joins(&line).unwrap());
            w.run();
            w.asks();
        }
        w.restart(HOST);
        w.run();
        assert_eq!(w.doors(), 0);
        let new = new.unwrap_or_else(|| w.joins(&line).unwrap());
        w.wait(MINUTE);
        assert_eq!(w.devices[new].steps().last(), Some(&Step::Over(Over::Closed)), "asked {asked}: {}", w.said());
        assert_eq!(w.devices[HOST].steps(), []);
    }
}

/// Without the internet nobody invites, and turning it off ends what goes on.
#[test]
fn an_invitation_needs_the_internet() {
    let mut w = World::new();
    w.invite(INVITE_S);
    let now = w.now;
    w.host().internet(now, false).unwrap();
    w.run();
    assert_eq!(w.devices[HOST].steps(), [Step::Over(Over::Closed)]);
    let e = w.host().open_door(now).unwrap_err();
    assert!(matches!(e, Error::Rule { code: "away/off", .. }), "{e}");
    assert_eq!(w.doors(), 1, "nobody reaches the server to close it");
    w.host().internet(now, true).unwrap();
    w.run();
    assert_eq!(w.doors(), 0);
}

/// The group goes to another server: nobody meets at the one before.
#[test]
fn another_server_ends_the_invitation() {
    let mut w = World::new();
    w.invite(INVITE_S);
    let (now, owner) = (w.now, w.owner());
    let other = Address::typed("server.example.org:8765").unwrap();
    w.host().set_server(now, owner, other).unwrap();
    w.run();
    assert_eq!(w.devices[HOST].steps(), [Step::Over(Over::Closed)]);
}

/// Each thing that goes over the server is lost once, comes twice, or its answer is
/// lost: the device comes in all the same.
#[test]
fn whatever_is_lost_on_the_way() {
    let mut at = 0;
    loop {
        let mut most = 0;
        for how in [Fails::Lost, Fails::Unsaid, Fails::Twice] {
            let mut w = World::new();
            let line = w.invite(INVITE_S);
            let (before, _) = w.office.put();
            w.office.fails(before + at, how);
            let new = w.joins(&line).unwrap();
            w.wait(MINUTE);
            let id = w.asks();
            w.admit(id);
            w.wait(3 * MINUTE);
            assert!(w.devices[HOST].steps.last() == Some(&Step::In(id)), "{how:?} of {at}: {}", w.said());
            most = w.office.put().0 - before;
            w.is_in(new);
        }
        at += 1;
        if at >= most.min(40) {
            break;
        }
    }
}

/// An invitation says all that a device needs, in one form.
#[test]
fn an_invitation_reads_as_it_was_written() {
    let mut w = World::new();
    let line = w.invite(INVITE_S);
    let Ok(Link::Invite(i)) = Link::read(&format!(" {}\n", *line)) else { panic!("no invitation") };
    assert_eq!(*Link::Invite(i.clone()).text(), *line);
    assert_eq!(i.server, Address::project());
    for cut in ["cbb://join#".len(), line.len() - 1, 40] {
        assert!(Link::read(&line[..cut]).is_err(), "{cut}");
    }
    let wall = |ms| time(ms).wall.unwrap();
    assert!(Invite::read(&line, wall(HOUR)).is_ok());
    let code = |text: &str, ms| match Invite::read(text, wall(ms)) {
        Err(Error::Rule { code, .. }) => code,
        Err(e) => panic!("{e}"),
        Ok(_) => "read",
    };
    assert_eq!(code(&line, 2 * HOUR), "join/invite_late");
    assert_eq!(code("cbb://join#AQ", 0), "join/not_invite");
    let mut later = Zeroizing::new(line.to_string());
    later.replace_range("cbb://join#".len().."cbb://join#".len() + 2, "Ag");
    assert_eq!(code(&later, 0), "join/newer");
}

/// The new device is on the network of the host after all: it stays there.
#[test]
fn a_device_that_came_over_the_server_is_met_on_the_network() {
    let net = Network::default();
    let mut w = World::new();
    let id = w.devices[HOST].id();
    let records = w.devices[HOST].records.clone();
    w.posts[HOST].0.lock().unwrap().take().unwrap().connect(false);
    w.starts(HOST, &records, Box::new(net.join(id)));
    w.run();
    let line = w.invite(INVITE_S);
    let new = w.joins_over(&line, Box::new(net.join_new())).unwrap();
    w.run();
    let id = w.asks();
    w.admit(id);
    w.run();
    net.admitted(id);
    w.wait(10 * SECOND);
    w.is_in(new);
    assert!(w.host().devices()[0].near, "{}", w.said());
    assert_eq!(w.doors(), 0);
}
