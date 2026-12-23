// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! One device of a group: the bus below ([`crate::bus::node`]), CBB's messages
//! and the current copy above it.
//!
//! A device exchanges once it has the certificate of the host in this
//! session. With each device it has a path to it first meets: both say what
//! their clipboards hold, and the copy that wins goes to the other one.
//! After that a copy goes to everybody at the moment of copying. The bus
//! confirms nothing, so what has no answer is sent again, the messages of the
//! bus itself among it.

use alloc::collections::{BTreeMap, VecDeque};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use cpb::device::names::{Role, StopReason};
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::clip::{Clip, Held, Taken, Times};
use crate::bus::error::Error;
use crate::bus::memory::Memory;
use crate::bus::message::{
    self, Body, Copy, Hello, Id, LIMITS, Last, MAX_TEXT, Mac, Message, Refused, Takes, protocol,
};
use crate::bus::node::{Happened, Node, Parts, Peer, Standing};
use crate::bus::records::RecordName;
use crate::bus::switch::{self, Off};

/// What has no answer for this long is sent again, and again after twice
/// the time, up to [`MAX_AGAIN_MS`].
const AGAIN_MS: u64 = 5_000;
const MAX_AGAIN_MS: u64 = 60_000;
/// The message IDs of a device remembered, with the answers they got.
const MAX_ANSWERS: usize = 1024;
/// The meetings of a device that wait for its word.
const MAX_ASKED: usize = 4;

/// What a device says of itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct About {
    /// The version of the app.
    pub version: String,
    /// What the device is: "phone", "laptop" and so on.
    pub form: String,
    /// Its system, and the version of it; empty where it names none.
    pub os: String,
    pub os_version: String,
    /// The hardware address of its network card. A computer on Linux names
    /// it, nothing else does.
    pub mac: Option<Mac>,
}

/// Another device, as this one knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Met {
    /// What the bus says of it.
    pub peer: Peer,
    /// Whether messages go to it now.
    pub near: bool,
    /// What it says of itself; None until the first meeting.
    pub about: Option<About>,
    /// Whether its exchange is off, as it said at the last meeting.
    pub off: bool,
}

/// Why this device exchanges nothing now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waiting {
    /// The host did not answer in this session: it is off, or there is no
    /// path to it.
    Host,
    /// The host suspended this device.
    Suspended,
    /// The device takes no further step in its group.
    Stopped(StopReason),
}

/// What happened, for the app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// This device exchanges with the group, or stopped to: see
    /// [`Member::waiting`].
    Standing,
    /// A device came or went, or its name or what it says of itself came.
    Devices,
    /// A copy of another device is on the clipboard.
    Arrived(Id),
    /// The lifetime of the copy ended.
    Ended(Id),
    /// The exchange turned on or off on this device: see [`Member::off`].
    Switch,
    /// Something did not work and nobody asked for it, so nobody has its
    /// error yet.
    Problem(Error),
}

#[derive(Clone, Debug)]
enum Answer {
    Ok,
    Refused(String),
    /// A `hello`: another one always has a new ID.
    None,
}

struct Pending {
    copy: Id,
    message: Id,
    number: u64,
    /// It won a meeting with this device, so it goes though it is unsent.
    won: bool,
    /// The message on its way in the node.
    token: Option<u64>,
    next: u64,
    wait: u64,
}

struct Asked {
    message: Id,
    mine: Option<Last>,
}

#[derive(Default)]
struct Other {
    /// The bus has keys with its session, so it takes messages of this
    /// device.
    session: bool,
    /// The number of that session, or of a later one whose keys are not
    /// made yet.
    boots: u32,
    /// There is a path to it now.
    near: bool,
    /// The device itself is at the end of that path.
    proven: bool,
    /// What it takes; None until it said so in a meeting.
    takes: Option<Takes>,
    /// What it says of itself.
    about: Option<About>,
    asked: Vec<Asked>,
    ask_next: Option<u64>,
    ask_wait: u64,
    copy: Option<Pending>,
    answers: VecDeque<(Id, Answer)>,
}

/// One device of a group.
pub struct Member<'m> {
    node: Node<'m>,
    clip: Clip,
    about: About,
    others: BTreeMap<DeviceId, Other>,
    events: VecDeque<Event>,
    waiting: Option<Waiting>,
    off: Option<Off>,
}

impl<'m> Member<'m> {
    /// Starts the device from its records. It exchanges nothing before the
    /// host answers.
    pub fn start(
        now: u64,
        memory: &'m mut Memory,
        mut parts: Parts,
        about: About,
        times: Times,
    ) -> Result<Member<'m>, Error> {
        let records = parts.records.load();
        let records = records.map_err(|error| Error::Record { name: RecordName::Copies, error })?;
        let node = Node::start(now, memory, parts, &records, &LIMITS)?;
        let me = node.standing().me.ok_or(Error::Broken("device/key"))?;
        let mut clip = Clip::new(me, times);
        if let Some((_, kept)) = records.iter().find(|(name, _)| *name == RecordName::Copies) {
            clip.restore(now, kept)?;
        }
        let switch = records.iter().find(|(name, _)| *name == RecordName::Switch);
        let off = switch.map_or(Ok(None), |(_, kept)| switch::read(kept))?;
        let mut member = Member {
            node,
            clip,
            about,
            others: BTreeMap::new(),
            events: VecDeque::new(),
            waiting: Some(Waiting::Host),
            off,
        };
        // Those there is a path to have what the start sent.
        for p in member.node.reached() {
            let o = member.others.entry(p.device).or_default();
            (o.near, o.proven) = (true, p.proven);
            o.meet(now);
        }
        member.drive(now)?;
        Ok(member)
    }

    /// What the bus says of this device.
    pub fn standing(&self) -> Standing {
        self.node.standing()
    }

    /// Why this device exchanges nothing now; None when it does.
    pub fn waiting(&self) -> Option<Waiting> {
        self.waiting
    }

    /// The other devices met since the start.
    pub fn devices(&self) -> Vec<Met> {
        let met = |peer: Peer| {
            let o = self.others.get(&peer.id);
            Met {
                near: o.is_some_and(|o| o.talks() && o.proven),
                about: o.and_then(|o| o.about.clone()),
                off: o.and_then(|o| o.takes).is_some_and(|t| !t.copies),
                peer,
            }
        };
        self.node.peers().into_iter().map(met).collect()
    }

    /// The copy on the clipboard, or what is left of it.
    pub fn current(&self) -> Option<&Held> {
        self.clip.held()
    }

    /// Whether the copy of this device reached nobody and waits for the
    /// group.
    pub fn unsent(&self, now: u64) -> bool {
        self.clip.unsent(now)
    }

    /// Whether the exchange is off on this device, and until when.
    pub fn off(&self) -> Option<Off> {
        self.off
    }

    /// Says at a start what time it is, in milliseconds since 1970: an
    /// exchange that is off for a while ends then by the clock of the group.
    pub fn time_of_day(&mut self, now: u64, wall: u64) {
        if let Some(o) = self.off.as_mut().filter(|o| o.wall > 0) {
            o.until = Some(now.saturating_add(o.wall.saturating_sub(wall)));
        }
    }

    /// Turns the exchange of this device off, or on with None. Off, it says
    /// so to every device it meets, and what is copied here stays here, also
    /// afterwards; on again, it meets everybody anew. The error of the record
    /// leaves it as it was.
    pub fn turn(&mut self, now: u64, off: Option<Off>) -> Result<(), Error> {
        let name = RecordName::Switch;
        let kept = switch::keep(off);
        self.node.records().write(name, false, &kept).map_err(|error| Error::Record { name, error })?;
        self.turned(now, off);
        self.drive(now)?;
        Ok(())
    }

    fn turned(&mut self, now: u64, off: Option<Off>) {
        let changed = self.off.is_some() != off.is_some();
        self.off = off;
        self.events.push_back(Event::Switch);
        if changed {
            for o in self.others.values_mut() {
                o.meet(now);
            }
        }
    }

    /// The end of a while that the exchange was off.
    fn turn_on_when_due(&mut self, now: u64) {
        if self.off.and_then(|o| o.until).is_some_and(|t| t <= now) {
            let name = RecordName::Switch;
            if let Err(error) = self.node.records().write(name, false, &switch::keep(None)) {
                // Its end is in the record: the next start turns it on.
                self.problem(Error::Record { name, error });
            }
            self.turned(now, None);
        }
    }

    /// What this device says of its copy: nothing while the exchange is off.
    fn mine(&self, now: u64) -> Option<Last> {
        self.clip.last(now).filter(|_| self.off.is_none())
    }

    /// The next thing that happened.
    pub fn event(&mut self) -> Option<Event> {
        self.events.pop_front()
    }

    /// The person copied `text` here. It is on this device's clipboard at
    /// once and goes to every device met; one that is away gets it at the
    /// next meeting, by the rule. The error of a record leaves everything
    /// as it was: a number goes out only once it is on the disk.
    pub fn copy(&mut self, now: u64, text: Zeroizing<String>) -> Result<Id, Error> {
        if text.len() > MAX_TEXT {
            return Err(Error::TooLong { length: text.len(), limit: MAX_TEXT });
        }
        let id = Id::random()?;
        let number = self.number()?;
        self.clip.copy(now, id, text);
        if self.off.is_some() {
            self.clip.stays();
        }
        self.keep();
        let gives = |o: &Other| self.off.is_none() && o.talks();
        let near: Vec<DeviceId> = self.others.iter().filter(|(_, o)| gives(o)).map(|(d, _)| *d).collect();
        for d in near {
            self.give(now, d, id, number, false)?;
        }
        self.drive(now)?;
        Ok(id)
    }

    /// The next number for a copy, on the disk.
    fn number(&mut self) -> Result<u64, Error> {
        let number = self.clip.take_number();
        let kept = self.clip.kept();
        let name = RecordName::Copies;
        self.node.records().write(name, false, &kept).map_err(|error| Error::Record { name, error })?;
        Ok(number)
    }

    /// Writes what the device keeps of the copies. Without it a copy could
    /// come back after the next start, no more, so the exchange goes on and
    /// the error goes to the app.
    fn keep(&mut self) {
        let kept = self.clip.kept();
        let name = RecordName::Copies;
        if let Err(error) = self.node.records().write(name, false, &kept) {
            self.problem(Error::Record { name, error });
        }
    }

    fn problem(&mut self, e: Error) {
        self.node.log(&format!("{e}"));
        self.events.push_back(Event::Problem(e));
    }

    /// The copy `copy` goes to `to`, if it takes copies.
    fn give(&mut self, now: u64, to: DeviceId, copy: Id, number: u64, won: bool) -> Result<(), Error> {
        let message = Id::random()?;
        if let Some(o) = self.others.get_mut(&to).filter(|o| o.takes.is_some_and(|t| t.copies)) {
            o.copy = Some(Pending { copy, message, number, won, token: None, next: now, wait: AGAIN_MS });
        }
        Ok(())
    }

    /// Takes what came and does what is due. Returns when to call again at
    /// the latest.
    pub fn drive(&mut self, now: u64) -> Result<Option<u64>, Error> {
        loop {
            let bus = self.node.drive(now)?;
            if let Some(e) = self.node.record_error() {
                // The node has said it in the log.
                self.events.push_back(Event::Problem(e));
            }
            let mut moved = false;
            while let Some(h) = self.node.happened() {
                moved = true;
                self.happened(now, h)?;
            }
            self.look(now);
            self.turn_on_when_due(now);
            if self.clip.tick(now)
                && let Some(h) = self.clip.held()
            {
                self.events.push_back(Event::Ended(h.id));
            }
            moved |= self.due(now)?;
            if !moved {
                return Ok(self.deadline(now, bus));
            }
        }
    }

    fn deadline(&self, now: u64, bus: Option<u64>) -> Option<u64> {
        let stopped = matches!(self.waiting, Some(Waiting::Stopped(_)));
        let talking = self.waiting.is_none();
        let others = self.others.values().filter(|o| !stopped && o.near);
        let copy = |o: &Other| o.copy.as_ref().filter(|_| talking && o.session).map(|c| c.next);
        let others = others.flat_map(|o| [o.ask_next, copy(o)]).flatten();
        // A copy that turns unsent changes what is due.
        let unsent = self.clip.unsent_at().filter(|t| *t > now);
        let on = self.off.and_then(|o| o.until);
        others.chain(bus).chain(self.clip.deadline()).chain(unsent).chain(on).min()
    }

    /// Looks who is there: a path that came is a meeting, one that went
    /// takes what was on its way with it. What the bus sent while there was
    /// no path goes first.
    fn look(&mut self, now: u64) {
        let standing = self.node.standing();
        let waiting = match self.waiting {
            Some(Waiting::Stopped(r)) => Some(Waiting::Stopped(r)),
            // The group ended. The bus on its host goes on, only to tell the
            // others.
            _ if standing.role == Role::HostAfterClosure => Some(Waiting::Stopped(StopReason::GroupClosed)),
            _ if !standing.ready => Some(Waiting::Host),
            _ if standing.suspended => Some(Waiting::Suspended),
            _ => None,
        };
        if waiting != self.waiting {
            self.waiting = waiting;
            self.events.push_back(Event::Standing);
        }
        let reached: BTreeMap<DeviceId, bool> = self.node.reached().iter().map(|p| (p.device, p.proven)).collect();
        for d in reached.keys() {
            self.others.entry(*d).or_default();
        }
        for p in self.node.peers() {
            let o = self.others.entry(p.id).or_default();
            if o.boots != p.boots {
                // It began again: the keys made with it are gone.
                o.boots = p.boots;
                o.session = false;
                o.meet(now);
            }
        }
        for (d, o) in &mut self.others {
            let near = reached.contains_key(d);
            let proven = reached.get(d).is_some_and(|p| *p);
            if (near, proven) == (o.near, o.proven) {
                continue;
            }
            o.proven = proven;
            if o.session {
                self.events.push_back(Event::Devices);
            }
            if near == o.near {
                continue;
            }
            o.near = near;
            o.meet(now);
            if near {
                self.node.repeat(*d);
            }
        }
    }

    fn happened(&mut self, now: u64, h: Happened) -> Result<(), Error> {
        match h {
            // Before the certificate nobody takes a word of this device, so
            // every meeting starts now.
            Happened::Ready | Happened::Group | Happened::Suspended(_) => {
                for o in self.others.values_mut() {
                    o.meet(now);
                }
            }
            Happened::Began => {
                for o in self.others.values_mut() {
                    o.session = false;
                    o.meet(now);
                }
            }
            Happened::Session(d) => {
                let boots = self.node.peers().iter().find(|p| p.id == d).map(|p| p.boots);
                let o = self.others.entry(d).or_default();
                o.session = true;
                o.boots = boots.unwrap_or(o.boots);
                o.meet(now);
                self.events.push_back(Event::Devices);
            }
            Happened::Name(..) => self.events.push_back(Event::Devices),
            Happened::Stopped(reason) => {
                self.waiting = Some(Waiting::Stopped(reason));
                self.node.turn_off();
                self.events.push_back(Event::Standing);
            }
            Happened::Unsent(token, _) => {
                // The node has said why in the log. The transfer ended with
                // the group state or the session, which starts a meeting;
                // else the copy goes again when it is due.
                for c in self.others.values_mut().filter_map(|o| o.copy.as_mut()) {
                    if c.token == Some(token) {
                        c.token = None;
                    }
                }
            }
            Happened::Message { from, protocol, bytes } => match Message::decode(&bytes) {
                Ok(m) => self.message(now, from, protocol, m)?,
                Err(rule) => self.node.log(&format!("a message of {from:?} breaks {rule}")),
            },
        }
        Ok(())
    }

    fn answer(&mut self, to: DeviceId, protocol: u16, re: Id, answer: &Answer) -> Result<(), Error> {
        let body = match answer {
            Answer::Ok => Body::Ok,
            Answer::Refused(code) => Body::Refused(Refused { code: code.clone() }),
            Answer::None => return Ok(()),
        };
        let m = Message { id: Id::random()?, re: Some(re), body };
        self.node.send(to, protocol, m.encode());
        Ok(())
    }

    fn message(&mut self, now: u64, from: DeviceId, on: u16, m: Message) -> Result<(), Error> {
        let o = self.others.entry(from).or_default();
        // The same message again: it gets the answer it got.
        if let Some((_, answer)) = o.answers.iter().find(|(id, _)| *id == m.id) {
            let answer = answer.clone();
            return self.answer(from, on, m.id, &answer);
        }
        let answer = match (m.body, m.re) {
            (Body::Hello(h), re) => {
                self.hello(now, from, m.id, re, h)?;
                Answer::None
            }
            (Body::Copy(c), None) => self.came(now, from, c),
            (Body::Ok, Some(re)) => {
                if let Some(c) = o.copy.take_if(|c| c.message == re) {
                    self.clip.shared(c.copy);
                }
                Answer::None
            }
            (Body::Refused(r), Some(re)) => {
                if o.copy.take_if(|c| c.message == re).is_some() {
                    // The word comes from outside: only a known one is said.
                    let word =
                        Some(r.code.as_str()).filter(|w| w.len() <= 16 && w.bytes().all(|b| b.is_ascii_lowercase()));
                    self.node.log(&format!("{from:?} refused a copy: {}", word.unwrap_or("?")));
                }
                Answer::None
            }
            // An answer nobody waits for says nothing.
            (_, Some(_)) => Answer::None,
            (Body::Ok | Body::Refused(_), None) => Answer::None,
            (Body::Unknown, None) => Answer::Refused("unsupported".into()),
        };
        self.answer(from, on, m.id, &answer)?;
        if let Some(o) = self.others.get_mut(&from) {
            if o.answers.len() >= MAX_ANSWERS {
                o.answers.pop_front();
            }
            o.answers.push_back((m.id, answer));
        }
        Ok(())
    }

    fn came(&mut self, now: u64, from: DeviceId, c: Copy) -> Answer {
        let id = c.id;
        if self.off.is_some() {
            return Answer::Refused("off".into());
        }
        let taken = self.clip.take(now, from, c);
        self.keep();
        match taken {
            Taken::New { met } => {
                self.events.push_back(Event::Arrived(id));
                for (d, o) in &mut self.others {
                    // Whatever this device was giving is no longer current.
                    o.copy = None;
                    // The copy came by a meeting, so the others may not have
                    // it: they meet again.
                    if met && *d != from {
                        o.meet(now);
                    }
                }
                Answer::Ok
            }
            Taken::Have => Answer::Ok,
            Taken::Refused(why) => {
                self.node.log(&format!("a copy of {from:?} is not taken: {}", why.word()));
                Answer::Refused(why.word().into())
            }
        }
    }

    /// `hello` came: a device asks to meet, or answers this one.
    fn hello(&mut self, now: u64, from: DeviceId, message: Id, re: Option<Id>, h: Hello) -> Result<(), Error> {
        self.clip.said(from, h.number);
        let mine = match re {
            None => {
                let mine = self.mine(now);
                self.say_hello(from, Some(message), mine)?;
                mine
            }
            Some(re) => {
                let Some(o) = self.others.get_mut(&from) else { return Ok(()) };
                let Some(at) = o.asked.iter().position(|a| a.message == re) else { return Ok(()) };
                let mine = o.asked.swap_remove(at).mine;
                o.asked.clear();
                o.ask_next = None;
                self.node.settled(&from);
                mine
            }
        };
        if let Some(o) = self.others.get_mut(&from) {
            let switched = o.takes.is_some_and(|t| t.copies != h.takes.copies);
            o.takes = Some(h.takes);
            let about = Some(About {
                version: h.version,
                form: h.form,
                os: h.os.unwrap_or_default(),
                os_version: h.os_version.unwrap_or_default(),
                mac: h.mac,
            });
            if o.about != about || switched {
                o.about = about;
                self.events.push_back(Event::Devices);
            }
        }
        // The clipboard of a device whose exchange is off is its own.
        if self.off.is_some() || !h.takes.copies {
            return Ok(());
        }
        let meeting = self.clip.meeting(from, mine, h.last);
        let offers = self.clip.met(now, &meeting);
        let Some(copy) = self.clip.held().map(|h| h.id).filter(|_| offers) else { return Ok(()) };
        let gives = self.others.get(&from).and_then(|o| o.copy.as_ref()).is_some_and(|c| c.copy == copy);
        if gives {
            return Ok(());
        }
        // A copy passed on gets a number of its own: the other device may
        // have heard of the last one already.
        match self.number() {
            Ok(number) => self.give(now, from, copy, number, true),
            Err(e) => {
                self.problem(e);
                Ok(())
            }
        }
    }

    fn say_hello(&mut self, to: DeviceId, re: Option<Id>, mine: Option<Last>) -> Result<(), Error> {
        let id = Id::random()?;
        let o = self.others.entry(to).or_default();
        // A copy on its way to it comes still, so its number is not said yet.
        let number = o.copy.as_ref().map_or(self.clip.number(), |c| c.number.saturating_sub(1));
        if re.is_none() {
            if o.asked.len() >= MAX_ASKED {
                o.asked.remove(0);
            }
            o.asked.push(Asked { message: id, mine });
        }
        let hello = Hello {
            version: self.about.version.clone(),
            form: self.about.form.clone(),
            last: mine,
            number,
            // Group settings, secrets and commands are not built yet.
            settings: 0,
            takes: Takes { copies: self.off.is_none(), ..Takes::default() },
            // What another device would refuse is not said.
            os: Some(self.about.os.clone()).filter(|v| message::os_ok(v)),
            os_version: Some(self.about.os_version.clone()).filter(|v| message::os_version_ok(v)),
            mac: self.about.mac,
        };
        let m = Message { id, re, body: Body::Hello(hello) };
        self.node.send(to, protocol::CONTROL, m.encode());
        Ok(())
    }

    /// Sends what is due to the devices there is a path to. True when it
    /// gave the node something.
    fn due(&mut self, now: u64) -> Result<bool, Error> {
        if matches!(self.waiting, Some(Waiting::Stopped(_))) {
            return Ok(false);
        }
        let talking = self.waiting.is_none();
        let mut moved = false;
        let unsent = self.clip.unsent(now);
        let near: Vec<DeviceId> = self.others.iter().filter(|(_, o)| o.near).map(|(d, _)| *d).collect();
        for d in near {
            let Some(o) = self.others.get_mut(&d) else { continue };
            // An unsent copy is not sent by itself: a meeting decides on it.
            if unsent && o.copy.as_ref().is_some_and(|c| !c.won) {
                o.meet(now);
            }
            let talking = talking && o.session;
            if o.ask_next.is_some_and(|t| t <= now) {
                let again = o.ask_wait > AGAIN_MS;
                o.ask_next = Some(now.saturating_add(o.ask_wait));
                o.ask_wait = longer(o.ask_wait);
                if again {
                    // No answer: it may miss a message of the bus.
                    self.node.repeat(d);
                }
                if talking {
                    let mine = self.mine(now);
                    self.say_hello(d, None, mine)?;
                    moved = true;
                }
            }
            moved |= talking && self.send_copy(now, d);
        }
        Ok(moved)
    }

    /// Sends the copy that goes to `to` when it is due, with its true age.
    fn send_copy(&mut self, now: u64, to: DeviceId) -> bool {
        let Some(o) = self.others.get_mut(&to) else { return false };
        let held = self.clip.held();
        let Some((c, h)) = o.copy.as_mut().zip(held).filter(|(c, h)| c.copy == h.id && c.next <= now) else {
            return false;
        };
        let Some(text) = &h.text else {
            o.copy = None;
            return false;
        };
        let copy = Copy { id: h.id, number: c.number, source: h.source, age: h.age(now) / 1000, text: text.clone() };
        let m = Message { id: c.message, re: None, body: Body::Copy(copy) };
        c.token = Some(self.node.send(to, protocol::COPY, m.encode()));
        c.next = now.saturating_add(c.wait);
        c.wait = longer(c.wait);
        true
    }
}

fn longer(wait: u64) -> u64 {
    wait.saturating_mul(2).clamp(AGAIN_MS, MAX_AGAIN_MS)
}

impl Other {
    /// Whether messages go to it now.
    fn talks(&self) -> bool {
        self.session && self.near
    }

    /// A meeting starts anew: what was on its way is decided by it.
    fn meet(&mut self, now: u64) {
        self.asked.clear();
        self.copy = None;
        self.ask_next = Some(now);
        self.ask_wait = AGAIN_MS;
    }
}
