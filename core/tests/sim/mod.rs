// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! One run of the simulation (docs/testing.md, "The simulation"): the group of
//! `tests/group` in troubles that all come from one number.

mod distant;
mod invited;
mod joined;
mod made;
mod moved;
mod watch;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::Ordering::Relaxed;

use cbb_core::bus::clip::{Content, Times};
use cbb_core::bus::error::{Error, Kind};
use cbb_core::bus::member::{Event, Member, Waiting};
use cbb_core::bus::memory::{Memory, Plan, Room};
use cbb_core::bus::node::Signer;
use cbb_core::bus::owner::InChip;
use cbb_core::bus::records::{MemoryRecords, RecordName, Records};
use cbb_core::bus::switch::Off;
use cbb_core::bus::transport::Flying;
use cbb_core::random::testing::Repeats;
use cpb::device::names::{KeyLocation, RecordKind, Role, StopReason};

use crate::group::{Change, Desk, EPOCH, Group, HOST, Hand, ONE, OUTSIDE, Says, TWO, plain};
pub use distant::{Distant, distant};
pub use invited::{Invited, invited};
pub use joined::{Joined, joined};
pub use made::{Life, made};
use moved::Road;
use watch::{Knows, Watch};

const ALL: [usize; 4] = [HOST, ONE, TWO, OUTSIDE];
const NAMES: [&str; 4] = ["the host", "one", "two", "three"];
const SECOND: u64 = 1_000;
const MINUTE: u64 = 60 * SECOND;
/// How long a session lasts at most in the test group, and in a group of CBB.
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;
/// The starts of a device whose memory a run gives back at its end.
const STARTS: usize = 12;
/// The changes of the owner key the host still brings a device over.
const KEPT_EPOCHS: u16 = 16;
/// The changes after which it still tells the device so.
const TOLD_EPOCHS: u16 = 64;
/// How often the devices may act at one moment before they are taken to
/// never come to rest.
const RESTLESS: usize = 20_000;

/// Whether the owner key of this run is in a chip that asks a person, who takes a
/// while: every eighth, and none that [`crate::FOUND`] and its like name.
fn in_chip(number: u64) -> bool {
    number % 8 == 7
}

/// The numbers of a run, xorshift64.
struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }

    fn of(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }

    fn one<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len() as u64) as usize]
    }
}

/// What the network does to messages: how many of a hundred are lost, come
/// twice or come damaged, how long one takes at most, and whether one may
/// overtake another.
#[derive(Clone, Copy, Debug)]
struct Weather {
    lost: u64,
    twice: u64,
    damaged: u64,
    delay: u64,
    mixed: bool,
}

const CALM: Weather = Weather { lost: 0, twice: 0, damaged: 0, delay: 10, mixed: false };

/// Why a run failed, and what it did until then.
pub struct Failure {
    pub number: u64,
    /// The variable that repeats it.
    again: &'static str,
    pub why: String,
    history: Vec<String>,
    logs: String,
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "run {} of the simulation: {}", self.number, self.why)?;
        writeln!(f, "again: {}={} cargo test -p cbb-core --test simulation\n", self.again, self.number)?;
        for line in &self.history {
            writeln!(f, "{line}")?;
        }
        write!(f, "{}", self.logs)
    }
}

/// What a run did, for a look at whether the runs reach everything.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Done {
    pub messages: usize,
    pub cuts: usize,
    pub keys: usize,
    pub removed: usize,
    pub closed: usize,
    pub behind: usize,
    pub lost_signatures: usize,
    /// The changes that waited for the person, and what they said to it.
    pub waited: usize,
    pub moves: usize,
    /// The moves that the person gave up, or that a rule or the disk refused.
    pub stays: usize,
    /// The moves with the copy that some device kept.
    pub kept: usize,
    /// The moves that repeated the one of a lost device.
    pub repeated: usize,
    /// Those that repeated more than one.
    pub twice: usize,
    /// The sum of everything that went over the network.
    pub sum: u64,
}

/// Runs number `number`; `close`: its history has each message, and the log of
/// each device in its place.
pub fn run(number: u64, close: bool) -> Result<Done, Failure> {
    play(number, close, false)
}

/// The same in a group that moves from one host to another.
pub fn moved(number: u64, close: bool) -> Result<Done, Failure> {
    play(number, close, true)
}

fn play(number: u64, close: bool, moves: bool) -> Result<Done, Failure> {
    let _repeats = Repeats::from(number);
    let mut memories = ALL.map(|d| {
        let key = if d == OUTSIDE { KeyLocation::External } else { KeyLocation::InLibrary };
        let plan = Plan::new(Room::group(4), key).unwrap();
        (0..STARTS).map(|_| Memory::new(plan).unwrap()).collect::<Vec<_>>()
    });
    let mut w = World::new(number, close, moves, memories.each_mut().map(|m| m.iter_mut().collect()));
    // A panic of the core fails the run as well, with what led to it.
    let played = catch_unwind(AssertUnwindSafe(|| w.play()));
    let why = played.unwrap_or_else(|_| Err("it panicked, as said above".into())).err();
    match why {
        None => Ok(w.done()),
        Some(why) => {
            let mut logs = String::new();
            for d in ALL {
                let _ = writeln!(logs, "\nthe log of {}:\n{}", NAMES[d], w.g.log(d));
            }
            let again = if moves { "CBB_SIM_MOVED" } else { "CBB_SIM_RUN" };
            Err(Failure { number, again, why, history: std::mem::take(&mut w.history), logs })
        }
    }
}

struct World<'m> {
    g: Group<'m>,
    random: Random,
    weather: Weather,
    /// The troubles are over.
    calm: bool,
    /// The messages on their way, by when they arrive.
    flying: BTreeMap<(u64, u64), Flying>,
    flown: u64,
    /// Messages somebody on the network kept, to send them once more.
    past: Vec<Flying>,
    /// When each device wants to be driven.
    due: [Option<u64>; 4],
    /// The devices whose disk is full now.
    full: [bool; 4],
    removed: [bool; 4],
    /// Why the group is over for a device that erased it.
    over: [Option<StopReason>; 4],
    /// The closure of the group, once its owner signed it.
    closure: Option<Vec<u8>>,
    /// What the owner began and did not finish, on the host that is off.
    change: Option<Change>,
    /// The device they remove on the host that is on, until it is done.
    removing: Option<usize>,
    /// A change that the host holds in memory alone.
    held: Option<Held>,
    /// One write of the device failed, or is about to.
    slipped: [bool; 4],
    /// The moves of the group; None in a run without any.
    road: Option<Road>,
    /// When the devices connect again whose connection the host closed.
    again: Option<u64>,
    epoch: u16,
    /// How long a session lasts at most.
    session: u64,
    copies: usize,
    /// The owner key is in a chip.
    chip: bool,
    waited: usize,
    /// What the device key held outside says when it signs: whether the
    /// platform says that it does so again.
    signs: Says,
    /// It refused.
    refused: bool,
    /// A disk was full.
    filled: bool,
    watch: Watch,
    cuts: usize,
    history: Vec<String>,
    /// Whether the history is a close one, and what of each log is in it.
    close: bool,
    logged: [usize; 4],
    knows: [Knows; 4],
}

/// A change that the owner signed on a host whose disk did not take the first record of
/// it. The host makes it as soon as the disk does, and it is gone when the host goes off
/// before that.
struct Held {
    host: usize,
    /// The group state it makes, and what the owner signed.
    number: (u16, u32),
    content: Vec<u8>,
}

impl<'m> World<'m> {
    fn new(number: u64, close: bool, moves: bool, spare: [Vec<&'m mut Memory<'m>>; 4]) -> World<'m> {
        let mut g = Group::new();
        g.spare = spare;
        g.times = Times::default();
        g.net.hold();
        World {
            g,
            random: Random(number.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1),
            weather: CALM,
            calm: false,
            flying: BTreeMap::new(),
            flown: 0,
            past: Vec::new(),
            due: [None; 4],
            full: [false; 4],
            removed: [false; 4],
            over: [None; 4],
            closure: None,
            change: None,
            removing: None,
            held: None,
            slipped: [false; 4],
            road: moves.then(Road::default),
            again: None,
            epoch: EPOCH,
            session: HOUR,
            copies: 0,
            chip: in_chip(number),
            waited: 0,
            signs: if number.is_multiple_of(2) { Says::Again } else { Says::Yes },
            refused: false,
            filled: false,
            watch: Watch::new(),
            cuts: 0,
            history: Vec::new(),
            close,
            logged: [0; 4],
            knows: Default::default(),
        }
    }

    fn done(&self) -> Done {
        Done {
            messages: self.watch.seen,
            cuts: self.cuts,
            keys: usize::from(self.epoch - EPOCH),
            removed: self.removed.iter().filter(|r| **r).count(),
            closed: self.closure.is_some().into(),
            behind: ALL.iter().filter(|d| self.waiting(**d) == Some(Waiting::Behind)).count(),
            lost_signatures: self.g.desk.lost,
            waited: self.waited,
            moves: self.road.as_ref().map_or(0, |r| r.moves),
            stays: self.road.as_ref().map_or(0, |r| r.stays),
            kept: self.road.as_ref().map_or(0, |r| r.kept),
            repeated: self.road.as_ref().map_or(0, |r| r.repeated),
            twice: self.road.as_ref().map_or(0, |r| r.twice),
            sum: self.watch.sum,
        }
    }

    fn tell(&mut self, line: String) {
        self.history.push(format!("{:>12} ms  {line}", self.g.now));
    }

    fn play(&mut self) -> Result<(), String> {
        if self.random.of(20) {
            for change in [Change::Keys(EPOCH + 1), Change::Sessions((DAY / 1_000) as u32)] {
                self.change = Some(change);
                self.finish()?;
            }
            self.session = DAY;
            self.watch.owner(self.epoch);
        }
        self.ready_to_move()?;
        for d in ALL {
            if self.random.of(90) {
                self.start(d)?;
            }
        }
        self.pass(MINUTE)?;
        for _ in 0..20 + self.random.below(30) {
            self.step()?;
            if self.random.of(60) {
                let ms = match self.random.below(20) {
                    0 => self.random.below(3 * self.session),
                    1..8 => self.random.below(MINUTE),
                    _ => self.random.below(2_000),
                };
                self.pass(ms)?;
            }
        }
        self.quiet()?;
        self.check()
    }

    /// The devices but the host.
    fn others(&self) -> Vec<usize> {
        ALL.into_iter().filter(|d| *d != self.g.host).collect()
    }

    fn on(&self, d: usize) -> bool {
        self.g.members[d].is_some()
    }

    fn waiting(&self, d: usize) -> Option<Waiting> {
        let here = self.g.members[d].as_ref().and_then(|m| m.waiting());
        self.over[d].map(Waiting::Stopped).or(here)
    }

    /// One trouble, or something a person does.
    fn step(&mut self) -> Result<(), String> {
        if self.road.is_some() && self.random.of(12) {
            return self.leave_for();
        }
        let d = self.random.one(&ALL);
        match self.random.below(108) {
            0..30 => self.copy(d),
            30..38 => {
                self.weather = Weather {
                    lost: self.random.one(&[0, 5, 30, 80]),
                    twice: self.random.one(&[0, 10, 40]),
                    damaged: self.random.one(&[0, 0, 5, 20]),
                    delay: self.random.one(&[1, 50, 2_000, 40_000]),
                    mixed: self.random.of(50),
                };
                self.tell(format!("the network: {:?}", self.weather));
                Ok(())
            }
            38..46 => {
                let other = self.random.one(&ALL);
                let parted = self.random.of(60);
                if other != d {
                    self.tell(format!(
                        "{} and {} are {}",
                        NAMES[d],
                        NAMES[other],
                        if parted { "parted" } else { "joined" }
                    ));
                    self.g.net.part(self.g.ids[d], self.g.ids[other], parted);
                    self.drive(d)?;
                    self.drive(other)?;
                }
                Ok(())
            }
            46..54 => {
                self.stop(d)?;
                Ok(())
            }
            54..68 => self.start(d),
            68..78 => {
                let (after, kept) = (self.random.below(8) as usize, self.random.of(50));
                if self.on(d) {
                    self.tell(format!("the power of {} goes after {after} records, that one kept: {kept}", NAMES[d]));
                    self.cut(d, after, kept);
                }
                Ok(())
            }
            78..82 => {
                self.full[d] = !self.full[d];
                self.filled = true;
                self.tell(format!("the disk of {} is full: {}", NAMES[d], self.full[d]));
                self.g.records[d].fail(self.full[d].then_some(28));
                Ok(())
            }
            82..87 => self.settings(),
            87..91 => {
                let off = self.random.of(50).then_some(Off::default());
                self.tell(format!("the exchange of {} is off: {}", NAMES[d], off.is_some()));
                self.act(d, |m, now| m.turn(now, off))
            }
            91..93 => self.unlocked(),
            93..95 => {
                let refuses = if self.signs == Says::Again { Says::Locked } else { Says::No };
                let says = self.random.one(&[self.signs, refuses, Says::Nothing]);
                self.refused |= says == refuses;
                self.tell(format!("the device key of three says: {says:?}"));
                *self.g.element.lock().unwrap() = says;
                self.drive(OUTSIDE)
            }
            95..98 => self.replay(d),
            _ => self.owner(),
        }
    }

    /// The device whose key is held outside is a phone. Another device starts
    /// while it is locked, so that it owes it an answer, and then the person
    /// unlocks it for some seconds. While it is locked it keeps its session,
    /// unless a change of the owner key ends it (format 7.1 of the bus). When the
    /// disk did not take the record of a session, there is none to keep.
    fn unlocked(&mut self) -> Result<(), String> {
        if self.signs != Says::Again || self.full[OUTSIDE] {
            return Ok(());
        }
        *self.g.element.lock().unwrap() = Says::Again;
        self.start(OUTSIDE)?;
        self.pass(MINUTE)?;
        if self.waiting(OUTSIDE).is_some() || !self.on(OUTSIDE) {
            return Ok(());
        }
        let (other, seconds) = (self.random.one(&[HOST, ONE, TWO]), 1 + self.random.below(20));
        self.tell(format!("three is locked, {} starts, three is unlocked for {seconds} s", NAMES[other]));
        self.refused = true;
        *self.g.element.lock().unwrap() = Says::Locked;
        self.start(other)?;
        let fails = self.g.records[OUTSIDE].slips();
        for (says, ms) in [(Says::Locked, 10_000), (Says::Again, seconds * 1_000), (Says::Locked, 3 * MINUTE)] {
            *self.g.element.lock().unwrap() = says;
            let session = |w: &Self| w.g.members[OUTSIDE].as_ref().map(|m| (m.standing().boots, m.standing().group.0));
            let before = session(self);
            self.drive(OUTSIDE)?;
            self.pass(ms)?;
            let same_epoch = |(_, epoch)| before.is_none_or(|(_, e)| e == epoch);
            let failed = fails && !self.g.records[OUTSIDE].slips();
            if says == Says::Locked && !failed && session(self).is_some_and(|s| Some(s) != before && same_epoch(s)) {
                return Err("three is locked and ends its session".into());
            }
        }
        Ok(())
    }

    /// Somebody sends a device messages of earlier once more, to it or to
    /// another one, as any device.
    fn replay(&mut self, d: usize) -> Result<(), String> {
        self.tell(format!("{} gets messages of earlier once more", NAMES[d]));
        for _ in 0..self.past.len().min(20) {
            let at = self.random.below(self.past.len() as u64) as usize;
            let mut m = Flying { to: self.g.ids[d], line: Flying::ANY, ..self.past[at].clone() };
            if self.random.of(30) {
                m.from = self.random.one(&self.g.ids);
            }
            if m.from != m.to {
                self.arrive(&m)?;
            }
        }
        Ok(())
    }

    /// A message arrives.
    fn arrive(&mut self, m: &Flying) -> Result<(), String> {
        // It may have come back as another device meanwhile.
        let Some(d) = self.g.ids.iter().position(|id| *id == m.to) else { return Ok(()) };
        self.g.net.deliver(m);
        self.drive(d)
    }

    fn cut(&mut self, d: usize, after: usize, kept: bool) {
        let (net, id) = (self.g.net.clone(), self.g.ids[d]);
        self.g.records[d].cut(after, kept, move || net.set(id, false));
    }

    fn stop(&mut self, d: usize) -> Result<(), String> {
        if self.on(d) {
            self.tell(format!("{} goes off", NAMES[d]));
        }
        self.g.stop(d);
        self.due[d] = None;
        if let Some(h) = self.held.take_if(|h| h.host == d) {
            let there = self.state_of(d)?.is_some_and(|is| h.number <= is);
            self.g.desk.signed_there(h.number, h.content, there)?;
        }
        Ok(())
    }

    /// The group state that `d`, which is the host or was it, comes to from its records;
    /// None when it heard that it was taken out of the group.
    fn state_of(&self, d: usize) -> Result<Option<(u16, u32)>, String> {
        let key = if d == OUTSIDE { KeyLocation::External } else { KeyLocation::InLibrary };
        let state = Desk::state_of(&self.g.records[d], key, self.g.now + self.g.ahead[d])?;
        if state.is_none() && !self.removed[d] {
            return Err(format!("{} is out of the group, and nobody removed it", NAMES[d]));
        }
        Ok(state)
    }

    /// The same of the host that is on.
    fn state_of_host(&self) -> Result<(u16, u32), String> {
        self.state_of(self.g.host)?.ok_or("the host is out of the group".into())
    }

    /// Whether the host still holds a change that is not on its disk.
    fn holds(&mut self) -> Result<bool, String> {
        let Some(h) = self.held.take() else { return Ok(false) };
        let is = self.state_of(h.host)?;
        let waits = is.is_some_and(|is| h.number > is);
        if waits {
            self.held = Some(h);
        } else {
            // One that was taken out of the group makes no change any more.
            self.g.desk.signed_there(h.number, h.content, is.is_some())?;
        }
        Ok(waits)
    }

    /// Turns a device on; one that is on starts again. Its clock begins
    /// anywhere.
    fn start(&mut self, d: usize) -> Result<(), String> {
        self.stop(d)?;
        if self.over[d].is_some() {
            // It is in no group.
            return Ok(());
        }
        self.g.records[d].light();
        if d == self.g.host && !self.finish()? {
            return Ok(());
        }
        self.g.ahead[d] = self.random.below(100 * MINUTE);
        self.tell(format!("{} starts, its clock at {}", NAMES[d], self.g.now + self.g.ahead[d]));
        if let Err(e) = self.g.start(d) {
            self.g.stop(d);
            return self.excuse(d, "start", &e);
        }
        let id = self.g.ids[d];
        self.knows[d].starts();
        self.knows[d].look(self.g.members[d].as_ref().unwrap(), id);
        self.after(d)?;
        self.drive(d)
    }

    /// Whether something is wrong with the disk of a device.
    fn wrong(&self, d: usize) -> bool {
        self.full[d] || self.g.records[d].dark() || self.slipped[d]
    }

    /// An error is excused by a disk that did not write.
    fn excuse(&mut self, d: usize, doing: &str, e: &Error) -> Result<(), String> {
        if self.wrong(d) {
            self.tell(format!("{} does not {doing}: {e}", NAMES[d]));
            return Ok(());
        }
        Err(format!("{} does not {doing}, and nothing is wrong with its disk: {e:?}", NAMES[d]))
    }

    /// A person does something on a device.
    fn act(
        &mut self,
        d: usize,
        what: impl FnOnce(&mut cbb_core::bus::member::Member<'m>, u64) -> Result<(), Error>,
    ) -> Result<(), String> {
        let (now, id) = (self.g.now + self.g.ahead[d], self.g.ids[d]);
        let Some(m) = self.g.members[d].as_mut() else { return Ok(()) };
        self.knows[d].look(m, id);
        let done = what(m, now);
        self.knows[d].look(m, id);
        match done {
            // A rule of CBB refused it, and said so.
            Err(e) if e.kind() != Kind::Refused => self.excuse(d, "do it", &e)?,
            _ => {}
        }
        self.after(d)?;
        self.drive(d)
    }

    fn copy(&mut self, d: usize) -> Result<(), String> {
        let hidden = self.random.of(25);
        self.copies += 1;
        let text = self.watch.text(self.copies);
        if self.on(d) {
            self.tell(format!("{} copies number {}, hidden: {hidden}", NAMES[d], self.copies));
        }
        self.act(d, |m, now| m.copy(now, Content { hidden, ..plain(&text) }).map(drop))
    }

    /// The owner changes the settings of the group on the host that is on, in
    /// the troubles of [`World::signs`].
    fn settings(&mut self) -> Result<(), String> {
        // The bus approves nothing in the first epoch of the test group.
        if !self.on(self.g.host) || self.closure.is_some() || self.epoch == EPOCH {
            return Ok(());
        }
        let (minutes, other, on) = (1 + self.random.below(60), self.random.one(&self.others()), self.random.of(50));
        let what = self.random.below(3);
        let id = self.g.ids[other];
        self.tell(match what {
            0 => format!("the owner sets that a copy lives {minutes} minutes"),
            1 => format!("the owner makes {} an admin: {on}", NAMES[other]),
            _ => format!("the owner lets {} keep a copy of the group: {on}", NAMES[other]),
        });
        let (answer, _) = self.signs(|m, now, owner| match what {
            0 => m.set_lifetimes(now, owner, Some(minutes * MINUTE), None),
            1 => m.set_admin(now, owner, id, on),
            _ => m.set_copy(now, owner, id, on),
        })?;
        match answer {
            Err(e) if e.kind() != Kind::Refused => self.excuse(self.g.host, "change the settings", &e)?,
            _ => {}
        }
        self.after(self.g.host)?;
        self.drive(self.g.host)
    }

    /// The owner signs a change of the group on the host that is on. The power
    /// may go while they do, one write may fail, and they may refuse to sign,
    /// which is an answer like any other then: whether they did comes with it. A
    /// key in a chip takes its time.
    fn signs(
        &mut self,
        change: impl FnOnce(&mut Member<'m>, u64, Box<dyn Signer>) -> Result<(), Error>,
    ) -> Result<(Result<(), Error>, bool), String> {
        let refuses = !self.calm && self.random.of(10);
        let (trouble, after, kept) = (self.random.below(3), self.random.below(8) as usize, self.random.of(50));
        if !self.calm && trouble == 0 {
            self.tell(format!("the power of the host goes after {after} records, that one kept: {kept}"));
            self.cut(self.g.host, after, kept);
        } else if !self.calm && trouble == 1 {
            self.tell(format!("a write of the host fails after {after} records"));
            (self.slipped[self.g.host], self.filled) = (true, true);
            self.g.records[self.g.host].slip(after, 28);
        }
        let hand = self.g.hand(refuses);
        let signed = hand.signed.clone();
        let (now, before) = (self.g.now + self.g.ahead[self.g.host], self.g.member(self.g.host).standing().group);
        let (host, id) = (self.g.host, self.g.ids[self.g.host]);
        let was = self.state_of_host()?;
        // What the host holds comes first.
        let was = if self.holds()? { self.held.as_ref().map_or(was, |h| h.number) } else { was };
        self.knows[host].look(self.g.members[host].as_ref().unwrap(), id);
        let (owner, waits): (Box<dyn Signer>, _) =
            if self.chip { (Box::new(InChip::new(hand.public_key())), Some(hand)) } else { (Box::new(hand), None) };
        let mut answer = change(self.g.member(host), now, owner);
        self.knows[host].look(self.g.members[host].as_ref().unwrap(), id);
        if let (Err(Error::Awaits), Some(hand)) = (&answer, waits) {
            let Some(late) = self.confirms(hand)? else { return Ok((Ok(()), true)) };
            answer = late;
        }
        let approved = RecordName::Bus { kind: RecordKind::ApprovedChange.value(), index: 0 };
        let group = self.g.member(self.g.host).standing().group;
        let (done, stored) = (group != before, self.g.records[self.g.host].load().unwrap());
        let waits = stored.iter().any(|(name, _)| *name == approved);
        // What came into force may be the change of before, which the host made
        // first: a signature is there once its records lead to its own state.
        let signed = std::mem::take(&mut *signed.lock().unwrap());
        let mut there = signed.is_empty() && (done || waits);
        let is = self.state_of_host()?;
        there |= self.holds()?;
        let unwritten = |e: &Error| matches!(e, Error::Unfinished(e) if matches!(**e, Error::Record { name, .. } if name == approved));
        for (number, content) in (was.1 + 1..).map(|n| (was.0, n)).zip(signed) {
            let has = number <= is;
            there |= has;
            if !has && self.held.is_none() && self.on(host) && answer.as_ref().is_err_and(unwritten) {
                there = true;
                self.held = Some(Held { host, number, content });
                continue;
            }
            self.g.desk.signed_there(number, content, has)?;
        }
        self.tell(format!("the host answers {answer:?}, refused: {refuses}, it is in force: {done}"));
        match &answer {
            Err(e @ Error::Unfinished(_)) if !there => {
                Err(format!("the host says that it goes on with a change that it did not save: {e}"))
            }
            Err(Error::Unsigned) if refuses => Ok((Ok(()), true)),
            _ => Ok((answer, false)),
        }
    }

    /// The person looks at the question of the chip, and the group goes on
    /// meanwhile. What the change came to; None when the host went off before.
    fn confirms(&mut self, mut hand: Hand) -> Result<Option<Result<(), Error>>, String> {
        let host = self.g.host;
        self.tell("the chip asks the person".into());
        self.waited += 1;
        self.after(host)?;
        self.drive(host)?;
        for _ in 0..self.random.below(4) {
            if self.random.of(50) {
                let d = self.random.one(&ALL);
                self.copy(d)?;
            }
            let ms = self.random.one(&[0, SECOND, 20 * SECOND, 5 * MINUTE, 2 * self.session]);
            self.pass(ms)?;
        }
        let (now, id) = (self.g.now + self.g.ahead[host], self.g.ids[host]);
        let Some(m) = self.g.members[host].as_mut() else {
            self.tell("the host went off before the person said anything".into());
            return Ok(None);
        };
        let content = m.to_sign().ok_or("the host does not know any more what the person is asked about")?;
        hand.begin(0, "", content);
        let signature = hand.ready().and_then(|(_, s)| s);
        let answer = m.owner_signs(now, signature.as_deref());
        self.knows[host].look(m, id);
        Ok(Some(answer))
    }

    /// The owner changes the group, mostly on the host while it is off for the
    /// others. The power may go while they do.
    fn owner(&mut self) -> Result<(), String> {
        if self.removing.is_some() {
            return self.remove();
        }
        if self.closure.is_some() || self.change.is_some() {
            return Ok(());
        }
        let what = self.random.below(20);
        // The desk of the test has no key that is held outside: on such a host
        // the owner works while it is on.
        if self.g.host == OUTSIDE && what < 18 {
            if what >= 9 {
                let d = self.random.one(&self.others());
                (self.removed[d], self.removing) = (true, Some(d));
            }
            return self.remove();
        }
        self.change = match what {
            0 => Some(Change::Keys(self.epoch + 17)),
            // The bus approves nothing on a host without the next owner
            // key's proof, and the test group has none before a new key.
            n if n < 9 || self.epoch == EPOCH => Some(Change::Keys(self.epoch + 1 + self.random.below(3) as u16)),
            9..18 => {
                let d = self.random.one(&self.others());
                self.removed[d] = true;
                if self.on(self.g.host) && self.random.of(60) {
                    self.removing = Some(d);
                    return self.remove();
                }
                Some(Change::Remove(self.g.ids[d]))
            }
            _ => {
                self.tell("the owner closes the group".into());
                let made = self.road.as_mut().and_then(|r| r.closure.take_if(|(epoch, _)| *epoch == self.epoch));
                self.closure = Some(made.map_or_else(|| self.g.closure_in(self.epoch), |(_, closure)| closure));
                return self.close();
            }
        };
        if let Some(Change::Keys(epoch)) = self.change {
            self.watch.owner(epoch);
        }
        self.stop(self.g.host)?;
        if self.random.of(60) {
            let (after, kept) = (self.random.below(16) as usize, self.random.of(50));
            self.tell(format!("the power goes after {after} records of the owner's change, that one kept: {kept}"));
            self.g.records[self.g.host].cut(after, kept, || {});
        } else if self.random.of(50) {
            let (after, kept) = (self.random.below(3) as usize, self.random.of(50));
            self.tell(format!("the power goes at copy {after} of the group, kept: {kept}"));
            self.g.desk.copies.cut(after, kept, || {});
        }
        if self.random.of(20) {
            let after = self.random.below(4) as usize;
            self.tell(format!("the owner refuses after {after} signatures"));
            self.g.desk.refuses = Some(after);
        }
        self.finish()?;
        if self.random.of(70) { self.start(self.g.host) } else { Ok(()) }
    }

    /// The owner removes a device on the host that is on. The power may go
    /// while they do, one write may fail, and they may refuse to sign: they
    /// remove it once more later.
    fn remove(&mut self) -> Result<(), String> {
        let Some(d) = self.removing.filter(|_| self.on(self.g.host)) else { return Ok(()) };
        self.tell(format!("the owner removes {} on the host that is on", NAMES[d]));
        let id = self.g.ids[d];
        let (answer, refused) = self.signs(|m, now, owner| m.remove(now, owner, &[id]))?;
        // They remove it once more when it is on again.
        if !self.on(self.g.host) {
            return Ok(());
        }
        let listed = self.g.listed(d);
        match answer {
            Ok(()) if listed && !refused => {
                return Err("the host says that it removed a device, which is in the group".into());
            }
            // It was done when the host said that it was not yet, or the
            // owner did it before.
            Err(Error::Rule { code: "devices/unknown", .. }) if !listed => {}
            Err(_) if !listed => return Err("the host removed a device and says that it did not".into()),
            Ok(()) => {}
            Err(e) => self.excuse(self.g.host, "remove a device", &e)?,
        }
        if !listed && !self.g.records[self.g.host].dark() {
            self.removing = None;
        }
        self.after(self.g.host)?;
        self.drive(self.g.host)
    }

    /// The owner goes on with what they began. False when it is still not
    /// done.
    fn finish(&mut self) -> Result<bool, String> {
        let Some(change) = self.change else { return Ok(true) };
        if self.full[self.g.host] {
            return Ok(false);
        }
        self.tell(format!("the owner: {change:?}"));
        let done = self.g.owner(change)?;
        self.cuts += usize::from(!done);
        self.g.records[self.g.host].light();
        self.g.desk.copies.light();
        if done {
            self.tell("the owner is done".into());
            if let Change::Keys(epoch) = change {
                self.epoch = epoch;
            }
            self.change = None;
            self.host_has_a_copy();
        }
        Ok(done)
    }

    /// The owner closes the group on the host, if it is on.
    fn close(&mut self) -> Result<(), String> {
        let Some(closure) = self.closure.clone() else { return Ok(()) };
        self.act(self.g.host, |m, now| m.close(now, &closure))
    }

    /// Lets a device do what is due, and takes what it sends.
    fn drive(&mut self, d: usize) -> Result<(), String> {
        let ahead = self.g.ahead[d];
        let now = self.g.now + ahead;
        let id = self.g.ids[d];
        let Some(m) = self.g.members[d].as_mut() else { return Ok(()) };
        self.knows[d].look(m, id);
        let driven = m.drive(now);
        self.knows[d].look(m, id);
        match driven {
            Ok(due) => self.due[d] = due.map(|t| t.saturating_sub(ahead)),
            Err(e) => {
                self.excuse(d, "go on", &e)?;
                self.stop(d)?;
            }
        }
        self.after(d)
    }

    /// What a device did goes out; one whose power went is off.
    fn after(&mut self, d: usize) -> Result<(), String> {
        if self.close {
            let log = self.g.log(d).to_string();
            for line in log.lines().skip(std::mem::replace(&mut self.logged[d], log.lines().count())) {
                self.tell(format!("  {} says: {line}", NAMES[d]));
            }
        }
        for m in self.g.net.take_held() {
            self.watch.message(&m)?;
            self.watch.sends(&m, &self.knows[d])?;
            if self.close {
                // A device that comes anew has another key.
                let of = |id| self.g.ids.iter().position(|i| *i == id).map_or("one that is gone", |d| NAMES[d]);
                self.tell(format!("  {} to {}: {}", of(m.from), of(m.to), watch::look(&m)));
            }
            // As many of late as of early.
            if self.past.len() < 200 {
                self.past.push(m.clone());
            } else if self.random.of(20) {
                let at = self.random.below(200) as usize;
                self.past[at] = m.clone();
            }
            if self.random.of(self.weather.lost) {
                continue;
            }
            for _ in 0..1 + usize::from(self.random.of(self.weather.twice)) {
                let mut m = m.clone();
                if self.random.of(self.weather.damaged) {
                    let at = self.random.below(m.bytes.len() as u64) as usize;
                    m.bytes[at] ^= 1 << self.random.below(8);
                }
                let delay = self.weather.delay;
                let at = self.g.now + if self.weather.mixed { 1 + self.random.below(delay) } else { delay };
                self.flown += 1;
                self.flying.insert((at, self.flown), m);
            }
        }
        let (mut over, wrong) = (None, self.wrong(d));
        if let Some(m) = self.g.members[d].as_mut() {
            while let Some(e) = m.event() {
                if let Event::Over(reason) = e {
                    over = Some(reason);
                }
                if matches!(e, Event::Arrived(_)) && m.off().is_some() {
                    return Err(format!("a copy arrives at {}, whose exchange is off", NAMES[d]));
                }
                let problem = matches!(e, Event::Problem(_));
                if problem && !wrong {
                    return Err(format!("{} has a problem, and nothing is wrong with its disk: {e:?}", NAMES[d]));
                }
            }
        }
        if self.g.records[d].dark() && self.on(d) {
            self.cuts += 1;
            self.tell(format!("the power of {} went", NAMES[d]));
            self.stop(d)?;
        }
        over.map_or(Ok(()), |reason| self.erase(d, reason))?;
        if self.again.is_none() && self.g.net.closed() {
            self.tell("the host closes a connection".into());
            self.again = Some(self.g.now + 1_000);
            ALL.into_iter().filter(|other| *other != d).try_for_each(|other| self.drive(other))?;
        }
        Ok(())
    }

    /// The group is over for a device: it erases what it keeps of it, unless
    /// the power goes before that; then it says so again after its start.
    fn erase(&mut self, d: usize, reason: StopReason) -> Result<(), String> {
        let right = match reason {
            StopReason::Removed => self.removed[d],
            StopReason::GroupClosed => d != self.g.host && self.closure.is_some(),
            _ => false,
        };
        if !right {
            return Err(format!("{} would erase its group: {reason:?}", NAMES[d]));
        }
        self.stop(d)?;
        if self.random.of(30) {
            self.tell(format!("the power of {} goes before it erases its group", NAMES[d]));
            return Ok(());
        }
        self.tell(format!("{} erases its group: {reason:?}", NAMES[d]));
        self.g.records[d] = MemoryRecords::default();
        self.over[d] = Some(reason);
        Ok(())
    }

    /// Lets time pass: messages arrive, and each device is driven when it
    /// asked for it.
    fn pass(&mut self, ms: u64) -> Result<(), String> {
        let until = self.g.now + ms;
        let mut acts = 0;
        loop {
            let message = self.flying.first_key_value().map(|((at, _), _)| *at);
            let due = ALL.iter().filter_map(|d| self.due[*d]).min();
            let first = message.into_iter().chain(due).chain(self.again).min();
            let Some(next) = first.filter(|t| *t <= until) else { break };
            if next > self.g.now {
                (self.g.now, acts) = (next, 0);
            }
            acts += 1;
            if acts > RESTLESS {
                let due = self.due.map(|t| t.map(|t| t as i64 - self.g.now as i64));
                return Err(format!(
                    "{} the devices do not come to rest: {} messages are on their way, due {due:?}",
                    self.g.now,
                    self.flying.len()
                ));
            }
            if self.again.take_if(|t| *t <= self.g.now).is_some() {
                self.g.net.connect_again();
                ALL.into_iter().try_for_each(|d| self.drive(d))?;
            }
            if message.is_some_and(|t| t <= self.g.now) {
                let (_, m) = self.flying.pop_first().unwrap();
                self.arrive(&m)?;
            }
            for d in ALL {
                if self.due[d].is_some_and(|t| t <= self.g.now) {
                    self.drive(d)?;
                }
            }
        }
        self.g.now = until;
        Ok(())
    }

    /// Turns on every device that is off and has a group.
    fn start_all(&mut self) -> Result<(), String> {
        for d in ALL {
            // One may lose its power once more before it erases its group.
            while !self.on(d) && self.over[d].is_none() {
                self.start(d)?;
            }
        }
        Ok(())
    }

    /// The troubles end: every device is on, and the owner finishes what
    /// they began.
    fn quiet(&mut self) -> Result<(), String> {
        self.tell("quiet".into());
        (self.weather, self.calm) = (CALM, true);
        self.g.desk.copies.light();
        self.g.desk.refuses = None;
        // Nothing says that the key signs again: the device whose answer it
        // refused waits for the next session.
        let owes = self.signs == Says::Yes && self.g.owes.load(Relaxed);
        *self.g.element.lock().unwrap() = self.signs;
        // Whatever did not fail until now does not any more.
        for d in ALL.into_iter().filter(|d| self.slipped[*d]) {
            self.g.records[d].slip(usize::MAX, 28);
        }
        self.slipped = [false; 4];
        for d in ALL {
            self.full[d] = false;
            self.g.records[d].fail(None);
            if !self.g.records[d].dark() {
                self.g.records[d].light();
            }
            for other in ALL {
                self.g.net.part(self.g.ids[d], self.g.ids[other], false);
                // A real connection that lost something is over, and there is another one.
                self.g.net.breaks(self.g.ids[d], self.g.ids[other]);
            }
        }
        if self.change.is_some() {
            self.stop(self.g.host)?;
        }
        for d in ALL {
            // One may lose its power once more before it erases its group.
            while !self.on(d) && self.over[d].is_none() {
                self.start(d)?;
            }
            self.act(d, |m, now| m.turn(now, None))?;
        }
        if self.closure.is_none() {
            self.remove()?;
        }
        self.close()?;
        // A device that could not begin a session tries again within ten.
        for _ in 0..if self.filled || self.refused { 11 } else { 5 } {
            // Two devices that do not know each other connect again each minute.
            for d in ALL.into_iter().filter(|d| self.removed[*d]) {
                self.g.net.greets(self.g.ids[d], self.g.ids[self.g.host]);
            }
            self.pass(MINUTE)?;
        }
        if owes {
            self.pass(self.session + MINUTE)?;
        }
        // One that the bus stopped (see `excuse`) is started by its person.
        self.start_all()?;
        // The host tells a removed device so within these minutes. One that it cannot
        // tell goes on in its session until that ends.
        if ALL.into_iter().any(|d| self.untold(d)) {
            self.pass(self.session + MINUTE)?;
        }
        self.start_all()
    }

    /// Whether `d` was removed and the host says nothing to it (see `check`).
    fn untold(&mut self, d: usize) -> bool {
        if !self.on(d) || !self.removed[d] {
            return false;
        }
        self.closure.is_some() || self.epoch - self.g.member(d).standing().group.0 > KEPT_EPOCHS
    }

    /// Copies the last thing on `from`: all devices of `there` have it, and
    /// nobody else.
    fn last(&mut self, from: usize, there: &[usize]) -> Result<(), String> {
        self.copies += 1;
        let last = self.watch.text(self.copies);
        self.tell(format!("{} copies number {}, the last", NAMES[from], self.copies));
        let text = last.clone();
        self.act(from, |m, now| m.copy(now, plain(&text)).map(drop))?;
        // A copy lives a minute at least.
        self.pass(MINUTE / 2)?;
        for d in ALL {
            let has = self.on(d) && self.g.shown(d).is_some_and(|t| t == last);
            if has != there.contains(&d) {
                return Err(format!("{} has the last copy: {has}", NAMES[d]));
            }
        }
        Ok(())
    }

    /// Whether `epoch` is of a host before the one of now, which may not serve
    /// it.
    fn before_host(&self, epoch: u16) -> bool {
        self.road.as_ref().is_some_and(|r| epoch < r.since)
    }

    /// Whether a former host that nobody can tell so is in the same old state
    /// as this device.
    fn with_former_host(&mut self, d: usize) -> bool {
        let group = self.g.member(d).standing().group;
        for h in ALL {
            if h == self.g.host || h == d || self.over[h].is_some() {
                continue;
            }
            let at = self.g.member(h).standing();
            if at.role == Role::Host && at.group == group && (self.removed[h] || self.epoch - group.0 > KEPT_EPOCHS) {
                return true;
            }
        }
        false
    }

    fn check(&mut self) -> Result<(), String> {
        if self.closure.is_none() && self.holds()? && self.held.as_ref().is_some_and(|h| h.host == self.g.host) {
            return Err("the host did not finish a change that it said it would".into());
        }
        let host = self.g.member(self.g.host).standing();
        let settings = self.g.member(self.g.host).settings().clone();
        let closed = self.closure.is_some();
        if host.role != if closed { Role::HostAfterClosure } else { Role::Host } || host.group.0 != self.epoch {
            return Err(format!("the host is {host:?}, the owner left it in epoch {}", self.epoch));
        }
        let mut there = vec![];
        for d in ALL {
            if let Some(reason) = self.over[d] {
                let right = if reason == StopReason::Removed { self.removed[d] } else { closed };
                if !right || self.on(d) {
                    return Err(format!("{} erased its group: {reason:?}", NAMES[d]));
                }
                continue;
            }
            let (is, standing) = (self.waiting(d), self.g.member(d).standing());
            let slept = self.epoch - standing.group.0;
            let asleep = slept > KEPT_EPOCHS;
            let right = match is {
                // Every other device erased the group.
                Some(Waiting::Stopped(StopReason::GroupClosed)) => closed && d == self.g.host,
                // It slept through too many keys. The host tells a device of
                // the group so, and one that it removed since gets no word
                // (format 7.6 of the bus); the host of a closed group knows
                // the devices that are still in it alone (6.6).
                Some(Waiting::Behind) => asleep,
                // A host serves the epochs since it is one, and those whose
                // change of the owner key it holds (7.1).
                Some(Waiting::Host) => {
                    (asleep || closed) && self.removed[d]
                        || slept > TOLD_EPOCHS
                        || asleep && self.before_host(standing.group.0)
                }
                // Nobody can tell a former host so: a device asks its host, and
                // this one takes itself for it. While it is in the group and
                // hears of the later state, it follows.
                None if standing.role == Role::Host && d != self.g.host => asleep || closed && self.removed[d],
                // A host says nothing to a device that it removed so long ago,
                // or before it closed the group, and does not bring one that
                // slept so long; the host before may still be with it. One of
                // an epoch that the host does not serve hears that nobody
                // answers when its session ends.
                None if closed || self.removed[d] && asleep => {
                    (self.removed[d] || asleep) && self.with_former_host(d)
                        || !self.removed[d] && asleep && self.before_host(standing.group.0)
                }
                None => !self.removed[d],
                _ => false,
            };
            if !right {
                let (removed, epoch) = (self.removed[d], self.epoch);
                return Err(format!(
                    "{} is {is:?} as {standing:?}; the group is closed: {closed}, it is removed: {removed}, epoch {epoch}",
                    NAMES[d]
                ));
            }
            if is.is_some() || closed || asleep {
                continue;
            }
            there.push(d);
            if standing.group != host.group {
                return Err(format!("{} is in {:?}, the host in {:?}", NAMES[d], standing.group, host.group));
            }
            if *self.g.member(d).settings() != settings {
                let has = self.g.member(d).settings();
                return Err(format!("{} has other settings than the host: {has:?}, and not {settings:?}", NAMES[d]));
            }
        }
        self.check_moves(&there)?;
        if !there.is_empty() {
            let from = self.random.one(&there);
            self.last(from, &there)?;
        }
        for d in ALL {
            self.watch.records(NAMES[d], &mut self.g.records[d])?;
        }
        self.watch.records("the copy of the group", &mut self.g.desk.copies)
    }
}
