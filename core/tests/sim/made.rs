// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! One run of the simulation of a new group (docs/testing.md, "The
//! simulation"): it is made from nothing in troubles that all come from one
//! number, and its host lives alone in them.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex};

use cbb_core::bus::DeviceId;
use cbb_core::bus::clip::{Content, Times};
use cbb_core::bus::error::{Error, Kind};
use cbb_core::bus::group::{Made, create};
use cbb_core::bus::local::Time;
use cbb_core::bus::mail::NoMail;
use cbb_core::bus::mark;
use cbb_core::bus::member::{About, Event, Member, Waiting};
use cbb_core::bus::memory::Room;
use cbb_core::bus::node::{DeviceKey, Diagnostics, Parts, Signer};
use cbb_core::bus::owner::{InChip, OwnerKey, new_seed};
use cbb_core::bus::records::{MemoryRecords, Records as _};
use cbb_core::bus::transport::{Flying, Network, Nowhere, To, Transport};
use cbb_core::random::testing::Repeats;
use cpb::device::names::{Role, StopReason};

use super::{DAY, Failure, MINUTE, RESTLESS, Random, in_chip, watch::Watch};
use crate::group::{Group, HOST, ONE, Says, plain};

/// The host on the network of a run, and somebody who hears and says
/// everything there.
const ME: DeviceId = DeviceId([1; 32]);
const SOMEBODY: DeviceId = DeviceId([2; 32]);
/// What the host says of itself.
const MAC: mark::Says = mark::Says { key: mark::KeyPlace::Hardware, kind: mark::DeviceKind::Computer };

/// What a run did, for a look at whether the runs reach everything.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Life {
    /// The power went while the group was made.
    pub cut: usize,
    /// The disk was full then, or the owner or the device did not sign.
    pub refused: usize,
    /// The groups whose recovery key nobody kept.
    pub unkept: usize,
    pub starts: usize,
    /// The power went after that.
    pub cuts: usize,
    pub closed: usize,
    /// The changes that waited for the person at the chip.
    pub waited: usize,
    pub messages: usize,
    /// The sum of everything that went over the network.
    pub sum: u64,
}

/// The owner, who may stop signing.
struct Person {
    key: OwnerKey,
    /// The signatures until they refuse.
    signs: Option<usize>,
}

impl Signer for Person {
    fn public_key(&self) -> &[u8] {
        self.key.public_key()
    }

    fn begin(&mut self, request: u32, purpose: &'static str, content: &[u8]) {
        self.key.begin(request, purpose, content);
    }

    fn ready(&mut self) -> Option<(u32, Option<Vec<u8>>)> {
        let (request, signature) = self.key.ready()?;
        let signs = match &mut self.signs {
            None => true,
            Some(0) => false,
            Some(n) => {
                *n -= 1;
                true
            }
        };
        Some((request, signature.filter(|_| signs)))
    }
}

/// Runs number `number`.
pub fn made(number: u64) -> Result<Life, Failure> {
    let _repeats = Repeats::from(number);
    let mut w = Alone::new(number);
    let played = catch_unwind(AssertUnwindSafe(|| w.play()));
    match played.unwrap_or_else(|_| Err("it panicked, as said above".into())) {
        Ok(()) => Ok(Life { messages: w.watch.seen, sum: w.watch.sum, ..w.life }),
        Err(why) => Err(Failure {
            number,
            again: "CBB_SIM_MADE",
            why,
            history: std::mem::take(&mut w.history),
            logs: format!("\nthe log of the host:\n{}", w.log.lock().unwrap().join("\n")),
        }),
    }
}

struct Alone {
    random: Random,
    now: u64,
    records: MemoryRecords,
    /// A device of another group: its key is the one held outside.
    others: Group<'static>,
    /// Whether the device key is held outside.
    outside: bool,
    /// The owner key is in a chip.
    chip: bool,
    net: Network,
    /// Messages of another group.
    foreign: Vec<Vec<u8>>,
    full: bool,
    boots: u32,
    copies: usize,
    /// The private and the public key of the group owner.
    owner: Option<(zeroize::Zeroizing<Vec<u8>>, Vec<u8>)>,
    /// How long a copy lives, when the host said that it is so.
    lifetime: Option<u64>,
    /// The closure went to the host.
    closing: bool,
    watch: Watch,
    log: Arc<Mutex<Vec<String>>>,
    history: Vec<String>,
    life: Life,
}

impl Alone {
    fn new(number: u64) -> Alone {
        let mut random = Random(number.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut others = Group::new();
        others.net.hold();
        let mut foreign = vec![others.closure(), others.next_epoch()];
        for d in [HOST, ONE] {
            others.start(d).unwrap();
        }
        for m in others.members.iter_mut().flatten() {
            m.drive(others.now).unwrap();
        }
        foreign.extend(others.net.take_held().into_iter().map(|m| m.bytes));
        let net = Network::default();
        net.hold();
        Alone {
            outside: random.of(30),
            chip: in_chip(number),
            now: 1 + random.below(100 * MINUTE),
            random,
            records: MemoryRecords::default(),
            others,
            net,
            foreign,
            full: false,
            boots: 0,
            copies: 0,
            owner: None,
            lifetime: None,
            closing: false,
            watch: Watch::of(Vec::new()),
            log: Arc::default(),
            history: Vec::new(),
            life: Life::default(),
        }
    }

    fn tell(&mut self, line: String) {
        self.history.push(format!("{:>12} ms  {line}", self.now));
    }

    fn parts(&self, transport: Box<dyn Transport>) -> Parts {
        let key = if self.outside { DeviceKey::Outside(Box::new(self.others.element())) } else { DeviceKey::InRecords };
        let log = self.log.clone();
        Parts {
            records: Box::new(self.records.clone()),
            transport,
            mail: Box::new(NoMail),
            key,
            log: Box::new(move |line| log.lock().unwrap().push(line.to_owned())),
            diagnostics: Diagnostics::Release,
        }
    }

    fn says(&mut self, says: Says) {
        *self.others.element.lock().unwrap() = says;
    }

    fn play(&mut self) -> Result<(), String> {
        let made = loop {
            if let Some(made) = self.make()? {
                break made;
            }
            // What a device does with a group that is only begun.
            self.records = MemoryRecords::default();
            self.full = false;
            self.now += self.random.below(MINUTE);
        };
        for _ in 0..3 + self.random.below(6) {
            self.on(&made, false)?;
            self.now += self.random.below(2 * DAY);
        }
        // Quiet.
        self.says(Says::Yes);
        self.full = false;
        self.records.fail(None);
        self.records.light();
        self.tell("quiet".into());
        self.on(&made, true)?;
        self.on(&made, true)?;
        self.watch.records("the host", &mut self.records)
    }

    /// Makes a group; None when something went wrong with it, or when nobody
    /// kept its recovery key.
    fn make(&mut self) -> Result<Option<Made>, String> {
        let seed = new_seed().map_err(|e| e.to_string())?;
        let key = OwnerKey::of_seed(&seed).map_err(|e| e.to_string())?;
        self.owner = Some((key.private().to_vec().into(), key.public_key().to_vec()));
        self.watch = Watch::of(vec![key.private().to_vec(), seed.to_vec()]);
        let mut signs = None;
        let mut trouble = "nothing";
        match self.random.below(8) {
            0..3 => {
                let (after, kept) = (self.random.below(24) as usize, self.random.of(50));
                self.tell(format!("the power goes after {after} records, that one kept: {kept}"));
                self.records.cut(after, kept, || {});
                trouble = "a cut";
            }
            3 => {
                self.full = true;
                self.records.fail(Some(28));
                trouble = "a full disk";
            }
            4 => {
                signs = Some(self.random.below(3) as usize);
                trouble = "a refusal";
            }
            _ => {}
        }
        self.tell(format!("a group is made, its device key outside: {}, with {trouble}", self.outside));
        let parts = self.parts(Box::new(Nowhere));
        let owner = Person { key, signs };
        let made = match create(self.now, parts, Box::new(owner), "Mac", MAC) {
            Ok(made) => made,
            Err(e) => {
                self.tell(format!("it is not made: {e}"));
                let right = match &e {
                    Error::Unsigned => signs.is_some(),
                    _ => self.full || self.records.dark(),
                };
                if !right {
                    return Err(format!("the group is not made with {trouble}: {e:?}"));
                }
                self.life.cut += usize::from(self.records.dark());
                self.life.refused += usize::from(!self.records.dark());
                return Ok(None);
            }
        };
        if self.records.dark() || self.full {
            return Err(format!("the group is made with {trouble}"));
        }
        self.watch.secret(made.recovery.seed.to_vec());
        self.watch.records("the new host", &mut self.records)?;
        let signature = &made.closure[made.closure.len() - 64..];
        for (name, bytes) in self.records.load().unwrap() {
            if bytes.windows(64).any(|w| w == signature) {
                return Err(format!("the closure is in {name}"));
            }
        }
        (self.boots, self.lifetime, self.closing) = (0, None, false);
        if self.random.of(20) {
            self.tell("nobody keeps its recovery key".into());
            self.life.unkept += 1;
            return Ok(None);
        }
        Ok(Some(made))
    }

    /// An error is excused by a disk that did not write.
    fn excuse(&mut self, doing: &str, e: &Error) -> Result<(), String> {
        if !self.full && !self.records.dark() {
            return Err(format!("the host does not {doing}, and nothing is wrong with its disk: {e:?}"));
        }
        self.tell(format!("the host does not {doing}: {e}"));
        Ok(())
    }

    /// The host is on for a while; `last`: in no trouble, for the check.
    fn on(&mut self, made: &Made, last: bool) -> Result<(), String> {
        self.records.light();
        let mut somebody = self.net.join(SOMEBODY);
        let parts = self.parts(Box::new(self.net.join(ME)));
        self.net.set(ME, true);
        if !last && self.random.of(25) {
            self.cut();
        }
        let mut memory =
            parts.memory(Room::of(&self.records.clone().load().unwrap())).map_err(|e| format!("no memory: {e:?}"))?;
        let time = Time { now: self.now, wall: Some(1_893_456_000_000 + self.now) };
        self.life.starts += 1;
        self.tell("the host starts".into());
        let mut host = match Member::start(time, &mut memory, parts, About::default(), Times::default()) {
            Ok(m) => m,
            Err(e) => return self.excuse("start", &e),
        };
        let boots = host.standing().boots;
        if boots <= self.boots {
            return Err(format!("start {boots} comes after start {}", self.boots));
        }
        self.boots = boots;
        self.pass(&mut host, 1_000)?;
        if last {
            return self.check(&mut host, &mut somebody, made);
        }
        for _ in 0..self.random.below(12) {
            if self.records.dark() {
                break;
            }
            let what = self.random.below(100);
            let ms = self.random.one(&[0, 1_000, MINUTE, 20 * MINUTE, DAY]);
            match what {
                0..35 => self.copy(&mut host)?,
                35..50 => {
                    let ms = (1 + self.random.below(60)) * MINUTE;
                    self.tell(format!("a copy lives {ms} ms"));
                    let (private, public) = self.owner.as_ref().ok_or("nobody owns the group")?;
                    let owner = OwnerKey::of(private, public).ok_or("no owner key")?;
                    let set = self.sets(&mut host, owner, ms)?;
                    self.lifetime = set.is_ok().then_some(ms);
                    self.did(set)?;
                }
                50..60 => {
                    self.full = !self.full;
                    self.tell(format!("the disk is full: {}", self.full));
                    self.records.fail(self.full.then_some(28));
                }
                60..70 => self.cut(),
                70..85 => {
                    let of = self.random.below(self.foreign.len() as u64) as usize;
                    self.tell(format!("message {of} of another group comes"));
                    let bytes = self.foreign[of].clone();
                    self.net.deliver(&Flying { from: SOMEBODY, to: ME, all: false, bytes, line: Flying::ANY });
                }
                85..95 => {
                    let says = self.random.one(&[Says::Yes, Says::No, Says::Nothing, Says::Locked]);
                    self.tell(format!("a device key held outside says: {says:?}"));
                    self.says(says);
                }
                _ => {
                    self.tell("the closure comes".into());
                    self.closing = true;
                    self.net.deliver(&Flying {
                        from: SOMEBODY,
                        to: ME,
                        all: false,
                        bytes: made.closure.to_vec(),
                        line: Flying::ANY,
                    });
                }
            }
            self.pass(&mut host, ms)?;
        }
        if self.records.dark() {
            self.tell("the power went".into());
            self.life.cuts += 1;
        }
        drop(host);
        self.net.set(ME, false);
        Ok(())
    }

    /// The person sets how long a copy lives. A key in a chip asks them, while the
    /// host goes on.
    fn sets(&mut self, host: &mut Member<'_>, mut key: OwnerKey, ms: u64) -> Result<Result<(), Error>, String> {
        if !self.chip {
            return Ok(host.set_lifetimes(self.now, Box::new(key), Some(ms), None));
        }
        let chip = Box::new(InChip::new(key.public_key()));
        let set = host.set_lifetimes(self.now, chip, Some(ms), None);
        if set != Err(Error::Awaits) {
            return Ok(set);
        }
        let (yes, thinks) = (self.random.of(80), self.random.one(&[0, MINUTE, 2 * DAY]));
        self.tell(format!("the chip asks the person, who confirms after {thinks} ms: {yes}"));
        self.life.waited += 1;
        self.pass(host, thinks)?;
        let content = host.to_sign().ok_or("the host does not know any more what the person is asked about")?.to_vec();
        key.begin(0, "", &content);
        let signature = key.ready().and_then(|(_, s)| s).filter(|_| yes);
        Ok(host.owner_signs(self.now, signature.as_deref()))
    }

    fn cut(&mut self) {
        let (after, kept) = (self.random.below(8) as usize, self.random.of(50));
        self.tell(format!("the power goes after {after} records, that one kept: {kept}"));
        self.records.cut(after, kept, || {});
    }

    /// What a person did went well, was refused by a rule of CBB, or met the
    /// disk.
    fn did(&mut self, how: Result<(), Error>) -> Result<(), String> {
        match how {
            Err(e) if e.kind() != Kind::Refused => self.excuse("do it", &e),
            _ => Ok(()),
        }
    }

    fn copy(&mut self, host: &mut Member<'_>) -> Result<(), String> {
        self.copies += 1;
        let (text, hidden) = (self.watch.text(self.copies), self.random.of(25));
        self.tell(format!("the host copies number {}, hidden: {hidden}", self.copies));
        let done = host.copy(self.now, Content { hidden, ..plain(&text) });
        self.did(done.map(drop))
    }

    /// Lets time pass, driving the host when it asked for it.
    fn pass(&mut self, host: &mut Member<'_>, ms: u64) -> Result<(), String> {
        let until = self.now + ms;
        for acts in 0.. {
            if acts > RESTLESS {
                return Err("the host does not come to rest".into());
            }
            if self.records.dark() {
                return Ok(());
            }
            let due = match host.drive(self.now) {
                Ok(due) => due,
                Err(e) => return self.excuse("go on", &e),
            };
            for m in self.net.take_held() {
                self.watch.message(&m)?;
            }
            while let Some(e) = host.event() {
                let right = match &e {
                    Event::Arrived(_) | Event::Over(_) => false,
                    Event::Problem(_) => self.full || self.records.dark(),
                    _ => true,
                };
                if !right {
                    return Err(format!("a host alone says {e:?}"));
                }
            }
            match due {
                Some(t) if t <= until => self.now = self.now.max(t),
                _ => break,
            }
        }
        self.now = until;
        Ok(())
    }

    /// The host is as its owner left it.
    fn check(&mut self, host: &mut Member<'_>, somebody: &mut dyn Transport, made: &Made) -> Result<(), String> {
        // The device key may have refused, and the host then tries within ten
        // minutes.
        self.pass(host, 11 * MINUTE)?;
        if self.closing {
            somebody.send(To::Device(ME, None), &made.closure).map_err(|_| "no way to the host")?;
            for m in self.net.take_held() {
                self.net.deliver(&m);
            }
            self.pass(host, MINUTE)?;
            self.life.closed = 1;
        }
        let (is, waiting) = (host.standing(), host.waiting());
        let right = match self.closing {
            true => (Role::HostAfterClosure, Some(Waiting::Stopped(StopReason::GroupClosed))),
            false => (Role::Host, None),
        };
        if (is.role, waiting) != right || is.group.0 != 0 || !host.devices().is_empty() {
            return Err(format!("the host is {waiting:?} as {is:?}; the group is closed: {}", self.closing));
        }
        if self.closing {
            return Ok(());
        }
        if self.lifetime.is_some_and(|ms| host.settings().copy_ms != ms) {
            return Err(format!("a copy lives {:?}, not {:?}", host.settings(), self.lifetime));
        }
        self.copies += 1;
        let text = self.watch.text(self.copies);
        host.copy(self.now, plain(&text)).map_err(|e| format!("no last copy: {e:?}"))?;
        self.pass(host, 1_000)?;
        match host.shown(self.now) {
            Some(_) => Ok(()),
            None => Err("the host does not show its last copy".into()),
        }
    }
}
