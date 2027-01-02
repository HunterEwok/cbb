// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The clipboard of a Mac and of Windows as a board. Both count the changes
//! of the clipboard and keep what is put there themselves, so the agent looks
//! at the counter, and knows its own writes by what the counter said after
//! them.

use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use super::Log;
use super::connector::{Board, Item, Takes, Target};
use super::stop::Stop;
use crate::error::Result;

/// How often the agent looks at the change counter.
const POLL_EVERY: Duration = Duration::from_millis(500);

/// How often an emptied clipboard is looked at, if programs fill it later:
/// for ten seconds.
const EMPTY_LOOKS: u32 = 20;

/// A clipboard with a change counter.
pub trait Pasteboard: Send + Sync + Sized + 'static {
    /// How long a program may take to put a copy there after it emptied the
    /// clipboard, which alone moves the counter; None where the two are one
    /// change.
    const FILLS_IN: Option<Duration> = None;
    /// The change counter.
    fn count(&self) -> i64;
    /// What the clipboard holds, None if nothing an Item has, with the
    /// counter of it. An error is one of the moment, such as another program
    /// that has the clipboard open: the same change can be read later.
    fn read(&self) -> Result<Held>;
    /// Puts an item into the clipboard; the counter after it.
    fn write(&self, it: &Item) -> Result<i64>;
    /// Empties the clipboard; the counter after it.
    fn clear(&self) -> Result<i64>;
    /// Where a remote paste goes in this session, if the agent is the one
    /// that pastes.
    fn target(_: &Watch<Self>) -> Option<&dyn Target> {
        None
    }
    /// Ends it.
    fn close(&self) {}
}

/// What a clipboard held at a count of its changes.
pub struct Held {
    pub count: i64,
    pub item: Result<Option<Item>>,
}

/// The counters that the watch knows.
#[derive(Default)]
struct Counts {
    /// The last one reported or written.
    seen: i64,
    /// The one after the last write, if the clipboard may still hold it.
    own: Option<i64>,
    /// The one whose reading failed for the moment, which is logged once.
    failed: Option<i64>,
    /// The one at which the clipboard was empty, and how often it has been
    /// looked at since.
    empty: Option<(i64, u32)>,
}

/// A clipboard with a change counter as a board. Its calls come one at a
/// time: none of these clipboards is for several threads at once.
pub struct Watch<P: Pasteboard> {
    pub board: P,
    pub log: Log,
    counts: Mutex<Counts>,
}

impl<P: Pasteboard> Watch<P> {
    pub fn new(board: P, log: &Log) -> Watch<P> {
        let counts = Mutex::new(Counts { seen: board.count(), ..Default::default() });
        Watch { board, log: log.clone(), counts }
    }

    fn lock(&self) -> MutexGuard<'_, Counts> {
        self.counts.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Looks at the clipboard: what it holds if it changed, other than by a
    /// write here. What cannot be read is logged, and the next copy is
    /// waited for.
    fn look(&self) -> Option<Item> {
        let mut c = self.lock();
        let now = self.board.count();
        if now == c.seen {
            return None;
        }
        if c.empty.is_none_or(|(count, _)| count != now)
            && let Some(wait) = P::FILLS_IN
        {
            std::thread::sleep(wait); // for all of the copy, a mark of a secret too
        }
        let held = match self.board.read() {
            Ok(held) => held,
            Err(e) => {
                if c.failed.replace(now) != Some(now) {
                    (self.log)(&cbb_core::said!("cbb: the clipboard cannot be read: {}", e.for_log()));
                }
                return None;
            }
        };
        if P::FILLS_IN.is_some() && c.own != Some(held.count) && matches!(held.item, Ok(None)) {
            let looks = c.empty.filter(|(count, _)| *count == held.count).map_or(1, |(_, n)| n + 1);
            c.empty = Some((held.count, looks));
            if looks < EMPTY_LOOKS {
                return None;
            }
        }
        c.seen = held.count;
        if c.own == Some(held.count) {
            return None;
        }
        held.item.unwrap_or_else(|e| {
            (self.log)(&cbb_core::said!("cbb: a copy is not synced: {}", e.for_log()));
            None
        })
    }
}

impl<P: Pasteboard> Board for Watch<P> {
    fn current(&self) -> Result<Option<Item>> {
        let mut c = self.lock();
        let held = self.board.read()?;
        c.seen = held.count;
        held.item
    }

    fn next(&self, stop: &Stop) -> Result<Option<Item>> {
        while !stop.wait(POLL_EVERY) {
            if let Some(it) = self.look() {
                return Ok(Some(it));
            }
        }
        Ok(None)
    }

    fn write(&self, it: &Item) -> Result<()> {
        let mut c = self.lock();
        // A write that fails before it changes anything leaves the one before
        // it, which is still to be cleared.
        let count = self.board.write(it)?;
        (c.seen, c.own) = (count, Some(count));
        Ok(())
    }

    fn settled(&self) -> Result<()> {
        Ok(()) // the system has it from the write on
    }

    fn clear_if_unchanged(&self) -> Result<()> {
        let mut c = self.lock();
        if c.own.is_some_and(|own| own == self.board.count()) {
            c.seen = self.board.clear()?;
            c.own = None;
        }
        Ok(())
    }

    fn holds(&self, _: &[u8]) -> bool {
        self.lock().own.is_some_and(|own| own == self.board.count())
    }

    fn takes(&self) -> Takes {
        Takes { images: true, files: true, html: true }
    }

    fn target(&self) -> Option<&dyn Target> {
        P::target(self)
    }

    fn close(&self) {
        self.board.close();
    }
}
