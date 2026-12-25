// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A new device joins the group of a host on the real bus
//! (docs/bus-joining.md).

use std::sync::{Arc, Mutex};

use cbb_core::bus::DeviceId;
use cbb_core::bus::clip::Times;
use cbb_core::bus::error::{Error, Kind};
use cbb_core::bus::group::{self, Came, Meet};
use cbb_core::bus::group_copy::Seals;
use cbb_core::bus::joining::{CODE_S, Link, Over, Step};
use cbb_core::bus::local::Time;
use cbb_core::bus::mark::{KeyPlace, Says};
use cbb_core::bus::member::{About, Event, Member};
use cbb_core::bus::memory::{Memory, Room};
use cbb_core::bus::node::joining::Shown;
use cbb_core::bus::node::{DeviceKey, Diagnostics, Parts, Signer as _};
use cbb_core::bus::owner::OwnerKey;
use cbb_core::bus::records::{MemoryRecords, RecordName, Records as _};
use cbb_core::bus::settings::Settings;
use cbb_core::bus::transport::{Door, Network, Nowhere, To, Transport};
use cpb::codec::MessageKind;
use zeroize::Zeroizing;

const WALL: u64 = 1_800_000_000_000;

type Lines = Arc<Mutex<Vec<String>>>;

fn parts(records: &MemoryRecords, transport: Box<dyn Transport>, log: &Lines, name: &'static str) -> Parts {
    let log = log.clone();
    Parts {
        records: Box::new(records.clone()),
        transport,
        key: DeviceKey::InRecords,
        log: Box::new(move |l| log.lock().unwrap().push(format!("{name}: {l}"))),
        diagnostics: Diagnostics::Release,
    }
}

fn time(now: u64) -> Time {
    Time { now, wall: Some(WALL + now) }
}

fn phone(key: KeyPlace) -> About {
    About { form: "phone".into(), key, ..About::default() }
}

fn laptop() -> About {
    About { form: "laptop".into(), key: KeyPlace::File, ..About::default() }
}

/// A device of the test, whose memory lives as long as the test.
struct Device {
    member: Member<'static>,
    records: MemoryRecords,
    /// What it said of a joining, and what is not looked at yet.
    steps: Vec<Step>,
    /// Its disk is full, which it may say.
    full: bool,
}

impl Device {
    fn new(member: Member<'static>, records: MemoryRecords) -> Device {
        Device { member, records, steps: Vec::new(), full: false }
    }

    fn id(&self) -> DeviceId {
        self.member.standing().me.unwrap()
    }

    fn drive(&mut self, now: u64) -> Option<u64> {
        let due = self.member.drive(now).unwrap();
        while let Some(e) = self.member.event() {
            match e {
                Event::Joining(step) => self.steps.push(step),
                Event::Problem(_) if self.full => {}
                Event::Problem(e) => panic!("{e}: {}", e.details()),
                _ => {}
            }
        }
        due
    }

    fn steps(&mut self) -> Vec<Step> {
        std::mem::take(&mut self.steps)
    }
}

/// The group of one host, and the network the others come to.
struct Home {
    net: Network,
    /// What the new devices are.
    about: About,
    now: u64,
    log: Lines,
    owner: OwnerKey,
    devices: Vec<Device>,
    /// The windows for digits that new devices opened, each once, as the
    /// network saw them; None while nobody looks.
    windows: Option<Vec<Vec<u8>>>,
}

const HOST: usize = 0;

impl Home {
    fn new() -> Home {
        Home::with(None)
    }

    /// The same, whose host seals the copy of the group with this.
    fn with(seals: Option<&Seals>) -> Home {
        let (records, log) = (MemoryRecords::default(), Lines::default());
        let owner = OwnerKey::random().unwrap();
        let signs = Box::new(OwnerKey::of(owner.private(), owner.public_key()).unwrap());
        group::create(1, parts(&records, Box::new(Nowhere), &log, "host"), signs, "Mac").unwrap();
        if let Some(seals) = seals {
            records.clone().write(RecordName::Seals, true, &seals.keep()).unwrap();
        }
        let mut home = Home {
            net: Network::default(),
            about: phone(KeyPlace::Hardware),
            now: 1_000,
            log,
            owner,
            devices: Vec::new(),
            windows: None,
        };
        let host = home.start(&records, "host");
        home.devices.push(host);
        home.run();
        home
    }

    /// Starts a device of the group from its records.
    fn start(&self, records: &MemoryRecords, name: &'static str) -> Device {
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
    fn new_device(&mut self, name: &'static str, link: Option<&str>) -> (usize, Shown) {
        let records = MemoryRecords::default();
        let place = self.net.join_new();
        let addrs = place.addrs();
        let p = parts(&records, Box::new(place), &self.log, name);
        let memory: &'static mut Memory = Box::leak(Box::new(p.memory(Room::group(16)).unwrap()));
        let meet = link.map_or(Meet::Show(addrs), Meet::Link);
        let (member, shown) =
            Member::join(time(self.now), memory, p, self.about.clone(), Times::default(), name, meet).unwrap();
        self.devices.push(Device::new(member, records));
        (self.devices.len() - 1, shown)
    }

    fn host(&mut self) -> &mut Member<'static> {
        &mut self.devices[HOST].member
    }

    fn take(&mut self, code: Came<'_>) {
        self.gets(HOST, code);
        self.run();
    }

    /// The person gives the host `at` a code; nobody does anything yet.
    fn gets(&mut self, at: usize, code: Came<'_>) {
        let now = self.now;
        self.devices[at].member.take_code(now, CODE_S, code).unwrap();
    }

    /// The host of another group on the same network.
    fn neighbour(&mut self) -> usize {
        let (records, owner) = (MemoryRecords::default(), Box::new(OwnerKey::random().unwrap()));
        group::create(1, parts(&records, Box::new(Nowhere), &self.log, "neighbour"), owner, "Neighbour").unwrap();
        let host = self.start(&records, "neighbour");
        self.devices.push(host);
        self.run();
        self.devices.len() - 1
    }

    /// Everybody does what there is to do now. The earliest time somebody has
    /// more is the answer.
    fn run(&mut self) -> Option<u64> {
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
    fn count_windows(&mut self) {
        self.net.hold();
        self.windows = Some(Vec::new());
    }

    /// Looks at every message on its way, and lets it go on. False when there
    /// is none.
    fn look(&mut self) -> bool {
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
    fn drive(&mut self) -> Option<u64> {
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
    fn wait(&mut self, ms: u64) {
        let until = self.now + ms;
        while let Some(due) = self.run().filter(|due| *due <= until) {
            self.now = due.max(self.now + 1);
        }
        self.now = until;
        self.run();
    }

    /// The device that asks the host, by its name.
    fn asks(&mut self) -> (DeviceId, String) {
        let steps = self.devices[HOST].steps();
        let [Step::Asks { device, name, says }] = &steps[..] else { panic!("{steps:?}\n{}", self.said()) };
        assert_eq!(*says, self.about.says(), "what the new device says of itself: {}", self.said());
        (*device, name.clone())
    }

    fn owner(&self) -> Box<OwnerKey> {
        Box::new(OwnerKey::of(self.owner.private(), self.owner.public_key()).unwrap())
    }

    fn admit(&mut self, device: DeviceId, name: &str) {
        let (now, owner) = (self.now, self.owner());
        self.host().admit(now, owner, device, name).unwrap();
        self.run();
    }

    /// The path between the host and the new device `at` is gone, or there
    /// again.
    fn part(&mut self, at: usize, parted: bool) {
        // Until the bus names it, the network has the new device by its place.
        let mut nobody = [0xee; 32];
        nobody[31] = u8::try_from(at).unwrap();
        for id in [DeviceId(nobody), self.devices[at].id()] {
            self.net.part(self.devices[HOST].id(), id, parted);
        }
    }

    fn said(&self) -> String {
        self.log.lock().unwrap().join("\n")
    }

    /// The new device `at` is in: it exchanges with the host.
    fn is_in(&mut self, at: usize) {
        let id = self.devices[at].id();
        let (new, host) = (self.devices[at].steps(), self.devices[HOST].steps());
        assert_eq!(new.last(), Some(&Step::In(id)), "{new:?}\n{}", self.said());
        assert_eq!(host, [Step::In(id)], "{}", self.said());
        let now = self.now;
        self.host().copy(now, Zeroizing::new("hello".into())).unwrap();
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

fn wrong(digits: &str) -> String {
    let first = if digits.starts_with('9') { '0' } else { '9' };
    format!("{first}{}", &digits[1..])
}

#[test]
fn a_device_joins_by_the_code_it_shows() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    home.run();
    home.take(Came::Link(&shown.link));
    let (id, name) = home.asks();
    assert_eq!((id, name.as_str()), (home.devices[new].id(), "Phone"));
    assert_eq!(home.devices[new].steps(), [Step::Waits]);
    assert_eq!(home.host().devices(), [], "it is nobody's before the owner said so");
    home.admit(id, "My phone");
    home.is_in(new);
    assert_eq!(home.host().devices()[0].peer.name, "My phone");
}

#[test]
fn a_device_joins_by_its_digits() {
    let mut home = Home::new();
    home.about = phone(KeyPlace::File);
    let (new, shown) = home.new_device("Phone", None);
    assert_eq!(shown.digits.len(), 8);
    home.take(Came::Digits(&format!(" {} {}", &shown.digits[..4], &shown.digits[4..])));
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
}

#[test]
fn a_device_joins_by_the_code_of_the_host() {
    let mut home = Home::new();
    let now = home.now;
    let place = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
    let line = home.host().make_code(now, CODE_S, vec![place]).unwrap();
    let (new, shown) = home.new_device("Phone", Some(&line));
    assert_eq!((shown.link.len(), shown.digits.len()), (0, 0));
    home.run();
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
}

/// One that does not say what it is is let in as one that did not.
#[test]
fn what_a_new_device_does_not_say_is_unknown() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    home.net.hold();
    let now = home.now;
    home.host().take_code(now, CODE_S, Came::Link(&shown.link)).unwrap();
    let mut kept = 0;
    loop {
        home.run();
        let flying = home.net.take_held();
        if flying.is_empty() {
            break;
        }
        for m in flying {
            // One of a later version may say what this one does not know.
            match m.bytes.as_slice() {
                [0, 7, 2, 2] => kept += 1,
                _ => home.net.deliver(&m),
            }
        }
    }
    assert!(kept > 0, "{}", home.said());
    home.net.release(true);
    let steps = home.devices[HOST].steps();
    let [Step::Asks { device, says, .. }] = &steps[..] else { panic!("{steps:?}") };
    assert_eq!(*says, Says::default());
    home.admit(*device, "Phone");
    // Its `hello` says that its key is in the hardware, which is not taken.
    let id = home.devices[new].id();
    assert_eq!(home.devices[HOST].member.settings().mark(id), None, "{}", home.said());
    assert!(home.said().contains("says Says { key: Hardware, kind: Phone } of itself"), "{}", home.said());
}

/// Anybody at the door may send a word: it is that guest's own, and says
/// nothing of the device that asks.
#[test]
fn the_word_of_another_guest_is_not_that_of_the_new_device() {
    let mut home = Home::new();
    let now = home.now;
    let place = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
    let line = home.host().make_code(now, CODE_S, vec![place]).unwrap();
    home.run();
    let mut guest = home.net.join_new();
    guest.door(Door::To(vec![place]));
    let there = guest.guests()[0].address;
    // A small device whose key is in a file.
    guest.send(To::Reply(there), &[0, 7, 1, 4]).unwrap();
    home.run();
    let (new, _) = home.new_device("Phone", Some(&line));
    home.run();
    let (id, _) = home.asks();
    guest.send(To::Reply(there), &[0, 7, 1, 4]).unwrap();
    home.run();
    home.admit(id, "Phone");
    home.is_in(new);
}

/// A device that is in the group hears what the next one is.
#[test]
fn everybody_hears_what_a_new_device_is() {
    let mut home = Home::new();
    let join = |home: &mut Home, name| {
        let (new, shown) = home.new_device(name, None);
        home.take(Came::Link(&shown.link));
        let (id, _) = home.asks();
        home.admit(id, name);
        home.is_in(new);
        (new, id)
    };
    let (first, _) = join(&mut home, "Phone");
    home.about = phone(KeyPlace::File);
    let (_, second) = join(&mut home, "Tablet");
    assert_eq!(home.devices[first].member.settings().says(second), home.about.says(), "{}", home.said());
}

/// Whom the group owner did not sign in leaves no mark, whatever failed.
#[test]
fn a_device_that_is_not_let_in_is_not_noted() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Link(&shown.link));
    let (id, _) = home.asks();
    let settings = |home: &mut Home| {
        let kept = home.devices[HOST].records.load().unwrap();
        let (_, kept) = kept.into_iter().find(|(name, _)| *name == RecordName::Settings).unwrap();
        assert_eq!(*kept, home.host().settings().keep());
        home.host().settings().clone()
    };
    let before = settings(&mut home);
    let now = home.now;
    let other = Box::new(OwnerKey::random().unwrap());
    assert!(home.host().admit(now, other, id, "Phone").is_err());
    home.run();
    assert_eq!(settings(&mut home), before);
    // No disk for the mark: nobody signs.
    home.devices[HOST].full = true;
    let disk = home.devices[HOST].records.clone();
    disk.slip(0, 28);
    let owner = home.owner();
    let e = home.host().admit(now, owner, id, "Phone").unwrap_err();
    assert!(matches!(e, Error::Record { name: RecordName::Settings, .. }), "{e:?}");
    disk.slip(usize::MAX, 28);
    assert_eq!((settings(&mut home), home.host().devices().len()), (before, 0));
    home.admit(id, "Phone");
    home.is_in(new);
}

/// A group whose settings no message would carry with one more device takes
/// none: the person hears it before the code, and at the decision too.
#[test]
fn a_group_without_room_in_its_settings_takes_no_device() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    let now = home.now;
    let full = |e: Error| assert_eq!((e.code().as_str(), e.kind()), ("group/settings_full", Kind::Refused));
    home.host().set_settings_room(Settings::longest(2) - 1);
    full(home.host().make_code(now, CODE_S, Vec::new()).map(drop).unwrap_err());
    full(home.host().take_code(now, CODE_S, Came::Link(&shown.link)).unwrap_err());
    assert!(home.said().contains("the settings of 1 and one more may have 99 bytes, at most 98"), "{}", home.said());

    home.host().set_settings_room(Settings::longest(2));
    home.take(Came::Link(&shown.link));
    let (id, _) = home.asks();
    home.host().set_settings_room(Settings::longest(2) - 1);
    let owner = home.owner();
    full(home.host().admit(now, owner, id, "Phone").unwrap_err());
    home.run();
    assert_eq!((home.host().devices(), home.host().settings().mark(id)), (vec![], None));

    home.host().set_settings_room(Settings::longest(2));
    home.admit(id, "Phone");
    home.is_in(new);
}

/// The secret of the host's code is in the QR code alone: the rest goes over the
/// network without it.
#[test]
fn the_secret_of_the_host_stays_in_its_qr_code() {
    let mut home = Home::new();
    let now = home.now;
    let place = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
    let line = home.host().make_code(now, CODE_S, vec![place]).unwrap();
    let Link::Host { secret, .. } = Link::read(&line).unwrap() else { panic!("{line:?}") };
    home.new_device("Phone", Some(&line));
    home.net.hold();
    let mut longest = 0;
    loop {
        home.run();
        let flying = home.net.take_held();
        if flying.is_empty() {
            break;
        }
        for m in flying {
            assert!(!m.bytes.windows(secret.len()).any(|w| w == secret.as_slice()), "the secret is on the network");
            // The code without it has zeros in its place.
            if m.bytes.starts_with(&[0, 4]) {
                longest = m.bytes.len();
            }
            home.net.deliver(&m);
        }
    }
    assert!(longest > 2_000, "the rest of the code did not go over the network");
    home.asks();
}

/// Nobody but the host that knows the new device refuses it.
#[test]
fn only_the_host_refuses() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    let mut guest = home.net.join_new();
    guest.door(Door::To(vec![([127, 0, 0, 1], 1).into()]));
    let there = guest.guests()[0].address;
    home.take(Came::Link(&shown.link));
    let (id, _) = home.asks();
    guest.send(To::Reply(there), &[0, 6]).unwrap();
    home.run();
    assert_eq!(home.devices[new].steps(), [Step::Waits]);
    home.admit(id, "Phone");
    home.is_in(new);
}

/// Wrong digits are said on both ends, and nothing but the person's press
/// gives the device another try.
#[test]
fn wrong_digits_need_other_ones() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Digits(&wrong(&shown.digits)));
    assert_eq!(home.devices[HOST].steps(), [Step::Wrong], "{}", home.said());
    assert_eq!(home.devices[new].steps(), [Step::Wrong]);

    // The right ones come too late, as a window takes one try. The host hears
    // so at once.
    home.take(Came::Digits(&shown.digits));
    assert_eq!(home.devices[HOST].steps(), [Step::Wrong], "{}", home.said());
    home.wait(20_000);
    assert_eq!((home.devices[HOST].steps(), home.devices[new].steps()), (vec![], vec![]));

    let now = home.now;
    let digits = home.devices[new].member.show_digits(now).unwrap();
    assert_ne!(digits, shown.digits);
    home.take(Came::Digits(&digits));
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
}

/// Somebody nearby adds a device of theirs by its digits, which are tried on
/// this one too. The person hears at once that the digits of this one are of no
/// more use, and new ones let it in.
#[test]
fn digits_that_a_neighbour_tried_are_said_to_be_wrong() {
    let mut home = Home::new();
    let near = home.neighbour();
    let (new, shown) = home.new_device("Phone", None);
    home.gets(near, Came::Digits(&wrong(&shown.digits)));
    home.run();
    assert_eq!((home.devices[near].steps(), home.devices[new].steps()), (vec![Step::Wrong], vec![Step::Wrong]));
    home.take(Came::Digits(&shown.digits));
    assert_eq!(home.devices[HOST].steps(), [Step::Wrong], "{}", home.said());

    let now = home.now;
    let digits = home.devices[new].member.show_digits(now).unwrap();
    home.take(Came::Digits(&digits));
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
}

/// Two hosts have digits at once: the new device serves one of them, and the
/// other one hears that there is nothing for it.
#[test]
fn a_new_device_serves_one_host_with_digits() {
    let mut home = Home::new();
    let near = home.neighbour();
    let (new, shown) = home.new_device("Phone", None);
    home.gets(near, Came::Digits(&shown.digits));
    home.gets(HOST, Came::Digits(&shown.digits));
    home.run();
    let steps = [near, HOST].map(|h| home.devices[h].steps());
    let asked = |s: &[Step]| matches!(s, [Step::Asks { device, .. }] if *device == home.devices[new].id());
    assert_eq!(steps.iter().filter(|s| asked(s)).count(), 1, "{steps:?}\n{}", home.said());
    assert_eq!(steps.iter().filter(|s| s[..] == [Step::Wrong]).count(), 1, "{steps:?}\n{}", home.said());
    assert_eq!(home.devices[new].steps(), [Step::Waits]);
}

/// The neighbour is gone in the middle of its try, wherever that was: the host
/// behind it gets its turn, or hears what became of the digits. It is not left
/// without a word.
#[test]
fn a_host_that_waits_for_its_turn_hears_what_became_of_it() {
    let mut asked = 0;
    for messages in 0..14 {
        let mut home = Home::new();
        let near = home.neighbour();
        let (new, shown) = home.new_device("Phone", None);
        home.run();
        home.net.hold();
        home.gets(near, Came::Digits(&wrong(&shown.digits)));
        let mut left = messages;
        while left > 0 {
            home.drive();
            let held = home.net.take_held();
            if held.is_empty() {
                break;
            }
            for m in held.iter().take(left) {
                home.net.deliver(m);
            }
            left = left.saturating_sub(held.len());
        }
        let gone = home.devices[near].id();
        home.net.set(gone, false);
        home.windows = Some(Vec::new());
        home.take(Came::Digits(&shown.digits));
        home.wait(u64::from(CODE_S) * 1_000);
        let steps = home.devices[HOST].steps();
        assert!(!steps.is_empty(), "after {messages} messages: {}", home.said());
        asked += usize::from(matches!(&steps[..], [Step::Asks { .. }, ..]));
        assert!(!home.devices[new].steps().is_empty());
    }
    assert!(asked > 0, "the host never got its turn");
}

/// The QR code is good after wrong digits, and after their time.
#[test]
fn the_code_outlives_the_digits() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Digits(&wrong(&shown.digits)));
    home.wait(u64::from(CODE_S) * 1_000);
    assert_eq!(home.devices[new].steps(), [Step::Wrong, Step::Digits(Over::Late)]);
    assert_eq!(home.devices[HOST].steps(), [Step::Wrong, Step::Over(Over::Late)]);
    home.take(Came::Link(&shown.link));
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
}

/// The host asks about a new device by a name that a list can show, whatever
/// the device calls itself.
#[test]
fn the_host_cleans_the_name_of_a_new_device() {
    for (says, asked) in [("Pho\u{202e}ne\u{200b}\n of\u{7} Ann\u{2066} ", "Phone of Ann"), ("\u{202e}\u{200b}", "?")] {
        let mut home = Home::new();
        let (new, shown) = home.new_device(says, None);
        home.take(Came::Link(&shown.link));
        let (id, name) = home.asks();
        assert_eq!((id, name.as_str()), (home.devices[new].id(), asked), "{}", home.said());
    }
}

/// Of two devices that join at once the host finds the one whose digits were
/// typed.
#[test]
fn the_digits_find_their_device() {
    let mut home = Home::new();
    let (other, _) = home.new_device("Other", None);
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Digits(&shown.digits));
    let steps = home.devices[HOST].steps();
    let id = home.devices[new].id();
    assert_eq!(
        steps,
        [Step::Wrong, Step::Asks { device: id, name: "Phone".into(), says: home.about.says() }],
        "{}",
        home.said()
    );
    assert_eq!(home.devices[other].steps(), [Step::Wrong]);
    home.admit(id, "Phone");
    home.is_in(new);
}

#[test]
fn a_refused_device_hears_it() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Link(&shown.link));
    home.asks();
    let now = home.now;
    home.host().stop_joining(now).unwrap();
    home.run();
    assert_eq!(home.devices[new].steps(), [Step::Waits, Step::Refused]);
    // And the next one joins.
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Link(&shown.link));
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
}

/// The connection breaks while the person decides, and the decision comes
/// while there is none.
#[test]
fn a_device_comes_back_to_the_door() {
    for (late, own) in [(false, true), (true, true), (false, false), (true, false)] {
        let mut home = Home::new();
        let now = home.now;
        let place = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
        let new = if own {
            let (new, shown) = home.new_device("Phone", None);
            home.take(Came::Link(&shown.link));
            new
        } else {
            let line = home.host().make_code(now, CODE_S, vec![place]).unwrap();
            home.new_device("Phone", Some(&line)).0
        };
        home.run();
        let (id, _) = home.asks();
        let host = home.devices[HOST].id();
        home.net.part(host, id, true);
        home.wait(5_000);
        if late {
            home.admit(id, "Phone");
            home.wait(5_000);
        }
        home.net.part(host, id, false);
        home.wait(10_000);
        if !late {
            home.admit(id, "Phone");
        }
        home.is_in(new);
    }
}

/// A host that is gone for good is not waited for.
#[test]
fn a_new_device_gives_up_a_host_that_is_gone() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Link(&shown.link));
    let (id, _) = home.asks();
    let host = home.devices[HOST].id();
    home.net.part(host, id, true);
    home.wait(130_000);
    assert_eq!(home.devices[new].steps(), [Step::Waits, Step::Over(Over::Lost)]);
    // The host learns it when it admits the device and that does not come.
    home.admit(id, "Phone");
    home.wait(130_000);
    assert_eq!(home.devices[HOST].steps(), [Step::Over(Over::Lost)]);
}

/// The host that starts again has no request left: nobody is asked about it,
/// and it takes no place from the next ones.
#[test]
fn a_restart_of_the_host_drops_the_request() {
    let mut home = Home::new();
    for _ in 0..3 {
        let (_, shown) = home.new_device("Phone", None);
        home.take(Came::Link(&shown.link));
        let (id, _) = home.asks();
        let records = home.devices[HOST].records.clone();
        home.devices[HOST] = home.start(&records, "host");
        home.run();
        let (now, owner) = (home.now, OwnerKey::of(home.owner.private(), home.owner.public_key()).unwrap());
        let e = home.host().admit(now, Box::new(owner), id, "Phone").unwrap_err();
        assert_eq!(e.code(), "join/gone");
    }
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Link(&shown.link));
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
}

/// A device asks while the disk of the host is full: the person hears that it was
/// not saved, and nobody is in the group who is not. Once the disk takes it, the
/// request of before does not stand in the way of the next one.
#[test]
fn a_request_that_is_not_saved_is_asked_again() {
    for by_host in [false, true] {
        let mut home = Home::new();
        let now = home.now;
        let place = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
        let full = home.devices[HOST].records.clone();
        let line = by_host.then(|| home.host().make_code(now, CODE_S, vec![place]).unwrap());
        let (_, shown) = home.new_device("Phone", line.as_ref().map(|l| l.as_str()));
        full.fail(Some(28));
        if !by_host {
            home.host().take_code(now, CODE_S, Came::Link(&shown.link)).unwrap();
        }
        home.devices[HOST].full = true;
        home.run();
        assert_eq!(home.devices[HOST].steps(), [Step::Over(Over::Unsaved)], "{by_host} {}", home.said());
        assert!(home.host().devices().is_empty());

        // The disk is still full: the host keeps its session, and says why there
        // is no code.
        let e = home.host().make_code(now, CODE_S, Vec::new()).unwrap_err();
        assert!(e.details().contains("28"), "{}", e.details());

        full.fail(None);
        home.devices[HOST].full = false;
        let (new, shown) = home.new_device("Tablet", None);
        home.take(Came::Link(&shown.link));
        let (id, name) = home.asks();
        assert_eq!(name, "Tablet");
        home.admit(id, "Tablet");
        home.is_in(new);
        assert_eq!(home.host().devices().len(), 1);
    }
}

/// The host could not write a record of the device it let in before, each in
/// turn, and cannot yet when the person lets the next one in: it says so, and
/// lets that one in when it is asked again.
#[test]
fn a_device_after_one_that_was_not_all_written_is_let_in_or_not() {
    let mut refused = 0;
    for after in 0.. {
        let mut home = Home::new();
        let disk = home.devices[HOST].records.clone();
        let (_, shown) = home.new_device("Phone", None);
        home.take(Came::Link(&shown.link));
        let (phone, _) = home.asks();
        home.devices[HOST].full = true;
        disk.slip(after, 28);
        let (now, owner) = (home.now, home.owner());
        let _ = home.host().admit(now, owner, phone, "Phone");
        if disk.slips() {
            break;
        }
        home.run();
        home.devices[HOST].steps();

        let (new, shown) = home.new_device("Tablet", None);
        home.take(Came::Link(&shown.link));
        let (tablet, _) = home.asks();
        disk.slip(0, 28);
        let owner = home.owner();
        let answer = home.host().admit(now, owner, tablet, "Tablet");
        let there = home.host().devices().iter().any(|d| d.peer.id == tablet);
        assert_eq!(there, answer.is_ok(), "{after}: {answer:?}: {}", home.said());
        disk.slip(usize::MAX, 28);
        if let Err(e) = answer {
            refused += 1;
            assert_eq!(e.code(), "bus/record", "{after}: {}", home.said());
            home.admit(tablet, "Tablet");
        }
        // What was not written goes on by itself.
        home.wait(60_000);
        home.is_in(new);
    }
    // The change before waits for its last records, or for them to be deleted.
    assert!(refused > 1, "{refused}");
}

/// The person closes the screen after the time of the code passed, and before
/// the host noticed.
#[test]
fn a_code_that_is_over_closes() {
    let mut home = Home::new();
    let now = home.now;
    home.host().make_code(now, 1, Vec::new()).unwrap();
    home.now += 1_000;
    let now = home.now;
    home.host().stop_joining(now).unwrap();
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Link(&shown.link));
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
}

/// The line of a host's code that is of no use: another device joined with it,
/// its screen is closed, or the host is gone. The new device cannot tell these
/// apart, and looks for no longer than such a code lives.
#[test]
fn a_new_device_stops_looking_for_the_host() {
    for used in [Some(true), Some(false), None] {
        let mut home = Home::new();
        let now = home.now;
        let place = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
        let line = home.host().make_code(now, CODE_S, vec![place]).unwrap();
        match used {
            Some(true) => {
                let (first, _) = home.new_device("Phone", Some(&line));
                home.run();
                let (id, _) = home.asks();
                home.admit(id, "Phone");
                home.is_in(first);
                // The host shows another code: its door is open.
                home.host().make_code(now, CODE_S, vec![place]).unwrap();
            }
            Some(false) => home.host().stop_joining(now).unwrap(),
            None => {}
        }
        let (new, _) = home.new_device("Tablet", Some(&line));
        if used.is_none() {
            home.part(new, true);
        }
        let began = home.now;
        home.wait(u64::from(CODE_S) * 1000 - 1);
        assert_eq!(home.devices[new].steps(), [], "used: {used:?}");
        let now = home.now;
        assert_eq!(home.devices[new].drive(now), Some(now + 1), "it wakes for that");
        home.wait(1);
        assert_eq!(home.devices[new].steps(), [Step::Over(Over::Late)], "used: {used:?}");
        assert_eq!(home.now, began + u64::from(CODE_S) * 1000);
    }
}

/// The person at the host takes their time: the new device that it knows waits
/// for longer than a code lives.
#[test]
fn a_new_device_waits_for_the_person() {
    let mut home = Home::new();
    let now = home.now;
    let place = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
    let line = home.host().make_code(now, CODE_S, vec![place]).unwrap();
    let (new, _) = home.new_device("Phone", Some(&line));
    home.run();
    let (id, _) = home.asks();
    home.wait(u64::from(CODE_S) * 2_000);
    assert_eq!(home.devices[new].steps(), [Step::Waits]);
    home.admit(id, "Phone");
    home.is_in(new);
}

/// The device goes before the person says yes: the host has it by the name of
/// its question, also after a start.
#[test]
fn a_device_that_never_came_back_has_its_name() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Link(&shown.link));
    let (id, name) = home.asks();
    home.part(new, true);
    home.admit(id, &name);
    let names = |home: &Home| -> Vec<(DeviceId, String)> {
        home.devices[HOST].member.devices().into_iter().map(|d| (d.peer.id, d.peer.name)).collect()
    };
    assert_eq!(names(&home), [(id, "Phone".to_owned())]);
    home.wait(130_000);
    assert_eq!(names(&home), [(id, "Phone".to_owned())]);
    let records = home.devices[HOST].records.clone();
    home.devices[HOST] = home.start(&records, "host");
    home.run();
    assert_eq!(names(&home), [(id, "Phone".to_owned())]);
}

/// Something that happens to the device at this place.
type Happens = fn(&mut Home, usize);

/// Whatever happens to a new device, only a person's press opens a window for
/// its digits: the bus counts the tries of one window, and that count is worth
/// nothing if a window opens by itself. The host that comes again would hear of
/// another window, whatever digits its person typed.
#[test]
fn only_a_person_opens_the_window() {
    let events: [(&str, Happens); 4] = [
        ("the digits were wrong", |_, _| {}),
        ("the time of the digits passed", |home, _| home.wait(u64::from(CODE_S) * 1_000)),
        ("the connection broke", |home, new| {
            for parted in [true, false] {
                home.part(new, parted);
                home.wait(5_000);
            }
        }),
        ("the device started again", |home, new| {
            let records = home.devices[new].records.clone();
            home.devices[new] = home.start(&records, "Phone");
            home.run();
        }),
    ];
    for (what, happens) in events {
        let mut home = Home::new();
        home.count_windows();
        let (new, shown) = home.new_device("Phone", None);
        home.take(Came::Digits(&wrong(&shown.digits)));
        assert_eq!(home.devices[new].steps(), [Step::Wrong], "{what}");
        happens(&mut home, new);
        for _ in 0..3 {
            home.devices[HOST].steps();
            home.take(Came::Digits(&shown.digits));
            home.wait(60_000);
            let steps = home.devices[HOST].steps();
            assert!(!steps.iter().any(|s| matches!(s, Step::Asks { .. })), "{what}: {steps:?}\n{}", home.said());
        }
        assert_eq!(home.windows.as_ref().unwrap().len(), 1, "{what}: a window opened by itself\n{}", home.said());

        // The press opens one more, and the host hears of it. A device that
        // started again joins no longer.
        let now = home.now;
        if home.devices[new].member.show_digits(now).is_ok() {
            home.take(Came::Digits(&shown.digits));
            assert_eq!(home.windows.as_ref().unwrap().len(), 2, "{what}\n{}", home.said());
        } else {
            assert_eq!(what, "the device started again");
        }
    }
}

/// Of a guest at the door only the messages of a joining reach the bus,
/// whatever it says: on the host and on a new device.
#[test]
fn a_guest_says_nothing_else_to_the_bus() {
    let of_joining = [
        MessageKind::NewDeviceAnnouncement,
        MessageKind::BootstrapHostAnnouncement,
        MessageKind::BootstrapDeviceAnnouncement,
        MessageKind::Packet,
        MessageKind::ShortCodeAnnouncement,
        MessageKind::ShortCodeHostAnnouncement,
        MessageKind::ShortCodeDeviceAnnouncement,
        MessageKind::ShortCodeConfirmation,
        MessageKind::ShortCodeDeviceConfirmation,
    ]
    .map(MessageKind::value);
    // What a device of another group says to everybody at its start.
    let mut other = Home::new();
    let mut ear = other.net.join(DeviceId([9; 32]));
    let records = other.devices[HOST].records.clone();
    other.devices[HOST] = other.start(&records, "other");
    other.run();
    let announced: Vec<Vec<u8>> = std::iter::from_fn(|| ear.receive()).map(|(_, m)| m).collect();
    assert!(!announced.is_empty());
    for at_host in [true, false] {
        let mut home = Home::new();
        let now = home.now;
        let to = if at_host {
            home.host().make_code(now, CODE_S, vec![([127, 0, 0, 1], 0).into()]).unwrap();
            home.run();
            0
        } else {
            home.new_device("Phone", None);
            1
        };
        let mut guest = home.net.join_new();
        guest.door(Door::To(vec![([127, 0, 0, 1], to).into()]));
        let there = guest.guests()[0].address;
        home.run();
        let said = home.said();
        for kind in (0..=255).filter(|k| !of_joining.contains(k)) {
            for rest in [0, 40, 5_000] {
                guest.send(To::Reply(there), &[&[1, 0, kind], &vec![kind; rest][..]].concat()).unwrap();
            }
            home.run();
        }
        for m in &announced {
            guest.send(To::Reply(there), m).unwrap();
            home.run();
        }
        assert_eq!(home.said(), said, "the bus was given something");
        // The bus looks at one of a joining, and says why it is none.
        let message = [&[1, 0, MessageKind::Packet.value()], &[7; 60][..]].concat();
        guest.send(To::Reply(there), &message).unwrap();
        home.run();
        assert_ne!(home.said(), said);
    }
}

/// The connection breaks at one message, each in turn, with every way to meet:
/// the two meet again, and the device is in.
#[test]
fn whatever_message_is_lost() {
    for way in ["link", "digits", "host"] {
        for lost in 0.. {
            let mut home = Home::new();
            home.net.hold();
            let now = home.now;
            let new = if way == "host" {
                let line = home.host().make_code(now, CODE_S, vec![([127, 0, 0, 1], 0).into()]).unwrap();
                home.new_device("Phone", Some(&line)).0
            } else {
                let (new, shown) = home.new_device("Phone", None);
                let came = if way == "link" { Came::Link(&shown.link) } else { Came::Digits(&shown.digits) };
                home.host().take_code(now, CODE_S, came).unwrap();
                new
            };
            let (mut seen, mut asked, mut back) = (0, false, None);
            for _ in 0..600 {
                home.drive();
                let sent = home.net.take_held();
                for m in &sent {
                    if seen == lost {
                        home.part(new, true);
                        back = Some(home.now + 700);
                    }
                    home.net.deliver(m);
                    seen += 1;
                }
                if back.take_if(|at| *at <= home.now).is_some() {
                    home.part(new, false);
                }
                if !asked && matches!(home.devices[HOST].steps.last(), Some(Step::Asks { .. })) {
                    asked = true;
                    let (id, _) = home.asks();
                    let owner = OwnerKey::of(home.owner.private(), home.owner.public_key()).unwrap();
                    let now = home.now;
                    home.host().admit(now, Box::new(owner), id, "Phone").unwrap();
                }
                if sent.is_empty() {
                    home.now += 500;
                }
            }
            home.net.release(false);
            home.run();
            println!("{way} {lost} of {seen}");
            home.is_in(new);
            if seen <= lost {
                assert!(lost > 5, "{way}: {lost}");
                break;
            }
        }
    }
}

/// Another new device asks while the devices of the group so far are away: the
/// host, and the device with what `about` says.
fn asks_beside(about: About) -> (Home, usize, DeviceId) {
    let mut home = Home::with(Some(&Seals::new(Some(&[3; 32]), Vec::new())));
    let mut first = 0;
    for (name, about) in [("first", about), ("second", phone(KeyPlace::Hardware))] {
        home.about = about;
        let (new, shown) = home.new_device(name, None);
        home.run();
        home.take(Came::Link(&shown.link));
        let (id, _) = home.asks();
        if first == 0 {
            home.admit(id, name);
            home.is_in(new);
            home.wait(60_000);
            home.part(new, true);
            home.wait(60_000);
            first = new;
            continue;
        }
        assert_eq!(home.devices[new].steps(), [Step::Waits]);
        home.admit(id, name);
        return (home, first, id);
    }
    unreachable!("the second one returns")
}

/// The owner admitted a device, and the only other one of the group is away: the
/// new device waits at the door for as long as it takes, and is in once the copy
/// of the group with it is saved there.
#[test]
fn a_new_device_waits_until_another_one_has_the_copy() {
    let (mut home, first, id) = asks_beside(laptop());
    let new = first + 1;
    home.wait(15 * 60_000);
    assert!(home.host().change_waits_long(), "{}", home.said());
    assert_eq!((home.devices[new].steps(), home.devices[HOST].steps()), (vec![], vec![]), "{}", home.said());
    assert_eq!(home.host().devices().len(), 1);
    // The person says yes again.
    home.admit(id, "second");
    home.part(first, false);
    home.wait(60_000);
    assert!(!home.host().change_waits(), "{}", home.said());
    home.is_in(new);
    assert_eq!(home.host().devices().len(), 2);
}

/// A watch and a small device have no room for the copy: nobody waits for them.
#[test]
fn a_new_device_does_not_wait_for_a_watch() {
    for form in ["watch", "board"] {
        let (mut home, first, _) = asks_beside(About { form: form.into(), ..About::default() });
        assert!(!home.host().change_waits(), "{form}: {}", home.said());
        home.is_in(first + 1);
    }
}

/// The new device goes away while its admission waits: it is a device of the
/// group all the same once the copy is saved, and comes in when it is back.
#[test]
fn a_new_device_that_goes_away_while_it_waits_is_in_later() {
    let (mut home, first, id) = asks_beside(laptop());
    let new = first + 1;
    home.wait(10_000);
    home.part(new, true);
    home.wait(5 * 60_000);
    home.part(first, false);
    home.wait(60_000);
    assert!(home.host().devices().iter().any(|d| d.peer.id == id), "{}", home.said());
    let steps = home.devices[new].steps();
    assert!(!steps.contains(&Step::In(id)), "{steps:?}");
}
