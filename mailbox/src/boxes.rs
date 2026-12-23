// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The mailboxes: who may open and use one, what lies in it, and for how
//! long (docs/mailbox.md, "A mailbox"). Everything is decided under one
//! lock; the bytes go to the disk outside it, and become visible under it in
//! one rename. A put, a get and a close of the same mailbox therefore see it
//! before or after each other, never in between.

use std::collections::{BTreeSet, HashMap};
use std::fs::File;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cbb_core::bytes::random_bytes;
use cbb_core::error::Error;
use cbb_core::secret::ct_eq;

use crate::budget::{Source, Speed};
use crate::clock::{Clock, ms};
use crate::disk::{Disk, Found, Item, Meta, Upload};
use crate::fail::{Code, Fail, Result};
use crate::gate::{Gate, Held, What};
use crate::limits::{BOX_LIFE, LIST_MAX, Room, Slot, Tier};
use crate::live::{Queue, SUPERSEDED};
use crate::places::Places;
use crate::{Log, lock};
use cbb_core::mailbox::names::{Id, Name, Tag, Token, hash, owns, put_token_of};
use cbb_core::mailbox::place::Entry;

/// Who may open a mailbox here.
#[derive(Clone, Copy)]
pub enum Openers {
    /// Whoever shows the entry of the hub's group, of which this is the
    /// SHA-256.
    Group([u8; 32]),
    /// Whoever has a pass for a tier, or nothing where tier 0 is on.
    Anyone,
}

/// An item as a list shows it.
pub type Listed = (Slot, Tag, Item);

/// What gives the right to open a mailbox.
#[derive(Clone, Copy)]
enum Right<'a> {
    /// The entry that the request shows.
    Shown(Option<&'a Token>),
    /// A place that was found to give it.
    Place,
}

/// The speed of one mailbox, which all its requests share.
pub struct Meter {
    speed: Mutex<Speed>,
    rate: u64,
    burst: u64,
}

impl Meter {
    /// Lets n bytes pass, and returns how long to wait before the next.
    pub fn pass(&self, n: u64, now: Duration) -> Duration {
        if self.rate == 0 {
            return Duration::ZERO;
        }
        lock(&self.speed).pass(n, self.rate, self.burst, now)
    }
}

struct Stored {
    item: Item,
    _held: Held,
}

/// What one sender has in one slot.
#[derive(Default)]
struct Shelf {
    stored: Option<Stored>,
    /// The puts under way: their order and what each counts for.
    pending: Vec<(u64, u64)>,
    /// The order of the newest put that was done: what arrived before it is
    /// older, also after its item was dropped.
    floor: u64,
}

impl Shelf {
    /// What it takes of the mailbox's room: a newer item counts in place of
    /// the older from the start of the put.
    fn charge(&self, slot: Slot) -> u64 {
        let stored = self.stored.as_ref().map_or(0, |s| Room::of(slot).charge(s.item.size));
        self.pending.iter().map(|p| p.1).fold(stored, u64::max)
    }
}

struct Mailbox {
    /// Tells it from another of the same name, before and after a closing.
    generation: u64,
    put_hash: [u8; 32],
    tier: Tier,
    until: u64,
    entries: HashMap<(Slot, Tag), Shelf>,
    /// What the entries count for, by room.
    used: [u64; 2],
    live: Option<(Arc<Queue>, Held)>,
    meter: Arc<Meter>,
    held: Held,
}

type Due = (u64, Name, Option<(Slot, Tag)>);

struct State {
    openers: Openers,
    boxes: HashMap<Name, Mailbox>,
    /// When each mailbox and each item ends.
    due: BTreeSet<Due>,
    order: u64,
    generation: u64,
    stopping: bool,
}

/// The arrival of a request's first line: its place in the order of all
/// requests, and the server's clock in milliseconds.
#[derive(Clone, Copy, Debug)]
pub struct Arrival {
    pub order: u64,
    pub at: u64,
}

pub struct Boxes {
    state: Mutex<State>,
    pub(crate) disk: Disk,
    pub(crate) gate: Arc<Gate>,
    pub(crate) places: Places,
    clock: Arc<dyn Clock>,
    /// The server's clock at the start, and the time since boot then.
    start: (u64, Duration),
    tiers: Vec<Tier>,
    others: u64,
    pub(crate) log: Log,
}

/// What opening and using mailboxes needs to know.
pub struct Settings {
    pub openers: Openers,
    /// The lowest first; a hub has one.
    pub tiers: Vec<Tier>,
    /// The room of one mailbox beside `copy`.
    pub others: u64,
    /// The largest copy of a group.
    pub group: u64,
}

fn meter(t: &Tier, now: Duration) -> Arc<Meter> {
    Arc::new(Meter { speed: Mutex::new(Speed::new(t.burst, now)), rate: t.rate, burst: t.burst })
}

/// Files that nobody finds any more, to be deleted after the lock.
#[derive(Default)]
struct Gone {
    items: Vec<(Name, Slot, Tag, Id)>,
    dirs: Vec<(Name, std::path::PathBuf)>,
}

impl Boxes {
    /// Reads what the disk kept. Its things count in the total alone, until
    /// they are opened or put anew.
    pub fn open(
        disk: Disk,
        gate: Arc<Gate>,
        clock: Arc<dyn Clock>,
        set: Settings,
        log: Log,
    ) -> cbb_core::error::Result<Boxes> {
        let (found, spoiled) = disk.load()?;
        let (places, more) = disk.load_places()?;
        let spoiled = spoiled + more;
        if spoiled > 0 {
            log(&cbb_core::said!("mailbox: threw away {spoiled} files that were not whole"));
        }
        let boot = clock.boot();
        // The server's clock goes on from where the last one was, by the date;
        // if the date went back, as if there had been no stop. It never
        // passes before what it already saw.
        let mut now =
            match disk.saved_clock().map_err(|e| Error::with(cbb_core::en!("cannot read the server's clock"), e))? {
                Some((clock_ms, date)) => clock_ms.saturating_add(clock.wall_ms().saturating_sub(date)),
                None => 0,
            };
        let items = || found.iter().flat_map(|b| &b.items);
        let copies = || places.iter().filter_map(|p| p.copy.as_ref());
        now = items().map(|(_, _, i)| i.arrived).chain(copies().map(|i| i.arrived)).fold(now, u64::max);
        let order = items().map(|(_, _, i)| i.order).chain(copies().map(|i| i.order)).max().unwrap_or(0);
        let places = Places::found(places, &gate, set.group).map_err(|f| Error::msg(f.details))?;
        let mut st = State {
            openers: set.openers,
            boxes: HashMap::new(),
            due: BTreeSet::new(),
            order,
            generation: 0,
            stopping: false,
        };
        let mut old = Vec::new();
        for b in found {
            st.found(b, &set.tiers, &gate, boot, &mut old)?;
        }
        let b = Boxes {
            state: Mutex::new(st),
            disk,
            gate,
            places,
            clock,
            start: (now, boot),
            tiers: set.tiers,
            others: set.others,
            log,
        };
        for (name, slot, tag, id) in old {
            let r = b.disk.remove(&name, slot, &tag, &id, false);
            r.map_err(|e| Error::with(cbb_core::en!("cannot remove an old item"), e))?;
        }
        b.save_clock().map_err(|f| Error::msg(f.details))?;
        Ok(b)
    }

    /// The server's clock, in milliseconds.
    pub fn now(&self) -> u64 {
        self.start.0.saturating_add(ms(self.clock.boot().saturating_sub(self.start.1)))
    }

    /// Lets another server have the folder.
    pub fn leave(&self) {
        self.disk.unlock();
    }

    pub fn save_clock(&self) -> Result<()> {
        self.disk.save_clock(self.now(), self.clock.wall_ms()).map_err(|e| Fail::disk("cannot write the clock", e))
    }

    /// Stamps a request whose first line has arrived.
    pub fn arrive(&self) -> Arrival {
        let mut st = lock(&self.state);
        st.order += 1;
        Arrival { order: st.order, at: self.now() }
    }

    /// Takes this entry from now on, and no other.
    pub fn set_entry(&self, hash: [u8; 32]) {
        lock(&self.state).openers = Openers::Group(hash);
    }

    pub fn needs_entry(&self) -> bool {
        matches!(lock(&self.state).openers, Openers::Group(_))
    }

    /// The largest copy of a group.
    pub fn group_max(&self) -> u64 {
        self.places.most
    }

    pub(crate) fn running(&self) -> Result<()> {
        lock(&self.state).running()
    }

    /// Whether what a new place shows is the present entry, where it needs
    /// one.
    pub(crate) fn checks_entry(&self, entry: Option<&Token>) -> Result<()> {
        match lock(&self.state).openers {
            Openers::Group(h) if !entry.is_some_and(|e| ct_eq(&hash(e), &h)) => Err(Fail::new(Code::Entry)),
            _ => Ok(()),
        }
    }

    pub(crate) fn is_open(&self, name: &Name) -> bool {
        lock(&self.state).boxes.get(name).is_some_and(|b| b.until > self.now())
    }

    pub fn tiers(&self) -> &[Tier] {
        &self.tiers
    }

    /// The tier that an opening gets. This is the one place that decides it:
    /// the number on a pass will come in here.
    fn tier_of(&self, openers: &Openers, right: Right<'_>) -> Result<Tier> {
        let (tier, code) = match openers {
            Openers::Group(h) => {
                let right = match right {
                    Right::Shown(entry) => entry.is_some_and(|e| ct_eq(&hash(e), h)),
                    Right::Place => true,
                };
                (self.tiers.first().filter(|_| right), Code::Entry)
            }
            Openers::Anyone => (self.tiers.iter().find(|t| t.number == 0), Code::Pass),
        };
        tier.copied().ok_or_else(|| Fail::new(code))
    }

    /// Opens the mailbox of an owner, or prolongs it.
    pub fn open_box(&self, name: &Name, secret: &Token, entry: Option<&Entry>, source: Source) -> Result<Tier> {
        if !owns(secret, name) {
            return Err(Fail::new(Code::Refused));
        }
        match entry {
            None => self.open_with(name, secret, Right::Shown(None), source),
            Some(Entry::Group(e)) => self.open_with(name, secret, Right::Shown(Some(e)), source),
            // Where nobody needs an entry, a place gives nothing more.
            Some(Entry::Place(..)) if !self.needs_entry() => self.open_with(name, secret, Right::Shown(None), source),
            Some(Entry::Place(p, t)) => self.opens(p, t, name, || self.open_with(name, secret, Right::Place, source)),
        }
    }

    fn open_with(&self, name: &Name, secret: &Token, right: Right<'_>, source: Source) -> Result<Tier> {
        loop {
            // An old one of the same name goes with its files first.
            self.expire_box(name)?;
            if let Some(tier) = self.try_open(name, secret, right, source)? {
                return Ok(tier);
            }
        }
    }

    /// Opens the mailbox, unless it was opened or closed at the same moment:
    /// then the caller looks at it anew.
    fn try_open(&self, name: &Name, secret: &Token, right: Right<'_>, source: Source) -> Result<Option<Tier>> {
        let (tier, exists) = {
            let st = lock(&self.state);
            st.running()?;
            (self.tier_of(&st.openers, right)?, st.boxes.contains_key(name))
        };
        let mut held = if exists { None } else { Some(self.gate.take(What::Boxes, source, 1)?) };
        let put_hash = hash(&put_token_of(secret));
        let until = self.now().saturating_add(BOX_LIFE * 1000);
        let meta = Meta { put_hash, tier: tier.number, until };
        let failed = |e| Fail::disk("cannot write a mailbox", e);
        let mut file = self.disk.write_meta(name, &meta, !exists).map_err(failed)?;
        {
            let mut guard = lock(&self.state);
            let st = &mut *guard;
            st.running()?;
            // The entry may have changed while the disk wrote.
            self.tier_of(&st.openers, right)?;
            if exists != st.boxes.contains_key(name) {
                return Ok(None);
            }
            if let Some(b) = st.boxes.get_mut(name) {
                b.held.move_to(source)?;
                file.show().map_err(failed)?;
                st.due.remove(&(b.until, *name, None));
                b.until = until;
                if b.tier != tier {
                    b.meter = meter(&tier, self.clock.boot());
                    b.tier = tier;
                }
            } else if let Some(held) = held.take() {
                file.show().map_err(failed)?;
                st.generation += 1;
                let b = Mailbox {
                    generation: st.generation,
                    put_hash,
                    tier,
                    until,
                    entries: HashMap::new(),
                    used: [0; 2],
                    live: None,
                    meter: meter(&tier, self.clock.boot()),
                    held,
                };
                st.boxes.insert(*name, b);
            }
            st.due.insert((until, *name, None));
        }
        file.keep().map_err(failed)?;
        Ok(Some(tier))
    }

    /// Closes the mailbox with everything in it.
    pub fn close_box(&self, name: &Name, secret: &Token) -> Result<()> {
        let mut gone = Gone::default();
        {
            let mut st = lock(&self.state);
            st.owned(name, secret, self.now())?;
            self.take_box(&mut st, name, &mut gone)?;
        }
        self.delete(gone, true)
    }

    /// Takes a mailbox out of sight, on the disk too.
    fn take_box(&self, st: &mut State, name: &Name, gone: &mut Gone) -> Result<()> {
        let hidden = self.disk.hide_box(name).map_err(|e| Fail::disk("cannot close a mailbox", e))?;
        gone.dirs.push((*name, hidden));
        let Some(b) = st.boxes.remove(name) else { return Ok(()) };
        st.due.remove(&(b.until, *name, None));
        for ((slot, tag), e) in b.entries {
            let Some(s) = e.stored else { continue };
            st.due.remove(&(s.item.until, *name, Some((slot, tag))));
            if slot == Slot::Copy {
                gone.items.push((*name, slot, tag, s.item.id));
            }
        }
        if let Some((q, _held)) = b.live {
            q.end(crate::live::CLOSED);
        }
        Ok(())
    }

    /// Deletes files that nobody finds any more. One that stays is no harm:
    /// it goes at the next start, or is over.
    fn delete(&self, gone: Gone, holds: bool) -> Result<()> {
        let mut first = Ok(());
        for (name, slot, tag, id) in &gone.items {
            first = first.and(self.disk.remove(name, *slot, tag, id, holds));
        }
        for (name, hidden) in &gone.dirs {
            first = first.and(self.disk.throw(name, hidden));
        }
        first.map_err(|e| Fail::disk("cannot delete a file", e))
    }

    fn expire_box(&self, name: &Name) -> Result<()> {
        let mut gone = Gone::default();
        {
            let mut st = lock(&self.state);
            if st.boxes.get(name).is_some_and(|b| b.until <= self.now()) {
                self.take_box(&mut st, name, &mut gone)?;
            }
        }
        self.delete(gone, false)
    }

    /// Removes the mailboxes and the items whose time is over.
    pub fn expire(&self) -> Result<()> {
        loop {
            let mut gone = Gone::default();
            let mut failed = Ok(());
            let more = {
                let mut st = lock(&self.state);
                let now = self.now();
                let due: Vec<Due> = st.due.iter().take_while(|d| d.0 <= now).take(256).copied().collect();
                for (until, name, item) in &due {
                    match item {
                        // The disk refused before: try again a minute later.
                        None => {
                            if let Err(f) = self.take_box(&mut st, name, &mut gone) {
                                st.postpone(name, *until, now + 60_000);
                                failed = Err(f);
                            }
                        }
                        Some(key) => {
                            st.due.remove(&(*until, *name, Some(*key)));
                            if let Some(s) = st.boxes.get_mut(name).and_then(|b| b.drop_item(key)) {
                                gone.items.push((*name, key.0, key.1, s.item.id));
                            }
                        }
                    }
                }
                due.len() == 256
            };
            failed = failed.and(self.delete(gone, false));
            if !more || failed.is_err() {
                return failed;
            }
        }
    }

    /// Begins to keep an item: checks the right, the size and the room, and
    /// charges it.
    pub fn put(&self, name: &Name, token: &Token, wish: Wish, source: Source, arrived: Arrival) -> Result<Put<'_>> {
        let Wish { slot, tag, size, life } = wish;
        let charge = Room::of(slot).charge(size);
        let (generation, meter) = {
            let mut st = lock(&self.state);
            st.running()?;
            let b = st.putter(name, token, self.now())?;
            self.fits(b, slot, size, life)?;
            let e = b.entries.entry((slot, tag)).or_default();
            let before = e.charge(slot);
            e.pending.push((arrived.order, charge));
            let after = e.charge(slot);
            let room = Room::of(slot) as usize;
            let most = if slot == Slot::Copy { b.tier.room } else { self.others };
            b.used[room] = b.used[room] - before + after;
            let full = b.used[room] > most;
            let r = (b.generation, b.meter.clone());
            if full {
                b.settle(&(slot, tag), arrived.order);
                return Err(Fail::new(Code::BoxFull).after(600));
            }
            r
        };
        // From here on the Put takes back what was counted.
        let item = Item {
            id: Id(random_bytes()),
            order: arrived.order,
            arrived: arrived.at,
            until: arrived.at.saturating_add(life.saturating_mul(1000)),
            size,
        };
        let mut put = Put { boxes: self, name: *name, slot, tag, item, generation, meter, file: None, held: None };
        put.held = Some(self.gate.take(Room::of(slot).into(), source, charge)?);
        put.file = Some(self.disk.begin(slot, &item).map_err(|e| Fail::disk("cannot write an item", e))?);
        Ok(put)
    }

    fn fits(&self, b: &Mailbox, slot: Slot, size: u64, life: u64) -> Result<()> {
        let (most, longest) = slot.bounds(&b.tier);
        if size <= most && life <= longest {
            return Ok(());
        }
        let long = if life > longest { Code::Malformed } else { Code::TooLarge };
        Err(self.beyond(slot == Slot::Copy, |t| size <= t.item && life <= t.life, long))
    }

    /// Names the lowest tier that allows what this one does not; if none
    /// does, it is refused with code.
    fn beyond(&self, by_tier: bool, allows: impl Fn(&Tier) -> bool, code: Code) -> Fail {
        match self.tiers.iter().find(|t| by_tier && allows(t)) {
            Some(t) => Fail::tier(t.number),
            None => Fail::new(code),
        }
    }

    /// What is kept, the item put last first: as many as a list holds, and
    /// whether there are more.
    pub fn list(&self, name: &Name, secret: &Token) -> Result<(Vec<Listed>, bool)> {
        let mut st = lock(&self.state);
        let now = self.now();
        let b = st.owned(name, secret, now)?;
        let mut all: Vec<_> = b
            .entries
            .iter()
            .filter_map(|((slot, tag), e)| e.stored.as_ref().map(|s| (*slot, *tag, s.item)))
            .filter(|(_, _, i)| i.until > now)
            .collect();
        all.sort_unstable_by_key(|(_, _, i)| std::cmp::Reverse(i.order));
        let more = all.len() > LIST_MAX;
        all.truncate(LIST_MAX);
        Ok((all, more))
    }

    /// One item, without its bytes.
    pub fn item(&self, name: &Name, secret: &Token, slot: Slot, tag: &Tag) -> Result<(Item, Arc<Meter>)> {
        let mut st = lock(&self.state);
        let now = self.now();
        let b = st.owned(name, secret, now)?;
        Ok((b.stored(slot, tag, now)?, b.meter.clone()))
    }

    /// The bytes of an item from `from` on. It is still the item that the
    /// caller saw, or item/none: every item has a file of its own.
    pub fn read(&self, name: &Name, slot: Slot, tag: &Tag, id: &Id, from: u64) -> Result<File> {
        self.disk.read(name, slot, tag, id, from).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => Fail::new(Code::NoItem),
            _ => Fail::disk("cannot read an item", e),
        })
    }

    /// Drops the item with this ID, and no newer one.
    pub fn drop_item(&self, name: &Name, secret: &Token, slot: Slot, tag: &Tag, id: &Id) -> Result<()> {
        {
            let mut st = lock(&self.state);
            let now = self.now();
            let b = st.owned(name, secret, now)?;
            let item = b.stored(slot, tag, now)?;
            if item.id != *id {
                return Err(Fail::new(Code::Changed));
            }
            b.drop_item(&(slot, *tag));
            st.due.remove(&(item.until, *name, Some((slot, *tag))));
        }
        self.disk.remove(name, slot, tag, id, true).map_err(|e| Fail::disk("cannot delete an item", e))
    }

    /// Makes q the owner's connection; the one before it ends.
    pub fn attach(&self, name: &Name, secret: &Token, source: Source, q: &Arc<Queue>) -> Result<()> {
        let mut st = lock(&self.state);
        st.running()?;
        let b = st.owned(name, secret, self.now())?;
        let held = match b.live.take() {
            None => self.gate.take(What::Lives, source, 1)?,
            Some((old, mut held)) => {
                if let Err(f) = held.move_to(source) {
                    b.live = Some((old, held));
                    return Err(f);
                }
                old.end(SUPERSEDED);
                held
            }
        };
        b.live = Some((q.clone(), held));
        Ok(())
    }

    /// Forgets the owner's connection, unless a newer one took its place.
    pub fn detach(&self, name: &Name, q: &Arc<Queue>) {
        if let Some(b) = lock(&self.state).boxes.get_mut(name)
            && b.live.as_ref().is_some_and(|(l, _)| Arc::ptr_eq(l, q))
        {
            b.live = None;
        }
    }

    /// Checks whether a message of size bytes may pass to the owner now.
    pub fn may_send(&self, name: &Name, token: &Token, size: u64) -> Result<Arc<Meter>> {
        let mut st = lock(&self.state);
        st.running()?;
        let b = st.putter(name, token, self.now())?;
        if size > b.tier.message {
            return Err(self.beyond(true, |t| size <= t.message, Code::TooLarge));
        }
        match &b.live {
            None => Err(Fail::new(Code::Away)),
            Some((q, _)) if q.is_full(size) => Err(Fail::new(Code::Busy).after(1)),
            Some(_) => Ok(b.meter.clone()),
        }
    }

    /// Puts the message on the owner's connection.
    pub fn send(&self, name: &Name, token: &Token, message: Vec<u8>, held: Held) -> Result<()> {
        let mut st = lock(&self.state);
        let b = st.putter(name, token, self.now())?;
        match &b.live {
            None => Err(Fail::new(Code::Away)),
            Some((q, _)) => q.push(message, held),
        }
    }

    /// Takes nothing new from now on and ends the live connections.
    pub fn stop(&self) {
        let mut st = lock(&self.state);
        st.stopping = true;
        for b in st.boxes.values_mut() {
            if let Some((q, _)) = b.live.take() {
                q.end(crate::live::STOPPING);
            }
        }
    }

    /// The mailboxes, the bytes on the disk and the live connections.
    pub fn counts(&self) -> [u64; 3] {
        let g = &self.gate;
        let bytes = [What::Copies, What::Others, What::Groups].map(|w| g.held(w)).iter().sum();
        [g.held(What::Boxes), bytes, g.held(What::Lives)]
    }

    #[cfg(test)]
    pub fn disk(&self) -> &Disk {
        &self.disk
    }
}

impl State {
    fn running(&self) -> Result<()> {
        if self.stopping { Err(Fail::new(Code::Stopping).after(5)) } else { Ok(()) }
    }

    /// Takes in what the disk kept of a mailbox; an item that a stop left
    /// beside its newer one goes to old.
    fn found(
        &mut self,
        b: Found,
        tiers: &[Tier],
        gate: &Arc<Gate>,
        boot: Duration,
        old: &mut Vec<(Name, Slot, Tag, Id)>,
    ) -> cbb_core::error::Result<()> {
        let take = |what, n| gate.take(what, Source::Kept, n).map_err(|f| Error::msg(f.details));
        // A tier that the settings do not have any more is the lowest.
        let tier = tiers.iter().find(|t| t.number == b.meta.tier).or(tiers.first()).copied().unwrap_or(Tier::NO_PASS);
        self.generation += 1;
        let mut m = Mailbox {
            generation: self.generation,
            put_hash: b.meta.put_hash,
            tier,
            until: b.meta.until,
            entries: HashMap::new(),
            used: [0; 2],
            live: None,
            meter: meter(&tier, boot),
            held: take(What::Boxes, 1)?,
        };
        let mut items = b.items;
        items.sort_unstable_by_key(|(_, _, i)| i.order);
        for (slot, tag, item) in items {
            let e = m.entries.entry((slot, tag)).or_default();
            let charge = Room::of(slot).charge(item.size);
            m.used[Room::of(slot) as usize] += charge;
            let stored = Stored { item, _held: take(Room::of(slot).into(), charge)? };
            if let Some(o) = e.stored.replace(stored) {
                m.used[Room::of(slot) as usize] -= Room::of(slot).charge(o.item.size);
                self.due.remove(&(o.item.until, b.name, Some((slot, tag))));
                old.push((b.name, slot, tag, o.item.id));
            }
            e.floor = item.order;
            self.due.insert((item.until, b.name, Some((slot, tag))));
        }
        self.due.insert((m.until, b.name, None));
        self.boxes.insert(b.name, m);
        Ok(())
    }

    /// The open mailbox of a proven owner.
    fn owned(&mut self, name: &Name, secret: &Token, now: u64) -> Result<&mut Mailbox> {
        if !owns(secret, name) {
            return Err(Fail::new(Code::Refused));
        }
        self.boxes.get_mut(name).filter(|b| b.until > now).ok_or_else(|| Fail::new(Code::Closed))
    }

    /// The open mailbox of a proven putter; everybody else learns nothing.
    fn putter(&mut self, name: &Name, token: &Token, now: u64) -> Result<&mut Mailbox> {
        let shown = hash(token);
        let open = self.boxes.get_mut(name).filter(|b| b.until > now);
        open.filter(|b| ct_eq(&b.put_hash, &shown)).ok_or_else(|| Fail::new(Code::Refused))
    }

    /// Looks at a mailbox again later that could not go now.
    fn postpone(&mut self, name: &Name, from: u64, to: u64) {
        self.due.remove(&(from, *name, None));
        if let Some(b) = self.boxes.get_mut(name) {
            // It counts as closed all the while.
            b.put_hash = [0; 32];
            self.due.insert((to, *name, None));
        }
    }
}

impl Mailbox {
    /// Takes the item of key out, and its count with it.
    fn drop_item(&mut self, key: &(Slot, Tag)) -> Option<Stored> {
        let e = self.entries.get_mut(key)?;
        let before = e.charge(key.0);
        let s = e.stored.take();
        let after = e.charge(key.0);
        self.recount(key, before, after);
        s
    }

    /// Ends the put of this order.
    fn settle(&mut self, key: &(Slot, Tag), order: u64) {
        let Some(e) = self.entries.get_mut(key) else { return };
        let before = e.charge(key.0);
        e.pending.retain(|p| p.0 != order);
        let after = e.charge(key.0);
        self.recount(key, before, after);
    }

    fn recount(&mut self, key: &(Slot, Tag), before: u64, after: u64) {
        let used = &mut self.used[Room::of(key.0) as usize];
        *used = *used - before + after;
        if self.entries.get(key).is_some_and(|e| e.stored.is_none() && e.pending.is_empty()) {
            self.entries.remove(key);
        }
    }

    fn stored(&self, slot: Slot, tag: &Tag, now: u64) -> Result<Item> {
        let s = self.entries.get(&(slot, *tag)).and_then(|e| e.stored.as_ref());
        s.map(|s| s.item).filter(|i| i.until > now).ok_or_else(|| Fail::new(Code::NoItem))
    }
}

/// What a put brings: the size in bytes and the life in seconds.
pub struct Wish {
    pub slot: Slot,
    pub tag: Tag,
    pub size: u64,
    pub life: u64,
}

/// An item on its way in. Until it is done nobody sees it, and if it goes
/// before, nothing of it stays.
pub struct Put<'a> {
    boxes: &'a Boxes,
    name: Name,
    slot: Slot,
    tag: Tag,
    item: Item,
    generation: u64,
    meter: Arc<Meter>,
    file: Option<Upload<'a>>,
    held: Option<Held>,
}

impl Put<'_> {
    pub fn meter(&self) -> Arc<Meter> {
        self.meter.clone()
    }

    pub fn write(&mut self, b: &[u8]) -> Result<()> {
        let file = self.file.as_mut().ok_or_else(|| Fail::new(Code::Broken))?;
        file.write(b).map_err(|e| Fail::disk("cannot write an item", e))
    }

    /// Makes it the item of its tag and slot. It returns its ID, and whether
    /// the owner is connected.
    pub fn done(mut self) -> Result<(Id, bool)> {
        let failed = |e| Fail::disk("cannot write an item", e);
        let (Some(mut file), Some(held)) = (self.file.take(), self.held.take()) else {
            return Err(Fail::new(Code::Broken));
        };
        file.sync().map_err(failed)?;
        let (key, item, name) = ((self.slot, self.tag), self.item, self.name);
        let old;
        let connected;
        {
            let mut guard = lock(&self.boxes.state);
            let st = &mut *guard;
            let now = self.boxes.now();
            let b = st.boxes.get_mut(&name).filter(|b| b.generation == self.generation && b.until > now);
            let b = b.ok_or_else(|| Fail::new(Code::Refused))?;
            let e = b.entries.entry(key).or_default();
            if e.floor > item.order {
                return Err(Fail::new(Code::Older));
            }
            if item.until <= now {
                return Err(Fail::new(Code::Over));
            }
            file.show(&name, &self.tag, &item.id).map_err(failed)?;
            // The put still counts until it is settled, below.
            let before = e.charge(key.0);
            old = e.stored.replace(Stored { item, _held: held });
            e.floor = item.order;
            let after = e.charge(key.0);
            b.recount(&key, before, after);
            if let Some(o) = &old {
                st.due.remove(&(o.item.until, name, Some(key)));
            }
            st.due.insert((item.until, name, Some(key)));
            connected = b.live.is_some();
            if let Some((q, _)) = &b.live {
                q.kept();
            }
        }
        file.keep(&name).map_err(failed)?;
        if let Some(o) = old
            && let Err(e) = self.boxes.disk.remove(&name, self.slot, &self.tag, &o.item.id, false)
        {
            // The newer item is there: the older one goes at the next start.
            let log = &self.boxes.log;
            log(&cbb_core::said!("mailbox: cannot delete an item that a newer one replaced: {e}"));
        }
        Ok((item.id, connected))
    }
}

impl Drop for Put<'_> {
    fn drop(&mut self) {
        if let Some(b) = lock(&self.boxes.state).boxes.get_mut(&self.name)
            && b.generation == self.generation
        {
            b.settle(&(self.slot, self.tag), self.item.order);
        }
    }
}
