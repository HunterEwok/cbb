// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The current copy of a device (docs/bus-exchange.md, "Which copy is current"). Every
//! copy has a stamp, the time of the group when it was made
//! ([`crate::bus::group_time`]), and the copy with the greatest one is on the
//! clipboards of the group, in whatever order they came. A copy goes out once,
//! when it is made; nothing brings an older one back. Nothing here does input
//! or output.

use alloc::collections::VecDeque;
use alloc::string::{String, ToString};
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;

use crate::bus::local::DAY_MS;
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::bus::group_time::GroupTime;
use crate::bus::limits::{AHEAD_MS, HIDDEN_KNOWN, SESSION_MS};
use crate::bus::message::{Code, Id, code};
use crate::bus::recognition::{keyed, mac};
use crate::cbor::{self, Value};
use crate::media::Manifest;
use crate::secret::Redacted;

/// How long things take, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Times {
    /// A copy lives this long.
    pub life: u64,
    /// A hidden text lives this long.
    pub hidden: u64,
    /// A copy that nobody took for this long is unsent.
    pub unsent: u64,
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
        Times { life: 300_000, hidden: 60_000, unsent: SESSION_MS, moved: 35 * DAY_MS, copies: 10 }
    }
}

/// What the person copied.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct Content {
    /// The text; of images what programs that take none paste, often empty.
    pub text: Zeroizing<String>,
    /// The same text with its formatting, as `text/html`.
    pub html: Option<Zeroizing<String>>,
    /// The person hid it.
    pub hidden: bool,
    /// The images or files, which stay on this device until the person sends
    /// them to another one; None for a text.
    pub media: Option<Arc<Manifest>>,
}

/// The place of a copy among those of the group: the greater one is newer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Stamp {
    /// The time of the group when it was made, in milliseconds since 1970.
    pub time: u64,
    /// The copy, for two of one millisecond.
    pub id: Id,
}

/// The copy a device holds, or what is left of it.
#[derive(Clone, PartialEq, Eq)]
pub struct Held {
    /// The copy.
    pub id: Id,
    /// The device it was copied on.
    pub source: DeviceId,
    /// Whether the person hid it.
    pub hidden: bool,
    /// Its text; None once its lifetime ended, and for a hidden one this device
    /// only knows of.
    pub text: Option<Zeroizing<String>>,
    /// Its formatting, while it lives.
    pub html: Option<Zeroizing<String>>,
    /// Its images or files, while it lives; None for a text.
    pub media: Option<Arc<Manifest>>,
    /// Its place among the copies of the group.
    pub stamp: u64,
    /// Its age when this device got it, and when that was.
    age: u64,
    at: u64,
    /// Another device has it, or its mailbox.
    shared: bool,
    /// It stays on this device.
    home: bool,
    /// Nobody took it, and nobody is asked any more.
    lost: bool,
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

    /// Whether it stays on this device: the exchange was off, or it is of
    /// images or files.
    pub fn stays(&self) -> bool {
        self.home
    }

    fn life(&self, times: &Times) -> u64 {
        if self.hidden { times.hidden } else { times.life }
    }
}

impl fmt::Debug for Held {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = self.text.as_ref().map(|t| Redacted(t.len()));
        let mut s = f.debug_struct("Held");
        s.field("id", &self.id).field("source", &self.source).field("hidden", &self.hidden);
        s.field("text", &text).field("parts", &self.media.as_ref().map_or(0, |m| m.parts.len()));
        s.finish_non_exhaustive()
    }
}

/// A copy that came from another device, with its texts.
#[derive(Clone, PartialEq, Eq)]
pub struct Came {
    /// Its place among the copies of the group.
    pub stamp: Stamp,
    /// The device it was copied on.
    pub source: DeviceId,
    /// How old it is, in milliseconds.
    pub age: u64,
    /// The person hid it.
    pub hidden: bool,
    /// Its text; None for a hidden one that this device does not take.
    pub text: Option<Zeroizing<String>>,
    /// Its formatting.
    pub html: Option<Zeroizing<String>>,
}

/// What became of a copy that came.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taken {
    /// It is on the clipboard now.
    New,
    /// It was there before, or a newer one is: nothing changes, and its sender
    /// need not do anything.
    Known,
    /// It is not taken.
    Refused(Code),
}

/// Which parts of a text go to a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goes {
    /// The text with its formatting, or a text that has none.
    Whole,
    /// The text without its formatting.
    Plain,
    /// Nothing: even the text alone is too long.
    Nothing,
}

/// What goes to a device that takes at most `most` bytes, None for as many as
/// there are, of a copy whose message has `whole` bytes, and `plain` without the
/// formatting. The text matters more than how it looks.
pub fn goes(whole: usize, plain: usize, most: Option<usize>) -> Goes {
    let fits = |length: usize| most.is_none_or(|most| length <= most);
    match () {
        () if fits(whole) => Goes::Whole,
        () if fits(plain) => Goes::Plain,
        () => Goes::Nothing,
    }
}

/// The clipboard of one device: its copy, and what it remembers of others.
pub struct Clip {
    me: DeviceId,
    times: Times,
    held: Option<Held>,
    /// The newest copy that this device knows of.
    last: Stamp,
    /// The hidden texts that were here, by their keyed hashes: whatever brings
    /// one back brings a hidden text.
    hidden: VecDeque<[u8; 32]>,
    key: Zeroizing<[u8; 32]>,
}

impl Clip {
    /// An empty clipboard of `me`.
    pub fn new(me: DeviceId, times: Times) -> Result<Clip, Error> {
        let mut key = Zeroizing::new([0; 32]);
        crate::random::fill(key.as_mut_slice()).map_err(|e| Error::Random(e.to_string()))?;
        let last = Stamp { time: 0, id: Id([0; 16]) };
        Ok(Clip { me, times, held: None, last, hidden: VecDeque::new(), key })
    }

    /// A copy and a hidden text live so long from now on, the one here as well.
    pub fn lifetimes(&mut self, copy_ms: u64, hidden_ms: u64) {
        (self.times.life, self.times.hidden) = (copy_ms, hidden_ms);
    }

    /// How long a copy lives.
    pub fn life(&self, hidden: bool) -> u64 {
        if hidden { self.times.hidden } else { self.times.life }
    }

    /// The copy on the clipboard, or what is left of it.
    pub fn held(&self) -> Option<&Held> {
        self.held.as_ref()
    }

    fn mark(&self, text: &str) -> [u8; 32] {
        mac(&keyed(self.key.as_slice()), &[text.as_bytes()])
    }

    /// Whether `text` is one of the hidden texts that were here lately.
    pub fn was_hidden(&self, text: &str) -> bool {
        let mark = self.mark(text);
        self.hidden.contains(&mark)
    }

    fn hides(&mut self, text: &str) {
        let mark = self.mark(text);
        self.hidden.retain(|m| *m != mark);
        while self.hidden.len() >= HIDDEN_KNOWN {
            self.hidden.pop_front();
        }
        self.hidden.push_back(mark);
    }

    /// The person copied `c` here, when the time of the group is `group`.
    pub fn copy(&mut self, now: u64, group: u64, id: Id, c: Content) {
        // Whatever this device knows of was there before.
        let time = group.max(self.last.time.saturating_add(1));
        let hidden = c.media.is_none() && (c.hidden || self.was_hidden(&c.text));
        if hidden {
            self.hides(&c.text);
        }
        self.last = Stamp { time, id };
        self.held = Some(Held {
            id,
            source: self.me,
            hidden,
            text: Some(c.text),
            html: c.html.filter(|_| !hidden),
            home: c.media.is_some(),
            media: c.media,
            stamp: time,
            age: 0,
            at: now,
            shared: false,
            lost: false,
        });
    }

    /// The copy made here is of this device alone: nobody hears of it.
    pub fn stays(&mut self) {
        if let Some(h) = self.held.as_mut().filter(|h| h.source == self.me && !h.shared) {
            h.home = true;
        }
    }

    /// Another device has copy `id`, or its mailbox.
    pub fn shared(&mut self, id: Id) {
        if let Some(h) = self.held.as_mut().filter(|h| h.id == id) {
            h.shared = true;
        }
    }

    /// Nobody took copy `id`, and nobody is asked any more.
    pub fn lost(&mut self, id: Id) {
        if let Some(h) = self.held.as_mut().filter(|h| h.id == id) {
            h.lost = true;
        }
    }

    /// Ends what is over. True when the copy's lifetime ended now.
    pub fn tick(&mut self, now: u64) -> bool {
        let times = self.times;
        let alive = |h: &&mut Held| h.text.is_some() && h.age(now) >= h.life(&times);
        match self.held.as_mut().filter(alive) {
            Some(h) => {
                (h.text, h.html, h.media) = (None, None, None);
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

    fn waits(&self) -> Option<&Held> {
        self.held.as_ref().filter(|h| h.source == self.me && !h.shared && !h.home && h.text.is_some())
    }

    /// Whether the copy made here reached nobody.
    pub fn unsent(&self, now: u64) -> bool {
        self.waits().is_some_and(|h| h.lost || h.here(now) >= self.times.unsent)
    }

    /// When the copy turns unsent, if nobody takes it before.
    pub fn unsent_at(&self) -> Option<u64> {
        self.waits().map(|h| h.at.saturating_add(self.times.unsent))
    }

    /// Whether the copy is a hidden text that lives and this device only knows
    /// of.
    pub fn is_only_known(&self, now: u64) -> bool {
        self.held.as_ref().is_some_and(|h| h.hidden && h.text.is_none() && h.age(now) < self.times.hidden)
    }

    /// Whether the copy with this stamp, or a newer one, was here.
    pub fn knows(&self, stamp: Stamp) -> bool {
        stamp <= self.last
    }

    /// A copy came, when the time of the group is `group`; None while nobody is
    /// sure of that.
    pub fn take(&mut self, now: u64, group: Option<u64>, c: Came) -> Taken {
        if self.knows(c.stamp) {
            return Taken::Known;
        }
        if group.is_some_and(|g| c.stamp.time > g.saturating_add(AHEAD_MS)) {
            return Taken::Refused(code::AHEAD);
        }
        if c.age >= self.life(c.hidden) {
            return Taken::Refused(code::LATE);
        }
        self.last = c.stamp;
        if let Some(text) = c.text.as_ref().filter(|_| c.hidden) {
            self.hides(text);
        }
        self.held = Some(Held {
            id: c.stamp.id,
            source: c.source,
            hidden: c.hidden,
            text: c.text,
            html: c.html,
            media: None,
            stamp: c.stamp.time,
            age: c.age,
            at: now,
            shared: true,
            home: false,
            lost: false,
        });
        Taken::New
    }

    /// What a device keeps of its copies between two starts, with the time of
    /// the group: the newest one, so that none before it comes back. Not the
    /// copy itself.
    pub fn kept(&self, time: &GroupTime) -> Vec<u8> {
        Value::Map(Vec::from([
            (0, Value::Uint(VERSION)),
            (1, Value::Uint(self.last.time.min(cbor::MAX_INT))),
            (2, Value::Bytes(&self.last.id.0)),
            (3, time.keep()),
        ]))
        .encode()
    }

    /// Takes back what [`Clip::kept`] gave, and gives the time of the group.
    pub fn restore(&mut self, kept: &[u8]) -> Result<GroupTime, Error> {
        let v = cbor::decode(kept).map_err(|_| Error::Broken("copies/cbor"))?;
        match v.get(0).and_then(Value::as_uint) {
            Some(VERSION) => {}
            Some(older) if older < VERSION => return Err(Error::Older),
            _ => return Err(Error::Broken("copies/version")),
        }
        let time = v.get(1).and_then(Value::as_uint).ok_or(Error::Broken("copies/last"))?;
        let id = v.get(2).and_then(Value::as_bytes).and_then(|b| b.try_into().ok());
        self.last = Stamp { time, id: Id(id.ok_or(Error::Broken("copies/last"))?) };
        GroupTime::read(v.get(3).ok_or(Error::Broken("copies/time"))?)
    }
}

/// The version of the record.
const VERSION: u64 = 2;

#[cfg(test)]
mod tests;
