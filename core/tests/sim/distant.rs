// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A group whose devices are in different networks, sleep and restart
//! (docs/testing.md, "The simulation"): they meet over their servers, which
//! keep something for the ones that sleep. In some runs the host is lost for
//! good, and a device that was never in the group takes it.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex};

use cbb_core::bus::command::{Order, Outcome, Paste, What};
use cbb_core::bus::error::Error;
use cbb_core::bus::mail::Mail as _;
use cbb_core::bus::member::{Event, Member, Waiting};
use cbb_core::bus::memory::{Memory, Plan, Room};
use cbb_core::bus::message::{Id, Text};
use cbb_core::bus::switch::Off;
use cbb_core::mailbox::names::Token;
use cbb_core::mailbox::tiers::Tier;
use cbb_core::mailbox::unit::UNIT;
use cbb_core::random::testing::Repeats;
use cpb::device::names::{KeyLocation, Role, StopReason};
use zeroize::Zeroizing;

use super::{ALL, Failure, MINUTE, NAMES, OUTSIDE, Random, SECOND};
use crate::group::{Group, HOST, plain};

/// The starts of a device in a run at most.
const STARTS: usize = 10;

/// What a run did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Distant {
    pub copies: usize,
    pub commands: usize,
    pub done: usize,
    pub slept: usize,
    pub starts: usize,
    pub recovered: usize,
    pub closed: usize,
    pub kept: usize,
    pub passed: usize,
}

/// A command that a person gave.
struct Given {
    from: usize,
    to: usize,
    /// The text it pastes: another one in each.
    text: String,
    ended: Arc<Mutex<Vec<Outcome>>>,
    /// How often the other device was told to do it.
    done: usize,
}

struct World<'m> {
    g: Group<'m>,
    random: Random,
    /// The devices that sleep: the system lets their programs do nothing.
    asleep: [Option<Member<'m>>; 4],
    /// Whether a device is in the network that the others are at home in.
    home: [bool; 4],
    given: Vec<Given>,
    /// The copies that came to each device since its start.
    came: [BTreeSet<Id>; 4],
    did: Distant,
    history: Vec<String>,
}

/// Runs number `number` of a group over servers.
pub fn distant(number: u64) -> Result<Distant, Failure> {
    let _repeats = Repeats::from(number);
    let mut memories = ALL.map(|d| {
        let key = if d == OUTSIDE { KeyLocation::External } else { KeyLocation::InLibrary };
        let plan = Plan::new(Room::group(4), key).unwrap();
        (0..STARTS + 4).map(|_| Memory::new(plan).unwrap()).collect::<Vec<_>>()
    });
    let mut g = Group::new();
    g.spare = memories.each_mut().map(|m| m.iter_mut().collect());
    let mut w = World {
        g,
        random: Random(number.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1),
        asleep: [const { None }; 4],
        home: [true; 4],
        given: Vec::new(),
        came: Default::default(),
        did: Distant::default(),
        history: Vec::new(),
    };
    let played = catch_unwind(AssertUnwindSafe(|| w.play()));
    match played.unwrap_or_else(|_| Err("it panicked, as said above".into())) {
        Ok(()) => Ok(w.did),
        Err(why) => {
            let mut logs = String::new();
            for d in ALL {
                let _ = writeln!(logs, "\nthe log of {}:\n{}", NAMES[d], w.g.log(d));
            }
            let history = std::mem::take(&mut w.history);
            Err(Failure { number, again: "CBB_SIM_DISTANT", why, history, logs })
        }
    }
}

impl World<'_> {
    fn tell(&mut self, line: String) {
        self.history.push(format!("{:>12} ms  {line}", self.g.now));
    }

    fn play(&mut self) -> Result<(), String> {
        self.g.recoverable();
        if self.random.of(60) {
            self.g.office.takes(Tier::HUB);
        }
        for d in ALL {
            self.g.start(d).unwrap();
        }
        self.g.settle();
        for d in ALL {
            self.g.internet(d);
        }
        self.pass(MINUTE)?;
        let recovers = self.random.of(50);
        for _ in 0..15 + self.random.below(25) {
            self.step()?;
            if self.random.of(70) {
                let ms = match self.random.below(10) {
                    0 => self.random.below(20 * MINUTE),
                    1..5 => self.random.below(MINUTE),
                    _ => self.random.below(3 * SECOND),
                };
                self.pass(ms)?;
            }
        }
        if recovers {
            self.lose_the_host()?;
            for _ in 0..5 + self.random.below(15) {
                self.step()?;
                let ms = self.random.below(3 * MINUTE);
                self.pass(ms)?;
            }
        }
        self.quiet()?;
        self.together()?;
        if !recovers && self.random.of(30) {
            return self.close();
        }
        Ok(())
    }

    fn awake(&self, d: usize) -> bool {
        self.asleep[d].is_none()
    }

    /// One trouble, or something a person does.
    fn step(&mut self) -> Result<(), String> {
        let d = self.random.one(&ALL);
        match self.random.below(100) {
            0..25 => self.copy(d),
            25..45 => self.command(d),
            45..60 => self.sleep(d),
            60..72 => {
                self.wake(d);
                self.home[d] = !self.home[d];
                self.tell(format!("{} {} home", NAMES[d], if self.home[d] { "comes" } else { "leaves" }));
                self.g.path(d, self.home[d]);
                Ok(())
            }
            72..79 => {
                self.wake(d);
                let on = self.random.of(50);
                self.tell(format!("the server of {} {}", NAMES[d], if on { "is there" } else { "is lost" }));
                self.g.connected(d, on);
                Ok(())
            }
            79..84 => {
                let units = self.random.below(70) as usize;
                self.tell(format!("the next connection of {} breaks after {units} units", NAMES[d]));
                self.g.office.breaks(self.g.mailbox(d), units);
                Ok(())
            }
            84..88 => {
                let up = self.random.of(50);
                self.tell(format!("the servers {}", if up { "answer" } else { "answer nobody" }));
                self.g.office.up(up);
                Ok(())
            }
            88..92 => {
                let n = self.random.below(20) as usize;
                self.tell(format!("the network at home loses {n} messages"));
                self.g.net.lose(n);
                Ok(())
            }
            92..96 => self.junk(d),
            _ => self.start(d),
        }
    }

    fn copy(&mut self, d: usize) -> Result<(), String> {
        self.wake(d);
        self.did.copies += 1;
        let length = if self.random.of(80) { 20 } else { self.random.below(100 << 10) as usize };
        let (n, hides, now) = (self.did.copies, self.random.of(20), self.g.now);
        self.tell(format!("copy {n} on {}: {length} more bytes{}", NAMES[d], if hides { ", hidden" } else { "" }));
        let mut content = plain(&format!("copy {n} {}", "x".repeat(length)));
        content.hidden = hides;
        match self.g.member(d).copy(now, content) {
            Ok(_) | Err(Error::OverLimit { .. }) => Ok(()),
            Err(e) => Err(format!("{} does not copy: {e:?}", NAMES[d])),
        }
    }

    fn command(&mut self, from: usize) -> Result<(), String> {
        let to = self.random.one(&ALL);
        if from == to {
            return Ok(());
        }
        self.wake(from);
        self.did.commands += 1;
        let text = format!("command {}", self.did.commands);
        self.tell(format!("{text} of {} for {}", NAMES[from], NAMES[to]));
        let ended = Arc::<Mutex<Vec<Outcome>>>::default();
        let hears = ended.clone();
        let what = What::Text(Text::Here(Zeroizing::new(text.clone())));
        let order = Order::Paste(Paste { what, hidden: false, typed: false, enter: false });
        let (now, id) = (self.g.now, self.g.ids[to]);
        let given = self.g.member(from).command(now, id, order, Box::new(move |o| hears.lock().unwrap().push(o)));
        // A device that it does not know yet, or no more, it says at once.
        if given.is_ok() {
            self.given.push(Given { from, to, text, ended, done: 0 });
        }
        Ok(())
    }

    fn sleep(&mut self, d: usize) -> Result<(), String> {
        if !self.awake(d) {
            self.wake(d);
            return Ok(());
        }
        self.tell(format!("{} sleeps", NAMES[d]));
        self.did.slept += 1;
        self.g.path(d, false);
        self.g.connected(d, false);
        self.asleep[d] = self.g.members[d].take();
        Ok(())
    }

    fn wake(&mut self, d: usize) {
        let Some(m) = self.asleep[d].take() else { return };
        self.tell(format!("{} wakes up", NAMES[d]));
        self.g.members[d] = Some(m);
        self.g.path(d, self.home[d]);
        self.g.connected(d, true);
    }

    /// Somebody who knows where the mailbox of a device is puts junk there.
    fn junk(&mut self, d: usize) -> Result<(), String> {
        let member = self.g.members[d].as_ref().or(self.asleep[d].as_ref()).unwrap();
        let Some(card) = member.away().card().cloned() else { return Ok(()) };
        self.tell(format!("junk for {}", NAMES[d]));
        let mut desk = self.g.office.desk(Token::new([9; 32]));
        for n in 0..1 + self.random.below(5) {
            let units = UNIT * (1 + self.random.below(4) as usize);
            let life = self.random.one(&[0, 60, 3_600]);
            let bytes: Vec<u8> = (0..units).map(|_| self.random.below(256) as u8).collect();
            desk.post(n, &card, life, bytes);
        }
        Ok(())
    }

    fn start(&mut self, d: usize) -> Result<(), String> {
        if self.g.spare[d].is_empty() {
            return Ok(());
        }
        self.wake(d);
        self.tell(format!("{} starts again", NAMES[d]));
        self.did.starts += 1;
        self.g.start(d).map_err(|e| format!("{} does not start: {e:?}", NAMES[d]))?;
        self.back(d);
        Ok(())
    }

    /// A device that started is where it was, and knows what it takes.
    fn back(&mut self, d: usize) {
        self.came[d].clear();
        self.g.path(d, self.home[d]);
        let now = self.g.now;
        self.g.member(d).turn(now, Some(Off::default())).err();
        self.g.member(d).turn(now, None).err();
        if self.random.of(80) {
            self.g.connected(d, true);
        }
    }

    /// The host is gone for good. A new device takes the group, far from the
    /// others or beside them, and may lose its power right after.
    fn lose_the_host(&mut self) -> Result<(), String> {
        self.wake(HOST);
        self.pass(SECOND)?;
        self.tell("the host is lost, and a new device takes the group".into());
        self.did.recovered += 1;
        let kept = self.g.kept();
        // Nobody hears any more how a command of the lost one or for it ended.
        self.given.retain(|c| c.from != HOST && c.to != HOST);
        self.g.recover(kept);
        self.g.internet(HOST);
        self.home[HOST] = self.random.of(30);
        self.back(HOST);
        self.g.connected(HOST, true);
        Ok(())
    }

    /// Lets time pass, and looks at what happened.
    fn pass(&mut self, ms: u64) -> Result<(), String> {
        let end = self.g.now + ms;
        while self.g.now < end {
            // The person sees a command at once, whenever it comes.
            let step = (end - self.g.now).min(SECOND);
            self.g.pass(step);
            self.look()?;
        }
        Ok(())
    }

    fn look(&mut self) -> Result<(), String> {
        for d in ALL {
            for e in std::mem::take(&mut self.g.events[d]) {
                match e {
                    Event::Arrived(id) if !self.came[d].insert(id) => {
                        return Err(format!("a copy came to {} twice", NAMES[d]));
                    }
                    Event::Order { request, order: Order::Paste(p), .. } => {
                        let What::Text(Text::Here(text)) = &p.what else { return Err(format!("{p:?}")) };
                        self.tell(format!("{} is told: {}", NAMES[d], text.as_str()));
                        let now = self.g.now;
                        if let Some(c) = self.given.iter_mut().find(|c| c.text == text.as_str()) {
                            c.done += 1;
                            if c.done > 1 || c.to != d {
                                return Err(format!("{} came to {} for the {}. time", c.text, NAMES[d], c.done));
                            }
                        }
                        if self.awake(d) {
                            self.g.member(d).ordered(now, request, &Outcome::Done).map_err(|e| format!("{e:?}"))?;
                        }
                    }
                    _ => {}
                }
            }
        }
        for c in &self.given {
            let ended = c.ended.lock().unwrap();
            let right = match ended.as_slice() {
                [] | [Outcome::Unknown] => true,
                [Outcome::Done] => c.done == 1,
                [Outcome::Away | Outcome::Refused { .. }] => c.done == 0,
                _ => false,
            };
            if !right {
                return Err(format!("{} was done {} times and ended as {ended:?}", c.text, c.done));
            }
        }
        Ok(())
    }

    /// All are awake and connected, some at home and some not, and it is quiet.
    fn quiet(&mut self) -> Result<(), String> {
        self.tell("it is quiet".into());
        self.g.net.lose(0);
        self.g.office.up(true);
        for d in ALL {
            self.wake(d);
            self.g.path(d, self.home[d]);
            self.g.connected(d, true);
            // What was to break its connection did, or does now.
            self.g.connected(d, false);
            self.g.connected(d, true);
            self.g.connected(d, true);
        }
        self.pass(12 * MINUTE)?;
        for c in &self.given {
            if c.ended.lock().unwrap().is_empty() && self.did.starts == 0 {
                return Err(format!("nobody hears how {} ended", c.text));
            }
        }
        self.did.done = self.given.iter().filter(|c| c.done == 1).count();
        let (put, kept) = self.g.office.put();
        (self.did.kept, self.did.passed) = (kept, put - kept);
        Ok(())
    }

    /// The devices have one group and a text of each comes to all.
    fn together(&mut self) -> Result<(), String> {
        let of = self.g.member(HOST).standing();
        if of.role != Role::Host {
            return Err(format!("the host is {:?}", of.role));
        }
        for d in ALL {
            let s = self.g.member(d).standing();
            if s.group != of.group || !s.ready {
                return Err(format!("{} is not in the group: {s:?}", NAMES[d]));
            }
        }
        for d in ALL {
            let text = format!("from {} at the end", NAMES[d]);
            let now = self.g.now;
            self.g.member(d).copy(now, plain(&text)).map_err(|e| format!("{e:?}"))?;
            self.pass(5 * SECOND)?;
            for o in ALL {
                if self.g.shown(o).as_ref() != Some(&text) {
                    return Err(format!("{} does not have the text of {}", NAMES[o], NAMES[d]));
                }
            }
        }
        for d in ALL {
            let lies = self.g.office.lie(self.g.mailbox(d));
            if lies > 0 {
                return Err(format!("{lies} units lie for {}, which is awake", NAMES[d]));
            }
        }
        Ok(())
    }

    /// The owner closes the group while some sleep, and all hear it.
    fn close(&mut self) -> Result<(), String> {
        for d in ALL {
            if d != HOST && self.random.of(40) {
                self.sleep(d)?;
            }
        }
        self.tell("the owner closes the group".into());
        self.did.closed += 1;
        let epoch = self.g.member(HOST).standing().group.0;
        let closure = self.g.closure_in(epoch);
        self.g.close(&closure).map_err(|e| format!("the group does not close: {e:?}"))?;
        self.pass(5 * MINUTE)?;
        ALL.into_iter().for_each(|d| self.wake(d));
        self.pass(10 * MINUTE)?;
        for d in ALL {
            if self.g.member(d).waiting() != Some(Waiting::Stopped(StopReason::GroupClosed)) {
                return Err(format!("{} does not know that the group is closed", NAMES[d]));
            }
        }
        Ok(())
    }
}
