// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Images and files between two devices (docs/bus.md, "Images and files"): a
//! copy lists them with their SHA-256, and a device that wants them asks for
//! one range after another. Nothing here does input or output: what a
//! device has it reads through [`Contents`], and what it gets goes to a
//! [`Sink`].

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::vec::Vec;

use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::bus::message::{Get, Id, Range};
use crate::bus::records::RecordError;

/// How much a device asks for at once. With its header such a range fits the
/// packets the bus remembers of a transfer, so they may come in any order.
const RANGE: u64 = 255 << 10;
/// What is asked for and did not come yet, at most: in bytes, and in ranges.
const ASKED: u64 = 512 << 10;
const ASKS: usize = 16;
/// A device that is silent this long is asked again, and after so many times
/// another one is.
const QUIET_MS: u64 = 5_000;
const TIMES: u32 = 3;
/// How long a device that has the content is waited for.
const AWAY_MS: u64 = 30_000;

/// The ranges on their way to one device at most, and their bytes; then the
/// same to all devices, which bounds the memory they take here.
const TO_ONE: (usize, usize) = (32, 4 << 20);
const TO_ALL: (usize, usize) = (256, 16 << 20);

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

/// Gets the images and files a device asked the others for.
pub trait Sink: Send {
    /// The next bytes of the item `item` of those asked for. An item comes
    /// after the one before it is whole; an error ends it all.
    fn write(&mut self, item: usize, bytes: &[u8]) -> Result<(), RecordError>;
    /// Everything came, and each item is what its SHA-256 says; or why not.
    /// The last call.
    fn end(&mut self, result: Result<(), Error>);
}

/// An image or a file to ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    /// Its SHA-256.
    pub sha256: [u8; 32],
    /// Its size, not 0.
    pub size: u64,
}

/// A range on its way.
struct Ask {
    message: Id,
    item: usize,
    get: Get,
    came: Option<Zeroizing<Vec<u8>>>,
}

/// Some images or files on their way to this device.
pub(crate) struct Fetch {
    items: Vec<Item>,
    sink: Box<dyn Sink>,
    source: DeviceId,
    /// The device asked, and those that do not have it or do not answer.
    from: Option<DeviceId>,
    without: Vec<DeviceId>,
    asks: VecDeque<Ask>,
    /// The next range to ask for: its item, and where it begins.
    next: (usize, u64),
    /// The SHA-256 of the item that is written now, as far as it came.
    hash: Sha256,
    /// When the device was heard last, or lost; and how often it was asked
    /// again since.
    heard: u64,
    again: u32,
}

/// What a fetch wants after a look at it.
pub(crate) enum Step {
    /// These go to the device.
    Ask(DeviceId, Vec<(Id, Get)>),
    /// Nothing now.
    Wait,
    /// It is over.
    Over(Result<(), Error>),
}

impl Fetch {
    pub fn new(now: u64, source: DeviceId, items: Vec<Item>, sink: Box<dyn Sink>) -> Fetch {
        Fetch {
            items,
            sink,
            source,
            from: None,
            without: Vec::new(),
            asks: VecDeque::new(),
            next: (0, 0),
            hash: Sha256::new(),
            heard: now,
            again: 0,
        }
    }

    /// The last word to the sink.
    pub fn end(&mut self, result: Result<(), Error>) {
        self.sink.end(result);
    }

    /// What is due, with the devices `near` that may be asked.
    pub fn step(&mut self, now: u64, near: &[DeviceId]) -> Result<Step, Error> {
        if self.asks.is_empty() && self.items.get(self.next.0).is_none() {
            return Ok(Step::Over(Ok(())));
        }
        let mut again = false;
        match self.from {
            Some(d) if !near.contains(&d) => self.leaves(now),
            Some(d) if self.heard.saturating_add(QUIET_MS) <= now => {
                self.again = self.again.saturating_add(1);
                self.heard = now;
                again = true;
                if self.again >= TIMES {
                    self.without.push(d);
                    self.leaves(now);
                }
            }
            _ => {}
        }
        let from = match self.from {
            Some(d) => d,
            None => {
                let may = |d: &&DeviceId| !self.without.contains(d);
                let source = Some(&self.source).filter(|d| near.contains(d)).filter(may);
                let Some(d) = source.or_else(|| near.iter().find(may)).copied() else {
                    let until = self.heard.saturating_add(AWAY_MS);
                    // The device it was copied on does not have it any more.
                    let gone = self.without.contains(&self.source);
                    let over = gone || until <= now;
                    return Ok(if over { Step::Over(Err(Error::Away)) } else { Step::Wait });
                };
                (self.from, self.again, self.heard, again) = (Some(d), 0, now, true);
                d
            }
        };
        let mut gets = Vec::new();
        if again {
            for a in self.asks.iter_mut().filter(|a| a.came.is_none()) {
                // Another ID: what the last device still says is not its
                // answer.
                a.message = Id::random()?;
                gets.push((a.message, a.get));
            }
        }
        while let Some((item, get)) = self.ask() {
            let message = Id::random()?;
            self.asks.push_back(Ask { message, item, get, came: None });
            gets.push((message, get));
        }
        Ok(if gets.is_empty() { Step::Wait } else { Step::Ask(from, gets) })
    }

    /// `coming` says when a packet of a device came last: one that sends a
    /// long range slowly is not silent.
    pub fn hears(&mut self, coming: impl FnOnce(DeviceId) -> Option<u64>) {
        if let Some(at) = self.from.and_then(coming) {
            self.heard = self.heard.max(at);
        }
    }

    /// When to look at it again at the latest.
    pub fn due(&self) -> Option<u64> {
        let wait = if self.from.is_some() { QUIET_MS } else { AWAY_MS };
        Some(self.heard.saturating_add(wait))
    }

    fn leaves(&mut self, now: u64) {
        (self.from, self.heard) = (None, now);
    }

    /// The next range, while there is room for it.
    fn ask(&mut self) -> Option<(usize, Get)> {
        let (item, offset) = self.next;
        let Item { sha256, size } = *self.items.get(item)?;
        let asked = self.asks.iter().fold(0u64, |sum, a| sum.saturating_add(a.get.length));
        if self.asks.len() >= ASKS || asked >= ASKED {
            return None;
        }
        let length = size.saturating_sub(offset).min(RANGE);
        let end = offset.saturating_add(length);
        self.next = if end >= size { (item.saturating_add(1), 0) } else { (item, end) };
        Some((item, Get { sha256, offset, length }))
    }

    /// Whether the message `re` is one of this fetch.
    pub fn asked(&self, re: Id) -> bool {
        self.asks.iter().any(|a| a.message == re)
    }

    /// `from` does not give what the message asked for.
    pub fn refused(&mut self, now: u64, from: DeviceId) {
        if self.from == Some(from) {
            self.without.push(from);
            self.leaves(now);
        }
    }

    /// The answer to the message `re` came.
    pub fn came(&mut self, now: u64, from: DeviceId, re: Id, r: Range) -> Result<(), Error> {
        let Some(a) = self.asks.iter_mut().find(|a| a.message == re) else { return Ok(()) };
        let whole = u64::try_from(r.bytes.len()) == Ok(a.get.length);
        if !whole || (r.sha256, r.offset) != (a.get.sha256, a.get.offset) {
            self.refused(now, from);
            return Ok(());
        }
        a.came = Some(r.bytes);
        (self.heard, self.again) = (now, 0);
        while let Some(a) = self.asks.pop_front_if(|a| a.came.is_some()) {
            let bytes = a.came.unwrap_or_default();
            self.hash.update(bytes.as_slice());
            self.sink.write(a.item, &bytes).map_err(Error::Keep)?;
            let end = a.get.offset.saturating_add(a.get.length);
            if self.items.get(a.item).is_some_and(|i| i.size == end) && self.hash.finalize_reset()[..] != a.get.sha256 {
                return Err(Error::Damaged);
            }
        }
        Ok(())
    }
}

/// The ranges this device gives, on their way in the node.
#[derive(Default)]
pub struct Given(Vec<OnItsWay>);

struct OnItsWay {
    to: DeviceId,
    /// The node's token of the message.
    token: u64,
    length: usize,
}

impl Given {
    /// Whether `length` bytes more may go to `to` now. `waits` says whether a
    /// message is still on its way.
    pub fn room(&mut self, to: DeviceId, length: usize, waits: impl Fn(u64) -> bool) -> bool {
        self.0.retain(|g| waits(g.token));
        let (mut one, mut all) = ((1usize, length), (1usize, length));
        for g in &self.0 {
            for sum in [Some(&mut all), (g.to == to).then_some(&mut one)].into_iter().flatten() {
                *sum = (sum.0.saturating_add(1), sum.1.saturating_add(g.length));
            }
        }
        let within = |sum: (usize, usize), most: (usize, usize)| sum.0 <= most.0 && sum.1 <= most.1;
        within(one, TO_ONE) && within(all, TO_ALL)
    }

    pub fn went(&mut self, to: DeviceId, token: u64, length: usize) {
        self.0.push(OnItsWay { to, token, length });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many ranges of `length` bytes go before there is no room, to
    /// devices one after another.
    fn go(given: &mut Given, devices: u8, length: usize) -> usize {
        let mut went = 0;
        for d in (0..devices).cycle() {
            let to = DeviceId([d; 32]);
            if !given.room(to, length, |_| true) {
                break;
            }
            given.went(to, went as u64, length);
            went += 1;
        }
        went
    }

    #[test]
    fn what_is_given_at_once_has_a_limit_for_one_device_and_for_all() {
        assert_eq!(go(&mut Given::default(), 1, 1), 32);
        assert_eq!(go(&mut Given::default(), 1, 1 << 20), 4);
        assert_eq!(go(&mut Given::default(), 100, 1), 256);
        let mut given = Given::default();
        assert_eq!(go(&mut given, 100, 1 << 20), 16);
        // One that arrived makes room for one.
        let to = DeviceId([200; 32]);
        assert!(!given.room(to, 1, |_| true));
        assert!(given.room(to, 1 << 20, |token| token != 3));
        assert!(!given.room(to, (1 << 20) + 1, |_| true));
    }
}
