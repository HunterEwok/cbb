// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! One run of the simulation of a group that others join from other networks
//! (docs/testing.md, "The simulation"): the host makes invitations, and whoever
//! has one comes to the door at the server of the group, in troubles that all come
//! from one number.

use std::panic::{AssertUnwindSafe, catch_unwind};

use cbb_core::bus::DeviceId;
use cbb_core::bus::clip::Content;
use cbb_core::bus::error::Error;
use cbb_core::bus::joining::{Over, Step};
use cbb_core::bus::mail::{Fails, Office};
use cbb_core::bus::memory::{Memory, Plan, Room};
use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::names::Name;
use cbb_core::random::testing::Repeats;
use cpb::device::names::KeyLocation;
use zeroize::Zeroizing;

use super::{Failure, MINUTE, Random, SECOND};
use crate::far::World;
use crate::far::home::HOST;

const HOUR: u64 = 60 * MINUTE;
/// The devices of a run at most, its host among them.
const MANY: usize = 10;
/// The starts of a run, each in memory of its own.
const STARTS: usize = 34;
/// The path of a server of the person's own.
const PATH: &str = "0123456789abcdefghijklmnopqrstuvwxyz";

/// What a run did, for a look at whether the runs reach everything.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Invited {
    pub made: usize,
    /// The devices that came with an invitation, and those of them that are in.
    pub came: usize,
    pub inside: usize,
    /// What the others heard.
    pub refused: usize,
    pub used: usize,
    pub closed: usize,
    pub late: usize,
    /// The devices let in that never got all they need.
    pub lost: usize,
    pub removed: usize,
    pub slept: usize,
    pub starts: usize,
    pub kept: usize,
    pub passed: usize,
}

struct Invitation {
    line: Zeroizing<String>,
    /// Its door at the server.
    door: Name,
    /// Until when it is good.
    until: u64,
    /// The host takes devices by it.
    open: bool,
    /// The device that the person was asked about.
    asked: Option<DeviceId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Is {
    /// It joins by the invitation of this number.
    New(usize),
    In,
    /// Not in the group: it was not let in, or removed.
    Out,
}

struct Run<'m> {
    w: World<'m>,
    random: Random,
    invitations: Vec<Invitation>,
    is: Vec<Is>,
    /// The device that the person decides about.
    asked: Option<DeviceId>,
    /// The devices they let in.
    admitted: Vec<DeviceId>,
    copies: usize,
    did: Invited,
    history: Vec<String>,
}

/// Runs number `number`.
pub fn invited(number: u64) -> Result<Invited, Failure> {
    let _repeats = Repeats::from(number);
    let plan = Plan::new(Room::group(16), KeyLocation::InLibrary).unwrap();
    let mut memories: Vec<Memory> = (0..STARTS).map(|_| Memory::new(plan).unwrap()).collect();
    let mut spare = memories.iter_mut();
    let mut random = Random(number.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let link = format!("cbb://server?addr=server.example.org:8765&path={PATH}");
    let office = if random.of(50) { Office::default() } else { Office::at(Address::from_link(&link).expect("a link")) };
    let w = World::at(office, Box::new(move || spare.next().expect("memory for each start")));
    let mut r = Run {
        w,
        random,
        invitations: Vec::new(),
        is: vec![Is::In],
        asked: None,
        admitted: Vec::new(),
        copies: 0,
        did: Invited::default(),
        history: Vec::new(),
    };
    let played = catch_unwind(AssertUnwindSafe(|| r.play()));
    match played.unwrap_or_else(|_| Err("it panicked, as said above".into())) {
        Ok(()) => Ok(r.did),
        Err(why) => {
            let (history, logs) = (std::mem::take(&mut r.history), format!("\nthe log:\n{}", r.w.said()));
            Err(Failure { number, again: "CBB_SIM_INVITED", why, history, logs })
        }
    }
}

impl Run<'_> {
    fn tell(&mut self, line: String) {
        self.history.push(format!("{:>12} ms  {line}", self.w.now));
    }

    fn play(&mut self) -> Result<(), String> {
        for _ in 0..20 + self.random.below(40) {
            self.step()?;
            let ms = match self.random.below(20) {
                0 => self.random.below(5 * HOUR),
                1..4 => self.random.below(30 * MINUTE),
                4..10 => self.random.below(MINUTE),
                _ => self.random.below(3 * SECOND),
            };
            self.wait(ms)?;
        }
        self.quiet()?;
        self.together()?;
        self.one_more()?;
        self.exact_words()
    }

    /// One trouble, or something a person does.
    fn step(&mut self) -> Result<(), String> {
        let one = self.random.below(self.is.len() as u64) as usize;
        match self.random.below(100) {
            0..16 => self.invite(),
            16..36 => self.comes(),
            36..54 => {
                let yes = self.random.of(75);
                self.decides(yes)
            }
            54..64 => {
                self.sleeps(one);
                Ok(())
            }
            64..71 => {
                self.connects(one);
                Ok(())
            }
            71..76 => {
                self.starts(one);
                Ok(())
            }
            76..80 => {
                let up = self.random.of(60);
                self.tell(format!("the server answers: {up}"));
                self.w.office.up(up);
                Ok(())
            }
            80..86 => {
                let (at, how) = (self.random.below(6), self.random.one(&[Fails::Lost, Fails::Unsaid, Fails::Twice]));
                self.tell(format!("{how:?}: what goes to the server after {at} others"));
                self.w.office.fails(self.w.office.put().0 + at as usize, how);
                Ok(())
            }
            86..89 => {
                let (door, units) = (self.random.of(50), self.random.below(12) as usize);
                let mailbox = self.w.posts[one].0.lock().unwrap().as_ref().map(|d| d.name());
                let name = if door { self.w.door() } else { mailbox };
                self.tell(format!(
                    "the next connection of device {one} breaks after {units} units, at its door: {door}"
                ));
                name.into_iter().for_each(|n| self.w.office.breaks(n, units));
                Ok(())
            }
            89..92 => {
                self.ends();
                Ok(())
            }
            92..96 => self.copies(one),
            _ => self.removes(one),
        }
    }

    /// The person makes an invitation; the one before it is over.
    fn invite(&mut self) -> Result<(), String> {
        self.wakes(HOST);
        let seconds = self.random.one(&[60, 600, 3_600, 3_600, 86_400]);
        self.over();
        self.asked = None;
        let now = self.w.now;
        self.w.host().open_door(now).map_err(|e| format!("no door: {e:?}"))?;
        self.w.engine(HOST);
        let door = self.w.door().ok_or("the host has no door")?;
        // Without the server nobody could come, and the engine makes none.
        if !self.w.office.has(door) {
            self.tell("the server does not open a door".into());
            let _ = self.w.host().stop_joining(now);
            return Ok(());
        }
        let line = self.w.invite(seconds);
        self.tell(format!("invitation {} for {seconds} s", self.invitations.len()));
        self.did.made += 1;
        self.invitations.push(Invitation {
            line,
            door,
            until: now + u64::from(seconds) * SECOND,
            open: true,
            asked: None,
        });
        Ok(())
    }

    /// The host takes nobody any more by an invitation from before.
    fn over(&mut self) {
        self.invitations.iter_mut().for_each(|i| i.open = false);
    }

    /// Somebody comes with an invitation: mostly with the last one, and not always the
    /// one it is for.
    fn comes(&mut self) -> Result<(), String> {
        if self.invitations.is_empty() || self.is.len() >= MANY {
            return Ok(());
        }
        let last = self.invitations.len() - 1;
        let of = if self.random.of(85) { last } else { self.random.below(last as u64 + 1) as usize };
        let line = self.invitations[of].line.clone();
        match self.w.joins(&line) {
            Ok(d) => {
                self.tell(format!("device {d} comes with invitation {of}"));
                self.did.came += 1;
                self.is.push(Is::New(of));
                Ok(())
            }
            // By its own clock, which goes right here. A host that sleeps did not say so yet.
            Err(Error::Rule { code: "join/invite_late", .. }) if self.invitations[of].until < self.w.now => Ok(()),
            Err(e) => Err(format!("nobody can come with invitation {of}: {e:?}")),
        }
    }

    fn decides(&mut self, yes: bool) -> Result<(), String> {
        if self.w.still[HOST] {
            return Ok(());
        }
        let Some(id) = self.asked.take() else { return Ok(()) };
        self.tell(format!("the person says to {}: {yes}", self.who(id)));
        self.over();
        if yes {
            self.admitted.push(id);
            self.w.admit(id);
        } else {
            let now = self.w.now;
            self.w.host().refuse(now).map_err(|e| format!("the host cannot say no: {e:?}"))?;
        }
        Ok(())
    }

    fn who(&self, id: DeviceId) -> usize {
        (0..self.is.len()).find(|d| self.w.devices[*d].id() == id).unwrap_or(usize::MAX)
    }

    fn sleeps(&mut self, d: usize) {
        if self.w.still[d] {
            return self.wakes(d);
        }
        self.tell(format!("device {d} sleeps"));
        self.did.slept += 1;
        self.w.still[d] = true;
        self.w.engine(d);
    }

    fn wakes(&mut self, d: usize) {
        if std::mem::take(&mut self.w.still[d]) {
            self.tell(format!("device {d} wakes up"));
            self.w.engine(d);
        }
    }

    fn connects(&mut self, d: usize) {
        self.wakes(d);
        let on = !self.w.on[d];
        self.tell(format!("device {d} is connected: {on}"));
        self.w.connects(d, on);
    }

    /// A device starts again. One that joins keeps nothing and is gone.
    fn starts(&mut self, d: usize) {
        if self.is[d] != Is::In || self.did.starts >= STARTS - MANY - 3 {
            return;
        }
        self.wakes(d);
        self.tell(format!("device {d} starts again"));
        self.did.starts += 1;
        self.w.restart(d);
        if d == HOST {
            self.over();
            self.asked = None;
        }
    }

    /// The person closes the screen of the invitation.
    fn ends(&mut self) {
        self.wakes(HOST);
        self.tell("the person ends the invitation".into());
        let now = self.w.now;
        // There may be none.
        let _ = self.w.host().stop_joining(now);
        self.over();
        self.asked = None;
    }

    fn copies(&mut self, d: usize) -> Result<(), String> {
        if self.is[d] != Is::In || self.w.still[d] {
            return Ok(());
        }
        self.copies += 1;
        let text = format!("copy {}", self.copies);
        self.tell(format!("{text} on device {d}"));
        self.copy(d, &text)
    }

    fn copy(&mut self, d: usize, text: &str) -> Result<(), String> {
        let (now, text) = (self.w.now, Zeroizing::new(text.to_owned()));
        let copied = self.w.devices[d].member.copy(now, Content { text, ..Content::default() });
        copied.map(drop).map_err(|e| format!("device {d} does not copy: {e:?}"))
    }

    fn removes(&mut self, d: usize) -> Result<(), String> {
        if d == HOST || self.is[d] != Is::In || self.w.still[HOST] {
            return Ok(());
        }
        self.tell(format!("the person removes device {d}"));
        self.did.removed += 1;
        self.is[d] = Is::Out;
        self.remove(self.w.devices[d].id())
    }

    fn remove(&mut self, id: DeviceId) -> Result<(), String> {
        let (now, owner) = (self.w.now, self.w.owner());
        self.w.host().remove(now, owner, &[id]).map(drop).map_err(|e| format!("no removal: {e:?}"))
    }

    /// Lets time pass, and looks at what happened.
    fn wait(&mut self, ms: u64) -> Result<(), String> {
        let end = self.w.now + ms;
        loop {
            let step = (end - self.w.now).min(10 * SECOND);
            self.w.wait(step);
            self.look()?;
            if self.w.now >= end {
                return Ok(());
            }
        }
    }

    fn look(&mut self) -> Result<(), String> {
        for step in self.w.devices[HOST].steps() {
            self.tell(format!("the host: {step:?}"));
            match step {
                Step::Asks { device, .. } => self.asks(device)?,
                Step::In(id) if self.admitted.contains(&id) => {}
                Step::Over(Over::Late | Over::Closed) => {
                    self.over();
                    self.asked = None;
                }
                Step::Over(Over::Lost) => {
                    // It is in the group and has not all it needs: the person removes it.
                    self.asked = None;
                    let Some(id) = self.admitted.last().copied() else { return Err("nobody was lost".into()) };
                    let d = self.who(id);
                    if self.is[d] != Is::In {
                        self.did.lost += 1;
                        self.is[d] = Is::Out;
                        self.remove(id)?;
                    }
                }
                step => return Err(format!("the host says {step:?}")),
            }
        }
        for d in 1..self.is.len() {
            for step in self.w.devices[d].steps() {
                self.tell(format!("device {d}: {step:?}"));
                self.hears(d, &step)?;
            }
        }
        Ok(())
    }

    /// The person is asked about one device in the life of an invitation, and only while
    /// it is good.
    fn asks(&mut self, device: DeviceId) -> Result<(), String> {
        let d = self.who(device);
        let Some((n, i)) = self.invitations.iter_mut().enumerate().next_back() else {
            return Err("no invitation".into());
        };
        if self.is.get(d) != Some(&Is::New(n)) {
            return Err(format!("the host asks about device {d}, which has not invitation {n}"));
        }
        if !i.open || i.asked.replace(device).is_some() {
            return Err(format!("the host asks about device {d}, and invitation {n} is over or used"));
        }
        self.asked = Some(device);
        Ok(())
    }

    /// What a new device says is true.
    fn hears(&mut self, d: usize, step: &Step) -> Result<(), String> {
        let id = self.w.devices[d].id();
        let of = match self.is[d] {
            Is::New(of) => of,
            // It was given up here, and may hear so.
            Is::Out => return Ok(()),
            Is::In => return Err(format!("device {d} is in and says {step:?}")),
        };
        let i = &self.invitations[of];
        let right = match step {
            // The host knows it, and may lose its connection before it asks.
            Step::Waits => i.asked.is_none_or(|a| a == id),
            Step::In(me) => *me == id && self.admitted.contains(&id),
            Step::Refused => !i.open && i.asked == Some(id) && !self.admitted.contains(&id),
            // Only the host closes a door, and the server says that it did.
            Step::Over(Over::Closed) => !i.open && !self.w.office.has(i.door),
            Step::Over(Over::Used) => i.asked.is_some_and(|a| a != id),
            Step::Over(Over::Late | Over::Lost) => true,
            _ => false,
        };
        if !right {
            return Err(format!("device {d} says {step:?}, which is not so"));
        }
        let (is, count) = match step {
            Step::Waits => return Ok(()),
            Step::In(_) => (Is::In, &mut self.did.inside),
            Step::Refused => (Is::Out, &mut self.did.refused),
            Step::Over(Over::Used) => (Is::Out, &mut self.did.used),
            Step::Over(Over::Closed) => (Is::Out, &mut self.did.closed),
            _ => (Is::Out, &mut self.did.late),
        };
        *count += 1;
        self.is[d] = is;
        Ok(())
    }

    /// All are awake and connected, the person decides, and it is quiet.
    fn quiet(&mut self) -> Result<(), String> {
        self.tell("it is quiet".into());
        self.w.office.up(true);
        for d in 0..self.is.len() {
            self.wakes(d);
            // What was to break its connection did, or does now.
            [false, true, false, true].into_iter().for_each(|on| self.w.connects(d, on));
        }
        self.wait(MINUTE)?;
        self.decides(true)?;
        self.wait(5 * MINUTE)?;
        self.ends();
        // So long the host waits for a device that it let in, and a new device until it
        // says its first message again.
        self.wait(2 * HOUR + MINUTE)?;
        if let Some(d) = self.is.iter().position(|is| matches!(is, Is::New(_))) {
            return Err(format!("device {d} still waits"));
        }
        if self.w.doors() > 0 {
            return Err(format!("the host has {} doors", self.w.doors()));
        }
        let open = self.invitations.iter().position(|i| self.w.office.has(i.door));
        if let Some(n) = open {
            return Err(format!("the server has the door of invitation {n}"));
        }
        let said = self.w.said();
        let secrets = self.invitations.iter().map(|i| &i.line["cbb://join#".len()..][..24]);
        if let Some(s) = secrets.chain([PATH, "cbb://"]).find(|s| said.contains(s)) {
            return Err(format!("the log has {s}"));
        }
        let (put, kept) = self.w.office.put();
        (self.did.kept, self.did.passed) = (kept, put - kept);
        Ok(())
    }

    /// Whoever was let in is in the group, and a text of each comes to all, also
    /// between two that never met anywhere but at the server.
    fn together(&mut self) -> Result<(), String> {
        let of = self.w.host().standing().group;
        let all: Vec<usize> = (0..self.is.len()).filter(|d| self.is[*d] == Is::In).collect();
        for &d in &all {
            let s = self.w.devices[d].member.standing();
            if s.group != of || !s.ready {
                return Err(format!("device {d} is not in the group: {s:?}"));
            }
        }
        for &d in &all {
            let text = format!("from device {d} at the end");
            self.copy(d, &text)?;
            self.wait(5 * SECOND)?;
            for &o in &all {
                let there = self.w.devices[o].member.current().and_then(|h| h.text.as_ref().map(|t| t.to_string()));
                if there.as_ref() != Some(&text) {
                    return Err(format!("device {o} does not have the text of device {d}, but {there:?}"));
                }
            }
        }
        Ok(())
    }

    /// With nothing lost on the way who was not let in hears why, and not only that
    /// the door is closed.
    fn exact_words(&mut self) -> Result<(), String> {
        self.invite()?;
        self.wait(SECOND)?;
        let line = self.invitations.last().ok_or("no invitation")?.line.clone();
        let before = (self.did.used, self.did.refused);
        for _ in 0..2 {
            self.w.joins(&line).map_err(|e| format!("a device cannot come at the end: {e:?}"))?;
            self.is.push(Is::New(self.invitations.len() - 1));
            self.wait(10 * SECOND)?;
        }
        if (self.did.used, self.did.refused) != (before.0 + 1, before.1) {
            return Err("the second device does not hear that another one was first".into());
        }
        self.decides(false)?;
        self.wait(10 * SECOND)?;
        if self.did.refused != before.1 + 1 {
            return Err("the first device does not hear the no".into());
        }
        Ok(())
    }

    /// After all that an invitation works.
    fn one_more(&mut self) -> Result<(), String> {
        self.invite()?;
        self.wait(SECOND)?;
        let line = self.invitations.last().ok_or("no invitation")?.line.clone();
        let d = self.w.joins(&line).map_err(|e| format!("the last device cannot come: {e:?}"))?;
        self.is.push(Is::New(self.invitations.len() - 1));
        // What was to be lost on its way to the server may be lost now.
        self.wait(20 * MINUTE)?;
        self.decides(true)?;
        self.wait(20 * MINUTE)?;
        if self.is[d] != Is::In {
            return Err("the last device is not in".into());
        }
        self.together()
    }
}
