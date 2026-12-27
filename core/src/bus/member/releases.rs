// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The signed releases of CBB that the devices of a group have for each other
//! (docs/bus-exchange.md, "Releases"): each says which one it has, and gives it
//! to whoever asks, as a content. Whether a release is signed is not checked here:
//! the app of who gets it does.

use alloc::vec::Vec;

use super::{Event, Member, Other};
use crate::bus::DeviceId;
use crate::bus::message::{Object, Release};

impl Member<'_> {
    /// The release that this device has for the others from now on; None for
    /// none. What it names has to be among what [`Member::gives`] reads from.
    pub fn has_release(&mut self, now: u64, release: Option<Release>) {
        if self.release != release {
            self.release = release;
            self.meet_all(now);
        }
    }

    /// The releases that others have, and that can be asked for at once
    /// ([`Member::fetch`]): straight, or over a server without a limit.
    pub fn releases(&self) -> Vec<(DeviceId, Release)> {
        let roomy = self.waiting.is_none().then(|| self.roomy());
        let of = |(d, o): (&DeviceId, &Other)| Some((*d, o.release.clone().filter(|_| o.gives_files(roomy))?));
        self.others.iter().filter_map(of).collect()
    }

    /// Whether `o` is part of the release that this device has.
    pub(super) fn of_release(&self, o: &Object) -> bool {
        self.release.as_ref().is_some_and(|r| r.set == *o || r.archives.contains(&o.sha256))
    }

    /// `from` said which release it has.
    pub(super) fn release_said(&mut self, from: DeviceId, release: Option<Release>) {
        let Some(o) = self.others.get_mut(&from).filter(|o| o.release != release) else { return };
        (o.release, o.release_told) = (release, false);
    }

    /// The app hears of each release once it can come from the device that has it,
    /// and again after the way to that device was lost.
    pub(super) fn releases_due(&mut self) {
        let roomy = self.waiting.is_none().then(|| self.roomy());
        let mut news = false;
        for o in self.others.values_mut() {
            let told = o.release.is_some() && o.gives_files(roomy);
            news |= told && !o.release_told;
            o.release_told = told;
        }
        if news {
            self.events.push_back(Event::Release);
        }
    }
}

impl Other {
    /// Whether files can come from it now: `roomy` says whether the server of this
    /// device has no limit, and None that this device takes no part in the exchange.
    fn gives_files(&self, roomy: Option<bool>) -> bool {
        self.talks() && roomy.is_some_and(|roomy| self.near || roomy)
    }
}
