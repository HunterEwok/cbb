// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! How far the files are that go between this device and the others
//! (docs/bus-exchange.md, "How far files are"): what goes out the core counts, what comes
//! for the person is counted here as it is written. The app hears of both
//! in one event.

use std::sync::{Arc, Mutex};

use cbb_api::v1::{self as api, event::Event as E};
use cbb_core::bus::content::Sink;
use cbb_core::bus::error::Error as BusError;
use cbb_core::bus::member::Member;
use cbb_core::bus::message::Id;
use cbb_core::bus::records::RecordError;

use super::{Inner, lock};

/// The app hears of the bytes at most this often.
const EVERY_MS: u64 = 500;

/// Files that come here for the person.
struct Coming {
    id: Id,
    from: api::DeviceRef,
    /// The bytes that are written here. A mutex, not an AtomicU64, which 32-bit
    /// MIPS has not.
    done: Arc<Mutex<u64>>,
    total: u64,
}

#[derive(Default)]
struct Said {
    /// What the app heard last, and when.
    list: Vec<api::FilesMoving>,
    at: u64,
}

/// The files on their way.
#[derive(Default)]
pub(super) struct Progress {
    coming: Mutex<Vec<Coming>>,
    said: Mutex<Said>,
}

/// Files are on their way here until it is dropped.
pub(super) struct Comes<'a> {
    progress: &'a Progress,
    id: Id,
    done: Arc<Mutex<u64>>,
}

impl Comes<'_> {
    /// Counts what goes into `sink`.
    pub fn counts(&self, sink: Box<dyn Sink>) -> Box<dyn Sink> {
        Box::new(Counted { sink, done: self.done.clone() })
    }
}

impl Drop for Comes<'_> {
    fn drop(&mut self) {
        lock(&self.progress.coming).retain(|c| c.id != self.id);
    }
}

struct Counted {
    sink: Box<dyn Sink>,
    done: Arc<Mutex<u64>>,
}

impl Sink for Counted {
    fn write(&mut self, item: usize, bytes: &[u8]) -> Result<(), RecordError> {
        self.sink.write(item, bytes)?;
        let mut done = lock(&self.done);
        *done = done.saturating_add(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
        Ok(())
    }

    fn end(&mut self, result: Result<(), BusError>) {
        self.sink.end(result);
    }
}

/// Files that are all there are not on their way: until the other device says
/// so, a byte is missing.
fn under(done: u64, total: u64) -> u64 {
    done.min(total.saturating_sub(1))
}

impl Progress {
    /// The files `id` of `from`, `total` bytes, come here from now on.
    pub fn comes(&self, id: Id, from: api::DeviceRef, total: u64) -> Comes<'_> {
        let done = Arc::<Mutex<u64>>::default();
        lock(&self.coming).push(Coming { id, from, done: done.clone(), total });
        Comes { progress: self, id, done }
    }

    fn here(&self) -> Vec<api::FilesMoving> {
        let coming = lock(&self.coming);
        let moving = coming.iter().filter(|c| c.total > 0).map(|c| api::FilesMoving {
            id: c.id.0.to_vec(),
            device: Some(c.from.clone()),
            incoming: true,
            done: under(*lock(&c.done), c.total),
            total: c.total,
        });
        moving.collect()
    }

    /// What the app has to hear at `now` of `list`, the files on their way; or
    /// when to ask again. A beginning and an end it hears at once.
    fn news(&self, now: u64, list: Vec<api::FilesMoving>) -> Result<api::ClipFilesMoving, Option<u64>> {
        let mut said = lock(&self.said);
        if list == said.list {
            return Err(None);
        }
        let of = |l: &[api::FilesMoving]| l.iter().map(|f| (f.incoming, f.id.clone())).collect::<Vec<_>>();
        let next = said.at.saturating_add(EVERY_MS);
        if now < next && of(&list) == of(&said.list) {
            return Err(Some(next));
        }
        *said = Said { list: list.clone(), at: now };
        Ok(api::ClipFilesMoving { moving: list })
    }

    /// The files on their way, as the app heard it last.
    pub fn said(&self) -> Vec<api::FilesMoving> {
        lock(&self.said).list.clone()
    }
}

impl Inner {
    /// Tells the app how far the files are, if it is time. It runs on the group's
    /// thread, and gives when it wants to run again at the latest.
    pub(super) fn tells_progress(&self, m: &Member<'_>, now: u64) -> Option<u64> {
        let mut list = self.progress.here();
        let mut going = m.going().filter(|g| g.total > 0).peekable();
        if going.peek().is_some() {
            let names = self.names(m);
            list.extend(going.map(|g| api::FilesMoving {
                id: g.id.0.to_vec(),
                device: Some(names.device(g.to)),
                incoming: false,
                done: under(g.done, g.total),
                total: g.total,
            }));
        }
        match self.progress.news(now, list) {
            Ok(news) => {
                self.emit(E::ClipFilesMoving(news));
                None
            }
            Err(again) => again,
        }
    }

    /// The group ended, and nothing is on its way any more.
    pub(super) fn no_progress(&self) {
        if let Ok(news) = self.progress.news(0, Vec::new()) {
            self.emit(E::ClipFilesMoving(news));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moving(id: u8, done: u64) -> api::FilesMoving {
        api::FilesMoving { id: vec![id], done, total: 100, ..Default::default() }
    }

    #[test]
    fn a_beginning_and_an_end_are_told_at_once_and_the_bytes_not_more_often() {
        let p = Progress::default();
        let told = |list: Vec<api::FilesMoving>| Ok(api::ClipFilesMoving { moving: list });
        assert_eq!(p.news(1000, vec![]), Err(None), "nothing began");
        assert_eq!(p.news(1000, vec![moving(1, 0)]), told(vec![moving(1, 0)]));
        assert_eq!(p.news(1001, vec![moving(1, 0)]), Err(None), "nothing moved");
        assert_eq!(p.news(1001, vec![moving(1, 5)]), Err(Some(1500)));
        assert_eq!(p.said(), [moving(1, 0)]);
        assert_eq!(p.news(1500, vec![moving(1, 9)]), told(vec![moving(1, 9)]));
        assert_eq!(p.news(1501, vec![moving(1, 9), moving(2, 0)]), told(vec![moving(1, 9), moving(2, 0)]));
        assert_eq!(p.news(1502, vec![moving(2, 0)]), told(vec![moving(2, 0)]));
        assert_eq!(p.news(1503, vec![]), told(vec![]));
    }

    #[test]
    fn what_comes_is_counted_as_it_is_written_and_ends_short_of_all() {
        struct To;
        impl Sink for To {
            fn write(&mut self, item: usize, _: &[u8]) -> Result<(), RecordError> {
                if item > 0 { Err(RecordError { code: 28, doing: "write" }) } else { Ok(()) }
            }
            fn end(&mut self, _: Result<(), BusError>) {}
        }
        let p = Progress::default();
        let from = api::DeviceRef { name: "mac".into(), ..Default::default() };
        let comes = p.comes(Id([7; 16]), from.clone(), 10);
        let folder = p.comes(Id([8; 16]), from, 0);
        let mut sink = comes.counts(Box::new(To));
        let done = || p.here().iter().map(|f| (f.id[0], f.incoming, f.done, f.total)).collect::<Vec<_>>();
        sink.write(0, &[0; 6]).unwrap();
        assert!(sink.write(1, &[0; 3]).is_err(), "what was not written does not count");
        assert_eq!(done(), [(7, true, 6, 10)], "empty folders are there at once");
        sink.write(0, &[0; 4]).unwrap();
        assert_eq!(done(), [(7, true, 9, 10)], "they are not kept yet");
        drop((comes, folder));
        assert_eq!(done(), []);
    }
}
