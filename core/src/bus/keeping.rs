// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! How the phones and computers of the group come to have the copy of it
//! (docs/bus-owner.md, "The copy of the group").
//!
//! The bus makes a new one at each change of the group owner. Each device says in
//! its state which one it keeps, and the host which one is the present one and by
//! what to ask for it. A device with an older one fetches it, as it does the
//! settings, and says its state again once the copy is on its disk.
//!
//! A change of the group waits for none of that: it is in force once the host
//! has the bus's copy with it on its own disk. The person sees which devices
//! have the present one ([`Member::has_copy`]).
//!
//! The person may take a device off those that keep one: it erases its copy then.
//! A device that leaves the group, is removed from it or hears that it is
//! closed erases the copy with everything else of the group.

use alloc::format;
use alloc::sync::Arc;

use cpb::device::names::Role;

use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::bus::group_copy::{Edition, Held, MAX_COPY, NAME};
use crate::bus::member::files::Thing;
use crate::bus::member::{Event, MAX_AGAIN_MS, Member};
use crate::bus::message::Object;
use crate::bus::records::{RecordName, Stored};

/// The copy of the group on one device.
#[derive(Default)]
pub(super) struct Keeping {
    held: Option<Arc<Held>>,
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

    /// When to look at it again.
    pub fn due(&self) -> Option<u64> {
        self.again
    }
}

/// The two ends of it on a device: what the host has to give, and what a device
/// does with a copy that came. How it gets from one to the other is below.
impl Member<'_> {
    /// The host keeps the bus's copy of the group as it is now, if the last one
    /// is of another time.
    pub(super) fn renew_copy(&mut self, now: u64) {
        let copied = self.node.copied();
        if !copied && self.keeping.again.is_some_and(|at| at > now) {
            return;
        }
        // Whatever is still to be done now is done, or says anew when it goes on.
        self.keeping.again = None;
        if !self.keeps_copy() {
            return self.drop_copy(now);
        }
        let Some((epoch, state)) = self.node.hosted().map(|h| h.state) else { return };
        let (held, signed) = (self.keeping.held().cloned(), self.settings().hash());
        let made = self.wall_at(now).unwrap_or(0);
        // A move makes its copy without the time.
        let dated = |h: &Held| h.made_ms > 0 || made == 0;
        let is = |h: &Held| h.edition == Edition { epoch, state } && h.settings.hash() == signed && dated(h);
        // The settings of the last change come a moment after it.
        if held.as_deref().is_some_and(is) || self.next().is_some_and(|next| next.hash() == self.node.settings_hash()) {
            return;
        }
        let recoveries = held.map(|h| h.recoveries.clone()).unwrap_or_default();
        let kept = self.kept().and_then(|records| Held::of_host(&records, made, &recoveries));
        // After a failed write the disk may still have those of the state before.
        let kept = kept.map(|held| held.filter(is));
        match kept.and_then(|held| held.map(|held| self.keep_copy(held)).transpose()) {
            // The others hear that there is a newer one.
            Ok(Some(())) => return self.meet_all(now),
            // The bus wrote none of this state yet, and it is looked at once it does.
            Ok(None) => {}
            Err(e) => self.problem(e),
        }
        self.keeping.again = Some(now.saturating_add(MAX_AGAIN_MS));
    }

    /// This device keeps no copy: one that it has goes from the disk.
    fn drop_copy(&mut self, now: u64) {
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
        self.node.records().write(name, true, held.record()).map_err(|error| Error::Record { name, error })?;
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

    /// The bytes of the copy `edition` came from the host. This device says to it
    /// which one it keeps now, and asks again for one that it could not keep.
    pub(super) fn group_copy_came(&mut self, now: u64, from: DeviceId, edition: Edition, bytes: &[u8]) {
        if !self.keeps_copy() || !self.is_host(from) || self.keeping.edition() >= edition {
            return;
        }
        match self.take_copy(edition, bytes) {
            Ok(()) => self.meet(now, from),
            Err(e) => {
                self.problem(e);
                self.host_again(now, from);
            }
        }
    }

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

    /// Which copy it keeps, for its state: the oldest one there could be when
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
    /// What the others ask the host for to get the copy.
    pub(super) fn copy_object(&self) -> Option<Object> {
        let host = self.node.standing().role == Role::Host;
        let held = self.keeping.held().filter(|_| host)?;
        Some(Object { sha256: *held.sha256(), length: u64::try_from(held.record().len()).ok()? })
    }

    /// The copy, if it is this content, on the host, for one that may keep it.
    pub(super) fn copy_as(&self, to: DeviceId, o: &Object) -> Option<&[u8]> {
        self.copy_object().filter(|kept| kept == o && self.should_keep(to))?;
        self.keeping.held().map(|held| held.record())
    }

    /// The host has the copy `edition`, which is the content `o`.
    pub(super) fn want_copy(&mut self, now: u64, from: DeviceId, edition: Edition, o: Object) {
        let older = self.keeps_copy() && self.keeping.edition() < edition;
        let known = |t: &Thing| matches!(t, Thing::GroupCopy(e, _) if *e >= edition);
        if older && usize::try_from(o.length).is_ok_and(|l| l <= MAX_COPY) && !self.gets(known) {
            self.get_all(now, from, None, Thing::GroupCopy(edition, Some(o)), 0);
        }
    }
}
