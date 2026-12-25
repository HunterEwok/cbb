// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Contents between two devices (docs/bus-exchange.md, "Files and long texts"): one
//! device names what it has by its SHA-256, the other asks for it, and it comes
//! in one transfer of the bus. The receiver says how far it came and names the
//! packets that were lost, and only those go again. After the end of a transfer
//! the next one brings what is missing. Nothing here does input or output: what
//! a device has it reads through [`Contents`], and what it gets goes to a
//! [`Sink`].

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::string::String;
use alloc::vec::Vec;

use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::bus::limits::{
    COMING, CONTENT_AWAY_MS, FILES, LIST, LOST_MS, QUIET_MS, QUIET_TIMES, TOOK, WINDOW, bytes_of, room_again,
};
use crate::bus::message::{Get, Given, Object, ROWS, Took};
use crate::bus::node::ExchangeId;
use crate::bus::records::RecordError;
use crate::cbor::{self, Value};
use crate::media::{Manifest, Part};
use crate::names::files_ok;

/// The images and files this device can give to others.
pub trait Contents: Send {
    /// `length` bytes from `offset` of the content with this SHA-256, fewer
    /// at its end; None when this device does not have it.
    fn read(
        &mut self,
        sha256: &[u8; 32],
        offset: u64,
        length: usize,
    ) -> Result<Option<Zeroizing<Vec<u8>>>, RecordError>;
}

/// Gets the images and files a device asked another one for.
pub trait Sink: Send {
    /// The next bytes of the item `item` of those asked for. An item comes
    /// after the one before it is whole; an error ends it all.
    fn write(&mut self, item: usize, bytes: &[u8]) -> Result<(), RecordError>;
    /// Everything came, and each item is what its SHA-256 says; or why not.
    /// The last call.
    fn end(&mut self, result: Result<(), Error>);
}

/// The SHA-256 of `bytes`, and their length.
pub fn object(bytes: &[u8]) -> Object {
    Object { sha256: Sha256::digest(bytes).into(), length: u64::try_from(bytes.len()).unwrap_or(u64::MAX) }
}

/// Whether other devices can save these images or files under their names.
pub fn media_ok(m: &Manifest) -> bool {
    m.validate().is_ok() && (!m.files() || files_ok(m.parts.iter().map(|p| (p.path.as_str(), p.dir))))
}

/// The list of the images or files of an offer: for each its type, its path,
/// its length, its SHA-256, and whether it is a folder. Each line is a document
/// of its own inside the list, so that [`FILES`] of them stay under the items
/// that a reader takes of one document. None when the list is too long, or no
/// list that another device takes.
pub fn write_list(m: &Manifest) -> Option<Vec<u8>> {
    if m.parts.len() > FILES || !media_ok(m) {
        return None;
    }
    let line = |p: &Part| {
        let mut m = Vec::new();
        m.extend((!p.kind.is_empty()).then_some((0, Value::Text(&p.kind))));
        m.extend((!p.path.is_empty()).then_some((1, Value::Text(&p.path))));
        m.extend((!p.dir).then(|| (2, Value::Uint(u64::try_from(p.size).unwrap_or(0)))));
        m.extend(p.sha256.as_ref().map(|h| (3, Value::Bytes(h))));
        m.extend(p.dir.then_some((4, Value::Uint(1))));
        Value::Map(m).encode()
    };
    let lines: Vec<Vec<u8>> = m.parts.iter().map(line).collect();
    let list = Value::Array(lines.iter().map(|l| Value::Bytes(l)).collect()).encode();
    (list.len() <= LIST).then_some(list)
}

/// Reads the list of an offer, whose files this device may save as they are
/// named.
pub fn read_list(b: &[u8]) -> Option<Manifest> {
    let v = cbor::decode(b).ok()?;
    let lines = v.as_array().filter(|l| l.len() <= FILES)?;
    let line = |l: &Value<'_>| {
        let l = cbor::decode(l.as_bytes()?).ok()?;
        l.as_map()?;
        let name = |key| l.get(key).map_or(Some(""), Value::as_text).map(String::from);
        let dir = l.get(4).and_then(Value::as_uint) == Some(1);
        let size = l.get(2).map_or(Some(0), Value::as_uint)?;
        let sha256 = l.get(3).and_then(Value::as_bytes).map(Vec::from);
        Some(Part { kind: name(0)?, path: name(1)?, dir, size: i64::try_from(size).ok()?, sha256 })
    };
    let parts: Vec<Part> = lines.iter().map(line).collect::<Option<_>>()?;
    let size = parts.iter().try_fold(0i64, |sum, p| sum.checked_add(p.size))?;
    Some(Manifest { size, parts }).filter(media_ok)
}

/// What the other device can ask for, each content once.
pub fn objects(m: &Manifest) -> BTreeSet<Object> {
    let object =
        |p: &Part| Some(Object { sha256: p.sha256.as_deref()?.try_into().ok()?, length: u64::try_from(p.size).ok()? });
    m.parts.iter().filter_map(object).collect()
}

/// An image or a file to ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    /// Its SHA-256.
    pub sha256: [u8; 32],
    /// Its size, not 0.
    pub size: u64,
}

/// The bytes of one packet.
const PACKET: u64 = bytes_of(1) as u64;

/// The packets of a content of `length` bytes.
fn packets(length: u64) -> u32 {
    u32::try_from(length.div_ceil(PACKET)).unwrap_or(u32::MAX)
}

/// Where the bytes go.
enum Goes {
    /// To the app.
    Out(Box<dyn Sink>),
    /// They stay here, for the thing with this number.
    Here(u64, Zeroizing<Vec<u8>>),
}

/// What the device has to do for a fetch.
pub(crate) enum Act {
    /// Nobody waits for the answer to this any more.
    Stop(ExchangeId),
    /// The rest of this transfer is not wanted.
    Discard(u32),
    /// The other device hears how far a content came.
    Tell(Took),
}

/// One content on its way.
struct Stream {
    item: usize,
    /// The question in which transfer it comes, and the answer.
    asked: Option<ExchangeId>,
    transfer: Option<u32>,
    /// The transfer before, which the other device may not know to be over.
    old: Option<u32>,
    /// The packets that came before this transfer, and those of it that came
    /// without a gap.
    before: u32,
    up_to: u32,
    /// Those behind a gap.
    early: BTreeMap<u32, Zeroizing<Vec<u8>>>,
    /// What came without a gap and is not written yet.
    whole: VecDeque<Zeroizing<Vec<u8>>>,
    /// How far the other device knows it came.
    told: u32,
    /// When the lost packets are named again, and the wait after that.
    lost_at: u64,
    lost_wait: u64,
}

impl Stream {
    fn new(item: usize) -> Stream {
        Stream {
            item,
            asked: None,
            transfer: None,
            old: None,
            before: 0,
            up_to: 0,
            early: BTreeMap::new(),
            whole: VecDeque::new(),
            told: 0,
            lost_at: u64::MAX,
            lost_wait: LOST_MS,
        }
    }

    /// The packets that are here.
    fn has(&self) -> u32 {
        self.before.saturating_add(self.up_to)
    }

    /// Something of it is on its way.
    fn comes(&self) -> bool {
        self.asked.is_some() || self.transfer.is_some()
    }

    /// Nothing more of it comes the way it came: the next transfer brings what is
    /// missing.
    fn again(&mut self, acts: &mut Vec<Act>) {
        acts.extend(self.asked.take().map(Act::Stop));
        if let Some(t) = self.transfer.take() {
            acts.push(Act::Discard(t));
            self.old = Some(t);
        }
        (self.before, self.up_to, self.told) = (self.has(), 0, 0);
        self.early.clear();
        (self.lost_at, self.lost_wait) = (u64::MAX, LOST_MS);
    }

    /// How far it came, with the gaps, and with `rest` everything behind the last
    /// packet that is here, of `count` packets.
    fn took(&self, transfer: u32, count: u32, rest: bool) -> Took {
        let mut lost = Vec::new();
        let mut next = self.up_to.saturating_add(1);
        for packet in self.early.keys() {
            if *packet > next {
                lost.push((next, packet.saturating_sub(1)));
            }
            next = packet.saturating_add(1);
        }
        if rest && next <= count {
            lost.push((next, count));
        }
        lost.truncate(ROWS);
        Took { transfer, up_to: self.up_to, lost }
    }
}

/// Contents on their way to this device.
pub(crate) struct Fetch {
    items: Vec<Item>,
    goes: Goes,
    /// The device that has them.
    pub from: DeviceId,
    /// Those that are on their way, in the order they are written in.
    streams: VecDeque<Stream>,
    /// The next item to ask for.
    next: usize,
    /// The SHA-256 of the item that is written now, as far as it came.
    hash: Sha256,
    /// When the device was heard last, or lost; and how often it was asked
    /// again since.
    heard: u64,
    again: u32,
    /// The device can be asked.
    near: bool,
    /// The bus or the other device had no room until then.
    later: u64,
    /// How long that was.
    paused: u64,
    acts: Vec<Act>,
}

/// How a fetch ended.
pub(crate) enum Over {
    /// The app has heard it.
    Told,
    /// The bytes of the thing with this number, or why there are none.
    Here(u64, Result<Zeroizing<Vec<u8>>, Error>),
}

impl Fetch {
    /// Images or files of `from`, for the app.
    pub fn new(now: u64, from: DeviceId, items: Vec<Item>, sink: Box<dyn Sink>) -> Fetch {
        Fetch::to(now, from, items, Goes::Out(sink))
    }

    /// One content of `from` for the core itself, which knows it by `number`.
    pub fn here(now: u64, from: DeviceId, o: Object, number: u64) -> Fetch {
        let item = Item { sha256: o.sha256, size: o.length };
        Fetch::to(now, from, Vec::from([item]), Goes::Here(number, Zeroizing::default()))
    }

    fn to(now: u64, from: DeviceId, items: Vec<Item>, goes: Goes) -> Fetch {
        Fetch {
            items,
            goes,
            from,
            streams: VecDeque::new(),
            next: 0,
            hash: Sha256::new(),
            heard: now,
            again: 0,
            near: false,
            later: 0,
            paused: 0,
            acts: Vec::new(),
        }
    }

    /// The last word of it.
    pub fn end(self, result: Result<(), Error>) -> Over {
        match self.goes {
            Goes::Out(mut sink) => {
                sink.end(result);
                Over::Told
            }
            Goes::Here(number, bytes) => Over::Here(number, result.map(|()| bytes)),
        }
    }

    /// What the device has to do now.
    pub fn acts(&mut self) -> Vec<Act> {
        core::mem::take(&mut self.acts)
    }

    /// Gives up everything that is on its way.
    pub fn stop(&mut self) {
        self.streams.iter_mut().for_each(|s| s.again(&mut self.acts));
    }

    /// Looks at the time: `near` says whether the device can be asked. Gives the
    /// result once it is over.
    pub fn look(&mut self, now: u64, near: bool) -> Option<Result<(), Error>> {
        if self.streams.is_empty() && self.items.get(self.next).is_none() {
            return Some(Ok(()));
        }
        let quiet = self.heard.saturating_add(QUIET_MS) <= now && self.streams.iter().any(Stream::comes);
        if self.near != near || quiet {
            // Nothing that was on its way comes any more.
            self.stop();
            self.again = if self.near == near { self.again.saturating_add(1) } else { 0 };
            (self.near, self.heard, self.later, self.paused) = (near, now, 0, 0);
        }
        for s in self.streams.iter_mut().filter(|s| s.lost_at <= now) {
            let Some(transfer) = s.transfer else { continue };
            let count = self.items.get(s.item).map_or(0, |i| packets(i.size)).saturating_sub(s.before);
            self.acts.push(Act::Tell(s.took(transfer, count, true)));
            s.lost_wait = s.lost_wait.saturating_mul(2);
            s.lost_at = now.saturating_add(s.lost_wait);
        }
        let away = !near && self.heard.saturating_add(CONTENT_AWAY_MS) <= now;
        (away || self.again >= QUIET_TIMES).then_some(Err(Error::Away))
    }

    /// Whether these are files, and not a long part of something else.
    pub fn is_files(&self) -> bool {
        matches!(self.goes, Goes::Out(_))
    }

    /// When to look at it again at the latest.
    pub fn due(&self) -> u64 {
        // While there is no room, nothing of it is late.
        let late = if self.later > 0 {
            self.later
        } else {
            self.heard.saturating_add(if self.near { QUIET_MS } else { CONTENT_AWAY_MS })
        };
        self.streams.iter().map(|s| s.lost_at).fold(late, u64::min)
    }

    /// The next content to ask for, if any; [`Fetch::asked`] says that it was.
    pub fn wants(&mut self, now: u64) -> Option<(usize, Get)> {
        if !self.near || self.later > now {
            return None;
        }
        self.later = 0;
        // Small ones come together, and a large one alone: what is not its turn
        // yet waits in the memory.
        while self.streams.len() < COMING
            && let Some(i) = self.items.get(self.next)
            && (self.streams.is_empty() || packets(i.size) <= WINDOW)
        {
            self.streams.push_back(Stream::new(self.next));
            self.next = self.next.saturating_add(1);
        }
        let items = &self.items;
        self.streams.iter().find_map(|s| {
            let i = items.get(s.item)?;
            let object = Object { sha256: i.sha256, length: i.size };
            let wanted = !s.comes() && s.has() < packets(i.size);
            wanted.then(|| (s.item, Get { object, from: s.has(), instead: s.old }))
        })
    }

    /// The item was asked for.
    pub fn asked(&mut self, now: u64, item: usize, exchange: ExchangeId) {
        if !self.streams.iter().any(Stream::comes) {
            self.heard = now;
        }
        if let Some(s) = self.streams.iter_mut().find(|s| s.item == item) {
            (s.asked, s.old) = (Some(exchange), None);
        }
    }

    /// There is no room now; the question `exchange` is asked again after a while.
    pub fn later(&mut self, now: u64, exchange: Option<ExchangeId>) {
        self.paused = room_again(self.paused);
        self.later = now.saturating_add(self.paused);
        let asked = |s: &&mut Stream| exchange.is_some() && s.asked == exchange;
        self.streams.iter_mut().filter(asked).for_each(|s| s.asked = None);
    }

    /// Whether `exchange` is one of this fetch.
    pub fn waits(&self, exchange: ExchangeId) -> bool {
        self.streams.iter().any(|s| s.asked == Some(exchange))
    }

    /// The other device gives what `exchange` asked for: at once, or in a transfer
    /// of which it sends nothing before it hears that this one is known here.
    pub fn given(&mut self, now: u64, exchange: ExchangeId, given: Given) -> Result<(), Error> {
        let Some(s) = self.streams.iter_mut().find(|s| s.asked == Some(exchange)) else { return Ok(()) };
        s.asked = None;
        (self.heard, self.again, self.paused) = (now, 0, 0);
        match given {
            Given::In(transfer) => {
                s.transfer = Some(transfer);
                s.lost_at = now.saturating_add(s.lost_wait);
                self.acts.push(Act::Tell(s.took(transfer, 0, false)));
                Ok(())
            }
            Given::Here(bytes) => {
                let size = self.items.get(s.item).map_or(0, |i| i.size);
                let rest = size.saturating_sub(u64::from(s.before).saturating_mul(PACKET));
                if u64::try_from(bytes.len()) != Ok(rest) {
                    return Err(Error::Damaged);
                }
                s.before = packets(size);
                s.whole.push_back(bytes);
                self.write()
            }
        }
    }

    /// Whether `transfer` brings something of this fetch.
    pub fn has(&self, transfer: u32) -> bool {
        self.streams.iter().any(|s| s.transfer == Some(transfer))
    }

    /// `transfer` is over, and what it did not bring is asked for.
    pub fn over(&mut self, transfer: u32) {
        let Some(s) = self.streams.iter_mut().find(|s| s.transfer == Some(transfer)) else { return };
        s.transfer = None;
        s.again(&mut self.acts);
    }

    /// The packet `packet` of `transfer` came.
    pub fn came(&mut self, now: u64, transfer: u32, packet: u32, bytes: Zeroizing<Vec<u8>>) -> Result<(), Error> {
        let Some(s) = self.streams.iter_mut().find(|s| s.transfer == Some(transfer)) else { return Ok(()) };
        let size = self.items.get(s.item).map_or(0, |i| i.size);
        let count = packets(size).saturating_sub(s.before);
        let at = u64::from(s.before).saturating_add(u64::from(packet)).saturating_sub(1).saturating_mul(PACKET);
        if packet > count || u64::try_from(bytes.len()) != Ok(size.saturating_sub(at).min(PACKET)) {
            return Err(Error::Damaged);
        }
        (self.heard, self.again) = (now, 0);
        (s.lost_wait, s.lost_at) = (LOST_MS, now.saturating_add(LOST_MS));
        let last = s.early.last_key_value().map_or(s.up_to, |(n, _)| *n);
        let gap = packet > last.saturating_add(1);
        s.early.insert(packet, bytes);
        while let Some(b) = s.early.remove(&s.up_to.saturating_add(1)) {
            s.up_to = s.up_to.saturating_add(1);
            s.whole.push_back(b);
        }
        if s.up_to == count {
            // The transfer ended with its last packet.
            s.transfer = None;
            s.lost_at = u64::MAX;
        } else if gap || s.up_to.saturating_sub(s.told) >= TOOK || s.up_to.saturating_add(1) == count {
            // The last packet goes only when all the others are here.
            s.told = s.up_to;
            self.acts.push(Act::Tell(s.took(transfer, count, false)));
        }
        self.write()
    }

    /// Writes what is here and whose turn it is.
    fn write(&mut self) -> Result<(), Error> {
        while let Some(s) = self.streams.front_mut() {
            let Some(i) = self.items.get(s.item) else { return Ok(()) };
            while let Some(bytes) = s.whole.pop_front() {
                self.hash.update(bytes.as_slice());
                match &mut self.goes {
                    Goes::Out(sink) => sink.write(s.item, &bytes).map_err(Error::Keep)?,
                    Goes::Here(_, whole) => {
                        // All of it at once, so that no copy of it stays behind.
                        if whole.is_empty() {
                            *whole = Zeroizing::new(Vec::with_capacity(usize::try_from(i.size).unwrap_or(0)));
                        }
                        whole.extend_from_slice(&bytes);
                    }
                }
            }
            if s.has() < packets(i.size) {
                return Ok(());
            }
            if self.hash.finalize_reset()[..] != i.sha256 {
                return Err(Error::Damaged);
            }
            self.streams.pop_front();
        }
        Ok(())
    }
}

/// A content on its way to another device.
pub(crate) struct Giving {
    /// Who gets it.
    pub to: DeviceId,
    /// Which one, and the transfer that has it.
    pub object: Object,
    pub transfer: u32,
    /// The packets that the other device had before, and those of this transfer.
    before: u32,
    count: u32,
    /// The highest packet that went, and how far the other device says it came.
    sent: u32,
    up_to: u32,
    /// The device knows the transfer.
    known: bool,
    /// The packets that go again.
    lost: Vec<(u32, u32)>,
    /// When it is given up, unless the device says something before.
    pub until: u64,
    /// What was read last, and where that begins.
    read: (u64, Zeroizing<Vec<u8>>),
}

impl Giving {
    /// The packets that a transfer has to bring for `g`; None when nothing is
    /// missing.
    pub fn count(g: &Get) -> Option<u32> {
        packets(g.object.length).checked_sub(g.from).filter(|n| *n > 0)
    }

    /// Where the bytes begin that `g` asks for.
    pub fn begins(g: &Get) -> u64 {
        u64::from(g.from).saturating_mul(PACKET)
    }

    /// What `g` asks for goes to `to` in `transfer`; `first` are the bytes from
    /// [`Giving::begins`] on.
    pub fn new(now: u64, to: DeviceId, g: &Get, transfer: u32, first: Zeroizing<Vec<u8>>) -> Giving {
        Giving {
            to,
            object: g.object,
            transfer,
            before: g.from,
            count: Giving::count(g).unwrap_or(0),
            sent: 0,
            up_to: 0,
            known: false,
            lost: Vec::new(),
            until: now.saturating_add(CONTENT_AWAY_MS),
            read: (Giving::begins(g), first),
        }
    }

    /// The device says how far it came.
    pub fn took(&mut self, now: u64, t: &Took) {
        self.known = true;
        self.until = now.saturating_add(CONTENT_AWAY_MS);
        self.up_to = self.up_to.max(t.up_to.min(self.sent));
        let (up_to, sent) = (self.up_to, self.sent);
        let row = |(first, last): &(u32, u32)| {
            let row = ((*first).max(up_to.saturating_add(1)), (*last).min(sent));
            (row.0 <= row.1).then_some(row)
        };
        self.lost = t.lost.iter().filter_map(row).collect();
    }

    /// The next packet that may go, and whether it is the last one: that one goes
    /// when the device has all the others, since nothing goes again after it.
    pub fn next(&self) -> Option<(u32, bool)> {
        if !self.known {
            return None;
        }
        if let Some((first, _)) = self.lost.first() {
            return Some((*first, false));
        }
        let next = self.sent.saturating_add(1);
        let last = next == self.count;
        let may = if last { self.up_to.saturating_add(1) == next } else { next <= self.up_to.saturating_add(WINDOW) };
        (may && next <= self.count).then_some((next, last))
    }

    /// The packet that [`Giving::next`] named went. True when it was the last one.
    pub fn went(&mut self, packet: u32) -> bool {
        if let Some(row) = self.lost.first_mut().filter(|row| row.0 == packet) {
            row.0 = packet.saturating_add(1);
            if row.0 > row.1 {
                self.lost.remove(0);
            }
            return false;
        }
        self.sent = packet;
        packet == self.count
    }

    /// Where the bytes of a packet begin in the content.
    pub fn at(&self, packet: u32) -> u64 {
        u64::from(self.before).saturating_add(u64::from(packet)).saturating_sub(1).saturating_mul(PACKET)
    }

    /// The bytes of a packet, when they were read; [`Giving::reads`] gives more.
    pub fn bytes(&self, packet: u32) -> Option<&[u8]> {
        let at = self.at(packet);
        let length = usize::try_from(self.object.length.saturating_sub(at).min(PACKET)).ok()?;
        let from = usize::try_from(at.checked_sub(self.read.0)?).ok()?;
        self.read.1.get(from..from.checked_add(length)?)
    }

    /// The bytes from `at` on were read.
    pub fn reads(&mut self, at: u64, bytes: Zeroizing<Vec<u8>>) {
        self.read = (at, bytes);
    }
}
