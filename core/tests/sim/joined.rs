// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! One run of the simulation of a group that others join (docs/testing.md,
//! "The simulation"): new devices come to its host in troubles that all come
//! from one number.

use std::collections::{BTreeMap, BTreeSet};
use std::net::{Ipv4Addr, SocketAddr};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex};

use cbb_core::bus::DeviceId;
use cbb_core::bus::carried::{Carried, Stands};
use cbb_core::bus::clip::Times;
use cbb_core::bus::error::{Error, Kind};
use cbb_core::bus::group::{self, Came, Meet};
use cbb_core::bus::group_copy::{Held, Opens, Recoveries};
use cbb_core::bus::joining::{CODE_S, Link, Over, Step};
use cbb_core::bus::local::Time;
use cbb_core::bus::locks::{AdminSecret, SECRET};
use cbb_core::bus::mail::NoMail;
use cbb_core::bus::mark::KeyPlace;
use cbb_core::bus::member::{About, Event, Member};
use cbb_core::bus::memory::{Memory, Plan, Room};
use cbb_core::bus::node::joining::Shown;
use cbb_core::bus::node::{DeviceKey, Diagnostics, Parts, Signer};
use cbb_core::bus::owner::{InChip, OwnerKey, new_seed};
use cbb_core::bus::records::{MemoryRecords, RecordName, Records as _};
use cbb_core::bus::transport::{Door, Endpoint, Flying, Network, Nowhere, To, Transport};
use cbb_core::random::testing::Repeats;
use cpb::device::names::{KeyLocation, StopReason};
use zeroize::Zeroizing;

use super::{DAY, Failure, MINUTE, RESTLESS, Random, SECOND, watch::Knows, watch::Watch, watch::holds};
use crate::group::plain;

const HOST: usize = 0;
/// The devices of a run at most, its host among them; the last ones join when
/// it is quiet.
const MANY: usize = 14;
const LAST: usize = 5;
/// The starts of a run, each in memory of its own.
const STARTS: usize = 48;
const ROOM: Room = Room::group(16);

/// What a run did, for a look at whether the runs reach everything.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Joined {
    /// The devices that are in at the end, before the last ones.
    pub inside: usize,
    /// How often the host asked the person, and they said no.
    pub asked: usize,
    pub refused: usize,
    /// How often an admin took the code of a new device to the host, and how
    /// many of the questions were about such a device.
    pub carried: usize,
    pub over_admins: usize,
    /// The devices that came in by the lock of an admin, with nobody asked.
    pub alone: usize,
    /// How often a device or the host said that the digits are wrong.
    pub wrong: usize,
    /// The devices admitted that never came in.
    pub lost: usize,
    pub removed: usize,
    /// The changes that waited for the person at the chip.
    pub waited: usize,
    /// How often the power of the host went, or its disk failed.
    pub cuts: usize,
    /// The runs whose devices heard each other only in the next session.
    pub met_late: usize,
    pub messages: usize,
    /// The sum of everything that went over the network.
    pub sum: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Is {
    /// It joins: its records are worth nothing yet.
    New,
    In,
    /// It is no device of this group, and never on again.
    Gone,
}

/// What device `d` is: each of the kinds and places in turn, the host a
/// computer with its key in a file.
fn about(d: usize) -> About {
    let form = ["laptop", "phone", "watch", "board", ""][d % 5].into();
    let key = [KeyPlace::File, KeyPlace::Hardware][d % 2];
    About { form, key, ..About::default() }
}

struct Device<'m> {
    name: String,
    member: Option<Member<'m>>,
    records: MemoryRecords,
    about: About,
    id: DeviceId,
    is: Is,
    shown: Shown,
    /// When it wants to be driven.
    due: Option<u64>,
    removed: bool,
    /// The host made it an admin.
    admin: bool,
    /// What it heard last of the code that it carries, while its person looks.
    carried: Option<Carried>,
    knows: Knows,
}

/// Runs number `number`; `close`: its history has each message.
pub fn joined(number: u64, close: bool) -> Result<Joined, Failure> {
    let _repeats = Repeats::from(number);
    let plan = Plan::new(ROOM, KeyLocation::InLibrary).unwrap();
    let mut memories: Vec<Memory> = (0..STARTS).map(|_| Memory::new(plan).unwrap()).collect();
    let mut w = House::new(number, close, memories.iter_mut().collect());
    let played = catch_unwind(AssertUnwindSafe(|| w.play()));
    match played.unwrap_or_else(|_| Err("it panicked, as said above".into())) {
        Ok(()) => Ok(Joined { messages: w.watch.seen, sum: w.watch.sum, ..w.did }),
        Err(why) => Err(Failure {
            number,
            again: "CBB_SIM_JOINED",
            why,
            history: std::mem::take(&mut w.history),
            logs: format!("\nthe log:\n{}", w.log.lock().unwrap().join("\n")),
        }),
    }
}

struct House<'m> {
    random: Random,
    now: u64,
    net: Network,
    owner: OwnerKey,
    devices: Vec<Device<'m>>,
    spare: Vec<&'m mut Memory<'m>>,
    /// The messages on their way, by when they arrive, from the device to the
    /// device. They go as over connections: in order, and all of them until one
    /// breaks.
    flying: BTreeMap<(u64, u64), (usize, usize, Flying)>,
    flown: u64,
    delay: u64,
    /// When the devices connect again whose connection one of them closed.
    again: Option<u64>,
    /// The host's disk is full.
    full: bool,
    /// The device the person at the host is asked about.
    asked: Option<(DeviceId, String)>,
    /// The admin that brought it, and whether its lock is tried before the
    /// person is asked.
    brought: Option<(DeviceId, bool)>,
    /// The owner key is in a chip. Nobody has a lock then.
    chip: bool,
    /// The person takes little time and confirms.
    calm: bool,
    /// What the group owner says of the locks, in every second run: the numbers
    /// of the other ones go on as they would without.
    locks: Option<Random>,
    /// The new devices whose code came to the host: from its own person, or
    /// from which device.
    came: BTreeSet<(Option<DeviceId>, DeviceId)>,
    /// The devices they let in.
    admitted: BTreeSet<DeviceId>,
    /// The secrets of the codes the host made.
    secrets: Vec<Vec<u8>>,
    /// Somebody who comes to every door, and what they heard so far.
    stranger: Option<Endpoint>,
    past: Vec<Vec<u8>>,
    copies: usize,
    /// What the recovery key of the group opens its copy with.
    opens: Option<Opens>,
    watch: Watch,
    log: Arc<Mutex<Vec<String>>>,
    logged: usize,
    close: bool,
    history: Vec<String>,
    did: Joined,
}

/// The name the network has for the device at `port` until the bus says it.
fn nobody(port: usize) -> DeviceId {
    let mut id = [0xee; 32];
    id[31] = u8::try_from(port).unwrap();
    DeviceId(id)
}

/// What opens the lock of the admin `d`, and the lock itself, which here is no
/// more than whose it is.
fn secret(d: usize) -> AdminSecret {
    AdminSecret::from_bytes(&[0xb0 + u8::try_from(d).unwrap(); SECRET]).unwrap()
}

fn lock(of: &AdminSecret) -> Zeroizing<Vec<u8>> {
    Zeroizing::new(vec![of.as_bytes()[0]])
}

fn nothing() -> Shown {
    Shown { link: Default::default(), digits: Default::default() }
}

/// Digits that no device shows.
const WRONG: &str = "wrong digits";

fn came<'a>(link: &'a str, digits: &'a str) -> Came<'a> {
    if link.is_empty() { Came::Digits(digits) } else { Came::Link(link) }
}

fn place(port: usize) -> Vec<SocketAddr> {
    vec![(Ipv4Addr::LOCALHOST, u16::try_from(port).unwrap()).into()]
}

impl<'m> House<'m> {
    fn new(number: u64, close: bool, spare: Vec<&'m mut Memory<'m>>) -> House<'m> {
        let mut random = Random(number.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let seed = new_seed().unwrap();
        let owner = OwnerKey::of_seed(&seed).unwrap();
        let net = Network::default();
        net.hold();
        let mut watch = Watch::of(vec![owner.private().to_vec(), seed.to_vec()]);
        (0..MANY).for_each(|d| watch.secret(secret(d).as_bytes().to_vec()));
        House {
            now: 1 + random.below(100 * MINUTE),
            random,
            net,
            watch,
            owner,
            devices: Vec::new(),
            spare,
            flying: BTreeMap::new(),
            flown: 0,
            delay: 10,
            again: None,
            full: false,
            asked: None,
            brought: None,
            chip: super::in_chip(number),
            calm: false,
            locks: number.is_multiple_of(2).then(|| Random(number.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1)),
            came: BTreeSet::new(),
            admitted: BTreeSet::new(),
            secrets: Vec::new(),
            stranger: None,
            past: Vec::new(),
            copies: 0,
            opens: None,
            log: Arc::default(),
            logged: 0,
            close,
            history: Vec::new(),
            did: Joined::default(),
        }
    }

    fn tell(&mut self, line: String) {
        self.history.push(format!("{:>12} ms  {line}", self.now));
    }

    fn signs(&self) -> Box<OwnerKey> {
        Box::new(OwnerKey::of(self.owner.private(), self.owner.public_key()).unwrap())
    }

    fn parts(&self, records: &MemoryRecords, transport: Box<dyn Transport>, name: &str) -> Parts {
        let (log, name) = (self.log.clone(), name.to_owned());
        Parts {
            records: Box::new(records.clone()),
            transport,
            mail: Box::new(NoMail),
            key: DeviceKey::InRecords,
            log: Box::new(move |l| log.lock().unwrap().push(format!("{name}: {l}"))),
            diagnostics: Diagnostics::Release,
        }
    }

    fn time(&self) -> Time {
        Time { now: self.now, wall: Some(1_893_456_000_000 + self.now) }
    }

    fn play(&mut self) -> Result<(), String> {
        let records = MemoryRecords::default();
        let made = group::create(
            self.now,
            self.parts(&records, Box::new(Nowhere), "host"),
            self.signs(),
            "Mac",
            about(0).says(),
        );
        let made = made.map_err(|e| format!("no group: {e:?}"))?;
        let recovery = made.recovery.seed;
        self.watch.secret(recovery.to_vec());
        self.opens = Some(Opens::of(&recovery));
        // What a host of CBB has too.
        let known = Recoveries::new(Some(&recovery));
        let copy = Held::of_host(&records.clone().load().unwrap(), made.state.into(), 0, &known);
        let copy = copy.map_err(|e| format!("no copy: {e:?}"))?.ok_or("the bus made no copy")?;
        records.clone().write(RecordName::KeptCopy, false, copy.record()).unwrap();
        let id = {
            let memory = self.spare.pop().unwrap();
            let p = self.parts(&records, Box::new(Nowhere), "host");
            Member::start(self.time(), memory, p, about(0), Times::default()).unwrap().standing().me.unwrap()
        };
        self.devices.push(Device {
            name: "host".into(),
            member: None,
            records,
            about: about(0),
            id,
            is: Is::In,
            shown: nothing(),
            due: None,
            removed: false,
            admin: false,
            carried: None,
            knows: Knows::default(),
        });
        self.start(HOST)?;
        // Some groups have devices before the troubles begin, most of them admins.
        self.calm = true;
        for _ in 0..self.random.below(4) {
            let way = self.random.below(LAST as u64);
            self.one_joins(way)?;
            let last = self.devices.len() - 1;
            if self.random.of(80) && self.on(last) {
                self.admin(last, true)?;
            }
        }
        self.calm = false;
        for _ in 0..15 + self.random.below(35) {
            self.step()?;
            self.owner_decides()?;
            let ms = self.random.one(&[0, 100, SECOND, SECOND, 5 * SECOND, 30 * SECOND, 2 * MINUTE, 6 * MINUTE]);
            self.pass(ms)?;
        }
        self.quiet()?;
        self.check()
    }

    fn on(&self, d: usize) -> bool {
        self.devices[d].member.is_some()
    }

    /// The devices that `is` of, and which are on.
    fn those(&self, is: Is) -> Vec<usize> {
        (1..self.devices.len()).filter(|d| self.devices[*d].is == is && self.on(*d)).collect()
    }

    fn any(&mut self, of: &[usize]) -> Option<usize> {
        (!of.is_empty()).then(|| self.random.one(of))
    }

    /// One trouble, or something a person does.
    fn step(&mut self) -> Result<(), String> {
        let (new, inside) = (self.those(Is::New), self.those(Is::In));
        let one = self.any(&(1..self.devices.len()).collect::<Vec<_>>());
        match self.random.below(130) {
            0..18 => {
                if self.devices.len() < MANY - LAST {
                    let by_host = self.random.of(30);
                    self.newcomer(by_host)?;
                }
            }
            18..38 => {
                let Some(d) = self.any(&new) else { return Ok(()) };
                let way = self.random.below(3);
                self.typed(d, way)?;
            }
            38..58 => {
                let yes = self.random.of(80);
                self.decide(yes)?;
            }
            58..64 => {
                let Some(d) = self.any(&new) else { return Ok(()) };
                self.digits(d)?;
            }
            64..72 => {
                let Some(d) = one else { return Ok(()) };
                let parted = self.random.of(60);
                self.part(d, parted)?;
            }
            72..75 => {
                self.off(HOST);
                self.start(HOST)?;
            }
            75..80 => {
                let Some(d) = one else { return Ok(()) };
                self.off(d);
                self.start(d)?;
            }
            80..85 => {
                let (after, kept) = (self.random.below(12) as usize, self.random.of(50));
                self.tell(format!("the power of the host goes after {after} records, that one kept: {kept}"));
                let (net, id) = (self.net.clone(), self.devices[HOST].id);
                self.devices[HOST].records.cut(after, kept, move || net.set(id, false));
            }
            85..88 => {
                self.full = !self.full;
                self.tell(format!("the disk of the host is full: {}", self.full));
                self.devices[HOST].records.fail(self.full.then_some(28));
            }
            88..92 => {
                let from = self.any(&inside).unwrap_or(HOST);
                self.copy(from)?;
            }
            92..95 => {
                let Some(d) = self.any(&inside) else { return Ok(()) };
                self.remove(self.devices[d].id)?;
            }
            95..97 => {
                self.delay = self.random.one(&[1, 50, 2 * SECOND]);
                self.tell(format!("a message takes {} ms", self.delay));
            }
            97..100 => self.stranger()?,
            100..107 => {
                let Some(d) = self.any(&inside) else { return Ok(()) };
                let on = self.random.of(80);
                self.admin(d, on)?;
            }
            107..123 => {
                let (Some(by), Some(d)) = (self.any(&inside), self.any(&new)) else { return Ok(()) };
                let way = self.random.below(3);
                self.carries(by, d, way)?;
            }
            _ => {
                let Some(d) = self.any(&inside) else { return Ok(()) };
                let on = self.random.of(60);
                self.looks(d, on)?;
            }
        }
        Ok(())
    }

    /// In some runs the group owner lets the host take in what admins bring
    /// without a question, takes that back, or has it ask about one again.
    fn owner_decides(&mut self) -> Result<(), String> {
        let Some(mut draws) = self.locks.take() else { return Ok(()) };
        let what = draws.below(20);
        let one = 1 + draws.below(MANY as u64) as usize;
        self.locks = Some(draws);
        match what {
            0..4 => {
                self.tell(format!("the devices of admins come in alone: {}", what > 0));
                self.changes(|m, now, owner| m.set_alone(now, owner, what > 0))?;
            }
            4 if one < self.devices.len() => {
                let id = self.devices[one].id;
                self.tell(format!("the host is to ask about {} again", self.devices[one].name));
                self.host(|m| m.erase_lock(id))?;
            }
            _ => {}
        }
        Ok(())
    }

    /// The host tries the lock of the admin that brought the device that asks,
    /// as the engine does beside its thread, and asks the person if it does not
    /// open.
    fn unlock(&mut self) -> Result<(), String> {
        let Some((admin, true)) = self.brought else { return Ok(()) };
        let (Some((id, name)), true) = (self.asked.clone(), self.on(HOST)) else { return Ok(()) };
        self.brought = Some((admin, false));
        let by = self.who(admin);
        let (has, came) = self.host(|m| Ok((m.lock_of(admin).cloned(), m.take_secret(admin))))?.unwrap_or_default();
        let (Some(has), Some(came)) = (has, came) else { return Ok(()) };
        if came != secret(by) || has != lock(&came) {
            return Err(format!("the host has another secret or lock of {}", self.devices[by].name));
        }
        if !self.devices[by].admin || self.devices[by].about.key != KeyPlace::Hardware {
            return Err(format!("the host trusts {}", self.devices[by].name));
        }
        self.tell(format!("the lock of {} lets {name} in", self.devices[by].name));
        self.asked = None;
        self.admitted.insert(id);
        self.did.alone += usize::from(self.changes(|m, now, owner| m.admit(now, owner, id, &name))?.is_some());
        Ok(())
    }

    /// A new device begins to join; with `by_host` by a code that the host
    /// makes for it.
    fn newcomer(&mut self, by_host: bool) -> Result<Option<usize>, String> {
        let mut link = None;
        if by_host {
            let now = self.now;
            self.tell("the host shows a code".into());
            self.asked = None;
            let made = self.host(|m| m.make_code(now, CODE_S, place(HOST)))?;
            let Some(line) = made else { return Ok(None) };
            let Ok(Link::Host { secret, .. }) = Link::read(&line) else { return Err("the code does not read".into()) };
            self.secrets.push(secret.to_vec());
            link = Some(line);
        }
        let Some(memory) = self.spare.pop() else { return Ok(None) };
        let (d, records) = (self.devices.len(), MemoryRecords::default());
        let name = format!("device {d}");
        self.tell(format!("{name} joins by the code of the host: {by_host}"));
        let parts = self.parts(&records, Box::new(self.net.join_new()), &name);
        let meet = link.as_ref().map_or_else(|| Meet::Show(place(d)), |l| Meet::Link(l));
        let begun = Member::join(self.time(), memory, parts, about(d), Times::default(), &name, meet);
        let (member, shown) = begun.map_err(|e| format!("{name} does not begin to join: {e:?}"))?;
        let id = member.standing().me.unwrap();
        let due = Some(self.now);
        if by_host {
            self.came.insert((None, id));
        } else {
            // Neither is anywhere but in the memory of the devices.
            self.watch.secret(shown.link.as_bytes().to_vec());
            self.watch.secret(shown.digits.as_bytes().to_vec());
        }
        self.devices.push(Device {
            name,
            member: Some(member),
            records,
            about: about(d),
            id,
            is: Is::New,
            shown,
            due,
            removed: false,
            admin: false,
            carried: None,
            knows: Knows::default(),
        });
        self.drive_all()?;
        Ok(Some(d))
    }

    /// The person at the host has the code of `d`, its digits, or digits that
    /// are wrong.
    fn typed(&mut self, d: usize, way: u64) -> Result<(), String> {
        let id = self.devices[d].id;
        let Some((what, link, digits)) = self.code(d, way) else { return Ok(()) };
        self.tell(format!("the host gets {what} of {}", self.devices[d].name));
        self.asked = None;
        if what != WRONG {
            self.came.insert((None, id));
        }
        let now = self.now;
        self.host(|m| m.take_code(now, CODE_S, came(&link, &digits)))?;
        Ok(())
    }

    /// The code of `d` that a person has: its link, or else digits.
    fn code(&self, d: usize, way: u64) -> Option<(&'static str, Zeroizing<String>, Zeroizing<String>)> {
        let (link, digits) = (self.devices[d].shown.link.clone(), self.devices[d].shown.digits.clone());
        if link.is_empty() || way > 0 && digits.is_empty() {
            return None;
        }
        let wrong = format!("{}{}", if digits.starts_with('9') { '0' } else { '9' }, digits.get(1..).unwrap_or(""));
        Some(match way {
            0 => ("the code", link, Default::default()),
            1 => ("the digits", Default::default(), digits),
            _ => (WRONG, Default::default(), wrong.into()),
        })
    }

    /// The person at the host makes `d` an admin, or takes that back.
    fn admin(&mut self, d: usize, on: bool) -> Result<(), String> {
        let id = self.devices[d].id;
        self.tell(format!("{} is an admin: {on}", self.devices[d].name));
        // It may be one although the host does not say so.
        self.devices[d].admin |= on;
        let done = self.changes(|m, now, owner| m.set_admin(now, owner, id, on))?;
        self.devices[d].admin &= on || done.is_none();
        Ok(())
    }

    /// The person at `by` has the code of `d`, its digits, or wrong ones, and
    /// `by` takes it to the host, if it is an admin.
    fn carries(&mut self, by: usize, d: usize, way: u64) -> Result<bool, String> {
        let Some((what, link, digits)) = self.code(d, way) else { return Ok(false) };
        self.tell(format!("{} takes {what} of {} to the host", self.devices[by].name, self.devices[d].name));
        let (now, id) = (self.now, self.devices[d].id);
        let member = self.devices[by].member.as_mut().unwrap();
        let opens = member.is_trusted().then(|| secret(by));
        let took = match member.carry(now, &came(&link, &digits), opens) {
            Ok(()) => true,
            Err(e) if e.kind() == Kind::Refused => false,
            Err(e) => return Err(format!("{} does not take the code: {e:?}", self.devices[by].name)),
        };
        if took {
            self.did.carried += 1;
            self.devices[by].carried = Some(Carried::Waits);
            if what != WRONG {
                self.came.insert((Some(self.devices[by].id), id));
            }
        }
        self.drive_all()?;
        Ok(took)
    }

    /// The person at `d` looks at the code that it carries, or no longer.
    fn looks(&mut self, d: usize, on: bool) -> Result<(), String> {
        let now = self.now;
        self.tell(format!("the person looks at the code that {} carries: {on}", self.devices[d].name));
        let stands = self.devices[d].member.as_mut().unwrap().watch_carried(now, on);
        let stands = stands.map_err(|e| format!("{} does not look: {e:?}", self.devices[d].name))?;
        self.devices[d].carried = stands.filter(|_| on);
        self.drive_all()
    }

    /// The person at the host decides about the device that asks.
    fn decide(&mut self, yes: bool) -> Result<(), String> {
        let Some((id, name)) = self.asked.take() else { return Ok(()) };
        if !self.on(HOST) {
            return Ok(());
        }
        self.tell(format!("the person lets {name} in: {yes}"));
        let now = self.now;
        if yes {
            // It may be in the group although the host does not say so.
            self.admitted.insert(id);
            let brought = self.brought.take().map(|(admin, _)| admin);
            // What came with the code gives the admin a lock, if it may have one.
            if self.chip {
                self.changes(|m, now, owner| m.admit(now, owner, id, &name))?;
                return Ok(());
            }
            let owner = self.signs();
            self.host(|m| {
                let secret = brought.and_then(|admin| Some((admin, m.take_secret(admin)?)));
                m.admit(now, owner, id, &name)?;
                secret.map_or(Ok(false), |(admin, s)| m.keep_lock(admin, lock(&s)))
            })?;
        } else {
            self.did.refused += 1;
            let no = self.random.of(50);
            self.host(|m| if no { m.refuse(now) } else { m.stop_joining(now) })?;
        }
        Ok(())
    }

    /// The person has a new device show other digits.
    fn digits(&mut self, d: usize) -> Result<(), String> {
        let now = self.now;
        let name = self.devices[d].name.clone();
        self.tell(format!("{name} shows other digits"));
        let device = &mut self.devices[d];
        match device.member.as_mut().unwrap().show_digits(now) {
            Ok(digits) => device.shown.digits = digits,
            // It has none of its own, or is further than that.
            Err(e) if e.kind() == Kind::Refused => {}
            Err(e) => return Err(format!("{name} shows no digits: {e:?}")),
        }
        self.drive_all()
    }

    fn remove(&mut self, id: DeviceId) -> Result<(), String> {
        self.tell(format!("the person removes {id:?}"));
        let d = self.who(id);
        self.did.removed += usize::from(!self.devices[d].removed);
        self.devices[d].removed = true;
        self.changes(|m, now, owner| m.remove(now, owner, &[id]))?;
        Ok(())
    }

    fn copy(&mut self, d: usize) -> Result<String, String> {
        self.copies += 1;
        let (now, text) = (self.now, self.watch.text(self.copies));
        self.tell(format!("{} copies number {}", self.devices[d].name, self.copies));
        if let Some(m) = &mut self.devices[d].member {
            match m.copy(now, plain(&text)) {
                Err(e) if e.kind() != Kind::Refused => self.excuse(d, &e)?,
                _ => {}
            }
        }
        self.drive_all()?;
        Ok(text)
    }

    /// Does `f` on the host. None when it is off, when a rule of CBB refuses it,
    /// or when its disk failed.
    fn host<T>(&mut self, f: impl FnOnce(&mut Member<'m>) -> Result<T, Error>) -> Result<Option<T>, String> {
        let Some(m) = &mut self.devices[HOST].member else { return Ok(None) };
        let done = match f(m) {
            Ok(t) => Some(t),
            Err(e) => {
                if e.kind() != Kind::Refused {
                    self.excuse(HOST, &e)?;
                }
                self.tell(format!("it does not: {}", e.code()));
                None
            }
        };
        self.drive_all()?;
        Ok(done)
    }

    /// Has the owner key sign `change` on the host. One in a chip asks the person,
    /// and the house goes on until they said yes or no.
    fn changes(
        &mut self,
        change: impl FnOnce(&mut Member<'m>, u64, Box<dyn Signer>) -> Result<(), Error>,
    ) -> Result<Option<()>, String> {
        let (now, mut key) = (self.now, self.signs());
        if !self.chip {
            return self.host(|m| change(m, now, key));
        }
        let mut waits = false;
        let done = self.host(|m| {
            let done = change(m, now, Box::new(InChip::new(key.public_key())));
            waits = done == Err(Error::Awaits);
            done
        })?;
        if !waits {
            return Ok(done);
        }
        self.did.waited += 1;
        let (yes, most) = (self.calm || self.random.of(85), if self.calm { 2 } else { 5 });
        let ms = self.random.one(&[0, SECOND, 20 * SECOND, 2 * MINUTE, 6 * MINUTE][..most]);
        self.tell(format!("the chip asks the person, who confirms after {ms} ms: {yes}"));
        self.pass(ms)?;
        let now = self.now;
        self.host(|m| {
            let content = m.to_sign().ok_or(Error::Broken("test/question"))?.to_vec();
            key.begin(0, "", &content);
            let signature = key.ready().and_then(|(_, s)| s).filter(|_| yes);
            m.owner_signs(now, signature.as_deref())
        })
    }

    /// An error is excused by a disk that did not write, and ends the device.
    fn excuse(&mut self, d: usize, e: &Error) -> Result<(), String> {
        if !self.full && !self.devices[d].records.dark() {
            return Err(format!("{} fails, and nothing is wrong with its disk: {e:?}", self.devices[d].name));
        }
        self.off(d);
        Ok(())
    }

    /// Somebody of no group comes to the door of a device, or leaves it, and
    /// says there what they heard before.
    fn stranger(&mut self) -> Result<(), String> {
        if self.stranger.take().is_some() || self.devices.len() + 1 >= MANY - LAST {
            return self.drive_all();
        }
        // They take the place of a device that is gone for good.
        let at = self.devices.len();
        let mut place_of = self.net.join_new();
        let to = self.random.below(at as u64) as usize;
        self.tell(format!("a stranger comes to the door of {}", self.devices[to].name));
        place_of.door(Door::To(place(to)));
        for guest in place_of.guests() {
            for _ in 0..self.random.below(6) {
                let bytes = match self.past.len() {
                    0 => vec![1, 0, 1],
                    n => self.past[self.random.below(n as u64) as usize].clone(),
                };
                let _ = place_of.send(To::Reply(guest.address), &bytes);
            }
        }
        self.stranger = Some(place_of);
        let records = MemoryRecords::default();
        self.devices.push(Device {
            name: "a stranger".into(),
            member: None,
            records,
            about: about(0),
            id: nobody(at),
            is: Is::Gone,
            shown: nothing(),
            due: None,
            removed: false,
            admin: false,
            carried: None,
            knows: Knows::default(),
        });
        self.drive_all()
    }

    /// The path between the host and `d` breaks, or is there again.
    fn part(&mut self, d: usize, parted: bool) -> Result<(), String> {
        self.tell(format!("the path between the host and {} is gone: {parted}", self.devices[d].name));
        if parted {
            self.flying.retain(|_, (from, to, _)| (*from, *to) != (HOST, d) && (*from, *to) != (d, HOST));
        }
        for id in [nobody(d), self.devices[d].id] {
            self.net.part(self.devices[HOST].id, id, parted);
        }
        self.drive_all()
    }

    /// The device goes off: one that is not in yet is gone for good.
    fn off(&mut self, d: usize) {
        if self.devices[d].member.take().is_none() {
            return;
        }
        self.tell(format!("{} goes off", self.devices[d].name));
        for id in [nobody(d), self.devices[d].id] {
            self.net.set(id, false);
        }
        self.flying.retain(|_, (from, to, _)| *from != d && *to != d);
        (self.devices[d].due, self.devices[d].carried) = (None, None);
        if d == HOST {
            self.asked = None;
            self.did.cuts += 1;
        }
        if self.devices[d].is == Is::New {
            self.devices[d].is = Is::Gone;
        }
    }

    fn start(&mut self, d: usize) -> Result<(), String> {
        if self.on(d) || self.devices[d].is != Is::In {
            return Ok(());
        }
        let Some(memory) = self.spare.pop() else { return Ok(()) };
        self.tell(format!("{} starts", self.devices[d].name));
        let (id, records) = (self.devices[d].id, self.devices[d].records.clone());
        records.light();
        let place = self.net.join(id);
        self.net.set(id, true);
        let parts = self.parts(&records, Box::new(place), &self.devices[d].name);
        match Member::start(self.time(), memory, parts, self.devices[d].about.clone(), Times::default()) {
            Ok(m) => {
                let device = &mut self.devices[d];
                device.knows.starts();
                device.knows.look(&m, id);
                (device.member, device.due) = (Some(m), Some(self.now));
            }
            Err(e) if self.full && d == HOST => {
                self.net.set(id, false);
                self.tell(format!("it does not start: {e}"));
            }
            Err(e) => return Err(format!("{} does not start: {e:?}", self.devices[d].name)),
        }
        self.drive_all()
    }

    fn drive_all(&mut self) -> Result<(), String> {
        (0..self.devices.len()).try_for_each(|d| self.drive(d))
    }

    fn drive(&mut self, d: usize) -> Result<(), String> {
        let Device { member: Some(m), knows, id, .. } = &mut self.devices[d] else { return Ok(()) };
        knows.look(m, *id);
        let driven = m.drive(self.now);
        knows.look(m, *id);
        match driven {
            Ok(due) => self.devices[d].due = due,
            Err(e) => self.excuse(d, &e)?,
        }
        if self.close {
            let lines = self.log.lock().unwrap()[self.logged..].to_vec();
            self.logged += lines.len();
            lines.into_iter().for_each(|l| self.tell(format!("  {l}")));
        }
        for m in self.net.take_held() {
            self.goes(m)?;
        }
        while let Some(e) = self.devices[d].member.as_mut().and_then(Member::event) {
            self.event(d, e)?;
        }
        if self.net.closed() && self.again.is_none() {
            self.again = Some(self.now + 300);
        }
        if self.devices[d].records.dark() {
            self.off(d);
        }
        Ok(())
    }

    fn who(&self, id: DeviceId) -> usize {
        (0..self.devices.len()).find(|d| self.devices[*d].id == id || nobody(*d) == id).unwrap()
    }

    /// A message goes out.
    fn goes(&mut self, m: Flying) -> Result<(), String> {
        self.watch.message(&m)?;
        if self.secrets.iter().any(|s| holds(&m.bytes, s)) {
            return Err("the secret of a code of the host is on the network".into());
        }
        let digits = self.devices.iter().map(|d| d.shown.digits.as_bytes()).filter(|d| !d.is_empty());
        if digits.into_iter().any(|d| holds(&m.bytes, d)) {
            return Err("the digits of a new device are on the network".into());
        }
        let (from, to) = (self.who(m.from), self.who(m.to));
        self.watch.sends(&m, &self.devices[from].knows, self.devices[to].id)?;
        if self.close {
            let (a, b) = (self.devices[from].name.clone(), self.devices[to].name.clone());
            self.tell(format!("  {a} to {b}: {}", super::watch::look(&m)));
        }
        if self.past.len() < 200 {
            self.past.push(m.bytes.clone());
        }
        // One connection keeps the order.
        let before = self.flying.iter().filter(|(_, (f, t, _))| (*f, *t) == (from, to)).map(|((at, _), _)| *at).max();
        let at = (self.now + self.delay).max(before.unwrap_or(0));
        self.flown += 1;
        self.flying.insert((at, self.flown), (from, to, m));
        Ok(())
    }

    /// A message arrives. The network may know the two by other names than when
    /// it was sent.
    fn arrives(&mut self, from: usize, to: usize, m: Flying) -> Result<(), String> {
        if let Some(to) = &self.devices[to].member {
            self.watch.arrives(&m, to.standing().group);
        }
        for f in [nobody(from), self.devices[from].id] {
            for t in [nobody(to), self.devices[to].id] {
                self.net.deliver(&Flying { from: f, to: t, ..m.clone() });
            }
        }
        self.drive(to)
    }

    fn event(&mut self, d: usize, e: Event) -> Result<(), String> {
        let step = match e {
            Event::Joining(step) => step,
            Event::Carried(carried) => return self.at_admin(d, carried),
            Event::Problem(e) if !self.full && !self.devices[d].records.dark() => {
                return Err(format!("{} has a problem: {e:?}", self.devices[d].name));
            }
            Event::Over(StopReason::Removed) if self.devices[d].removed => {
                self.tell(format!("{} hears that it is removed", self.devices[d].name));
                self.off(d);
                self.devices[d].is = Is::Gone;
                return Ok(());
            }
            Event::Over(reason) => return Err(format!("the group is over for {}: {reason:?}", self.devices[d].name)),
            _ => return Ok(()),
        };
        self.tell(format!("{}: {step:?}", self.devices[d].name));
        if d == HOST { self.at_host(step) } else { self.at_new(d, step) }
    }

    fn at_host(&mut self, step: Step) -> Result<(), String> {
        match step {
            Step::Asks { device, name, says, by } => {
                if self.asked.is_some() {
                    return Err("the host asks about two devices at once".into());
                }
                if !self.devices.iter().any(|d| d.id == device && d.is == Is::New) {
                    return Err("the host asks about a device that does not join".into());
                }
                if !self.came.contains(&(by, device)) {
                    return Err(format!("the host says that the code of {device:?} came from {by:?}"));
                }
                self.did.over_admins += usize::from(by.is_some());
                // The word goes right before the answer, over one connection.
                let is = self.devices[self.who(device)].about.says();
                if says != is {
                    return Err(format!("the host heard of a new device that it is {says:?}, not {is:?}"));
                }
                self.did.asked += 1;
                self.asked = Some((device, name));
                self.brought = by.map(|admin| (admin, self.locks.is_some()));
            }
            Step::In(id) if !self.admitted.contains(&id) => {
                return Err("the host has a device that nobody let in".into());
            }
            Step::Over(_) => self.asked = None,
            Step::Wrong => self.did.wrong += 1,
            Step::In(_) => {}
            step => return Err(format!("the host says {step:?}")),
        }
        Ok(())
    }

    /// What an admin hears of the code that it took to the host.
    fn at_admin(&mut self, d: usize, carried: Carried) -> Result<(), String> {
        let (name, by) = (self.devices[d].name.clone(), Some(self.devices[d].id));
        self.tell(format!("{name} hears of its code: {carried:?}"));
        let of = |w: &Self, one: &dyn Fn(&Device<'_>) -> bool| {
            w.devices.iter().any(|new| one(new) && w.came.contains(&(by, new.id)))
        };
        let right = match &carried {
            _ if d == HOST => false,
            Carried::Stands(Stands::Asks { name }) => of(self, &|new| new.name == *name),
            Carried::Stands(Stands::In { device, .. }) => {
                self.admitted.contains(device) && of(self, &|new| new.id == *device)
            }
            _ => true,
        };
        if !right {
            return Err(format!("{name} hears of its code: {carried:?}"));
        }
        self.devices[d].carried = Some(carried);
        Ok(())
    }

    fn at_new(&mut self, d: usize, step: Step) -> Result<(), String> {
        let id = self.devices[d].id;
        match step {
            Step::In(me) => {
                if me != id || !self.admitted.contains(&id) || self.devices[d].is != Is::New {
                    return Err(format!("{} is in, and nobody let it", self.devices[d].name));
                }
                // The power may go before its records are of use.
                if self.random.of(5) {
                    self.off(d);
                } else {
                    self.net.admitted(id);
                    self.devices[d].is = Is::In;
                    self.watch.records(&self.devices[d].name, &mut self.devices[d].records.clone())?;
                }
            }
            // The joining is over: the app drops the device.
            Step::Refused | Step::Over(_) => self.off(d),
            Step::Wrong => self.did.wrong += 1,
            Step::Digits(Over::Late | Over::Tried) => self.devices[d].shown.digits = Default::default(),
            Step::Waits => {}
            step => return Err(format!("{} says {step:?}", self.devices[d].name)),
        }
        Ok(())
    }

    /// Lets time pass, and what is to come in it.
    fn pass(&mut self, ms: u64) -> Result<(), String> {
        let until = self.now + ms;
        let mut acts = 0;
        loop {
            let message = self.flying.first_key_value().map(|((at, _), _)| *at);
            let due = self.devices.iter().filter_map(|d| d.due).min();
            let Some(next) = message.into_iter().chain(due).chain(self.again).min().filter(|t| *t <= until) else {
                break;
            };
            if next > self.now {
                (self.now, acts) = (next, 0);
            }
            acts += 1;
            if acts > RESTLESS {
                return Err("the devices do not come to rest".into());
            }
            if self.again.take_if(|t| *t <= self.now).is_some() {
                self.net.connect_again();
                self.drive_all()?;
            }
            if message.is_some_and(|t| t <= self.now)
                && let Some((_, (from, to, m))) = self.flying.pop_first()
            {
                self.arrives(from, to, m)?;
            }
            for d in 0..self.devices.len() {
                if self.devices[d].due.is_some_and(|t| t <= self.now) {
                    self.drive(d)?;
                }
            }
            self.unlock()?;
            self.nobody_else()?;
        }
        self.now = until;
        Ok(())
    }

    /// The host has only devices that the person let in.
    fn nobody_else(&mut self) -> Result<(), String> {
        let Some(m) = &self.devices[HOST].member else { return Ok(()) };
        match m.devices().iter().find(|d| !self.admitted.contains(&d.peer.id)) {
            Some(d) => Err(format!("{:?} is in the group, and nobody let it in", d.peer)),
            None => Ok(()),
        }
    }

    /// The troubles end. Whoever still joins gives up.
    fn quiet(&mut self) -> Result<(), String> {
        self.tell("quiet".into());
        self.calm = true;
        (self.full, self.delay, self.stranger) = (false, 10, None);
        let host = &self.devices[HOST].records;
        host.fail(None);
        if !host.dark() {
            host.light();
        }
        for d in 1..self.devices.len() {
            self.part(d, false)?;
        }
        self.start(HOST)?;
        self.decide(false)?;
        for d in self.those(Is::New) {
            self.off(d);
        }
        for d in 1..self.devices.len() {
            self.start(d)?;
        }
        // The host gives up whom it waits for, and everybody finds it.
        self.pass(6 * MINUTE)?;
        // An admin whose person looked all the time knows how its code ended.
        if let Some(d) = self.devices.iter().find(|d| d.carried.as_ref().is_some_and(|c| !c.is_over())) {
            return Err(format!("{} still hears of its code: {:?}", d.name, d.carried));
        }
        self.did.inside = self.those(Is::In).len();
        // Those the person let in and which never came.
        let has: Vec<DeviceId> =
            self.devices[HOST].member.as_ref().unwrap().devices().iter().map(|d| d.peer.id).collect();
        for id in has {
            let d = self.who(id);
            if self.devices[d].is == Is::Gone {
                self.did.lost += 1;
                self.remove(id)?;
            }
        }
        self.pass(MINUTE)?;
        // The host and a device prove a removal to each other once in a session
        // (format 7.6). When the connection breaks at that moment, the device
        // hears it in the next one, within a day.
        if self.unheard().is_some() {
            self.tell("a day more".into());
            self.pass(DAY + MINUTE)?;
        }
        match self.unheard() {
            Some(d) => Err(format!("{} never hears that it is removed", self.devices[d].name)),
            None => Ok(()),
        }
    }

    /// A device that is out of the group and does not know it.
    fn unheard(&self) -> Option<usize> {
        let has = self.devices[HOST].member.as_ref()?.devices();
        self.those(Is::In).into_iter().find(|d| !has.iter().any(|h| h.peer.id == self.devices[*d].id))
    }

    /// A device joins and nothing is in its way: by the code it shows, by its
    /// digits, by the code of the host, or by the first two over an admin.
    fn one_joins(&mut self, way: u64) -> Result<(), String> {
        let by_host = way == 2;
        let Some(d) = self.newcomer(by_host)? else { return Err("the last device does not begin".into()) };
        self.pass(SECOND)?;
        let mut inside = self.those(Is::In);
        inside.retain(|d| !self.devices[*d].removed);
        let by = self.any(&inside).filter(|_| way > 2);
        match by {
            Some(by) => {
                // The host may wait still for one whose power went, and
                // takes no code of an admin before its person is done.
                let now = self.now;
                self.host(|m| m.stop_joining(now))?;
                self.admin(by, true)?;
                self.pass(SECOND)?;
                if !self.carries(by, d, way - 3)? {
                    return Err(format!("{} does not take the code to the host", self.devices[by].name));
                }
            }
            None if by_host => {}
            None => self.typed(d, way % 3)?,
        }
        self.pass(10 * SECOND)?;
        // The lock of an admin let it in already, and nobody is asked.
        let id = self.devices[d].id;
        let alone = by.is_some() && self.admitted.contains(&id);
        if !alone && self.asked.as_ref().is_none_or(|(id, _)| *id != self.devices[d].id) {
            return Err(format!("the host does not ask about {}, but {:?}", self.devices[d].name, self.asked));
        }
        self.decide(!alone)?;
        // The power of a new device may still go, which is no trouble of
        // the others.
        self.pass(30 * SECOND)?;
        if self.devices[d].is == Is::New {
            return Err(format!("{} is not in", self.devices[d].name));
        }
        if let Some(by) = by.map(|by| &self.devices[by])
            && !matches!(&by.carried, Some(Carried::Stands(Stands::In { device, .. })) if *device == id)
        {
            return Err(format!("{} does not hear that its device is in: {:?}", by.name, by.carried));
        }
        Ok(())
    }

    /// Everybody who came in is in the group, and the next ones join at once,
    /// each in another way.
    fn check(&mut self) -> Result<(), String> {
        for way in 0..LAST as u64 {
            self.one_joins(way)?;
        }
        let host = self.devices[HOST].member.as_ref().unwrap();
        let (group, has) = (host.standing().group, host.devices());
        let mut inside = self.those(Is::In);
        for d in &inside {
            let device = &self.devices[*d];
            let m = device.member.as_ref().unwrap();
            let (waits, is) = (m.waiting(), m.standing().group);
            if waits.is_some() || is != group || !has.iter().any(|h| h.peer.id == device.id) {
                return Err(format!("{} waits for {waits:?} in {is:?}, the host is in {group:?}", device.name));
            }
        }
        inside.push(HOST);
        // What each one said of itself stayed through all of it.
        for d in &inside {
            let device = &self.devices[*d];
            let settings = device.member.as_ref().unwrap().settings();
            if let Some(o) =
                inside.iter().find(|o| settings.says(self.devices[**o].id) != self.devices[**o].about.says())
            {
                return Err(format!("{} has another mark of {}: {settings:?}", device.name, self.devices[*o].name));
            }
        }
        // Whoever came in has the copy of the group with everybody in it.
        let whole = self.devices[HOST].member.as_ref().unwrap().group_copy().ok_or("the host has no copy")?;
        let opens = self.opens.as_ref().unwrap();
        if (whole.edition.epoch, whole.edition.state) != group || !whole.knows(&opens.name()) {
            return Err(format!("the copy of the host is {whole:?}, the group is in {group:?}"));
        }
        for d in &inside {
            let has = self.devices[*d].member.as_ref().unwrap().group_copy();
            let keeps = self.devices[*d].about.says().kind.keeps_copy();
            if has != keeps.then_some(whole) {
                return Err(format!("{} keeps {has:?}, and the host {whole:?}", self.devices[*d].name));
            }
        }
        if !self.everybody_copies(&inside, true)? {
            // Until one of the two begins its next session.
            self.pass(DAY + MINUTE)?;
            self.everybody_copies(&inside, false)?;
            self.did.met_late += 1;
        }
        self.watch.records("the host", &mut self.devices[HOST].records.clone())
    }

    /// Each of `inside` copies something, and the others have it at once, but
    /// for those that are [`House::apart`] from it where that is allowed. False
    /// when one of those did not get it.
    fn everybody_copies(&mut self, inside: &[usize], may_be_apart: bool) -> Result<bool, String> {
        let mut all = true;
        for from in inside {
            let text = self.copy(*from)?;
            self.pass(2 * SECOND)?;
            for d in inside {
                let m = self.devices[*d].member.as_ref().unwrap();
                if m.shown(self.now).and_then(|h| h.text.as_ref()).is_some_and(|t| **t == text) {
                    continue;
                }
                if !may_be_apart || !self.apart(*from, *d) {
                    return Err(format!("{} has no copy of {}", self.devices[*d].name, self.devices[*from].name));
                }
                all = false;
            }
        }
        Ok(all)
    }

    /// Whether two devices do not hear each other because the group changed
    /// while they began to, as in the group of four (`apart` in `mod.rs`): the
    /// one case that waits for the bus (docs/bus.md, "Joining the exchange").
    /// The host is never apart from anybody.
    fn apart(&self, a: usize, b: usize) -> bool {
        if a == b || a == HOST || b == HOST {
            return false;
        }
        let of = |d: usize| {
            let s = self.devices[d].member.as_ref().unwrap().standing();
            ((self.devices[d].id.0.to_vec(), s.boots), s.group)
        };
        let ((a, in_a), (b, in_b)) = (of(a), of(b));
        self.watch.missed(&a, &b, in_b) || self.watch.missed(&b, &a, in_a)
    }
}
