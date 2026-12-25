// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The rule of the current copy (docs/bus.md): what
//! arrived last is on the clipboard, and wherever two copies have to be
//! compared, the younger wins. Nothing here does input or output, and no
//! two clocks are compared: a copy carries its age, and each device adds the
//! time since the receipt by its own clock.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use crate::bus::local::DAY_MS;
use crate::cbor::{self, Value};
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::bus::message::{Copy, Id, Last, SecretMark, State};
use crate::media::Manifest;
use crate::secret::Redacted;

/// How long things take, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Times {
    /// A copy lives this long.
    pub life: u64,
    /// A secret lives this long.
    pub secret: u64,
    /// A copy that nobody took for this long is unsent.
    pub unsent: u64,
    /// The ID of a copy is remembered this long: the longest life a group
    /// may set.
    pub seen: u64,
    /// A new host takes the secret of the local network from before it became
    /// the host for this long at most: a device that slept through that knows
    /// no other one.
    pub moved: u64,
    /// Devices outside the group that have the recovery key get so many answers
    /// a minute from one device, with the copy of the group in them.
    pub copies: usize,
}

impl Default for Times {
    fn default() -> Times {
        Times { life: 300_000, secret: 60_000, unsent: 30_000, seen: 3_600_000, moved: 35 * DAY_MS, copies: 10 }
    }
}

/// The most IDs of copies remembered.
const MAX_SEEN: usize = 1024;
const SECOND: u64 = 1000;

/// What the person copied.
#[derive(Clone, PartialEq, Eq)]
pub struct Content {
    /// The text; of images what programs that take none paste, often empty.
    pub text: Zeroizing<String>,
    /// Whether it is a secret.
    pub secret: bool,
    /// The images or files; None for a text.
    pub media: Option<Arc<Manifest>>,
}

/// The text of a copy, and its images or files.
type Inside = (Zeroizing<String>, Option<Arc<Manifest>>);

/// The copy a device holds, or what is left of it.
#[derive(Clone, PartialEq, Eq)]
pub struct Held {
    /// The copy.
    pub id: Id,
    /// The device it was copied on.
    pub source: DeviceId,
    /// Whether it is a secret.
    pub secret: bool,
    /// Its text; None once its lifetime ended, and for a secret this device
    /// only knows of.
    pub text: Option<Zeroizing<String>>,
    /// Its images or files, while it lives; None for a text.
    pub media: Option<Arc<Manifest>>,
    /// Its age when this device got it, and when that was.
    age: u64,
    at: u64,
    /// Whether another device has it.
    shared: bool,
    /// It was made while the exchange was off, and stays on this device.
    home: bool,
    after: Option<Id>,
}

impl Held {
    /// Its age now, in milliseconds.
    pub fn age(&self, now: u64) -> u64 {
        self.age.saturating_add(now.saturating_sub(self.at))
    }

    /// How long this device has it, in milliseconds.
    pub fn here(&self, now: u64) -> u64 {
        now.saturating_sub(self.at)
    }

    fn life(&self, times: &Times) -> u64 {
        if self.secret { times.secret } else { times.life }
    }
}

impl fmt::Debug for Held {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = self.text.as_ref().map(|t| Redacted(t.len()));
        let mut s = f.debug_struct("Held");
        s.field("id", &self.id).field("source", &self.source).field("secret", &self.secret);
        s.field("text", &text).field("parts", &self.media.as_ref().map_or(0, |m| m.parts.len()));
        s.finish_non_exhaustive()
    }
}

/// Why a copy is not taken; its word goes into `refused`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// A copy of the same sender with this number or a higher one came.
    Number,
    /// It was on the clipboard before.
    Seen,
    /// Its lifetime is over.
    Expired,
    /// A younger copy is on the clipboard.
    Older,
}

impl Why {
    /// The word.
    pub fn word(self) -> &'static str {
        match self {
            Why::Number => "number",
            Why::Seen => "seen",
            Why::Expired => "expired",
            Why::Older => "older",
        }
    }
}

/// What became of a copy that came.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taken {
    /// It is on the clipboard now. `met`: it won when two devices met, so
    /// the others may not have it yet.
    New {
        /// Whether a meeting decided it.
        met: bool,
    },
    /// It already was.
    Have,
    /// It is not taken.
    Refused(Why),
}

/// Whose copy wins when two devices meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Winner {
    /// Both have the same one, or none.
    Both,
    /// This device's.
    Mine,
    /// The other one's.
    Theirs,
}

/// What two devices say of their copies when they meet, seen from one of
/// them. The other one sees the same turned round and comes to the same
/// winner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Meeting {
    /// The other one.
    pub them: DeviceId,
    /// This device's copy.
    pub mine: Option<Last>,
    /// The other one's.
    pub theirs: Option<Last>,
    /// This device's copy was made on the other one.
    pub mine_of_them: bool,
    /// The other one's copy was made here.
    pub theirs_of_me: bool,
}

impl Meeting {
    /// The winner.
    pub fn winner(&self) -> Winner {
        let (mine, theirs) = match (&self.mine, &self.theirs) {
            (None, None) => return Winner::Both,
            (Some(_), None) => return Winner::Mine,
            (None, Some(_)) => return Winner::Theirs,
            (Some(m), Some(t)) if m.id == t.id => return Winner::Both,
            (Some(m), Some(t)) => (m, t),
        };
        // The one made when its device had the other one already is the last,
        // whatever the ages say: they count whole seconds.
        match (mine.after == Some(theirs.id), theirs.after == Some(mine.id)) {
            (true, false) => return Winner::Mine,
            (false, true) => return Winner::Theirs,
            _ => {}
        }
        let current = |l: &Last| matches!(l.state, State::Live | State::Secret);
        // The group's copy stays before one that reached nobody, unless the
        // same device had made it: then the group copied nothing meanwhile.
        if mine.state == State::Unsent && current(theirs) {
            return if self.theirs_of_me { Winner::Mine } else { Winner::Theirs };
        }
        if theirs.state == State::Unsent && current(mine) {
            return if self.mine_of_them { Winner::Theirs } else { Winner::Mine };
        }
        // The younger wins; of two of one age, the greater ID.
        let younger = (core::cmp::Reverse(mine.age), mine.id) > (core::cmp::Reverse(theirs.age), theirs.id);
        if younger { Winner::Mine } else { Winner::Theirs }
    }
}

struct Seen {
    id: Id,
    at: u64,
    /// Whether it was copied here.
    own: bool,
}

/// The clipboard of one device: its copy, and what it remembers of others.
pub struct Clip {
    me: DeviceId,
    times: Times,
    held: Option<Held>,
    /// The last number this device gave a copy.
    number: u64,
    /// The last number of every sender.
    numbers: BTreeMap<DeviceId, u64>,
    seen: Vec<Seen>,
    /// The copy that won a meeting and is on its way: it is taken whatever
    /// its age.
    awaited: Option<Id>,
}

impl Clip {
    /// An empty clipboard of `me`.
    pub fn new(me: DeviceId, times: Times) -> Clip {
        Clip { me, times, held: None, number: 0, numbers: BTreeMap::new(), seen: Vec::new(), awaited: None }
    }

    /// A copy and a secret live so long from now on, the one here as well.
    pub fn lifetimes(&mut self, copy_ms: u64, secret_ms: u64) {
        (self.times.life, self.times.secret) = (copy_ms, secret_ms);
    }

    /// The copy on the clipboard, or what is left of it.
    pub fn held(&self) -> Option<&Held> {
        self.held.as_ref()
    }

    /// The last number this device gave a copy.
    pub fn number(&self) -> u64 {
        self.number
    }

    /// The next number for a copy. It has to be on the disk before it goes
    /// out: [`Clip::kept`].
    pub fn take_number(&mut self) -> u64 {
        self.number = self.number.saturating_add(1);
        self.number
    }

    /// The number just taken is not on the disk. No other device may hear of
    /// it: after a start this one gives it again.
    pub fn untake_number(&mut self) {
        self.number = self.number.saturating_sub(1);
    }

    /// The person copied `c` here.
    pub fn copy(&mut self, now: u64, id: Id, c: Content) {
        // A copy that reached nobody is no copy of the group: this one comes
        // after the one that did.
        let after = match &self.held {
            Some(h) if h.shared => Some(h.id),
            Some(h) => h.after,
            None => None,
        };
        let Content { text, secret, media } = c;
        let (source, text) = (self.me, Some(text));
        self.put(Held { id, source, secret, text, media, age: 0, at: now, shared: false, home: false, after });
    }

    /// The copy made here is of this device alone: nobody hears of it.
    pub fn stays(&mut self) {
        if let Some(h) = self.held.as_mut().filter(|h| h.source == self.me && !h.shared) {
            h.home = true;
        }
    }

    fn put(&mut self, held: Held) {
        self.awaited = None;
        let (at, me) = (held.at, self.me);
        if let Some(old) = self.held.replace(held) {
            if self.seen.len() >= MAX_SEEN {
                self.seen.remove(0);
            }
            self.seen.push(Seen { id: old.id, at, own: old.source == me });
        }
    }

    /// Another device has copy `id`.
    pub fn shared(&mut self, id: Id) {
        if let Some(h) = self.held.as_mut().filter(|h| h.id == id) {
            h.shared = true;
        }
    }

    /// Ends what is over. True when the copy's lifetime ended now.
    pub fn tick(&mut self, now: u64) -> bool {
        let keep = self.times.seen;
        self.seen.retain(|s| now.saturating_sub(s.at) < keep);
        let times = self.times;
        match self.held.as_mut().filter(|h| h.text.is_some() && h.age(now) >= h.life(&times)) {
            Some(h) => {
                (h.text, h.media) = (None, None);
                true
            }
            None => false,
        }
    }

    /// When [`Clip::tick`] has something to do.
    pub fn deadline(&self) -> Option<u64> {
        let h = self.held.as_ref().filter(|h| h.text.is_some())?;
        Some(h.at.saturating_add(h.life(&self.times).saturating_sub(h.age)))
    }

    /// Whether the copy reached nobody for so long that it is unsent.
    pub fn unsent(&self, now: u64) -> bool {
        let waits = |h: &Held| !h.shared && !h.home && h.text.is_some() && h.age(now) >= self.times.unsent;
        self.held.as_ref().is_some_and(waits)
    }

    /// When the copy turns unsent, if nobody takes it before.
    pub fn unsent_at(&self) -> Option<u64> {
        let h = self.held.as_ref().filter(|h| !h.shared && !h.home && h.text.is_some())?;
        Some(h.at.saturating_add(self.times.unsent.saturating_sub(h.age)))
    }

    /// What this device says of its copy.
    pub fn last(&self, now: u64) -> Option<Last> {
        let h = self.held.as_ref().filter(|h| !h.home)?;
        let state = if h.text.is_none() && !self.is_live_secret(h, now) {
            State::Gone
        } else if self.unsent(now) {
            State::Unsent
        } else if h.secret {
            State::Secret
        } else {
            State::Live
        };
        Some(Last { id: h.id, age: h.age(now) / SECOND, state, after: h.after })
    }

    fn is_live_secret(&self, h: &Held, now: u64) -> bool {
        h.secret && h.age(now) < self.times.secret
    }

    /// Whether the copy is a secret that lives and this device only knows of.
    pub fn is_hidden(&self, now: u64) -> bool {
        self.held.as_ref().is_some_and(|h| h.text.is_none() && self.is_live_secret(h, now))
    }

    /// The meeting with `them`, from what both said.
    pub fn meeting(&self, them: DeviceId, mine: Option<Last>, theirs: Option<Last>) -> Meeting {
        let made = |id: Id, by: DeviceId| self.held.as_ref().is_some_and(|h| h.id == id && h.source == by);
        let own = |id: Id| self.seen.iter().any(|s| s.own && s.id == id);
        Meeting {
            them,
            mine,
            theirs,
            mine_of_them: mine.is_some_and(|m| made(m.id, them)),
            theirs_of_me: theirs.is_some_and(|t| own(t.id) || made(t.id, self.me)),
        }
    }

    /// Does what the meeting decided. True when this device offers its copy;
    /// a secret, only when it was copied here, and also to a device that says
    /// it knows of it: it may not have it.
    /// A copy that came or was made since this device said `mine` is not
    /// touched: it went to everybody by itself.
    pub fn met(&mut self, now: u64, m: &Meeting) -> bool {
        if self.held.as_ref().map(|h| h.id) != m.mine.map(|l| l.id) {
            return false;
        }
        let me = self.me;
        let gives = |h: &Held| h.text.is_some() && (!h.secret || h.source == me);
        match (m.winner(), m.theirs) {
            // Both have the same copy, so somebody else has this one.
            (Winner::Both, _) => self.held.as_mut().is_some_and(|h| {
                h.shared = true;
                h.secret && gives(h)
            }),
            (Winner::Mine, _) => self.held.as_ref().is_some_and(gives),
            (Winner::Theirs, Some(t)) if matches!(t.state, State::Live | State::Unsent) => {
                self.awaited = Some(t.id);
                false
            }
            // Of two copies of one second, the device that made the second one
            // knows which came last, and the others go by the ages. Once both
            // are gone, one that this device had already does not come back:
            // the two would chase each other through the group.
            (Winner::Theirs, Some(t)) if self.both_gone(now, &t) && self.seen.iter().any(|s| s.id == t.id) => false,
            // A secret or a copy that is gone: the older one here goes too,
            // and its ID and age stay, so that none before it comes back.
            (Winner::Theirs, Some(t)) => {
                self.put(Held {
                    id: t.id,
                    source: m.them,
                    secret: t.state == State::Secret,
                    text: None,
                    media: None,
                    age: t.age.saturating_mul(SECOND),
                    at: now,
                    shared: true,
                    home: false,
                    after: None,
                });
                false
            }
            (Winner::Theirs, None) => false,
        }
    }

    fn both_gone(&self, now: u64, theirs: &Last) -> bool {
        theirs.state == State::Gone && self.last(now).is_some_and(|l| l.state == State::Gone)
    }

    /// `from` said that no copy of it up to `number` comes any more.
    pub fn said(&mut self, from: DeviceId, number: u64) {
        let last = self.numbers.entry(from).or_default();
        *last = (*last).max(number);
    }

    /// A copy came from `from`, or a secret.
    pub fn take(&mut self, now: u64, from: DeviceId, c: Copy) -> Taken {
        // Its source gives a secret, nobody else.
        let source = if c.secret { from } else { c.source };
        self.came(now, from, (c.id, c.number, c.age), (source, c.secret, Some((c.text, c.media))))
    }

    /// `from` says that a secret of it is the current copy.
    pub fn mark(&mut self, now: u64, from: DeviceId, m: SecretMark) -> Taken {
        self.came(now, from, (m.id, m.number, m.age), (from, true, None))
    }

    fn came(
        &mut self,
        now: u64,
        from: DeviceId,
        (id, number, age): (Id, u64, u64),
        (source, secret, inside): (DeviceId, bool, Option<Inside>),
    ) -> Taken {
        let late = self.numbers.get(&from).is_some_and(|last| number <= *last);
        self.said(from, number);
        if self.held.as_ref().is_some_and(|h| h.id == id) {
            self.shared(id);
            let fills = !late && secret && inside.is_some() && self.is_hidden(now);
            let Some(h) = self.held.as_mut().filter(|_| fills) else { return Taken::Have };
            // This device knew of the secret; now it has it.
            h.source = source;
            (h.text, h.media) = inside.map_or((None, None), |(text, media)| (Some(text), media));
            return Taken::New { met: false };
        }
        let age = age.saturating_mul(SECOND);
        let met = self.awaited == Some(id);
        if late {
            return Taken::Refused(Why::Number);
        }
        if self.seen.iter().any(|s| s.id == id) {
            return Taken::Refused(Why::Seen);
        }
        if age >= if secret { self.times.secret } else { self.times.life } {
            return Taken::Refused(Why::Expired);
        }
        if !met && self.held.as_ref().is_some_and(|h| h.age(now) < age) {
            return Taken::Refused(Why::Older);
        }
        let (text, media) = inside.map_or((None, None), |(text, media)| (Some(text), media));
        self.put(Held { id, source, secret, text, media, age, at: now, shared: true, home: false, after: None });
        Taken::New { met }
    }

    /// What a device keeps of its copies between two starts: the numbers,
    /// and the IDs that may not come back. Not the copy itself: the device
    /// gets it again from the group, so its ID is left out while it lives.
    pub fn kept(&self) -> Vec<u8> {
        let numbers = self.numbers.iter().map(|(d, n)| Value::Array(vec![Value::Bytes(&d.0), Value::Uint(*n)]));
        let gone = self.held.as_ref().filter(|h| h.text.is_none());
        let seen = self.seen.iter().map(|s| (&s.id, s.own)).chain(gone.map(|h| (&h.id, h.source == self.me)));
        let seen = seen.map(|(id, own)| Value::Array(vec![Value::Bytes(&id.0), Value::Uint(u64::from(own))]));
        Value::Map(vec![
            (0, Value::Uint(1)),
            (1, Value::Uint(self.number)),
            (2, Value::Array(numbers.collect())),
            (3, Value::Array(seen.collect())),
        ])
        .encode()
    }

    /// Takes back what [`Clip::kept`] gave. How long ago the IDs were seen
    /// is unknown after a start, so they are remembered in full again.
    pub fn restore(&mut self, now: u64, kept: &[u8]) -> Result<(), Error> {
        let v = cbor::decode(kept).map_err(|_| Error::Broken("copies/cbor"))?;
        if v.get(0).and_then(Value::as_uint) != Some(1) {
            return Err(Error::Broken("copies/version"));
        }
        let pairs = |key, rule: &'static str| v.get(key).and_then(Value::as_array).ok_or(Error::Broken(rule));
        self.number = v.get(1).and_then(Value::as_uint).ok_or(Error::Broken("copies/number"))?;
        for p in pairs(2, "copies/numbers")? {
            let Some([Value::Bytes(d), Value::Uint(n)]) = p.as_array() else {
                return Err(Error::Broken("copies/numbers"));
            };
            self.numbers.insert(DeviceId::from_reference(d).ok_or(Error::Broken("copies/numbers"))?, *n);
        }
        for p in pairs(3, "copies/seen")? {
            let Some([Value::Bytes(id), Value::Uint(own)]) = p.as_array() else {
                return Err(Error::Broken("copies/seen"));
            };
            let id = Id((*id).try_into().map_err(|_| Error::Broken("copies/seen"))?);
            self.seen.push(Seen { id, at: now, own: *own == 1 });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use alloc::format;

    use super::*;

    const A: DeviceId = DeviceId([0xA; 32]);
    const B: DeviceId = DeviceId([0xB; 32]);
    const C: DeviceId = DeviceId([0xC; 32]);

    fn clip(me: DeviceId) -> Clip {
        Clip::new(me, Times::default())
    }

    fn id(n: u8) -> Id {
        Id([n; 16])
    }

    fn text(s: &str) -> Zeroizing<String> {
        Zeroizing::new(s.into())
    }

    fn content(s: &str) -> Content {
        Content { text: text(s), secret: false, media: None }
    }

    fn copy(n: u8, number: u64, source: DeviceId, age: u64) -> Copy {
        Copy { id: id(n), number, source, age, secret: false, text: text(&format!("copy {n}")), media: None }
    }

    fn shown(c: &Clip) -> Option<&str> {
        c.held().and_then(|h| h.text.as_ref()).map(|t| t.as_str())
    }

    fn last(n: u8, age: u64, state: State) -> Last {
        Last { id: id(n), age, state, after: None }
    }

    /// The winner as both devices see it; the test fails when they differ.
    fn winner(mine: Option<Last>, theirs: Option<Last>, mine_of_them: bool, theirs_of_me: bool) -> Winner {
        let here = Meeting { them: B, mine, theirs, mine_of_them, theirs_of_me }.winner();
        let there =
            Meeting { them: A, mine: theirs, theirs: mine, mine_of_them: theirs_of_me, theirs_of_me: mine_of_them }
                .winner();
        let turned = match there {
            Winner::Both => Winner::Both,
            Winner::Mine => Winner::Theirs,
            Winner::Theirs => Winner::Mine,
        };
        assert_eq!(here, turned, "both sides decide the same: {mine:?} {theirs:?}");
        here
    }

    #[test]
    fn both_sides_of_every_meeting_decide_the_same() {
        let mut all = vec![None];
        for n in [1, 2] {
            for age in [0, 5] {
                for state in [State::Live, State::Secret, State::Gone, State::Unsent] {
                    for after in [None, Some(id(1)), Some(id(2)), Some(id(9))] {
                        all.push(Some(Last { id: id(n), age, state, after }));
                    }
                }
            }
        }
        for mine in &all {
            for theirs in &all {
                for (a, b) in [(false, false), (true, false), (false, true)] {
                    winner(*mine, *theirs, a, b);
                }
            }
        }
    }

    #[test]
    fn the_younger_wins_and_of_one_age_the_greater_id() {
        let (one, two) = (Some(last(1, 3, State::Live)), Some(last(2, 4, State::Live)));
        assert_eq!(winner(one, two, false, false), Winner::Mine);
        let same = Some(last(2, 3, State::Live));
        assert_eq!(winner(one, same, false, false), Winner::Theirs);
        assert_eq!(winner(one, None, false, false), Winner::Mine);
        assert_eq!(winner(one, one, false, false), Winner::Both);
        assert_eq!(winner(None, None, false, false), Winner::Both);
    }

    /// Ages count whole seconds, so a copy and the one made right after it
    /// say the same one.
    #[test]
    fn the_copy_made_after_the_other_wins_whatever_the_ages_say() {
        let first = |state| Some(last(9, 3, state));
        for state in [State::Live, State::Secret, State::Gone, State::Unsent] {
            for age in [3, 4] {
                let then = Some(Last { after: Some(id(9)), ..last(1, age, state) });
                for before in [State::Live, State::Secret, State::Gone] {
                    assert_eq!(winner(then, first(before), false, false), Winner::Mine, "{state:?} after {before:?}");
                }
            }
        }
        // Each names the other: that says nothing, and the ages decide.
        let one = Some(Last { after: Some(id(2)), ..last(1, 3, State::Live) });
        let two = Some(Last { after: Some(id(1)), ..last(2, 4, State::Live) });
        assert_eq!(winner(one, two, false, false), Winner::Mine);
    }

    /// Two copies of one second are gone everywhere. The device that made the
    /// second one knows that it came after the first, so there the second
    /// wins; elsewhere only the ages count, and the first may seem younger.
    /// A device whose copy changes meets the others again, so the two would
    /// chase each other for ever.
    #[test]
    fn two_copies_of_one_second_that_are_gone_do_not_take_turns() {
        // From, to, what it said, and in an answer what the other had said.
        type Said = (usize, usize, Option<Last>, Option<Option<Last>>);
        let who = [1, 2, 3, 4, 5].map(|n| DeviceId([n; 32]));
        let mut clips = who.map(clip);
        clips[1].met(9_000, &clips[1].meeting(who[2], None, Some(last(1, 0, State::Gone))));
        clips[1].copy(9_000, id(2), content("second"));
        clips[1].tick(400_000);
        clips[2].met(9_500, &clips[2].meeting(who[1], None, Some(last(1, 0, State::Gone))));
        clips[3].met(9_100, &clips[3].meeting(who[1], None, Some(last(2, 0, State::Gone))));
        clips[4].met(9_100, &clips[4].meeting(who[1], None, Some(last(2, 0, State::Gone))));

        // The first device starts again and meets everybody.
        let (mut now, mut turns) = (500_200, 0);
        let mut way: Vec<Said> = (1..5).map(|to| (0, to, None, None)).collect();
        while !way.is_empty() {
            now += 50;
            for (from, me, theirs, re) in core::mem::take(&mut way) {
                let mine = re.unwrap_or_else(|| clips[me].last(now));
                if re.is_none() {
                    way.push((me, from, mine, Some(theirs)));
                }
                let had = clips[me].last(now).map(|l| l.id);
                let meeting = clips[me].meeting(who[from], mine, theirs);
                clips[me].met(now, &meeting);
                let has = clips[me].last(now);
                if has.map(|l| l.id) != had {
                    turns += 1;
                    assert!(turns <= 10, "each device takes each copy once at most");
                    way.extend((0..5).filter(|d| *d != me && *d != from).map(|d| (me, d, has, None)));
                }
            }
        }
    }

    /// A copy that is gone and that this device never had takes the place of an
    /// older one that is gone, so that nothing from before it comes back.
    #[test]
    fn a_gone_copy_that_is_new_here_takes_the_place_of_an_older_one() {
        let mut c = clip(A);
        c.met(500_000, &c.meeting(B, None, Some(last(1, 200, State::Gone))));
        c.met(500_000, &c.meeting(B, c.last(500_000), Some(last(2, 70, State::Gone))));
        assert_eq!(c.last(500_000), Some(last(2, 70, State::Gone)));
        // It is younger than the first one and older than the second.
        let between = c.take(500_000, B, copy(3, 1, B, 100));
        assert!(matches!(between, Taken::Refused(Why::Older)), "{between:?}");
        assert_eq!(shown(&c), None);
    }

    #[test]
    fn a_copy_that_is_gone_ends_an_older_one_once() {
        let mut c = clip(A);
        c.copy(1_000, id(3), content("mine"));
        c.met(2_000, &c.meeting(B, c.last(2_000), Some(last(4, 0, State::Gone))));
        assert_eq!(shown(&c), None);
        assert_eq!(c.last(2_000), Some(last(4, 0, State::Gone)));
    }

    #[test]
    fn an_unsent_copy_goes_only_when_the_group_copied_nothing_meanwhile() {
        let group = Some(last(1, 200, State::Live));
        let mut unsent = last(2, 40, State::Unsent);
        assert_eq!(winner(Some(unsent), group, false, false), Winner::Theirs, "the group copied something");
        assert_eq!(winner(Some(unsent), Some(last(1, 200, State::Secret)), false, false), Winner::Theirs);
        assert_eq!(winner(Some(unsent), Some(last(1, 400, State::Gone)), false, false), Winner::Mine);
        assert_eq!(winner(Some(unsent), None, false, false), Winner::Mine, "the group has nothing");
        unsent.after = Some(id(1));
        assert_eq!(winner(Some(unsent), group, false, false), Winner::Mine, "it had the group's copy before");
        unsent.after = None;
        assert_eq!(winner(Some(unsent), group, false, true), Winner::Mine, "the group's copy is its own earlier one");
    }

    #[test]
    fn what_arrives_last_is_on_the_clipboard() {
        let mut a = clip(A);
        a.copy(1_000, id(1), content("mine"));
        assert_eq!(a.take(1_050, B, copy(2, 1, B, 0)), Taken::New { met: false });
        assert_eq!(shown(&a), Some("copy 2"));
    }

    #[test]
    fn an_older_copy_that_comes_late_does_not_replace_a_younger_one() {
        let mut a = clip(A);
        a.copy(10_000, id(1), content("mine"));
        assert_eq!(a.take(12_000, B, copy(2, 1, B, 5)), Taken::Refused(Why::Older));
        assert_eq!(shown(&a), Some("mine"));
    }

    #[test]
    fn numbers_and_ids_keep_old_copies_away() {
        let mut a = clip(A);
        assert_eq!(a.take(0, B, copy(1, 5, B, 0)), Taken::New { met: false });
        assert_eq!(a.take(1, B, copy(1, 5, B, 0)), Taken::Have);
        assert_eq!(a.take(2, B, copy(2, 4, B, 0)), Taken::Refused(Why::Number), "held back on the way");
        assert_eq!(a.take(3, B, copy(3, 6, B, 0)), Taken::New { met: false });
        assert_eq!(a.take(4, C, copy(1, 1, B, 0)), Taken::Refused(Why::Seen), "another device passes it on");
        a.said(C, 9);
        assert_eq!(a.take(5, C, copy(4, 9, C, 0)), Taken::Refused(Why::Number));
        assert_eq!(a.take(6, C, copy(4, 10, C, 0)), Taken::New { met: false });
    }

    #[test]
    fn a_copy_ends_by_its_age_and_leaves_its_id() {
        let mut a = clip(A);
        assert_eq!(a.take(1_000, B, copy(1, 1, B, 299)), Taken::New { met: false });
        assert_eq!(a.deadline(), Some(2_000));
        assert!(!a.tick(1_999));
        assert!(a.tick(2_000));
        assert_eq!((shown(&a), a.last(2_000)), (None, Some(last(1, 300, State::Gone))));
        assert_eq!(a.take(2_001, C, copy(1, 1, B, 0)), Taken::Have, "it does not come back");
        assert_eq!(a.take(2_002, C, copy(2, 2, C, 301)), Taken::Refused(Why::Expired));
        assert_eq!(a.take(2_003, C, copy(3, 3, C, 299)), Taken::New { met: false }, "younger than the one gone");
    }

    #[test]
    fn a_copy_nobody_took_is_unsent_after_30_seconds() {
        let mut a = clip(A);
        assert_eq!(a.take(0, B, copy(1, 1, B, 0)), Taken::New { met: false });
        a.copy(1_000, id(2), content("alone"));
        assert_eq!(a.last(30_999).unwrap().state, State::Live);
        let l = a.last(31_000).unwrap();
        assert_eq!((l.state, l.after), (State::Unsent, Some(id(1))));
        a.copy(40_000, id(3), content("alone again"));
        assert_eq!(a.last(80_000).unwrap().after, Some(id(1)), "the group's copy, not the unsent one");
        a.shared(id(3));
        assert_eq!(a.last(80_000).unwrap().state, State::Live);
    }

    #[test]
    fn the_copy_that_won_a_meeting_is_taken_whatever_its_age() {
        let mut a = clip(A);
        a.copy(0, id(2), content("alone"));
        let (now, theirs) = (40_000, last(1, 200, State::Live));
        let m = a.meeting(B, a.last(now), Some(theirs));
        assert_eq!(m.winner(), Winner::Theirs);
        assert!(!a.met(now, &m));
        assert_eq!(a.take(now, B, copy(1, 1, B, 200)), Taken::New { met: true });
        assert_eq!(a.take(now, C, copy(2, 1, A, 40)), Taken::Refused(Why::Seen));
    }

    #[test]
    fn a_secret_or_a_gone_copy_that_wins_takes_the_older_one_away() {
        for state in [State::Secret, State::Gone] {
            let mut a = clip(A);
            assert_eq!(a.take(0, B, copy(1, 1, B, 100)), Taken::New { met: false });
            let m = a.meeting(C, a.last(0), Some(last(2, 10, state)));
            assert!(!a.met(0, &m));
            assert_eq!(shown(&a), None);
            assert_eq!(a.take(1, B, copy(3, 2, B, 50)), Taken::Refused(Why::Older));
        }
    }

    #[test]
    fn a_secret_is_offered_by_its_source_alone_and_fills_what_was_known_of_it() {
        let secret = |n, number| Copy { secret: true, ..copy(n, number, C, 0) };
        let mark = |n, number, age| SecretMark { id: id(n), number, age };
        let (mut a, mut b) = (clip(A), clip(B));
        a.copy(0, id(1), Content { secret: true, ..content("pin") });
        assert_eq!(a.last(1_000), Some(last(1, 1, State::Secret)));
        // B hears of it, does not have it, and says so; then it comes.
        assert_eq!(b.mark(1_000, A, mark(1, 1, 1)), Taken::New { met: false });
        assert!(b.is_hidden(1_000) && shown(&b).is_none());
        assert_eq!(b.last(1_000), a.last(1_000));
        let m = a.meeting(B, a.last(1_000), b.last(1_000));
        assert!(a.met(1_000, &m), "B may not have it");
        assert_eq!(b.take(1_000, A, secret(1, 1)), Taken::Have, "a number it had");
        assert_eq!(b.take(1_000, A, secret(1, 2)), Taken::New { met: false });
        assert_eq!((shown(&b), b.held().unwrap().source), (Some("copy 1"), A), "of who gave it");
        // B has it, and offers it to nobody.
        let m = b.meeting(C, b.last(1_000), None);
        assert_eq!((m.winner(), b.met(1_000, &m)), (Winner::Mine, false));
        // A minute after it was copied it is over, and does not come again.
        assert!(!b.tick(59_999) && b.tick(60_000));
        assert_eq!(b.last(60_000), Some(last(1, 60, State::Gone)));
        assert_eq!(b.take(60_000, A, secret(1, 3)), Taken::Have);
        assert_eq!(b.mark(60_000, C, mark(2, 1, 60)), Taken::Refused(Why::Expired));
        assert!(!format!("{:?}", b.take(60_000, C, secret(3, 2))).contains("copy 3"));
        assert!(!format!("{:?}", b.held()).contains("copy 3"), "no secret in what a log could print");
    }

    #[test]
    fn a_copy_made_during_a_meeting_is_left_alone() {
        let mut a = clip(A);
        a.copy(0, id(1), content("first"));
        let said = a.last(0);
        a.copy(1, id(2), content("second"));
        let m = a.meeting(B, said, Some(last(3, 0, State::Gone)));
        assert!(!a.met(2, &m));
        assert_eq!(shown(&a), Some("second"));
    }

    #[test]
    fn a_start_keeps_the_numbers_and_the_ids_and_lets_the_living_copy_come_again() {
        let mut a = clip(A);
        assert_eq!(a.take_number(), 1);
        assert_eq!(a.take(0, B, copy(1, 7, B, 0)), Taken::New { met: false });
        assert_eq!(a.take(1, B, copy(2, 8, B, 0)), Taken::New { met: false });
        let kept = a.kept();
        let mut again = clip(A);
        again.restore(0, &kept).unwrap();
        assert_eq!(again.take_number(), 2);
        assert_eq!(again.take(0, B, copy(3, 8, B, 0)), Taken::Refused(Why::Number));
        assert_eq!(again.take(0, C, copy(1, 1, B, 3)), Taken::Refused(Why::Seen));
        assert_eq!(again.take(0, C, copy(2, 2, B, 3)), Taken::New { met: false });
        assert_eq!(again.restore(0, &[0x01]), Err(Error::Broken("copies/version")));
        assert_eq!(again.restore(0, &[]), Err(Error::Broken("copies/cbor")));
    }
}
