// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What one device gives another as a content (docs/bus-exchange.md, "Files and long
//! texts"): the files a person sends to a device, the texts and lists that no
//! message holds, and the settings of the group. Whoever wants something asks
//! for it, and gets only what was named to it.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use zeroize::Zeroizing;

use super::send::{Fate, What};
use super::{Event, Member};
use crate::bus::DeviceId;
use crate::bus::command::{End, Order, Outcome, Paste, What as Pastes};
use crate::bus::content::{Act, Fetch, Giving, Item, Over, Sink, object, objects, read_list, write_list};
use crate::bus::error::Error;
use crate::bus::group_copy::Edition;
use crate::bus::limits::{GIVING, INSIDE, MESSAGE, OFFER_MS, OUTCOME_MS, SETTLES_MS, SHORT, WAKE_MS};
use crate::bus::message::{
    Arrived, Bring, Code, Copy, Do, Get, Id, List, Made, Object, Offer, Purpose, Request, Text, Took,
};
use crate::bus::message::{Given, code};
use crate::bus::node::data::Data;
use crate::bus::node::{Answer, ExchangeId, RequestHandle, Way};
use crate::gather;
use crate::media::Manifest;
use crate::refusal;

/// A list of files up to this long goes with the offer: any server passes it.
const LIST_INSIDE: usize = 32 << 10;
/// The bytes of a content that are read together.
const READ: usize = 64 << 10;
/// The packets of one content that go before the device looks what came.
const TOGETHER: usize = 64;
/// The long texts a device gives at once.
const LENT: usize = 16;

/// A long text or list of this device that others may ask for.
pub(super) struct Lent {
    object: Object,
    /// For whom; None for every device of the group.
    to: Option<DeviceId>,
    bytes: Zeroizing<Vec<u8>>,
    until: u64,
}

/// Files of this device for another one.
pub(super) struct Offered {
    id: Id,
    to: DeviceId,
    /// Each file with how many bytes of it the device has.
    files: BTreeMap<Object, u64>,
    /// How many that are together, and how many there are.
    done: u64,
    total: u64,
    /// The paste that follows once the files are there.
    then: Option<Order>,
    until: u64,
    end: Option<End>,
}

/// How far the files went that this device sends to another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Going {
    /// The offer, by the ID that [`Member::send_files`] gave.
    pub id: Id,
    /// Who gets them.
    pub to: DeviceId,
    /// The bytes that are there, as that device says. They only grow, and are never
    /// more than `total`.
    pub done: u64,
    /// The bytes of all files, the same content counted once.
    pub total: u64,
}

impl Offered {
    /// The device has `bytes` of the file `o`, or had more of it before. What it says
    /// never counts for more than the file is long.
    fn has(&mut self, o: &Object, bytes: u64) {
        if let Some(had) = self.files.get_mut(o) {
            let more = bytes.min(o.length).saturating_sub(*had);
            *had = had.saturating_add(more);
            self.done = self.done.saturating_add(more);
        }
    }
}

/// Something that is here once the contents it names are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::bus) enum Thing {
    Copy(Copy),
    Offer(Offer),
    Do(Do),
    /// The code of a new device, which an admin brings.
    Code(Bring),
    /// The settings with this number; None once they are here.
    Settings(u64, Option<Object>),
    /// This copy of the group; None once it is here.
    GroupCopy(Edition, Option<Object>),
}

/// A thing whose contents are on their way.
pub(super) struct Getting {
    number: u64,
    from: DeviceId,
    /// The request that gets its answer when the thing is here.
    request: Option<RequestHandle>,
    thing: Thing,
    /// How old it was, and when that was.
    age: u64,
    at: u64,
}

impl Thing {
    /// A text that is not here yet.
    fn text(&mut self) -> Option<&mut Text> {
        let long = |t: &&mut Text| matches!(t, Text::Object(_));
        match self {
            Thing::Copy(c) => c.text.as_mut().filter(long).or(c.html.as_mut().filter(long)),
            Thing::Do(Do { order: Order::Paste(Paste { what: Pastes::Text(t), .. }), .. }) => Some(t).filter(long),
            _ => None,
        }
    }

    /// The next content that is not here.
    pub fn lacks(&mut self) -> Option<Object> {
        match self {
            Thing::Offer(Offer { list: List::Object(o), .. })
            | Thing::Settings(_, Some(o))
            | Thing::GroupCopy(_, Some(o)) => return Some(*o),
            _ => {}
        }
        match self.text() {
            Some(Text::Object(o)) => Some(*o),
            _ => None,
        }
    }

    /// Puts in what it lacked; false for bytes that are no text.
    fn fill(&mut self, bytes: &Zeroizing<Vec<u8>>) -> bool {
        match self {
            Thing::Offer(o) => o.list = List::Here(bytes.to_vec()),
            Thing::Settings(_, o) | Thing::GroupCopy(_, o) => *o = None,
            _ => {
                let Ok(text) = core::str::from_utf8(bytes) else { return false };
                if let Some(t) = self.text() {
                    *t = Text::Here(Zeroizing::new(String::from(text)));
                }
            }
        }
        true
    }
}

impl Member<'_> {
    /// Keeps `bytes` for `to`, or for every device, `ms` long.
    pub(super) fn lend(&mut self, now: u64, to: Option<DeviceId>, bytes: &[u8], ms: u64) -> Object {
        let object = object(bytes);
        self.lent.retain(|l| l.until > now && (l.object, l.to) != (object, to));
        while self.lent.len() >= LENT {
            self.lent.remove(0);
        }
        let until = now.saturating_add(ms);
        self.lent.push(Lent { object, to, bytes: Zeroizing::new(bytes.to_vec()), until });
        object
    }

    /// Sends the images or files `media` to `to`, which saves them; `end` hears
    /// how that ended. Their content has to be among what [`Member::gives`]
    /// reads from.
    pub fn send_files(&mut self, now: u64, to: DeviceId, media: &Manifest, end: End) -> Result<Id, Error> {
        self.offer(now, to, media, Purpose::Files, None, end)
    }

    /// Pastes the images or files `media` on `to`, which gets them first.
    pub fn paste_files(
        &mut self,
        now: u64,
        to: DeviceId,
        media: &Manifest,
        enter: bool,
        end: End,
    ) -> Result<Id, Error> {
        self.offer(now, to, media, Purpose::Paste, Some(enter), end)
    }

    fn offer(
        &mut self,
        now: u64,
        to: DeviceId,
        media: &Manifest,
        purpose: Purpose,
        enter: Option<bool>,
        end: End,
    ) -> Result<Id, Error> {
        let list = write_list(media).ok_or(Error::Unsaved)?;
        let id = Id::random()?;
        // For a phone that comes once it is woken the time begins then.
        let lives = OFFER_MS.saturating_add(if purpose == Purpose::Files { WAKE_MS } else { 0 });
        let list = if list.len() <= LIST_INSIDE {
            List::Here(list)
        } else {
            List::Object(self.lend(now, Some(to), &list, lives))
        };
        let paste = |enter| Order::Paste(Paste { what: Pastes::Offer(id), hidden: false, typed: false, enter });
        let files = gather::map(objects(media).into_iter().map(|o| (o, 0)));
        let total = files.keys().fold(0, |sum: u64, f| sum.saturating_add(f.length));
        let (then, until) = (enter.map(paste), now.saturating_add(lives));
        self.offers.push(Offered { id, to, files, done: 0, total, then, until, end: Some(end) });
        self.send(now, to, What::Offer(Offer { id, purpose, list, made: Made::default() }));
        self.drive(now)?;
        Ok(id)
    }

    /// The offer `id` went to `to`.
    pub(super) fn offer_goes(&mut self, now: u64, to: DeviceId, id: Id) {
        self.offers.iter_mut().filter(|o| (o.id, o.to) == (id, to)).for_each(|o| {
            o.until = now.saturating_add(OFFER_MS);
        });
    }

    /// How far the files went that this device sends, each until the device they are for
    /// says how they arrived.
    pub fn going(&self) -> impl Iterator<Item = Going> {
        self.offers.iter().map(|o| Going { id: o.id, to: o.to, done: o.done, total: o.total })
    }

    /// `to` has `bytes` of the content `o`.
    fn has(&mut self, to: DeviceId, o: &Object, bytes: u64) {
        self.offers.iter_mut().filter(|f| f.to == to).for_each(|f| f.has(o, bytes));
    }

    /// What became of the offer `id` for `to`: the device takes the files and says
    /// later how they arrived, or does not.
    pub(super) fn offer_went(&mut self, to: DeviceId, id: Id, fate: Fate) {
        let outcome = match fate {
            Fate::Answer(Answer::Body(_)) => return,
            Fate::Answer(answer) => Outcome::of(&answer),
            Fate::Silent { went: true } => Outcome::Unknown,
            Fate::NoFiles => Outcome::NoFiles,
            _ => Outcome::Away,
        };
        self.offer_over(to, id, outcome);
    }

    /// The offer `id` for `to` ended.
    pub(super) fn offer_over(&mut self, to: DeviceId, id: Id, outcome: Outcome) {
        let Some(at) = self.offers.iter().position(|o| (o.id, o.to) == (id, to)) else { return };
        if let Some(end) = self.offers.swap_remove(at).end {
            end(outcome);
        }
    }

    /// `from` says how the files of the offer `id` arrived. Once they are there,
    /// they are pasted, if that is what they are for: only the paste itself has to
    /// be done within the time that a command has.
    pub(super) fn arrived_there(&mut self, now: u64, from: DeviceId, id: Id, how: Arrived) {
        let failed = |reason: &str| Outcome::Refused { word: String::new(), reason: reason.into() };
        let outcome = match how {
            Arrived::Saved => Outcome::Done,
            Arrived::Damaged => failed("the files did not come whole"),
            Arrived::Failed => failed("the device could not get or save the files"),
            Arrived::NoRoom => Outcome::refused(refusal::NO_ROOM),
        };
        let offer = self.offers.iter_mut().find(|o| (o.id, o.to) == (id, from));
        let paste = offer.filter(|_| outcome == Outcome::Done).and_then(|o| Some((o.then.take()?, o.end.take()?)));
        self.offer_over(from, id, outcome);
        if let Some((order, end)) = paste {
            self.send_do(now, from, order, end);
        }
    }

    /// Files of `from` came with the offer `o`: the app hears of them, and asks for
    /// them.
    pub(super) fn offer_came(&mut self, from: DeviceId, o: Offer) -> Result<(), (Code, &'static str)> {
        let List::Here(list) = &o.list else { return Err((Code::EXECUTION_FAILED, "the list did not come")) };
        let Some(media) = read_list(list) else {
            return Err((Code::MALFORMED_REQUEST, "the list names files that this device cannot save"));
        };
        let near = self.others.get(&from).is_some_and(|o| o.near);
        let most = if near { self.most_files.0 } else { self.most_files.1 };
        if u64::try_from(media.size).map_or(true, |size| size > most) {
            return Err((code::TOO_LARGE, "the files are larger than this device takes"));
        }
        self.events.push_back(Event::Offer { from, id: o.id, purpose: o.purpose, media: Arc::new(media) });
        Ok(())
    }

    /// The files of the offer `id` of `from` arrived here, or did not:
    /// [`Event::Offer`].
    pub fn arrived(&mut self, now: u64, from: DeviceId, id: Id, how: Arrived) -> Result<(), Error> {
        self.send(now, from, What::Arrived(id, how));
        self.drive(now)?;
        Ok(())
    }

    /// Asks `from` for `items` of what it offered. They go into `sink`, one
    /// after another.
    pub fn fetch(&mut self, now: u64, from: DeviceId, items: Vec<Item>, sink: Box<dyn Sink>) {
        self.fetches.push(Fetch::new(now, from, items, sink));
    }

    /// Whether such a thing is on its way.
    pub(in crate::bus) fn gets(&self, what: impl Fn(&Thing) -> bool) -> bool {
        self.getting.iter().any(|g| what(&g.thing))
    }

    /// The thing `thing` of `from`, which was `age` old, is done once all of it
    /// is here.
    pub(in crate::bus) fn get_all(
        &mut self,
        now: u64,
        from: DeviceId,
        request: Option<RequestHandle>,
        mut thing: Thing,
        age: u64,
    ) {
        let Some(o) = thing.lacks() else { return self.is_here(now, from, request, thing, age) };
        self.number = self.number.wrapping_add(1);
        let number = self.number;
        self.getting.push(Getting { number, from, request, thing, age, at: now });
        self.fetches.push(Fetch::here(now, from, o, number));
    }

    /// The content that the thing `number` lacked came, or did not.
    fn content_here(&mut self, now: u64, number: u64, content: Result<Zeroizing<Vec<u8>>, Error>) {
        let Some(at) = self.getting.iter().position(|g| g.number == number) else { return };
        let Getting { from, request, mut thing, age, at, .. } = self.getting.swap_remove(at);
        let age = age.saturating_add(now.saturating_sub(at));
        let content = content.and_then(|b| if thing.fill(&b) { Ok(b) } else { Err(Error::Damaged) });
        match content {
            Ok(b) if matches!(thing, Thing::Settings(..)) => self.settings_came(now, from, &b),
            Ok(b) if let Thing::GroupCopy(edition, _) = thing => self.group_copy_came(now, from, edition, &b),
            Ok(_) => self.get_all(now, from, request, thing, age),
            Err(e) => {
                self.node.log(&format!("a content that {from:?} named did not come: {e}"));
                let why = Outcome::Refused { word: String::new(), reason: e.details() };
                match (thing, request) {
                    (Thing::Do(_), Some(r)) => self.ended(now, r, &why),
                    (Thing::Settings(..) | Thing::GroupCopy(..), _) => self.host_again(now, from),
                    (_, Some(r)) => self.node.fail(now, r, Code::EXECUTION_FAILED, "a content of it did not come"),
                    (_, None) => {}
                }
            }
        }
    }

    /// The bytes from `at` on of a content that `from` may have.
    fn content_for(
        &mut self,
        now: u64,
        from: DeviceId,
        o: &Object,
        at: u64,
    ) -> Result<Zeroizing<Vec<u8>>, (Code, &'static str)> {
        let absent = |why| Err((code::ABSENT, why));
        let lent = |l: &&Lent| l.object == *o && l.to.is_none_or(|d| d == from) && l.until > now;
        let own = self.settings_as(o).or_else(|| self.copy_as(from, o));
        let here = own.or_else(|| self.lent.iter().find(lent).map(|l| l.bytes.as_slice()));
        if let Some(whole) = here {
            let rest = usize::try_from(at).ok().and_then(|at| whole.get(at..)).unwrap_or_default();
            return Ok(Zeroizing::new(rest.iter().take(READ).copied().collect()));
        }
        if let Some(offer) = self.offers.iter_mut().find(|f| f.to == from && f.files.contains_key(o)) {
            offer.until = now.saturating_add(OFFER_MS);
        } else if !self.of_release(o) {
            return absent("nothing with this hash was given to this device");
        }
        match self.contents.read(&o.sha256, at, READ) {
            Ok(Some(bytes)) => Ok(bytes),
            Ok(None) => absent("the file is gone or is another one now"),
            Err(e) => {
                self.problem(Error::Keep(e));
                Err((Code::EXECUTION_FAILED, "the file does not read"))
            }
        }
    }

    /// Another device asks for a content, or for the rest of one.
    pub(super) fn get(&mut self, now: u64, from: DeviceId, request: RequestHandle, g: &Get) {
        if let Some(old) = g.instead {
            self.givings.retain(|h| (h.to, h.transfer) != (from, old));
            self.node.cancel(now, from, old);
        }
        let Some(count) = Giving::count(g) else {
            return self.node.fail(now, request, code::ABSENT, "nothing of it is missing");
        };
        if self.givings.len() >= GIVING {
            return self.node.fail(now, request, Code::BUSY, "too many contents at once");
        }
        let at = Giving::begins(g);
        let rest = g.object.length.saturating_sub(at);
        let first = match self.content_for(now, from, &g.object, at) {
            Ok(first) if u64::try_from(first.len()).is_ok_and(|l| l >= rest.min(SHORT as u64)) => first,
            Ok(_) => return self.node.fail(now, request, code::ABSENT, "the file is another one now"),
            Err((code, why)) => return self.node.fail(now, request, code, why),
        };
        // What goes in the answer is there with it: nothing else would say so.
        let there = if rest <= SHORT as u64 { g.object.length } else { at };
        self.has(from, &g.object, there);
        if rest <= SHORT as u64 {
            return self.node.reply(now, request, &Given::Here(first).encode());
        }
        match self.node.open(now, from, count) {
            Ok(transfer) => {
                self.goes_on(now, from, &g.object);
                self.givings.push(Giving::new(now, from, g, transfer, first));
                self.node.reply(now, request, &Given::In(transfer).encode());
            }
            Err(e) => {
                let code = if e.may_pass() { Code::BUSY } else { Code::EXECUTION_FAILED };
                self.node.fail(now, request, code, &e.details());
            }
        }
    }

    /// `from` says how far a content came to it.
    pub(super) fn took(&mut self, now: u64, from: DeviceId, t: &Took) {
        let over = self.node.connection(&from);
        if let Some(g) = self.givings.iter_mut().find(|g| (g.to, g.transfer) == (from, t.transfer))
            && {
                g.goes_over(over);
                g.took(now, t)
            }
        {
            let (o, there) = (g.object, g.there());
            self.goes_on(now, from, &o);
            self.has(from, &o, there);
        }
    }

    /// Gives the bus the packets that may go. True when some went.
    fn give_due(&mut self, now: u64) -> Result<bool, Error> {
        let mut moved = false;
        for mut g in core::mem::take(&mut self.givings) {
            if g.until <= now {
                self.node.cancel(now, g.to, g.transfer);
                continue;
            }
            // While nothing may go, nothing is asked.
            let waits = g.next().is_some() && !self.node.is_settled(&g.to);
            g.goes_over(self.node.connection(&g.to));
            g.waits = waits.then(|| now.saturating_add(SETTLES_MS));
            if waits || self.give_some(now, &mut g, &mut moved)? {
                self.givings.push(g);
            }
        }
        if moved {
            self.node.send_on(now)?;
        }
        Ok(moved)
    }

    /// Some packets of `g`; false when it is over.
    fn give_some(&mut self, now: u64, g: &mut Giving, moved: &mut bool) -> Result<bool, Error> {
        for _ in 0..TOGETHER {
            let Some((packet, last)) = g.next() else { break };
            if g.bytes(packet).is_none() {
                let at = g.at(packet);
                match self.content_for(now, g.to, &g.object, at) {
                    Ok(bytes) => g.reads(at, bytes),
                    Err((_, why)) => self.node.log(&format!("a content for {:?} ends: {why}", g.to)),
                }
            }
            let Some(bytes) = g.bytes(packet) else {
                // The device asks again and hears why there is no more.
                self.node.cancel(now, g.to, g.transfer);
                return Ok(false);
            };
            *moved = true;
            if !self.node.give(now, g.to, (g.transfer, packet, last), bytes)? {
                return Ok(false);
            }
            if g.went(packet) {
                // It went because the device has all the others.
                self.has(g.to, &g.object, g.object.length);
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// A transfer of a content ended before its last packet.
    pub(super) fn content_over(&mut self, with: DeviceId, transfer: u32, mine: bool) {
        if mine {
            self.givings.retain(|g| (g.to, g.transfer) != (with, transfer));
        } else {
            self.fetches.iter_mut().filter(|f| f.from == with).for_each(|f| f.over(transfer));
        }
    }

    /// A packet of a content came.
    pub(super) fn data_came(&mut self, now: u64, d: Data) {
        let Some(at) = self.fetches.iter().position(|f| f.from == d.from && f.has(d.transfer)) else { return };
        let Some(f) = self.fetches.get_mut(at) else { return };
        if let Err(e) = f.came(now, d.transfer, d.packet, d.bytes) {
            self.fetch_over(now, at, Err(e));
        }
    }

    /// The answer to a question for a content came. True when it was one.
    pub(super) fn given_came(&mut self, now: u64, exchange: ExchangeId, answer: &Answer) -> bool {
        let Some(at) = self.fetches.iter().position(|f| f.waits(exchange)) else { return false };
        let Some(f) = self.fetches.get_mut(at) else { return false };
        let failed = match answer {
            Answer::Body(b) => match Given::decode(b).map_err(|_| Error::Damaged) {
                Ok(given) => match f.given(now, exchange, given) {
                    Ok(()) => return true,
                    Err(e) => e,
                },
                Err(e) => e,
            },
            Answer::Error { code: Code::BUSY, .. } => {
                f.later(now, Some(exchange));
                return true;
            }
            Answer::Error { code, reason } => {
                self.node.log(&format!("{:?} does not give a content: {code:?} {reason}", f.from));
                Error::Away
            }
            Answer::Version(_) | Answer::Nonsense => Error::Damaged,
        };
        self.fetch_over(now, at, Err(failed));
        true
    }

    fn fetch_over(&mut self, now: u64, at: usize, result: Result<(), Error>) {
        let mut f = self.fetches.swap_remove(at);
        f.stop();
        self.act(now, f.from, f.acts());
        if let Over::Here(number, content) = f.end(result) {
            self.content_here(now, number, content);
        }
    }

    fn act(&mut self, now: u64, with: DeviceId, acts: Vec<Act>) {
        for act in acts {
            match act {
                Act::Stop(x) => self.node.stop(now, x),
                Act::Discard(transfer) => self.node.discard(now, with, transfer),
                Act::Tell(took) => self.node.tell_took(now, with, &took),
            }
        }
    }

    /// Asks for the contents that are due and gives those the others asked for,
    /// and ends the offers nobody asks for any more. True when something changed.
    pub(super) fn files_due(&mut self, now: u64) -> Result<bool, Error> {
        let mut moved = self.give_due(now)?;
        while let Some(o) = self.offers.iter().find(|o| o.until <= now) {
            let (to, id) = (o.to, o.id);
            self.offer_over(to, id, Outcome::Unknown);
            moved = true;
        }
        self.lent.retain(|l| l.until > now);
        let roomy = self.roomy();
        let mut at = 0;
        while let Some(f) = self.fetches.get_mut(at) {
            let from = f.from;
            let way = |o: &super::Other| o.talks() && (o.near || roomy || !f.is_files());
            let near = self.waiting.is_none() && self.others.get(&from).is_some_and(way);
            let over = f.look(now, near);
            let acts = f.acts();
            moved |= !acts.is_empty();
            self.act(now, from, acts);
            if let Some(result) = over {
                self.fetch_over(now, at, result);
                moved = true;
                continue;
            }
            while let Some((item, get)) = self.fetches.get_mut(at).and_then(|f| f.wants(now)) {
                let request = Request::Get(get);
                let on = (request.protocol(), request.answer());
                let asked = self.node.ask(now, from, on, &request.encode(), Way::Now);
                let Some(f) = self.fetches.get_mut(at) else { break };
                match asked {
                    Ok((x, _)) => f.asked(now, item, x),
                    Err(e) if e.may_pass() => f.later(now, None),
                    Err(e @ Error::Protocols { .. }) => {
                        self.fetch_over(now, at, Err(e));
                        break;
                    }
                    Err(e) => return Err(e),
                }
                moved = true;
            }
            at = at.saturating_add(1);
        }
        Ok(moved)
    }

    /// Whether files come over the server of this device: only when it has no
    /// limit.
    pub(super) fn roomy(&self) -> bool {
        self.node.my_card().is_some_and(|c| c.packets >= u64::from(MESSAGE))
    }

    /// When [`Member::files_due`] has something to do.
    pub(super) fn files_next(&self) -> Option<u64> {
        let offers = self.offers.iter().map(|o| o.until);
        let givings = self.givings.iter().map(|g| g.waits.map_or(g.until, |at| at.min(g.until)));
        let lent = self.lent.iter().map(|l| l.until);
        self.fetches.iter().map(Fetch::due).chain(offers).chain(givings).chain(lent).min()
    }

    /// A text of a copy or a paste, lent to `to` when no message holds it.
    pub(super) fn long(&mut self, now: u64, to: Option<DeviceId>, text: &str, beside: usize) -> Option<Object> {
        let inside = text.len().saturating_add(beside) <= INSIDE;
        (!inside).then(|| self.lend(now, to, text.as_bytes(), OUTCOME_MS.saturating_mul(2)))
    }

    /// The answer that says only yes.
    pub(super) fn done(&mut self, now: u64, request: Option<RequestHandle>) {
        if let Some(r) = request {
            self.node.reply(now, r, &[]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_file_counts_for_more_than_it_is_long() {
        let [a, b] = [b"abcde".as_slice(), b"xyz"].map(object);
        let files = gather::map([(a, 0), (b, 0)]);
        let (id, to) = (Id([1; 16]), DeviceId([2; 32]));
        let mut o = Offered { id, to, files, done: 0, total: 8, then: None, until: 0, end: None };
        for (file, bytes, done) in [(a, 2, 2), (a, 1, 2), (a, 9, 5), (a, u64::MAX, 5), (b, 4, 8), (object(b"no"), 2, 8)]
        {
            o.has(&file, bytes);
            assert_eq!(o.done, done, "{bytes} of {}", file.length);
        }
    }
}
