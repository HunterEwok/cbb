// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The places that hold the copies of groups (docs/mailbox.md, "The copy of
//! the group"): who may change one, what makes the next, and which mailbox
//! one opens.
//!
//! A change reads the place's state from the disk, writes it anew and only
//! then becomes known here. Meanwhile nobody else changes the place
//! ([`Hold`]), and the lock is free for the others.

use std::collections::{BTreeSet, HashMap};
use std::fs::File;
use std::sync::{Arc, Condvar, Mutex, PoisonError};

use cbb_core::bytes::random_bytes;
use cbb_core::mailbox::names::{Id, Name, Place, Token, hash};
use cbb_core::mailbox::place::{Entry, Note};
use cbb_core::secret::ct_eq;

use crate::boxes::{Arrival, Boxes};
use crate::budget::Source;
use crate::disk::places::{Found, State};
use crate::disk::{Item, Upload};
use crate::fail::{Code, Fail, Result};
use crate::gate::{Gate, Held, What};
use crate::http::Replaces;
use crate::limits::{DAY, NOTE_MAX, PLACE_CHARGE, PLACE_LIFE};
use crate::lock;

/// How often places whose time is over are looked for, in milliseconds.
const SWEEP: u64 = 3600 * 1000;

/// What the memory knows of a place; the disk has the rest.
struct Known {
    put: [u8; 32],
    mover: [u8; 32],
    until: u64,
    copy: Option<(Item, Held)>,
    began: Option<Id>,
    used: Option<Id>,
    closed: bool,
    opened: Option<Name>,
    _held: [Held; 2],
}

#[derive(Default)]
struct All {
    known: HashMap<Place, Known>,
    /// Those that somebody changes now.
    busy: BTreeSet<Place>,
    /// When the next sweep is due.
    sweep: u64,
}

/// The places of a server.
pub struct Places {
    all: Mutex<All>,
    free: Condvar,
    /// The largest copy.
    pub most: u64,
}

/// Places that nobody else changes until this goes.
struct Hold<'a> {
    places: &'a Places,
    held: Vec<Place>,
}

impl Drop for Hold<'_> {
    fn drop(&mut self) {
        let mut all = lock(&self.places.all);
        for p in &self.held {
            all.busy.remove(p);
        }
        drop(all);
        self.places.free.notify_all();
    }
}

impl Places {
    /// Takes in what the disk kept. A place that made another before a stop
    /// is closed, whatever its own state says.
    pub fn found(found: Vec<Found>, gate: &Arc<Gate>, most: u64) -> Result<Places> {
        let closed: BTreeSet<Place> = found.iter().filter_map(|f| f.state.from).collect();
        let mut all = All::default();
        for f in found {
            let take = |what, n| gate.take(what, Source::Kept, n);
            let copy = f.copy.map(|i| Ok((i, take(What::Groups, i.size)?))).transpose()?;
            let held = [take(What::Places, 1)?, take(What::Groups, PLACE_CHARGE)?];
            let mut k = Known::of(&f.state, copy, held);
            k.closed |= closed.contains(&f.place);
            all.known.insert(f.place, k);
        }
        Ok(Places { all: Mutex::new(all), free: Condvar::new(), most })
    }

    /// Waits until nobody else changes these.
    fn hold(&self, mut held: Vec<Place>) -> Hold<'_> {
        held.dedup();
        let all = lock(&self.all);
        let taken = |all: &mut All| held.iter().any(|p| all.busy.contains(p));
        let mut all = self.free.wait_while(all, taken).unwrap_or_else(PoisonError::into_inner);
        all.busy.extend(held.iter().copied());
        drop(all);
        Hold { places: self, held }
    }
}

impl Known {
    fn of(s: &State, copy: Option<(Item, Held)>, held: [Held; 2]) -> Known {
        Known {
            put: s.put,
            mover: s.mover,
            until: s.until,
            copy,
            began: s.began.as_ref().map(|n| n.0),
            used: s.used.as_ref().map(|n| n.0),
            closed: s.closed,
            opened: s.opened,
            _held: held,
        }
    }

    /// Whether it still gives rights.
    fn open(&self) -> bool {
        !self.closed && self.used.is_none()
    }
}

/// The part of a place that a request changes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Copy,
    Note(Note),
}

/// What a change of a place shows.
pub struct Shown {
    pub token: Token,
    /// The SHA-256 of the other token, for a new place.
    pub other: Option<[u8; 32]>,
    pub entry: Option<Entry>,
    pub replaces: Replaces,
}

/// Which place a change finds.
enum Finds {
    Old,
    /// None yet; and the place that it follows, if one stood in for the
    /// entry.
    New(Option<Place>),
}

/// A copy on its way in; if it goes before it is done, nothing of it stays.
pub struct CopyPut<'a> {
    boxes: &'a Boxes,
    place: Place,
    shown: Shown,
    source: Source,
    item: Item,
    file: Upload<'a>,
    held: Held,
}

/// A place as a *get* finds it.
pub struct Given {
    pub state: State,
    pub copy: Option<(Item, File)>,
    /// How long the copy lay, in milliseconds.
    pub lay: u64,
}

fn failed(e: std::io::Error) -> Fail {
    Fail::disk("cannot write a place", e)
}

impl Boxes {
    /// The known place, unless its time is over.
    fn place<T>(&self, p: &Place, f: impl FnOnce(&mut Known) -> T) -> Option<T> {
        let now = self.now();
        lock(&self.places.all).known.get_mut(p).filter(|k| k.until > now).map(f)
    }

    /// Checks a change: the token, whether the place is closed, what it
    /// replaces, and for a new place the entry.
    fn finds(&self, p: &Place, part: Part, s: &Shown) -> Result<Finds> {
        self.running()?;
        if part != Part::Copy && s.replaces == Replaces::Any {
            return Err(Fail::why(Code::Malformed, "a note without If-Match or If-None-Match"));
        }
        let shown = hash(&s.token);
        let old = self.place(p, |k| {
            let right = if part == Part::Copy { &k.put } else { &k.mover };
            if !ct_eq(right, &shown) {
                return Err(Fail::new(Code::Refused));
            }
            if !k.open() && part != Part::Note(Note::Used) {
                return Err(Fail::new(Code::GroupUsed));
            }
            let there = match part {
                Part::Copy => k.copy.as_ref().map(|c| c.0.id),
                Part::Note(Note::Began) => k.began,
                Part::Note(Note::Used) => k.used,
            };
            let fits = match s.replaces {
                Replaces::Any => true,
                Replaces::None => there.is_none(),
                Replaces::One(id) => there == Some(id),
            };
            if fits { Ok(()) } else { Err(Fail::new(Code::GroupChanged)) }
        });
        if let Some(r) = old {
            return r.map(|()| Finds::Old);
        }
        if let Replaces::One(_) = s.replaces {
            return Err(Fail::new(Code::NoGroup));
        }
        if s.other.is_none() {
            return Err(Fail::why(Code::Malformed, "a new place without CBB-Other"));
        }
        let from = match &s.entry {
            Some(Entry::Place(old, token)) => {
                let shown = hash(token);
                let right = self.place(old, |k| k.open() && ct_eq(&k.mover, &shown));
                if part != Part::Copy || old == p || right != Some(true) {
                    return Err(Fail::new(Code::Entry));
                }
                Some(*old)
            }
            Some(Entry::Group(e)) => self.checks_entry(Some(e)).map(|()| None)?,
            None => self.checks_entry(None).map(|()| None)?,
        };
        Ok(Finds::New(from))
    }

    /// The whole state of a known place, from the disk.
    fn state_of(&self, p: &Place) -> Result<State> {
        let mut state = self.disk.read_state(p).map_err(|e| Fail::disk("cannot read a place", e))?;
        // A stop can leave a closed place whose own state does not say so.
        state.closed |= self.place(p, |k| k.closed) == Some(true);
        Ok(state)
    }

    fn life(&self) -> u64 {
        self.now().saturating_add(PLACE_LIFE * 1000)
    }

    /// Begins to take a copy: checks the right, the size and the room.
    pub fn put_copy(&self, p: &Place, s: Shown, size: u64, source: Source, arrived: Arrival) -> Result<CopyPut<'_>> {
        self.finds(p, Part::Copy, &s)?;
        if size > self.places.most {
            return Err(Fail::new(Code::TooLarge));
        }
        let held = self.gate.take(What::Groups, source, size)?;
        // Its own life has no end: it goes with the place.
        let item = Item { id: Id(random_bytes()), order: arrived.order, arrived: arrived.at, until: u64::MAX, size };
        let file = self.disk.begin_copy(&item).map_err(failed)?;
        Ok(CopyPut { boxes: self, place: *p, shown: s, source, item, file, held })
    }

    /// Writes a change of a place, and then makes it known. `copy` is a new
    /// one with its file and its charge.
    fn change(
        &self,
        p: &Place,
        finds: &Finds,
        source: Source,
        shown: Option<([u8; 32], [u8; 32])>,
        copy: Option<(Item, &mut Upload<'_>, Held)>,
        f: impl FnOnce(&mut State),
    ) -> Result<()> {
        let mut state = match finds {
            Finds::Old => self.state_of(p)?,
            Finds::New(from) => {
                let (put, mover) = shown.ok_or_else(|| Fail::new(Code::Broken))?;
                State { put, mover, from: *from, ..State::default() }
            }
        };
        let new = matches!(finds, Finds::New(_));
        let held = match new {
            true => {
                Some([self.gate.take(What::Places, source, 1)?, self.gate.take(What::Groups, source, PLACE_CHARGE)?])
            }
            false => None,
        };
        state.until = self.life();
        if let Some((i, _, _)) = &copy {
            state.copy = Some(i.id);
        }
        f(&mut state);
        let (file, copy) = copy.map_or((None, None), |(i, f, h)| (Some(f), Some((i, h))));
        self.disk.write_place(p, &state, file, new).map_err(failed)?;
        let old = {
            let mut all = lock(&self.places.all);
            let before = all.known.remove(p);
            let (old, held) = match (before, held) {
                (Some(k), None) => (k.copy, k._held),
                (_, Some(h)) => (None, h),
                (None, None) => return Err(Fail::new(Code::Broken)),
            };
            let (now, gone) = if copy.is_none() && state.copy.is_some() { (old, None) } else { (copy, old) };
            all.known.insert(*p, Known::of(&state, now, held));
            gone
        };
        if let Some((i, _)) = old
            && let Err(e) = self.disk.remove_copy(p, &i.id)
        {
            // The change is there: the older copy goes at the next start.
            (self.log)(&cbb_core::said!("mailbox: cannot delete the copy of a group that was replaced: {e}"));
        }
        Ok(())
    }

    /// Puts or replaces a note. The note `used` takes the place of the copy
    /// and of `began`.
    pub fn put_note(&self, p: &Place, note: Note, s: &Shown, bytes: Vec<u8>, source: Source) -> Result<Id> {
        let _hold = self.places.hold(vec![*p]);
        self.expire_place(p)?;
        let finds = self.finds(p, Part::Note(note), s)?;
        let id = Id(random_bytes());
        let hashes = s.other.map(|put| (put, hash(&s.token)));
        self.change(p, &finds, source, hashes, None, |state| match note {
            Note::Began => state.began = Some((id, bytes)),
            Note::Used => {
                state.used = Some((id, bytes));
                state.began = None;
                state.copy = None;
            }
        })?;
        Ok(id)
    }

    /// Checks the right and the size of a note before its bytes come.
    pub fn may_note(&self, p: &Place, note: Note, s: &Shown, size: u64) -> Result<()> {
        self.finds(p, Part::Note(note), s)?;
        if size > NOTE_MAX { Err(Fail::new(Code::TooLarge)) } else { Ok(()) }
    }

    /// Takes the note `began` away.
    pub fn drop_began(&self, p: &Place, token: Token, id: Id, source: Source) -> Result<()> {
        let _hold = self.places.hold(vec![*p]);
        let s = Shown { token, other: None, entry: None, replaces: Replaces::One(id) };
        let finds = self.finds(p, Part::Note(Note::Began), &s)?;
        self.change(p, &finds, source, None, None, |state| state.began = None)
    }

    /// The copy and the notes of a place.
    pub fn read_place(&self, p: &Place) -> Result<Given> {
        self.running()?;
        let _hold = self.places.hold(vec![*p]);
        let none = || Fail::new(Code::NoGroup);
        let (item, until) = self.place(p, |k| (k.copy.as_ref().map(|c| c.0), k.until)).ok_or_else(none)?;
        let read = |e| Fail::disk("cannot read a place", e);
        let mut state = self.state_of(p)?;
        if state.copy.is_none() && state.began.is_none() && state.used.is_none() {
            return Err(none());
        }
        let copy = item.map(|i| Ok((i, self.disk.read_copy(p, &i.id).map_err(read)?))).transpose()?;
        // A day is exact enough for a year, and spares the disk.
        let life = self.life();
        if until.saturating_add(DAY * 1000) <= life {
            state.until = life;
            match self.disk.write_place(p, &state, None, false) {
                Ok(()) => {
                    self.place(p, |k| k.until = life);
                }
                // A full disk does not keep the copy from a new host.
                Err(e) => (self.log)(&cbb_core::said!("mailbox: cannot prolong the life of a place: {e}")),
            }
        }
        let lay = item.map_or(0, |i| self.now().saturating_sub(i.arrived));
        Ok(Given { state, copy, lay })
    }

    /// Whether a place stands in for the entry at the opening of `name`: the
    /// one mailbox of its host. `f` opens it then.
    pub fn opens<T>(&self, p: &Place, token: &Token, name: &Name, f: impl FnOnce() -> Result<T>) -> Result<T> {
        let _hold = self.places.hold(vec![*p]);
        let shown = hash(token);
        let right = self.place(p, |k| (k.open() && ct_eq(&k.put, &shown)).then_some(k.opened)).flatten();
        let refused = || Fail::new(Code::Entry);
        let opened = right.ok_or_else(refused)?;
        if opened != Some(*name) {
            if opened.is_some_and(|n| self.is_open(&n)) {
                return Err(refused());
            }
            let mut state = self.state_of(p)?;
            state.opened = Some(*name);
            self.disk.write_place(p, &state, None, false).map_err(failed)?;
            self.place(p, |k| k.opened = Some(*name));
        }
        f()
    }

    /// Removes a place whose time is over; the caller holds it.
    fn expire_place(&self, p: &Place) -> Result<()> {
        let now = self.now();
        let over = lock(&self.places.all).known.get(p).is_some_and(|k| k.until <= now);
        if over {
            self.disk.remove_place(p).map_err(|e| Fail::disk("cannot delete a place", e))?;
            lock(&self.places.all).known.remove(p);
        }
        Ok(())
    }

    /// Removes the places whose time is over, now and then.
    pub fn expire_places(&self) -> Result<()> {
        let now = self.now();
        let over: Vec<Place> = {
            let mut all = lock(&self.places.all);
            if now < all.sweep {
                return Ok(());
            }
            all.sweep = now + SWEEP;
            all.known.iter().filter(|(_, k)| k.until <= now).map(|(p, _)| *p).collect()
        };
        for p in over {
            let _hold = self.places.hold(vec![p]);
            self.expire_place(&p)?;
        }
        Ok(())
    }
}

impl CopyPut<'_> {
    pub fn write(&mut self, b: &[u8]) -> Result<()> {
        self.file.write(b).map_err(failed)
    }

    /// Makes it the copy of its place, and returns its ID. A new place that
    /// follows another closes that one.
    pub fn done(self) -> Result<Id> {
        let CopyPut { boxes, place, shown, source, item, mut file, held } = self;
        file.sync().map_err(failed)?;
        let mut names = vec![place];
        if let Some(Entry::Place(old, _)) = &shown.entry {
            names.push(*old);
        }
        let _hold = boxes.places.hold(names);
        boxes.expire_place(&place)?;
        // Much may have changed since the first byte.
        let finds = boxes.finds(&place, Part::Copy, &shown)?;
        // A put that arrived earlier does not hide a later one.
        if boxes.place(&place, |k| k.copy.as_ref().is_some_and(|c| c.0.order > item.order)) == Some(true) {
            return Err(Fail::new(Code::GroupChanged));
        }
        let hashes = shown.other.map(|mover| (hash(&shown.token), mover));
        boxes.change(&place, &finds, source, hashes, Some((item, &mut file, held)), |_| {})?;
        if let Finds::New(Some(old)) = finds {
            // The new place names the old one, so a stop here closes it too.
            boxes.place(&old, |k| k.closed = true);
            let state = boxes.state_of(&old)?;
            boxes.disk.write_place(&old, &state, None, false).map_err(failed)?;
        }
        Ok(item.id)
    }
}
