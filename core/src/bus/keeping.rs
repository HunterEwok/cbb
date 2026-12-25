// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! How the phones and computers of the group come to have the copy of it
//! (docs/bus-owner.md, "The copy of the group").
//!
//! The bus makes a new one at each change of the group owner. Each device says in
//! its `hello` which one it keeps; the host tells it of a newer one, and the
//! device fetches it by its hash, as it does images. Once it is on the disk the
//! device says so. Until then the host tells it again.
//!
//! A change of the group waits for none of that: it is in force once the host
//! has the bus's copy with it on its own disk. The person sees which devices
//! have the present one ([`Member::has_copy`]).
//!
//! The person may take a device off those that keep one: it erases its copy then.
//! A device that leaves the group, is removed from it or hears that it is
//! closed erases the copy with everything else of the group.

use alloc::boxed::Box;
use alloc::format;
use alloc::sync::Arc;
use alloc::vec::Vec;

use cpb::device::names::Role;
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::content::{Fetch, Item, Sink, Step};
use crate::bus::error::Error;
use crate::bus::group_copy::{Edition, Held, MAX_COPY, NAME};
use crate::bus::member::{Answer, Event, MAX_AGAIN_MS, Member};
use crate::bus::message::{Body, CopyNotice, Get, Id, Message, Range, protocol};
use crate::bus::records::{RecordError, RecordName, Stored};
use crate::sync::Mutex;

/// The bytes of a copy as they come.
#[derive(Clone, Default)]
struct Came(Arc<Mutex<Vec<u8>>>);

impl Sink for Came {
    fn write(&mut self, _: usize, bytes: &[u8]) -> Result<(), RecordError> {
        self.0.lock().extend_from_slice(bytes);
        Ok(())
    }

    // What came whole says the fetch.
    fn end(&mut self, _: Result<(), Error>) {}
}

/// A copy on its way to this device.
struct Coming {
    edition: Edition,
    from: DeviceId,
    /// The message that told of it, which gets the answer.
    message: Id,
    fetch: Fetch,
    bytes: Came,
}

/// The copy of the group on one device.
#[derive(Default)]
pub(super) struct Keeping {
    held: Option<Arc<Held>>,
    coming: Option<Coming>,
    /// When the host tries again to write one.
    again: Option<u64>,
}

impl Keeping {
    /// What the `records` of a device have.
    pub fn restore(records: &[Stored]) -> Result<Keeping, Error> {
        let kept = records.iter().find(|(n, _)| *n == RecordName::KeptCopy);
        let held = kept.map(|(_, kept)| Held::read(kept)).transpose()?.map(Arc::new);
        Ok(Keeping { held, ..Keeping::default() })
    }

    /// The copy this device keeps.
    pub fn held(&self) -> Option<&Arc<Held>> {
        self.held.as_ref()
    }

    fn edition(&self) -> Edition {
        self.held.as_ref().map(|h| h.edition).unwrap_or_default()
    }

    /// The range that `g` asks for, if it is of the copy.
    pub fn range(&self, g: &Get, length: usize) -> Option<Zeroizing<Vec<u8>>> {
        let held = self.held.as_ref().filter(|h| *h.sha256() == g.sha256)?;
        let from = usize::try_from(g.offset).ok()?;
        let end = from.saturating_add(length).min(held.record().len());
        Some(Zeroizing::new(held.record().get(from..end).unwrap_or_default().to_vec()))
    }

    /// When to look at it again.
    pub fn due(&self) -> Option<u64> {
        self.coming.as_ref().and_then(|c| c.fetch.due()).into_iter().chain(self.again).min()
    }
}

/// The two ends of it on a device: what the host has to give, and what a device
/// does with a copy that came. How it gets from one to the other is below.
impl Member<'_> {
    /// The host keeps the bus's copy of the group as it is now, if the last one
    /// is of another time.
    pub(super) fn renew_copy(&mut self, now: u64) {
        if self.keeping.again.is_some_and(|at| at > now) {
            return;
        }
        if !self.keeps_copy() {
            return self.drop_copy(now);
        }
        let Some((epoch, state)) = self.node.hosted().map(|h| h.state) else { return };
        let (held, signed) = (self.keeping.held().cloned(), self.settings().hash());
        let made = self.wall_at(now).unwrap_or(0);
        // A move makes its copy without the time.
        let dated = |h: &Held| h.made_ms > 0 || made == 0;
        let is = |h: &Arc<Held>| h.edition == Edition { epoch, state } && h.settings.hash() == signed && dated(h);
        // The settings of the last change come a moment after it.
        if held.as_ref().is_some_and(is) || self.next().is_some_and(|next| next.hash() == self.node.settings_hash()) {
            return;
        }
        self.keeping.again = None;
        let recoveries = held.map(|h| h.recoveries.clone()).unwrap_or_default();
        let kept = self.kept().and_then(|records| Held::of_host(&records, made, &recoveries));
        let done = kept.and_then(|held| held.map_or(Ok(()), |held| self.keep_copy(held)));
        if let Err(e) = done {
            self.keeping.again = Some(now.saturating_add(MAX_AGAIN_MS));
            self.problem(e);
        }
    }

    /// This device keeps no copy: one that it has goes from the disk.
    fn drop_copy(&mut self, now: u64) {
        self.keeping.coming = None;
        self.keeping.again = None;
        if self.keeping.held.is_none() {
            return;
        }
        let name = RecordName::KeptCopy;
        if let Err(error) = self.node.records().delete(name) {
            self.keeping.again = Some(now.saturating_add(MAX_AGAIN_MS));
            return self.problem(Error::Record { name, error });
        }
        self.node.log("the copy of the group is gone: this device keeps none");
        self.keeping.held = None;
        self.push(Event::Devices);
    }

    /// Keeps this copy in the place of the one before.
    fn keep_copy(&mut self, held: Held) -> Result<(), Error> {
        let name = RecordName::KeptCopy;
        self.node.records().write(name, false, held.record()).map_err(|error| Error::Record { name, error })?;
        let Edition { epoch, state } = held.edition;
        let length = held.record().len();
        self.node.log(&format!("the copy of the group is {epoch}.{state}: {length} bytes"));
        self.keeping.held = Some(Arc::new(held));
        self.push(Event::Devices);
        Ok(())
    }

    /// The former recovery key called `name` is gone: the person destroyed the
    /// sheet, or this device erased it from the YubiKey. False when there is no
    /// such key here.
    pub fn recovery_key_gone(&mut self, name: &[u8; NAME]) -> Result<bool, Error> {
        let Some(held) = self.keeping.held().cloned() else { return Ok(false) };
        let Some(left) = held.recoveries.gone(name) else { return Ok(false) };
        self.keep_copy(Held::new(held.edition, held.made_ms, &held.settings, &left, held.group())?)?;
        Ok(true)
    }

    /// The bytes of the copy `edition` came from the host: whether this device
    /// keeps it now.
    fn take_copy(&mut self, edition: Edition, bytes: &[u8]) -> Result<(), Error> {
        let held = Held::read(bytes)?;
        if held.edition != edition {
            return Err(Error::Broken("copy/edition"));
        }
        self.keep_copy(held)
    }
}

/// Where the copy is.
impl Member<'_> {
    /// The copy of the group that this device keeps.
    pub fn group_copy(&self) -> Option<&Arc<Held>> {
        self.keeping.held()
    }

    /// Whether this device keeps a copy: the host does, and of the others each
    /// phone and computer that the person lets.
    pub(super) fn keeps_copy(&self) -> bool {
        let s = self.node.standing();
        let lets = s.role == Role::Host || s.me.is_none_or(|me| self.settings().lets_keep(me));
        lets && self.about().says().kind.keeps_copy()
    }

    /// Which copy it keeps, for its `hello`: the oldest one there could be when
    /// it has none, and None when it keeps none at all.
    pub(super) fn says_copy(&self) -> Option<Edition> {
        self.keeps_copy().then(|| self.keeping.edition())
    }

    /// Whether the settings say that `device` keeps a copy.
    pub(super) fn should_keep(&self, device: DeviceId) -> bool {
        self.settings().lets_keep(device) && self.settings().says(device).kind.keeps_copy()
    }

    /// On the host, which copy the others should have.
    pub(super) fn present_copy(&self) -> Option<Edition> {
        let host = self.node.standing().role == Role::Host;
        self.keeping.held().filter(|_| host).map(|h| h.edition)
    }
}

/// How a copy goes from the host to a device.
impl Member<'_> {
    /// The host tells `to` of the copy when it keeps an older one.
    pub(super) fn give_copy(&mut self, now: u64, to: DeviceId) -> Result<bool, Error> {
        let host = self.node.standing().role == Role::Host;
        let held = self.keeping.held().filter(|_| host).cloned();
        // One that was let only now said that it keeps none. Before it said
        // anything in this meeting it may not have the group state yet.
        let has = self.copy_of(to).unwrap_or_default();
        let keeps = self.should_keep(to) && self.has_met(to);
        let Some(held) = held.filter(|h| keeps && has < h.edition) else {
            self.gives_no_copy(to);
            return Ok(false);
        };
        let Some(id) = self.copy_due(now, to, held.edition)? else { return Ok(false) };
        let size = u64::try_from(held.record().len()).unwrap_or(u64::MAX);
        let body = Body::GroupCopy(CopyNotice { edition: held.edition, sha256: *held.sha256(), size });
        self.node.send(to, protocol::CONTROL, Message { id, re: None, body }.encode());
        Ok(true)
    }

    /// The host told of its copy in the message `id`.
    pub(super) fn copy_told(&mut self, now: u64, from: DeviceId, id: Id, n: &CopyNotice) -> Answer {
        if !self.keeps_copy() {
            return Answer::Refused("unsupported".into());
        }
        if self.keeping.held().is_some_and(|h| h.edition >= n.edition) {
            return Answer::Ok;
        }
        if n.size == 0 || usize::try_from(n.size).map_or(true, |size| size > MAX_COPY) {
            return Answer::Refused("length".into());
        }
        match &mut self.keeping.coming {
            Some(c) if (c.edition, c.from) == (n.edition, from) => c.message = id,
            coming => {
                let bytes = Came::default();
                let item = Item { sha256: n.sha256, size: n.size };
                let fetch = Fetch::new(now, from, Vec::from([item]), Box::new(bytes.clone()));
                *coming = Some(Coming { edition: n.edition, from, message: id, fetch, bytes });
            }
        }
        // It hears once the copy is on the disk.
        Answer::None
    }

    /// Asks for what is due of the copy on its way. True when it gave the node
    /// something.
    pub(super) fn fetch_copy(&mut self, now: u64) -> Result<bool, Error> {
        let Some(c) = &mut self.keeping.coming else { return Ok(false) };
        let from = c.from;
        c.fetch.hears(|d| self.node.coming(d, protocol::CONTENT));
        let near: Vec<DeviceId> = self.talks().into_iter().filter(|d| *d == from).collect();
        let Some(c) = &mut self.keeping.coming else { return Ok(false) };
        match c.fetch.step(now, &near)? {
            Step::Ask(to, gets) => {
                for (id, get) in gets {
                    self.node.send(to, protocol::CONTENT, Message { id, re: None, body: Body::Get(get) }.encode());
                }
                Ok(true)
            }
            Step::Wait => Ok(false),
            Step::Over(result) => {
                let Some(c) = self.keeping.coming.take() else { return Ok(false) };
                let bytes = core::mem::take(&mut *c.bytes.0.lock());
                if let Err(e) = result.and_then(|()| self.take_copy(c.edition, &bytes)) {
                    // Without an answer the host tells of it again.
                    self.node.log(&format!("the copy of the group from {from:?} did not come: {e}"));
                    return Ok(false);
                }
                let m = Message { id: Id::random()?, re: Some(c.message), body: Body::Ok };
                self.node.send(from, protocol::CONTROL, m.encode());
                Ok(true)
            }
        }
    }

    /// Whether the message `re` asked for a part of the copy; `r` is the part,
    /// None when `from` does not give it.
    pub(super) fn copy_came(&mut self, now: u64, from: DeviceId, re: Id, r: Option<&Range>) -> Result<bool, Error> {
        let Some(c) = self.keeping.coming.as_mut().filter(|c| c.fetch.asked(re)) else { return Ok(false) };
        let taken = match r {
            Some(r) => c.fetch.came(now, from, re, r.clone()),
            None => {
                c.fetch.refused(now, from);
                Ok(())
            }
        };
        if let Err(e) = taken {
            self.keeping.coming = None;
            self.node.log(&format!("the copy of the group from {from:?} did not come: {e}"));
        }
        Ok(true)
    }
}
