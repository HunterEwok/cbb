// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Images and files between two devices of the group (docs/bus-exchange.md, "Files and
//! long texts"): this device sends them to one that saves them or pastes them,
//! and gets those of others.

use std::sync::mpsc::channel;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use cbb_api::v1::{self as api, event::Event as E, response::Result as R};
use cbb_core::bus::DeviceId;
use cbb_core::bus::command::{End, Outcome};
use cbb_core::bus::content::objects;
use cbb_core::bus::error::Error as BusError;
use cbb_core::bus::member::Member;
use cbb_core::bus::message::{Arrived, Id, Purpose};
use cbb_core::media::Manifest;

use super::content::{self, Fetched, Outgoing};
use super::received::Received;
use super::{Cpb, Inner, bus_error, lock, show};
use crate::{Answer, error};

/// What came for a paste stays here this long after it was offered.
const PASTES: Duration = Duration::from_secs(600);
/// And this much of it at once.
const OFFERS: usize = 16;
/// The files that wait here for the person are at most this many times as much
/// as the device takes at once.
const LOTS: u64 = 4;

/// Images or files that another device wants to paste here.
struct Offer {
    id: Id,
    since: Instant,
    /// None while they are on their way.
    here: Option<Result<Fetched, api::Error>>,
}

/// Those there are, and who waits for one.
#[derive(Default)]
pub(super) struct Offers {
    all: Mutex<Vec<Offer>>,
    news: Condvar,
}

impl Offers {
    fn begin(&self, id: Id) {
        let mut all = lock(&self.all);
        all.retain(|o| o.since.elapsed() < PASTES);
        if all.len() >= OFFERS {
            all.remove(0);
        }
        all.push(Offer { id, since: Instant::now(), here: None });
    }

    fn end(&self, id: Id, here: Result<Fetched, api::Error>) {
        if let Some(o) = lock(&self.all).iter_mut().find(|o| o.id == id) {
            o.here = Some(here);
        }
        self.news.notify_all();
    }

    fn has(&self, id: Id) -> bool {
        lock(&self.all).iter().any(|o| o.id == id)
    }

    /// The offer `id` once it is whole, or why it is not; None when there is
    /// none.
    fn get(&self, id: Id) -> Option<Result<Fetched, api::Error>> {
        let waits = |all: &mut Vec<Offer>| all.iter().any(|o| o.id == id && o.here.is_none());
        let all = self.news.wait_while(lock(&self.all), waits).unwrap_or_else(PoisonError::into_inner);
        all.iter().find(|o| o.id == id)?.here.clone()
    }

    /// The group ended: nothing more comes.
    pub fn close(&self) {
        lock(&self.all).clear();
        self.news.notify_all();
    }
}

impl Inner {
    /// Another device offers images or files. It runs on the group's thread, so
    /// another one gets them.
    pub(super) fn offered(self: &Arc<Self>, m: &Member<'_>, from: DeviceId, id: Id, to: Purpose, media: Arc<Manifest>) {
        if to == Purpose::Paste {
            self.offers.begin(id);
        }
        let (me, name) = (self.clone(), self.names(m).device(from));
        let run = move || {
            let how = me.gets(from, &name, id, to, media);
            // A paste follows once they are here. Err: the group ended, and nobody
            // waits.
            let _ = me.ask(move |m, now, _| m.arrived(now, from, id, how));
        };
        if let Err(e) = std::thread::Builder::new().name("cbb-files".into()).spawn(run) {
            (self.setup.log)(&cbb_core::said!("files of another device do not come: {e}"));
            self.offers.end(id, Err(error::bug("engine/thread", e.to_string())));
        }
    }

    fn gets(
        self: &Arc<Self>,
        from: DeviceId,
        name: &api::DeviceRef,
        id: Id,
        to: Purpose,
        media: Arc<Manifest>,
    ) -> Arrived {
        let size = u64::try_from(media.size).unwrap_or(u64::MAX);
        let received = self.received();
        if to == Purpose::Files
            && let Some(r) = &received
            && r.size().saturating_add(size) > self.place.most().0.saturating_mul(LOTS)
        {
            (self.setup.log)(&cbb_core::said!("files of {} are not taken: others still wait here", name.name));
            return Arrived::NoRoom;
        }
        // The person waits for files; a paste only shows once it is there.
        let all = || objects(&media).iter().fold(0, |sum: u64, o| sum.saturating_add(o.length));
        let comes = (to == Purpose::Files).then(|| self.progress.comes(id, name.clone(), all()));
        let came = self.shelf().and_then(|shelf| {
            let ask = |items, sink| {
                let sink = comes.iter().fold(sink, |sink, c| c.counts(sink));
                self.ask(move |m, now, _| m.fetch(now, from, items, sink))
            };
            Ok(Fetched::sealed(media.clone(), shelf.fetch(&media, u64::MAX, ask)?))
        });
        let kept = match to {
            Purpose::Paste => {
                self.offers.end(id, came.clone());
                came.map(drop)
            }
            Purpose::Files => came.and_then(|media| {
                let received = received.ok_or_else(|| error::unavailable("files of other devices"))?;
                let files = received.keep(id, name, &media, show::wall_ms())?;
                self.emit(E::ClipFilesArrived(files));
                self.poke();
                Ok(())
            }),
        };
        let Err(e) = kept else { return Arrived::Saved };
        (self.setup.log)(&cbb_core::said!(
            "files of {} did not arrive: {}: {} ({})",
            name.name,
            e.code,
            e.message,
            e.details
        ));
        if e.code == BusError::Damaged.code() { Arrived::Damaged } else { Arrived::Failed }
    }

    /// Where the files wait that others send, if this device takes any.
    pub(super) fn received(&self) -> Option<Received<'_>> {
        Some(Received::new(self.place.received()?, &*self.place, &self.received_key, &self.setup.log))
    }

    /// What this device takes of the others' images and files.
    pub(super) fn takes(&self, m: &mut Member<'_>, now: u64) {
        let (straight, server) = self.place.most();
        m.most_files(straight, server);
        m.takes_files(now, self.place.received().is_some());
    }
}

impl Cpb {
    /// The images or files `id` that another device sent for a paste, or for
    /// this one to save.
    pub(super) fn came(&self, id: Id) -> Option<Result<Fetched, api::Error>> {
        let s = &self.inner;
        s.offers.get(id).or_else(|| s.received().and_then(|r| r.get(id)).map(Ok))
    }

    /// Whether another device sent images or files `id` to paste here, which may
    /// still be on their way.
    pub fn offered(&self, id: &[u8]) -> bool {
        id.try_into().is_ok_and(|id| self.inner.offers.has(Id(id)))
    }

    /// The files that wait here for the person, the oldest first.
    pub fn files(&self) -> Vec<api::Files> {
        self.inner.received().map(|r| r.list()).unwrap_or_default()
    }

    /// The files on their way, as the last event said.
    pub fn moving(&self) -> Vec<api::FilesMoving> {
        self.inner.progress.said()
    }

    /// The files `id` that wait here, which need no group any more.
    pub fn waiting(&self, id: &[u8]) -> Option<Fetched> {
        self.inner.received()?.get(Id(id.try_into().ok()?))
    }

    /// Saves the files that wait here under the ID that `m` names, whatever
    /// became of the group. What is here was taken already, so only the `max` of
    /// the asker refuses it. None when none wait under it.
    pub(super) fn save_waiting(&self, m: &api::ClipMedia) -> Option<Answer> {
        let files = self.waiting(&m.copy)?;
        let max = if m.max == 0 { u64::MAX } else { m.max };
        let saved = content::fits(&files.manifest, max).and_then(|()| files.save(m.into.as_ref()));
        Some(saved.map(|parts| R::ClipMedia(api::ClipMediaResult { parts })))
    }

    /// The person has the files `id`.
    pub fn files_took(&self, id: &[u8]) -> Result<(), api::Error> {
        let id = id.try_into().map(Id).ok();
        let took = self.inner.received().zip(id).map(|(r, id)| r.took(id)).transpose()?;
        match took {
            Some(true) => Ok(()),
            _ => Err(error::refused("clip/gone", "These files are no longer here.")),
        }
    }

    /// Sends images or files to one device, which saves them. It waits until
    /// that device has them all, or says why not. Before any event about them
    /// `began` gets their ID, on the group's thread.
    pub fn send_files(
        &self,
        device: &[u8],
        media: Outgoing,
        began: impl FnOnce(&[u8]) + Send + 'static,
    ) -> Result<(), api::Error> {
        self.gives(device, media, true, |m, now, to, media, end| m.send_files(now, to, media, end), began)
    }

    /// Pastes images or files on one device, and Enter after them with `enter`;
    /// `began` is as above.
    pub fn paste_files(
        &self,
        device: &[u8],
        media: Outgoing,
        enter: bool,
        began: impl FnOnce(&[u8]) + Send + 'static,
    ) -> Result<(), api::Error> {
        let paste = move |m: &mut Member<'_>, now: u64, to: DeviceId, media: &Manifest, end: End| {
            m.paste_files(now, to, media, enter, end)
        };
        self.gives(device, media, false, paste, began)
    }

    fn gives(
        &self,
        device: &[u8],
        media: Outgoing,
        wakes: bool,
        f: impl FnOnce(&mut Member<'_>, u64, DeviceId, &Manifest, End) -> Result<Id, BusError> + Send + 'static,
        began: impl FnOnce(&[u8]) + Send + 'static,
    ) -> Result<(), api::Error> {
        let s = &self.inner;
        // Files go from one device to the other only while both are there: a closed phone is
        // woken first.
        let to = self.reached(device, false, wakes)?;
        let media = s.shelf()?.put(media)?;
        self.waits(to, move |m, now, end| f(m, now, to, &media, end).map(|id| began(&id.0)).map_err(|e| bus_error(&e)))
    }

    /// Does `f` for the device `to`, and waits for the outcome that it gives to its last
    /// argument.
    pub(super) fn waits(
        &self,
        to: DeviceId,
        f: impl FnOnce(&mut Member<'_>, u64, End) -> Result<(), api::Error> + Send + 'static,
    ) -> Result<(), api::Error> {
        let (tell, told) = channel();
        let end: End = Box::new(move |o| drop(tell.send(o)));
        self.inner.ask(move |m, now, _| f(m, now, end))??;
        // The core always says one. A group that stopped says nothing any more,
        // and may have sent it.
        let o = told.recv().unwrap_or(Outcome::Unknown);
        let away = o == Outcome::Away;
        let ended = super::orders::ended_as(o);
        if away { ended.map_err(|e| self.inner.wakes.why(to, e)) } else { ended }
    }
}
