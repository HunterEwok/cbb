// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The mailboxes: who may open and use one, what lies in it, and for how
//! long (docs/mailbox.md, "A mailbox"). Everything is decided under one
//! lock; the bytes go to the disk outside it, and a unit lies in the mailbox
//! once it has its number under it. A put, an erasing and a close of the same
//! mailbox therefore see it before or after each other, never in between.

use std::collections::{BTreeSet, HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cbb_core::error::Error;
use cbb_core::secret::ct_eq;

use crate::budget::{Source, Speed};
use crate::clock::{Clock, ms};
use crate::disk::{Disk, Meta};
use crate::fail::{Code, Fail, Result};
use crate::gate::{Gate, Held, What};
use crate::limits::{self, BOX_LIFE, PUT_LEAST, REQUEST_MAX, Tier, UNIT_LIFE};
use crate::live::{Given, Queue, SUPERSEDED};
use crate::{Log, lock};
use cbb_core::mailbox::names::{Name, Token, hash, owns, put_token_of};
use cbb_core::mailbox::unit::UNIT;

/// Who may open a mailbox here.
#[derive(Clone, Copy)]
pub enum Openers {
    /// Whoever shows the entry of the hub's group, of which this is the
    /// SHA-256.
    Group([u8; 32]),
    /// Whoever has a pass for a tier, or nothing where tier 0 is on.
    Anyone,
}

/// A speed of one mailbox, which all its requests share.
pub struct Meter {
    speed: Mutex<Speed>,
    set: limits::Speed,
}

impl Meter {
    /// Lets n bytes pass, and returns how long to wait before the next.
    pub fn pass(&self, n: u64, now: Duration) -> Duration {
        if self.set.rate == 0 {
            return Duration::ZERO;
        }
        lock(&self.speed).pass(n, self.set.rate, self.set.burst, now)
    }

    fn new(set: limits::Speed, now: Duration) -> Arc<Meter> {
        Arc::new(Meter { speed: Mutex::new(Speed::new(set.burst, now)), set })
    }
}

/// The speeds of a mailbox: of what lies there, and of what is passed on.
struct Meters {
    kept: Arc<Meter>,
    relay: Arc<Meter>,
}

impl Meters {
    fn new(t: &Tier, now: Duration) -> Meters {
        Meters { kept: Meter::new(t.kept, now), relay: Meter::new(t.relay, now) }
    }
}

/// A unit that waits for its owner.
struct Unit {
    number: u64,
    /// Where it stands on the disk.
    cell: u32,
    until: u64,
    /// The charge of the put that brought it, which ends with its last unit.
    _held: Arc<Held>,
}

struct Mailbox {
    /// Tells it from another of the same name, before and after a closing.
    generation: u64,
    put_hash: [u8; 32],
    tier: Tier,
    until: u64,
    /// In the order of their numbers, which is the one in which they came.
    units: VecDeque<Unit>,
    /// The number of the next one.
    next: u64,
    /// The bytes of the units, with those on their way in.
    used: u64,
    /// When something in it ends, or it does itself, at the earliest.
    due: u64,
    live: Option<(Arc<Queue>, Held)>,
    meters: Meters,
    held: Held,
}

struct State {
    openers: Openers,
    boxes: HashMap<Name, Mailbox>,
    /// The due of each mailbox.
    due: BTreeSet<(u64, Name)>,
    generation: u64,
    stopping: bool,
}

pub struct Boxes {
    state: Mutex<State>,
    disk: Disk,
    gate: Arc<Gate>,
    clock: Arc<dyn Clock>,
    /// The server's clock at the start, and the time since boot then.
    start: (u64, Duration),
    tiers: Vec<Tier>,
}

/// What opening and using mailboxes needs to know.
pub struct Settings {
    pub openers: Openers,
    /// The lowest first; a hub has one.
    pub tiers: Vec<Tier>,
}

/// What nobody finds any more: cells to be freed after the lock, and mailboxes
/// whose going has to last.
#[derive(Default)]
struct Gone {
    cells: Vec<u32>,
    boxes: Vec<Name>,
}

/// The number of a mailbox's first unit. It grows with the server's clock by
/// more than units can come, so that no number returns when the server starts
/// anew: who erases an old unit then erases no new one.
fn first_number(now: u64) -> u64 {
    now.saturating_mul(1 << 20)
}

impl Boxes {
    /// Reads which mailboxes the disk kept. They count in the total alone,
    /// until they are opened anew.
    pub fn open(
        disk: Disk,
        gate: Arc<Gate>,
        clock: Arc<dyn Clock>,
        set: Settings,
        log: &Log,
    ) -> cbb_core::error::Result<Boxes> {
        let (found, spoiled) = disk.load()?;
        if spoiled > 0 {
            log(&cbb_core::said!("mailbox: threw away {spoiled} files that were not whole"));
        }
        let boot = clock.boot();
        // The server's clock goes on from where the last one was, by the date;
        // if the date went back, as if there had been no stop.
        let now =
            match disk.saved_clock().map_err(|e| Error::with(cbb_core::en!("cannot read the server's clock"), e))? {
                Some((clock_ms, date)) => clock_ms.saturating_add(clock.wall_ms().saturating_sub(date)),
                None => 0,
            };
        let mut st =
            State { openers: set.openers, boxes: HashMap::new(), due: BTreeSet::new(), generation: 0, stopping: false };
        for (name, meta) in found {
            st.found(name, &meta, &set.tiers, &gate, (now, boot))?;
        }
        let b = Boxes { state: Mutex::new(st), disk, gate, clock, start: (now, boot), tiers: set.tiers };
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

    /// Takes this entry from now on, and no other.
    pub fn set_entry(&self, hash: [u8; 32]) {
        lock(&self.state).openers = Openers::Group(hash);
    }

    pub fn needs_entry(&self) -> bool {
        matches!(lock(&self.state).openers, Openers::Group(_))
    }

    pub fn tiers(&self) -> &[Tier] {
        &self.tiers
    }

    /// The tier that an opening gets. This is the one place that decides it:
    /// the number on a pass will come in here.
    fn tier_of(&self, openers: &Openers, entry: Option<&Token>) -> Result<Tier> {
        let (tier, code) = match openers {
            Openers::Group(h) => {
                let right = entry.is_some_and(|e| ct_eq(&hash(e), h));
                (self.tiers.first().filter(|_| right), Code::Entry)
            }
            Openers::Anyone => (self.tiers.iter().find(|t| t.number == 0), Code::Pass),
        };
        tier.copied().ok_or_else(|| Fail::new(code))
    }

    /// Opens the mailbox of an owner, or prolongs it.
    pub fn open_box(&self, name: &Name, secret: &Token, entry: Option<&Token>, source: Source) -> Result<Tier> {
        if !owns(secret, name) {
            return Err(Fail::new(Code::Refused));
        }
        loop {
            // An old one of the same name goes with its files first.
            self.expire_box(name)?;
            if let Some(tier) = self.try_open(name, secret, entry, source)? {
                return Ok(tier);
            }
        }
    }

    /// Opens the mailbox, unless it was opened or closed at the same moment:
    /// then the caller looks at it anew.
    fn try_open(&self, name: &Name, secret: &Token, entry: Option<&Token>, source: Source) -> Result<Option<Tier>> {
        let (tier, exists) = {
            let st = lock(&self.state);
            st.running()?;
            (self.tier_of(&st.openers, entry)?, st.boxes.contains_key(name))
        };
        let mut held = if exists { None } else { Some(self.gate.take(What::Boxes, source, 1)?) };
        let put_hash = hash(&put_token_of(secret));
        let until = self.now().saturating_add(BOX_LIFE * 1000);
        let meta = Meta { put_hash, tier: tier.number, until };
        let failed = |e| Fail::disk("cannot write a mailbox", e);
        let mut file = self.disk.write_meta(name, &meta).map_err(failed)?;
        {
            let mut guard = lock(&self.state);
            let st = &mut *guard;
            st.running()?;
            // The entry may have changed while the disk wrote.
            self.tier_of(&st.openers, entry)?;
            if exists != st.boxes.contains_key(name) {
                return Ok(None);
            }
            if let Some(b) = st.boxes.get_mut(name) {
                b.held.move_to(source)?;
                file.show().map_err(failed)?;
                b.until = until;
                if b.tier != tier {
                    b.meters = Meters::new(&tier, self.clock.boot());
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
                    units: VecDeque::new(),
                    next: first_number(self.now()),
                    used: 0,
                    due: until,
                    live: None,
                    meters: Meters::new(&tier, self.clock.boot()),
                    held,
                };
                st.boxes.insert(*name, b);
                st.due.insert((until, *name));
            }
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
        self.delete(gone)
    }

    /// Takes a mailbox out of sight, on the disk too.
    fn take_box(&self, st: &mut State, name: &Name, gone: &mut Gone) -> Result<()> {
        self.disk.remove_box(name).map_err(|e| Fail::disk("cannot close a mailbox", e))?;
        gone.boxes.push(*name);
        let Some(b) = st.boxes.remove(name) else { return Ok(()) };
        st.due.remove(&(b.due, *name));
        gone.cells.extend(b.units.iter().map(|u| u.cell));
        if let Some((q, _held)) = b.live {
            q.end(crate::live::CLOSED);
        }
        Ok(())
    }

    /// Frees the cells that nobody finds any more, and has the mailboxes stay
    /// gone.
    fn delete(&self, gone: Gone) -> Result<()> {
        let mut first = self.disk.free(gone.cells);
        for name in &gone.boxes {
            first = first.and(self.disk.settle(name));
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
        self.delete(gone)
    }

    /// Removes the mailboxes and the units whose time is over.
    pub fn expire(&self) -> Result<()> {
        loop {
            let mut gone = Gone::default();
            let mut failed = Ok(());
            let more = {
                let mut st = lock(&self.state);
                let now = self.now();
                let due: Vec<_> = st.due.iter().take_while(|d| d.0 <= now).take(256).copied().collect();
                for (_, name) in &due {
                    let Some(b) = st.boxes.get_mut(name) else { continue };
                    if b.until > now {
                        gone.cells.extend(b.expire(now));
                        let next = b.units.iter().map(|u| u.until).fold(b.until, u64::min);
                        st.look_at(name, next);
                    } else if let Err(f) = self.take_box(&mut st, name, &mut gone) {
                        // The disk refused: try again a minute later. It counts
                        // as closed all the while.
                        if let Some(b) = st.boxes.get_mut(name) {
                            b.put_hash = [0; 32];
                        }
                        st.look_at(name, now + 60_000);
                        failed = Err(f);
                    }
                }
                due.len() == 256
            };
            failed = failed.and(self.delete(gone));
            if !more || failed.is_err() {
                return failed;
            }
        }
    }

    /// Begins to keep `n` units for `life` seconds from this moment of the
    /// server's clock: checks the right, the number and the room, and charges
    /// them all.
    pub fn put(&self, name: &Name, token: &Token, n: u64, life: u64, source: Source, arrived: u64) -> Result<Put<'_>> {
        let bytes = n.saturating_mul(UNIT as u64);
        let (generation, meter) = {
            let mut st = lock(&self.state);
            st.running()?;
            let b = st.putter(name, token, self.now())?;
            if life > UNIT_LIFE {
                return Err(Fail::why(Code::Malformed, "a life over an hour"));
            }
            if bytes > b.tier.most() {
                return Err(self.beyond(|t| bytes <= t.most()));
            }
            if b.used + bytes > b.tier.room {
                return Err(Fail::new(Code::BoxFull).after(600));
            }
            b.used += bytes;
            (b.generation, b.meters.kept.clone())
        };
        // From here on the Put takes back what was counted.
        let until = arrived.saturating_add(life.saturating_mul(1000));
        let mut put = Put { boxes: self, name: *name, generation, meter, until, left: n, connected: false, held: None };
        put.held = Some(Arc::new(self.gate.take(What::Units, source, bytes.max(PUT_LEAST))?));
        Ok(put)
    }

    /// Names the lowest tier that allows what this one does not; if none
    /// does, it is too large for this server.
    fn beyond(&self, allows: impl Fn(&Tier) -> bool) -> Fail {
        match self.tiers.iter().find(|t| allows(t)) {
            Some(t) => Fail::tier(t.number),
            None => Fail::new(Code::TooLarge),
        }
    }

    /// Erases the units up to this number, which the owner has taken. Those that
    /// are not there are erased already.
    pub fn erase(&self, name: &Name, secret: &Token, upto: u64) -> Result<()> {
        let gone: Vec<Unit> = {
            let mut st = lock(&self.state);
            let b = st.owned(name, secret, self.now())?;
            let n = b.units.partition_point(|u| u.number <= upto);
            b.used -= (n * UNIT) as u64;
            b.units.drain(..n).collect()
        };
        self.disk.free(gone.iter().map(|u| u.cell)).map_err(|e| Fail::disk("cannot free the disk", e))
    }

    /// The first unit of a mailbox from one number to another, for its owner's
    /// connection: the bytes in memory are charged to the owner's source. An
    /// error comes with the number of the unit that cannot be read.
    pub fn give(&self, name: &Name, from: u64, to: u64, source: Source) -> Result<Given, (u64, Fail)> {
        let first = || {
            let (st, now) = (lock(&self.state), self.now());
            let b = st.boxes.get(name)?;
            let at = b.units.partition_point(|u| u.number < from);
            let u = b.units.range(at..).take_while(|u| u.number <= to).find(|u| u.until > now)?;
            Some((u.number, u.cell, b.meters.kept.clone()))
        };
        loop {
            let Some((number, cell, meter)) = first() else { return Ok(Given::Nothing) };
            let Ok(held) = self.gate.take(What::Waiting, source, UNIT as u64) else {
                return Ok(Given::Later(Duration::from_secs(1)));
            };
            let read = self.disk.read(cell);
            // While the unit lies there, its cell is no other's. If it went
            // meanwhile, these may be the bytes of another mailbox.
            if first().is_none_or(|again| again.0 != number) {
                continue;
            }
            let bytes = read.map_err(|e| (number, Fail::disk("cannot read a unit", e)))?;
            return Ok(Given::Unit(number, bytes, held, meter.pass(UNIT as u64, self.clock.boot())));
        }
    }

    /// The numbers of what lies in a mailbox.
    #[cfg(test)]
    pub fn lies(&self, name: &Name) -> Option<Vec<u64>> {
        let now = self.now();
        let st = lock(&self.state);
        let b = st.boxes.get(name).filter(|b| b.until > now)?;
        Some(b.units.iter().filter(|u| u.until > now).map(|u| u.number).collect())
    }

    /// Makes q the owner's connection; the one before it ends. What lies in
    /// the mailbox waits in q first, and what is put from now on behind it.
    pub fn attach(&self, name: &Name, secret: &Token, source: Source, q: &Arc<Queue>) -> Result<()> {
        let mut st = lock(&self.state);
        st.running()?;
        let now = self.now();
        let b = st.owned(name, secret, now)?;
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
        q.begin(b.units.back().map(|u| u.number));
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

    /// Checks whether units of `size` bytes may be passed on to the owner now.
    pub fn may_pass(&self, name: &Name, token: &Token, size: u64) -> Result<Arc<Meter>> {
        let mut st = lock(&self.state);
        st.running()?;
        let b = st.putter(name, token, self.now())?;
        if size > REQUEST_MAX {
            return Err(Fail::new(Code::TooLarge));
        }
        match &b.live {
            None => Err(Fail::new(Code::Away)),
            Some((q, _)) if q.is_full(size) => Err(Fail::new(Code::Busy).after(1)),
            Some(_) => Ok(b.meters.relay.clone()),
        }
    }

    /// Passes whole units on to the owner's connection, and keeps nothing of
    /// them.
    pub fn pass(&self, name: &Name, token: &Token, bytes: Vec<u8>, held: Held) -> Result<()> {
        let mut st = lock(&self.state);
        let b = st.putter(name, token, self.now())?;
        match &b.live {
            None => Err(Fail::new(Code::Away)),
            Some((q, _)) => q.pass(bytes, held),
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
        [What::Boxes, What::Units, What::Lives].map(|w| self.gate.held(w))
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

    /// Takes in a mailbox that the disk kept.
    fn found(
        &mut self,
        name: Name,
        meta: &Meta,
        tiers: &[Tier],
        gate: &Arc<Gate>,
        (now, boot): (u64, Duration),
    ) -> cbb_core::error::Result<()> {
        // A tier that the settings do not have any more is the lowest.
        let tier = tiers.iter().find(|t| t.number == meta.tier).or(tiers.first()).copied().unwrap_or(Tier::NO_PASS);
        self.generation += 1;
        let m = Mailbox {
            generation: self.generation,
            put_hash: meta.put_hash,
            tier,
            until: meta.until,
            units: VecDeque::new(),
            next: first_number(now),
            used: 0,
            due: meta.until,
            live: None,
            meters: Meters::new(&tier, boot),
            held: gate.take(What::Boxes, Source::Kept, 1).map_err(|f| Error::msg(f.details))?,
        };
        self.due.insert((m.due, name));
        self.boxes.insert(name, m);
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

    /// Looks at a mailbox at this moment, and no other.
    fn look_at(&mut self, name: &Name, due: u64) {
        if let Some(b) = self.boxes.get_mut(name) {
            self.due.remove(&(b.due, *name));
            b.due = due;
            self.due.insert((due, *name));
        }
    }
}

impl Mailbox {
    /// Takes out the units whose life is over, and returns their cells.
    fn expire(&mut self, now: u64) -> Vec<u32> {
        let mut cells = Vec::new();
        self.units.retain(|u| {
            if u.until <= now {
                cells.push(u.cell);
            }
            u.until > now
        });
        self.used -= (cells.len() * UNIT) as u64;
        cells
    }
}

/// A put whose units come one after another. Each lies in the mailbox as soon as
/// it is there. When the put goes before its end, what came of it stays: the
/// sender puts the whole again, and the owner's bus takes each packet once.
pub struct Put<'a> {
    boxes: &'a Boxes,
    name: Name,
    generation: u64,
    meter: Arc<Meter>,
    until: u64,
    /// The units that are still to come.
    left: u64,
    connected: bool,
    held: Option<Arc<Held>>,
}

impl Put<'_> {
    pub fn meter(&self) -> Arc<Meter> {
        self.meter.clone()
    }

    /// Lays the next unit in the mailbox, and on the way to a connected owner.
    pub fn unit(&mut self, unit: &[u8; UNIT]) -> Result<()> {
        let Some(held) = self.held.clone().filter(|_| self.left > 0) else {
            return Err(Fail::why(Code::Malformed, "more units than were said"));
        };
        let disk = &self.boxes.disk;
        let cell = disk.write(unit).map_err(|e| Fail::disk("cannot write a unit", e))?;
        let laid = self.lay(cell, held);
        if laid.is_err() {
            disk.free([cell]).map_err(|e| Fail::disk("cannot free the disk", e))?;
        }
        laid
    }

    fn lay(&mut self, cell: u32, held: Arc<Held>) -> Result<()> {
        let mut st = lock(&self.boxes.state);
        let now = self.boxes.now();
        let b = st.boxes.get_mut(&self.name).filter(|b| b.generation == self.generation && b.until > now);
        let b = b.ok_or_else(|| Fail::new(Code::Refused))?;
        if self.until <= now {
            return Err(Fail::new(Code::Over));
        }
        let number = b.next;
        b.next += 1;
        b.units.push_back(Unit { number, cell, until: self.until, _held: held });
        self.left -= 1;
        self.connected = b.live.is_some();
        if let Some((q, _)) = &b.live {
            q.kept(number);
        }
        if self.until < b.due {
            st.look_at(&self.name, self.until);
        }
        Ok(())
    }

    /// Whether the owner was connected when the last unit came.
    pub fn connected(&self) -> bool {
        self.connected
    }
}

impl Drop for Put<'_> {
    fn drop(&mut self) {
        if self.left > 0
            && let Some(b) = lock(&self.boxes.state).boxes.get_mut(&self.name)
            && b.generation == self.generation
        {
            b.used -= self.left * UNIT as u64;
        }
    }
}
