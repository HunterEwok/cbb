// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The signed releases of CBB that the devices of a group have for each other
//! (docs/bus-exchange.md, "Releases"). This device says which one it has, and
//! takes a newer one from one other device: the signed files at once, an archive
//! when the program around asks for it. That program, the [`Place`](super::Place),
//! keeps the files and checks the signatures.

use std::fs::File;
use std::io::{self, Write};
use std::path::Path;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, Weak};

use cbb_api::v1 as api;
use cbb_core::bus::DeviceId;
use cbb_core::bus::content::{Contents, Item, Sink};
use cbb_core::bus::error::Error as BusError;
use cbb_core::bus::message::Object;
use cbb_core::bus::records::RecordError;
use zeroize::Zeroizing;

use super::content::{Shelf, system};
use super::{Cpb, Inner, bus_error, lock};
use crate::error;

/// So many contents are remembered that a device named and that were no release.
const REFUSED: usize = 64;

type Hash = [u8; 32];

/// What this device does about the releases of the others.
#[derive(Default)]
pub(super) struct Releases(Mutex<Looks>);

#[derive(Default)]
struct Looks {
    /// A thread takes the newest one, and has to look once more.
    on: bool,
    again: bool,
    /// What did not hold, by who named it. It is not asked for again.
    refused: Vec<(DeviceId, Hash)>,
}

/// What this device gives to the others: the files of the copies, and its release.
struct Gives {
    shelf: Shelf,
    engine: Weak<Inner>,
}

impl Contents for Gives {
    fn read(&mut self, sha: &Hash, offset: u64, length: usize) -> Result<Option<Zeroizing<Vec<u8>>>, RecordError> {
        if let Some(bytes) = self.shelf.read(sha, offset, length)? {
            return Ok(Some(bytes));
        }
        let path = self.engine.upgrade().and_then(|e| e.place.release_file(sha));
        path.map(|p| part(&p, offset, length).map_err(system("read"))).transpose()
    }
}

/// `length` bytes of the file at `path` from `offset` on, fewer at its end.
fn part(path: &Path, offset: u64, length: usize) -> io::Result<Zeroizing<Vec<u8>>> {
    use std::io::{Read as _, Seek as _, SeekFrom};
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(offset))?;
    let mut bytes = Zeroizing::new(Vec::with_capacity(length));
    file.take(length as u64).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Writes one content that comes from another device, and gives back where it
/// wrote it.
struct Writes<W>(Option<W>, Sender<Result<W, BusError>>);

impl<W: Write + Send> Sink for Writes<W> {
    fn write(&mut self, _: usize, bytes: &[u8]) -> Result<(), RecordError> {
        self.0.as_mut().map_or(Ok(()), |w| w.write_all(bytes)).map_err(system("write"))
    }

    fn end(&mut self, result: Result<(), BusError>) {
        if let Some(w) = self.0.take() {
            // One who no longer waits needs no answer.
            drop(self.1.send(result.map(|()| w)));
        }
    }
}

impl Inner {
    /// Has the others know which release is here, and gives it to them.
    pub(super) fn has_release(self: &Arc<Self>) {
        let (me, shelf) = (self.clone(), lock(&self.shelf).clone());
        // Asked there, so that the last answer is the one that stays. Err: it is in
        // no group, or its group stopped and says why.
        let _ = self.ask(move |m, now, _| {
            if let Some(shelf) = shelf {
                m.gives(Box::new(Gives { shelf, engine: Arc::downgrade(&me) }));
            }
            m.has_release(now, me.place.release());
            if !m.releases().is_empty() {
                me.look_for_release();
            }
        });
    }

    /// Another device has a release, or can give it only now. This may be the
    /// group's thread, so another one asks for it, one at a time.
    pub(super) fn look_for_release(self: &Arc<Self>) {
        let mut looks = lock(&self.releases.0);
        looks.again = true;
        if looks.on {
            return;
        }
        let me = self.clone();
        match std::thread::Builder::new().name("cbb-release".into()).spawn(move || me.take_releases()) {
            Ok(_) => looks.on = true,
            Err(e) => (self.setup.log)(&cbb_core::said!("a release of another device does not come: {}", e)),
        }
    }

    fn take_releases(self: &Arc<Self>) {
        while {
            let mut looks = lock(&self.releases.0);
            looks.on = std::mem::take(&mut looks.again);
            looks.on
        } {
            // Each device once: one that did not give it is asked again when it is
            // back.
            let mut asked = Vec::new();
            while let Some((from, name, set)) = self.newest(&asked) {
                asked.push((from, set.sha256));
                if let Err((why, holds)) = self.take_release(from, set) {
                    (self.setup.log)(&cbb_core::said!("the release of {} is not taken: {}", name, why));
                    if !holds {
                        self.refuse(from, set.sha256);
                    }
                }
            }
        }
    }

    /// The device with the newest release that this one lacks, but for those that
    /// were `asked`.
    fn newest(self: &Arc<Self>, asked: &[(DeviceId, Hash)]) -> Option<(DeviceId, String, Object)> {
        let all = self.ask(|m, _, names| {
            let all = m.releases().into_iter();
            all.map(|(d, r)| (d, names.device(d).name, r)).collect::<Vec<_>>()
        });
        // Err: the group ended.
        let mut all = all.unwrap_or_default();
        let refused = lock(&self.releases.0).refused.clone();
        all.retain(|(d, _, r)| {
            let this = (*d, r.set.sha256);
            !asked.contains(&this) && !refused.contains(&this) && self.place.wants_release(r)
        });
        let newest = all.into_iter().max_by_key(|(_, _, r)| (r.keys, r.channel));
        newest.map(|(d, name, r)| (d, name, r.set))
    }

    /// Takes the signed files `set` from `from`. The error has why not, and whether
    /// they may be good all the same.
    fn take_release(self: &Arc<Self>, from: DeviceId, set: Object) -> Result<(), (String, bool)> {
        let came = self.get_one(from, set, Vec::new());
        let bytes = came.map_err(|e| (format!("{}: {}", e.code, e.details), e.code != BusError::Damaged.code()))?;
        match self.place.takes_release(&bytes) {
            Ok(true) => {
                self.has_release();
                self.poke();
                Ok(())
            }
            Ok(false) => Err(("it is no newer than the one here".into(), false)),
            Err(why) => Err((why, false)),
        }
    }

    fn refuse(&self, from: DeviceId, set: Hash) {
        let refused = &mut lock(&self.releases.0).refused;
        if refused.len() >= REFUSED {
            refused.remove(0);
        }
        refused.push((from, set));
    }

    /// The content `o` of `from`, written to `to`.
    fn get_one<W: Write + Send + 'static>(self: &Arc<Self>, from: DeviceId, o: Object, to: W) -> Result<W, api::Error> {
        let (done, came) = channel();
        let items = vec![Item { sha256: o.sha256, size: o.length }];
        self.ask(move |m, now, _| m.fetch(now, from, items, Box::new(Writes(Some(to), done))))?;
        came.recv().map_err(|_| error::closed())?.map_err(|e| bus_error(&e))
    }
}

impl Cpb {
    /// The release here ([`Place::release`](super::Place::release)) is another one now,
    /// or has another archive.
    pub fn release_changed(&self) {
        self.inner.has_release();
    }

    /// Gets the archive with this SHA-256, `size` bytes long, from one of the
    /// devices that say they have it, and writes it to the new file `at`; one that
    /// does not give it whole is followed by the next. Whether it is there now.
    pub fn archive(&self, sha256: Hash, size: u64, at: &Path) -> Result<bool, api::Error> {
        let s = &self.inner;
        let mut asked: Vec<DeviceId> = Vec::new();
        loop {
            let mut has = s.ask(move |m, _, names| {
                let all = m.releases().into_iter().filter(|(_, r)| r.archives.contains(&sha256));
                all.map(|(d, _)| (d, names.device(d).name)).collect::<Vec<_>>()
            })?;
            has.retain(|(d, _)| !asked.contains(d));
            let Some((from, name)) = has.into_iter().next() else { return Ok(false) };
            asked.push(from);
            let kept = |e| bus_error(&BusError::Keep(e));
            let file = File::create(at).map_err(system("create")).map_err(kept)?;
            match s.get_one(from, Object { sha256, length: size }, file) {
                Ok(_) => {
                    (s.setup.log)(&cbb_core::said!("an archive of the release came from {}", name));
                    return Ok(true);
                }
                // The next device would not make room on this disk.
                Err(e) if e.code == kept(RecordError { code: 0, doing: "" }).code => return Err(e),
                Err(e) => (s.setup.log)(&cbb_core::said!(
                    "an archive of the release did not come from {}: {}: {}",
                    name,
                    e.code,
                    e.details
                )),
            }
        }
    }
}
