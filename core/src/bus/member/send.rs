// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What this device sends to one other device, from the moment it wants to
//! until it knows what came of it (docs/bus-exchange.md, "How a thing goes").
//!
//! A thing goes once. Straight comes first. A device that gives no answer in
//! time, or is not there, finds the same packets in its mailbox, if the thing is
//! one that may lie there; a thing without a life is only passed on, to a device
//! that is connected to its server. Whichever way they come, the bus takes them
//! once. A change of the group ends what is on its way, so the bus seals it for
//! the new group and it goes then. Where neither way is open the thing is
//! forgotten: nothing waits for a device to come, and nothing goes to one again
//! that begins a session later. Only what is for one phone alone wakes it and waits
//! for it ([`crate::bus::waking`]), and goes once then.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::{Event, Member};
use crate::bus::DeviceId;
use crate::bus::carried::Asks;
use crate::bus::clip::{Goes, goes};
use crate::bus::command::{End, Order, Outcome, Paste, What as Pastes};
use crate::bus::error::Error;
use crate::bus::limits::{
    ANSWER_MS, COMMAND_MS, INSIDE, LEAVE_MS, LONG_MS, LONG_STEP, MESSAGE, OUTCOME_MS, TAKES_MS, WAKE_MS, room,
    room_again,
};
use crate::bus::local::Number;
use crate::bus::mail::Posted;
use crate::bus::message::{Arrived, Copy, Do, Id, List, Made, Object, Offer, Purpose, Request, Text};
use crate::bus::node::{Answer, ExchangeId, Way};
use crate::bus::waking::{Call, Need, Step};
use crate::mailbox::tiers::UNIT_LIFE;

/// How long the answer of a server is waited for.
const POST_MS: u64 = 30_000;
/// How long the word of a device that leaves lies in the mailboxes: as long as
/// a server keeps anything. A person tells the others sooner or later all the
/// same.
const LEAVE_LIES_MS: u64 = UNIT_LIFE * 1000;

/// What goes to a device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum What {
    /// The question what its clock says.
    Clock,
    /// The host's secret for the local networks.
    Secret(Number),
    /// The current copy.
    Copy(Id),
    /// Files.
    Offer(Offer),
    /// How its files arrived.
    Arrived(Id, Arrived),
    /// A command. The answer says how it ended.
    Do(Order),
    /// The code of a new device, or the question how one stands.
    Code(Asks),
    /// The question what it is, in the words of the bus.
    Version,
    /// This device leaves the group.
    Leave,
}

/// One thing on its way to one device.
pub(super) struct Sending {
    pub to: DeviceId,
    pub what: What,
    /// When the person or the device wanted it.
    born: u64,
    /// When to look at it again, and when to give up.
    pub next: u64,
    until: u64,
    /// How long it waited for the bus last.
    paused: u64,
    /// The request on its way, and when it went.
    pub exchange: Option<ExchangeId>,
    asked: u64,
    /// How long it is, its messages as the bus sealed them, and in which session
    /// and group state: they are of use in no other.
    length: usize,
    sealed: Vec<Vec<u8>>,
    seal: (u32, (u16, u32)),
    /// How much longer the answer to a long one takes.
    long: u64,
    /// The units on their way to the mailbox.
    pub token: Option<u64>,
    /// It lies in the mailbox, and only the answer is waited for.
    lies: bool,
    /// It went somewhere.
    went: bool,
    /// What the device asks this one for before it answers.
    rest: Vec<Object>,
    /// Who hears the outcome of a command.
    end: Option<End>,
    /// Its device was not there and is woken, and whether the thing waits for it still.
    pub call: Option<(Call, bool)>,
}

impl Sending {
    /// The bus does not take it now.
    fn pause(&mut self, now: u64) {
        self.paused = room_again(self.paused);
        self.next = now.saturating_add(self.paused).min(self.until);
    }
}

/// What came of a thing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Fate {
    /// The device answered.
    Answer(Answer),
    /// It lies in the mailbox of the device, or was passed on from there.
    Lies,
    /// No answer came. `went` says that the device may have it.
    Silent {
        /// Whether it went anywhere.
        went: bool,
    },
    /// There is nothing to send any more: something newer took its place.
    Gone,
    /// The only way is over a server, which takes no more than `limit` bytes.
    TooLong {
        /// How long it is.
        length: usize,
        /// The most that goes there.
        limit: usize,
    },
    /// Files, and the only way is over a server with a limit.
    NoFiles,
}

/// Whether the phone it is for is woken for it: for files and for a switch. A paste and a
/// quick action are for a computer that somebody looks at, and a copy is for everybody.
fn wakes(what: &What) -> bool {
    match what {
        What::Offer(o) => o.purpose == Purpose::Files,
        What::Do(order) => matches!(order, Order::Set(_)),
        _ => false,
    }
}

/// The contents that a request names, which the device asks for.
fn named(r: &Request) -> Vec<Object> {
    let texts = match r {
        Request::Copy(c) => [c.text.as_ref(), c.html.as_ref()],
        Request::Do(Do { order: Order::Paste(Paste { what: Pastes::Text(t), .. }), .. }) => [Some(t), None],
        _ => [None, None],
    };
    let object = |t: &Text| if let Text::Object(o) = t { Some(*o) } else { None };
    texts.into_iter().flatten().filter_map(object).collect()
}

/// The bytes that a request names beside those it has.
fn beside(r: &Request) -> usize {
    named(r).iter().fold(0, |sum, o| sum.saturating_add(usize::try_from(o.length).unwrap_or(usize::MAX)))
}

impl Member<'_> {
    /// `what` goes to `to` from now on.
    pub(super) fn send(&mut self, now: u64, to: DeviceId, what: What) {
        let wait = match what {
            What::Do(_) | What::Code(Asks::Code(_)) => COMMAND_MS,
            What::Leave => LEAVE_MS,
            _ => TAKES_MS,
        };
        self.sendings.push(Sending {
            to,
            what,
            born: now,
            next: now,
            until: now.saturating_add(wait),
            paused: 0,
            exchange: None,
            asked: 0,
            length: 0,
            sealed: Vec::new(),
            seal: (0, (0, 0)),
            long: 0,
            token: None,
            lies: false,
            went: false,
            rest: Vec::new(),
            end: None,
            call: None,
        });
    }

    /// The command `order` goes to `to`; `end` hears the outcome.
    pub(super) fn send_do(&mut self, now: u64, to: DeviceId, order: Order, end: End) {
        self.send(now, to, What::Do(order));
        if let Some(s) = self.sendings.last_mut() {
            s.end = Some(end);
        }
    }

    /// Whether something like `what` is on its way to `to`.
    pub(super) fn sends(&self, to: DeviceId, what: impl Fn(&What) -> bool) -> bool {
        self.sendings.iter().any(|s| s.to == to && what(&s.what))
    }

    /// The way to `to` is another one now, or it said what it takes: what did not
    /// go out yet and what waits for an answer looks again.
    pub(super) fn wake(&mut self, now: u64, to: DeviceId) {
        self.sendings.iter_mut().filter(|s| s.to == to && s.token.is_none() && !s.lies).for_each(|s| {
            (s.next, s.paused) = (now, 0);
        });
    }

    /// `to` got more of the content `o`, or asks for it. What names it is answered once
    /// the device has all of it, however slow the line is: the wait begins anew.
    pub(super) fn goes_on(&mut self, now: u64, to: DeviceId, o: &Object) {
        self.sendings.iter_mut().filter(|s| s.to == to && s.exchange.is_some() && s.rest.contains(o)).for_each(|s| {
            s.until = s.until.max(now.saturating_add(OUTCOME_MS));
        });
    }

    /// The group is another one now. What waits for an answer goes again once its
    /// device says a word in the new group, for which it has as long as a thing
    /// that did not go yet.
    pub(super) fn group_changed(&mut self, now: u64) {
        self.sendings.iter_mut().filter(|s| s.exchange.is_some() && s.token.is_none() && !s.lies).for_each(|s| {
            s.until = s.until.max(now.saturating_add(TAKES_MS));
        });
    }

    /// When something of it is due.
    pub(super) fn sendings_due(&self) -> Option<u64> {
        self.sendings.iter().map(|s| s.next.min(s.until)).min()
    }

    /// Does what is due. True when something changed.
    pub(super) fn send_due(&mut self, now: u64) -> Result<bool, Error> {
        let mut moved = false;
        let (mut stay, mut ended) = (Vec::new(), Vec::new());
        for mut s in core::mem::take(&mut self.sendings) {
            if s.next.min(s.until) > now {
                stay.push(s);
                continue;
            }
            moved = true;
            match self.step(now, &mut s)? {
                None => stay.push(s),
                Some(fate) => ended.push((s, fate)),
            }
        }
        stay.append(&mut self.sendings);
        self.sendings = stay;
        // What still goes to others counts for what became of a copy.
        ended.into_iter().for_each(|(s, fate)| self.fate(now, s, fate));
        Ok(moved)
    }

    fn step(&mut self, now: u64, s: &mut Sending) -> Result<Option<Fate>, Error> {
        let there = s.token.is_some() || s.lies;
        let left = self.others.get(&s.to).is_some_and(|o| o.left);
        let waits = s.exchange.is_none() && !there && !s.went && !left && wakes(&s.what);
        if waits && self.waits_for_woken(now, s) {
            return Ok(None);
        }
        let Some(o) = self.others.get(&s.to).filter(|o| !o.left) else { return Ok(Some(Fate::Gone)) };
        let (session, hears, straight, passed) = (o.session, o.hears, o.near, o.relay && self.node.uses_internet());
        // A copy needs the word of the device whether it takes one.
        let ready = o.takes.is_some() || !matches!(s.what, What::Copy(_));
        let life = if there { None } else { self.life(now, s).filter(|_| self.node.way_to(s.to).is_some()) };
        if let Some(x) = s.exchange.filter(|_| !there) {
            if straight && hears && !self.is_current(s) {
                return self.send_anew(now, s, x);
            }
            let answer = s.asked.saturating_add(ANSWER_MS).saturating_add(s.long);
            if let Some(life) = life.filter(|_| answer <= now || !straight) {
                if self.fits(s) {
                    return self.leave_there(now, s, x, life);
                }
                // What a mailbox does not take whole may go there without its
                // formatting. The device knows a copy by its ID, should it have it.
                if matches!(s.what, What::Copy(_)) && (s.rest.is_empty() || !straight) {
                    self.node.stop(now, x);
                    (s.exchange, s.until) = (None, now.saturating_add(TAKES_MS));
                    return self.ask(now, s, Some(life));
                }
            }
            if s.until > now {
                s.next = if life.is_some() && answer > now { s.until.min(answer) } else { s.until };
                return Ok(None);
            }
        }
        if s.until <= now {
            if let Some(x) = s.exchange.take() {
                self.node.give_up(now, x, name(&s.what));
            }
            return Ok(Some(Fate::Silent { went: s.went }));
        }
        s.next = s.until;
        if there {
            return Ok(None);
        }
        if !session {
            // There is nothing to seal it with.
            return Ok(Some(Fate::Silent { went: s.went }));
        }
        if !ready || self.waiting.is_some() {
            return Ok(None);
        }
        let answer = s.born.saturating_add(ANSWER_MS);
        match life {
            None if !straight && !passed => Ok(Some(Fate::Silent { went: s.went })),
            // On its way to a device that did not say a word yet it may be lost.
            _ if !hears && (life.is_none() || straight && now < answer) => {
                s.next = if life.is_some() { s.until.min(answer) } else { s.until };
                Ok(None)
            }
            _ if straight && hears => self.ask(now, s, None),
            Some(life) => self.ask(now, s, Some(life)),
            None => self.ask(now, s, None),
        }
    }

    /// Whether `s` waits for a phone that is not there and can be woken. It is looked at
    /// again when the phone came, or is to be asked for or woken now.
    fn waits_for_woken(&mut self, now: u64, s: &mut Sending) -> bool {
        // One that this device did not meet since its start is not there either.
        let o = self.others.get(&s.to);
        let near = o.is_some_and(|o| o.near);
        let comes = o.is_some_and(|o| o.talks() && o.hears) && self.waiting.is_none();
        let there = |c: &Call| near || c.is_connected();
        if comes && s.call.as_ref().map_or(near, |(c, _)| there(c)) {
            if let Some((_, waits @ true)) = &mut s.call {
                // It goes now, as if the person had sent it at this moment.
                *waits = false;
                let wait = if matches!(s.what, What::Do(_)) { COMMAND_MS } else { TAKES_MS };
                (s.born, s.until) = (now, now.saturating_add(wait));
            }
            return false;
        }
        if self.push_address(s.to).is_none() {
            return false;
        }
        let (call, waits) = s.call.get_or_insert_with(|| (Call::new(now, Need::Person), true));
        *waits = true;
        s.until = call.since().saturating_add(WAKE_MS);
        if s.until <= now {
            return false;
        }
        let next = if near { None } else { self.calls(now, s.to, call) };
        s.next = next.map_or(s.until, |at| at.min(s.until));
        true
    }

    /// What waits for a phone goes on when that one is heard: in another network no
    /// straight way says that it came. It ends when that one is in the group no more.
    pub(super) fn hears_woken(&mut self, now: u64) {
        let waits = self.sendings.iter().filter(|s| matches!(s.call, Some((_, true)))).map(|s| s.to);
        let gone: Vec<DeviceId> = waits.filter(|d| self.lists(*d) == Some(false)).collect();
        for s in &mut self.sendings {
            let Some((call, true)) = &mut s.call else { continue };
            let heard = || self.node.peer(s.to).and_then(|p| p.heard);
            if gone.contains(&s.to) || heard().is_some_and(|at| call.heard(at)) {
                s.next = now;
            }
        }
    }

    /// Does what `call` has to do for `to`, which has no straight way here: asks its
    /// server whether it is there, or wakes it. Returns when to look again.
    pub(super) fn calls(&mut self, now: u64, to: DeviceId, call: &mut Call) -> Option<u64> {
        loop {
            match call.step(now, self.node.is_open(), self.person.acts(now)) {
                Step::Wait(until) => return until,
                Step::Look => {
                    let token = self.node.looks_for(to);
                    call.asks(now, token);
                }
                Step::Push(push) => {
                    call.went(now, push);
                    self.node.log(&format!("{to:?} is not there: a {push:?} push goes to it"));
                    self.push(Event::Wake { device: to, push });
                }
            }
        }
    }

    /// A server answered whether a device is there. True when somebody asked.
    pub(super) fn looked(&mut self, now: u64, token: u64, how: &Posted) -> bool {
        if self.host_call.as_mut().is_some_and(|(_, c)| c.said(token, how)) {
            return true;
        }
        for s in &mut self.sendings {
            if s.call.as_mut().is_some_and(|(c, _)| c.said(token, how)) {
                s.next = now;
                return true;
            }
        }
        false
    }

    /// Whether the devices take what the bus sealed for `s`: they do in one
    /// session and one state of the group.
    fn is_current(&self, s: &Sending) -> bool {
        let standing = self.node.standing();
        s.seal == (standing.boots, standing.group)
    }

    /// The group changed while the request was on its way, so the bus ended it
    /// there: it goes in the new group. A device that took it before takes it no
    /// second time, and answers.
    fn send_anew(&mut self, now: u64, s: &mut Sending, x: ExchangeId) -> Result<Option<Fate>, Error> {
        match self.node.again(now, s.to, x, Way::Now) {
            Ok(sealed) => self.sealed(s, sealed),
            Err(e) if e.may_pass() && s.until > now => {
                s.pause(now);
                return Ok(None);
            }
            Err(Error::Protocols { .. }) => {
                self.node.stop(now, x);
                s.exchange = None;
                return Ok(Some(Fate::Silent { went: s.went }));
            }
            Err(e) => return Err(e),
        }
        self.is_on_its_way(now, s);
        Ok(None)
    }

    /// The request just went out: when to look for its answer, and until when.
    fn is_on_its_way(&self, now: u64, s: &mut Sending) {
        (s.asked, s.paused) = (now, 0);
        // The outcome of a command is its answer, and what the device has to ask
        // for takes as long as that.
        let slow = !s.rest.is_empty() || matches!(s.what, What::Do(_));
        let more = if slow { OUTCOME_MS } else { ANSWER_MS };
        s.until = now.saturating_add(more).saturating_add(s.long);
        // The next look says how long the answer is waited for.
        s.next = now;
    }

    /// Keeps what the bus sealed.
    fn sealed(&self, s: &mut Sending, sealed: Vec<Vec<u8>>) {
        let standing = self.node.standing();
        (s.sealed, s.seal) = (sealed, (standing.boots, standing.group));
    }

    /// Whether the mailbox of its device takes the request as it went out.
    fn fits(&self, s: &Sending) -> bool {
        s.rest.is_empty() && self.node.way_to(s.to).is_some_and(|c| s.length <= room(c.packets))
    }

    /// The messages that went out go into the mailbox too, for `life` seconds. In
    /// another group state the device takes them no longer, and the bus seals the
    /// same request again.
    fn leave_there(&mut self, now: u64, s: &mut Sending, x: ExchangeId, life: u64) -> Result<Option<Fate>, Error> {
        // The bus may have no room for it at once, and this device may have slept
        // since it went.
        if s.paused == 0 {
            s.until = s.until.max(now.saturating_add(TAKES_MS));
        }
        if !self.is_current(s) || s.sealed.is_empty() {
            match self.node.again(now, s.to, x, Way::Held) {
                Ok(sealed) => self.sealed(s, sealed),
                Err(e) if e.may_pass() && s.until > now => {
                    s.pause(now);
                    return Ok(None);
                }
                Err(e) if e.may_pass() => {
                    self.node.stop(now, x);
                    s.exchange = None;
                    return Ok(Some(Fate::Silent { went: s.went }));
                }
                // The device began a new session, and what went to it went.
                Err(Error::Protocols { .. }) => {
                    self.node.stop(now, x);
                    s.exchange = None;
                    return Ok(Some(Fate::Silent { went: s.went }));
                }
                Err(e) => return Err(e),
            }
        }
        Ok(self.post(now, s, x, life))
    }

    /// Gives the mailbox what the bus sealed for `x`.
    fn post(&mut self, now: u64, s: &mut Sending, x: ExchangeId, life: u64) -> Option<Fate> {
        let limit = self.node.way_to(s.to).map_or(0, |c| room(c.packets));
        s.token = self.node.post(s.to, &core::mem::take(&mut s.sealed), life);
        if !matches!(s.what, What::Do(_)) {
            // Nobody needs its answer: the server says that the thing is there.
            self.node.stop(now, x);
            s.exchange = None;
        }
        s.until = s.until.max(now.saturating_add(POST_MS));
        s.next = s.until;
        s.token.is_none().then_some(Fate::TooLong { length: s.length, limit })
    }

    /// Gives the thing to the bus: on its way, or with `life` in seconds into the
    /// mailbox.
    fn ask(&mut self, now: u64, s: &mut Sending, life: Option<u64>) -> Result<Option<Fate>, Error> {
        let asked = if s.what == What::Version {
            self.node.describe(now, s.to)
        } else {
            let Some(request) = self.request(now, s, life.is_some()) else { return Ok(Some(Fate::Gone)) };
            let request = match request {
                Ok(r) => r,
                Err(fate) => return Ok(Some(fate)),
            };
            let body = request.encode();
            let long = body.len().saturating_add(beside(&request)) / LONG_STEP;
            s.long = u64::try_from(long).unwrap_or(0).saturating_mul(LONG_MS);
            (s.length, s.rest) = (body.len(), named(&request));
            let way = if life.is_some() { Way::Held } else { Way::Now };
            self.node.ask(now, s.to, (request.protocol(), request.answer()), &body, way)
        };
        let (x, sealed) = match asked {
            Ok(asked) => asked,
            Err(e) if e.may_pass() => {
                s.pause(now);
                return Ok(None);
            }
            Err(e @ Error::Protocols { .. }) => {
                self.problem(e);
                return Ok(Some(Fate::Silent { went: s.went }));
            }
            Err(e) => return Err(e),
        };
        self.sealed(s, sealed);
        s.exchange = Some(x);
        self.is_on_its_way(now, s);
        if let Some(life) = life {
            return Ok(self.post(now, s, x, life));
        }
        s.went = true;
        if let What::Offer(o) = &s.what {
            let id = o.id;
            self.offer_goes(now, s.to, id);
        }
        if let (What::Code(Asks::Code(number)), Some(c)) = (&s.what, &mut self.carrying) {
            c.went(now, s.to, *number);
        }
        Ok(None)
    }

    /// How long the thing may lie in a mailbox, in seconds; None for one that is
    /// of no use there.
    fn life(&self, now: u64, s: &Sending) -> Option<u64> {
        let ms = match &s.what {
            What::Copy(id) => {
                let h = self.clip.held().filter(|h| h.id == *id)?;
                self.clip.life(h.hidden).saturating_sub(h.age(now))
            }
            What::Do(Order::Paste(Paste { what: Pastes::Offer(_), .. })) => return None,
            What::Do(_) => COMMAND_MS.saturating_sub(now.saturating_sub(s.born)),
            What::Leave => LEAVE_LIES_MS,
            What::Clock | What::Secret(_) | What::Offer(_) | What::Arrived(..) | What::Code(_) | What::Version => {
                return None;
            }
        };
        Some(ms / 1000).filter(|s| *s > 0)
    }

    /// The request of a thing, for a device that takes it straight or, with
    /// `lies`, from its mailbox; None when there is nothing to send any more.
    fn request(&self, now: u64, s: &Sending, lies: bool) -> Option<Result<Request, Fate>> {
        let made = Made { age: now.saturating_sub(s.born), clock: now };
        let request = match &s.what {
            What::Clock => Request::Clock,
            What::Secret(number) => {
                Request::LocalSecret(self.local.for_device(s.to).filter(|given| given.number == *number)?)
            }
            What::Copy(id) => return self.copy_for(now, s.to, *id, lies),
            What::Offer(_) if !self.files_go(s.to) => return Some(Err(Fate::NoFiles)),
            What::Offer(o) => Request::Offer(Offer { made, ..o.clone() }),
            What::Arrived(id, how) => Request::Done(*id, *how),
            What::Do(order) => Request::Do(Do { made, order: order.clone() }),
            What::Code(Asks::Code(number)) => {
                Request::Code(self.carrying.as_ref().and_then(|c| c.request(*number, Made { age: 0, clock: now }))?)
            }
            What::Code(Asks::State(number)) => Request::CodeState(*number),
            What::Leave => Request::Leave,
            What::Version => return None,
        };
        // A person's text has the limit of the server; what the devices say to
        // each other always fits.
        let length = request.encode().len().saturating_add(beside(&request));
        let most = self.most(s.to, lies).filter(|most| length > *most);
        Some(match (&request, most) {
            (Request::Do(_), Some(limit)) => Err(Fate::TooLong { length, limit }),
            _ => Ok(request),
        })
    }

    /// The most bytes that a thing for `to` may have; None where there is no
    /// limit: straight, and over a server that takes whole messages as long as
    /// the bus has them, to a device that can ask for the rest.
    fn most(&self, to: DeviceId, lies: bool) -> Option<usize> {
        let straight = self.others.get(&to).is_some_and(|o| o.near);
        let packets = self.node.way_to(to).map(|c| c.packets)?;
        let whole = packets >= u64::from(MESSAGE);
        ((lies || !straight) && (lies || !whole)).then(|| room(packets))
    }

    /// Whether files go to `to` now: straight, or over a server without a limit.
    fn files_go(&self, to: DeviceId) -> bool {
        self.most(to, false).is_none()
    }

    /// The current copy for `to`, if it is `id`.
    fn copy_for(&self, now: u64, to: DeviceId, id: Id, lies: bool) -> Option<Result<Request, Fate>> {
        let h = self.clip.held().filter(|h| h.id == id && !h.stays())?;
        let text = h.text.as_ref()?;
        let takes = self.others.get(&to).and_then(|o| o.takes)?;
        let copy = |text, html| {
            let made = Made { age: h.age(now), clock: now };
            Request::Copy(Copy { id, stamp: h.stamp, made, text, hidden: h.hidden, html })
        };
        if h.hidden && !takes.hidden {
            return Some(Ok(copy(None, None)));
        }
        let [long_text, long_html] = self.long_copy;
        let part = |t: &zeroize::Zeroizing<alloc::string::String>, long: Option<_>| match long {
            Some(o) => Text::Object(o),
            None => Text::Here(t.clone()),
        };
        let plain = copy(Some(part(text, long_text)), None);
        let whole = copy(Some(part(text, long_text)), h.html.as_ref().map(|t| part(t, long_html)));
        let length = |r: &Request| r.encode().len().saturating_add(beside(r));
        let most = self.most(to, lies);
        // In a mailbox nothing can be asked for.
        Some(match goes(length(&whole), length(&plain), most) {
            Goes::Whole => Ok(whole),
            Goes::Plain => Ok(plain),
            Goes::Nothing => Err(Fate::TooLong { length: text.len(), limit: most.unwrap_or(INSIDE) }),
        })
    }

    /// The answer to `exchange` came; true when something waited for it.
    pub(super) fn answered(&mut self, now: u64, exchange: ExchangeId, answer: &Answer) -> bool {
        let Some(at) = self.sendings.iter().position(|s| s.exchange == Some(exchange)) else { return false };
        let s = self.sendings.remove(at);
        self.fate(now, s, Fate::Answer(answer.clone()));
        true
    }

    /// What came of the units with this token.
    pub(super) fn posted(&mut self, now: u64, token: u64, how: Posted) {
        let Some(at) = self.sendings.iter().position(|s| s.token == Some(token)) else { return };
        let mut s = self.sendings.remove(at);
        s.token = None;
        // The answer of the server may have been lost, and the thing not.
        s.went |= matches!(how, Posted::Taken { .. } | Posted::Failed);
        if s.exchange.is_some() && s.went {
            (s.lies, s.until) = (true, s.asked.saturating_add(OUTCOME_MS).saturating_add(s.long));
            s.next = s.until;
            return self.sendings.push(s);
        }
        if let Some(x) = s.exchange.take() {
            self.node.stop(now, x);
        }
        let fate = if matches!(how, Posted::Taken { .. }) { Fate::Lies } else { Fate::Silent { went: s.went } };
        self.fate(now, s, fate);
    }

    fn fate(&mut self, now: u64, Sending { to, what, asked, end, .. }: Sending, fate: Fate) {
        match &fate {
            Fate::Answer(Answer::Error { code, reason }) => {
                self.node.log(&format!("{to:?} did not take {}: {code:?} {reason}", name(&what)));
            }
            Fate::Silent { went: true } => self.node.log(&format!("{to:?} did not answer {}", name(&what))),
            Fate::Silent { went: false } => self.node.log(&format!("no way to {to:?} for {}", name(&what))),
            // Only the newest copy goes: of one that waited for its turn nobody hears.
            Fate::Gone if matches!(what, What::Copy(id) if self.clip.held().is_some_and(|h| h.id != id)) => {
                self.node.log(&format!("{} does not go to {to:?}: a newer one took its place", name(&what)));
            }
            _ => {}
        }
        match what {
            What::Clock => self.clock_came(now, to, asked, &fate),
            What::Secret(number) => self.secret_came(now, to, number, &fate),
            What::Copy(id) => self.copy_went(id, &fate),
            What::Offer(o) => self.offer_went(to, o.id, fate),
            What::Code(asks) => self.carry_came(now, asks, asked, &fate),
            What::Version => self.version_came(now, to, &fate),
            What::Do(_) => {
                let outcome = match fate {
                    Fate::Answer(answer) => Outcome::of(&answer),
                    Fate::Lies | Fate::Silent { went: true } => Outcome::Unknown,
                    Fate::TooLong { length, limit } => Outcome::TooLong { length, limit },
                    Fate::Silent { went: false } | Fate::Gone | Fate::NoFiles => Outcome::Away,
                };
                if let Some(end) = end {
                    end(outcome);
                }
            }
            What::Leave => {
                let ends = core::mem::take(&mut self.leaves);
                let (told, rest): (Vec<_>, Vec<_>) = ends.into_iter().partition(|(d, _)| *d == to);
                self.leaves = rest;
                let knows = matches!(fate, Fate::Answer(Answer::Body(_)) | Fate::Lies);
                told.into_iter().for_each(|(_, end)| end(if knows { Outcome::Done } else { Outcome::Away }));
            }
            What::Arrived(..) => {}
        }
    }

    fn copy_went(&mut self, id: Id, fate: &Fate) {
        match fate {
            Fate::Answer(Answer::Body(_)) | Fate::Lies => {
                if self.clip.shared(id) {
                    self.push(Event::Sent { id, reached: true });
                }
            }
            Fate::TooLong { length, limit } => {
                self.node.log(&format!("a copy of {length} bytes does not go over the server, which takes {limit}"));
                self.too_long = Some((*length, *limit));
            }
            _ => {}
        }
        if !self.sendings.iter().any(|s| s.what == What::Copy(id)) {
            // Whoever took it before said so.
            self.no_more(id);
        }
    }
}

/// What the log calls it.
fn name(what: &What) -> String {
    match what {
        What::Clock => "a question for its clock",
        What::Secret(_) => "the local secret",
        What::Copy(id) => return format!("copy {id}"),
        What::Offer(o) if matches!(o.list, List::Object(_)) => "many files",
        What::Offer(_) => "files",
        What::Arrived(..) => "the word that its files arrived",
        What::Do(..) => "a command",
        What::Code(Asks::Code(_)) => "the code of a new device",
        What::Code(Asks::State(_)) => "a question how a code stands",
        What::Version => "a question what it is",
        What::Leave => "the word that this device leaves",
    }
    .into()
}
