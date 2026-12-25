// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The host is lost, and a device that was never in the group takes it with the
//! recovery key.

use cbb_core::bus::group::Recovery;
use cbb_core::bus::group_copy::{Held, Recoveries};
use cbb_core::bus::mark::Says;
use cbb_core::bus::moving::{Key, Means, look};
use cbb_core::bus::node::{Diagnostics, Parts};
use cbb_core::bus::owner::Seed;
use cbb_core::bus::records::{RecordName, Records as _};

use super::{EPOCH, Group, HOST, Owner};

/// What the owner has of the group: a copy of it, and the recovery key.
pub struct Kept {
    copy: Held,
    key: Seed,
}

fn recovery_key() -> Seed {
    Owner::of(EPOCH + 2).signer().seed().unwrap()
}

impl Group<'_> {
    /// The group, off, gets a recovery key and a host with the records that a
    /// host of CBB has.
    pub fn recoverable(&mut self) {
        self.change_owner_key(1);
        let copy = self.desk.copies.load().unwrap().pop().unwrap().1;
        self.records[HOST].write(RecordName::GroupCopy, false, &copy).unwrap();
        self.records[HOST].write(RecordName::Owner, true, b"sealed").unwrap();
        let kept = self.records[HOST].load().unwrap();
        let first = Held::of_host(&kept, 1, &Recoveries::new(Some(&recovery_key()))).unwrap().unwrap();
        self.records[HOST].write(RecordName::KeptCopy, false, first.record()).unwrap();
    }

    /// What the owner keeps of the group as it is now. The mailboxes of the
    /// devices are in the settings that the owner signs, so they sign some.
    pub fn kept(&mut self) -> Kept {
        self.set_lifetimes(Some(240_000), None).unwrap();
        self.settle();
        let kept = self.records[HOST].load().unwrap();
        let (_, copy) = kept.iter().find(|(n, _)| *n == RecordName::KeptCopy).expect("the host keeps a copy");
        Kept { copy: Held::read(copy).unwrap(), key: recovery_key() }
    }

    /// The host is lost. A new device takes its place and the group, without the
    /// lost one, and is on.
    pub fn recover(&mut self, kept: Kept) {
        let lost = self.ids[HOST];
        self.new_device(HOST);
        let means = |g: &Group<'_>| {
            let Parts { key, log, .. } = g.parts(HOST);
            Means { key, log, diagnostics: Diagnostics::Debug, says: Says::default() }
        };
        let offer = look(self.now, means(self), &[], kept.copy, Key { seed: kept.key, place: None }).unwrap();
        let (recovery, _) = Recovery::random().unwrap();
        let moved = offer.take(self.now, means(self), &[], &[], &recovery, &[lost], "New phone").unwrap();
        moved.keep(&mut self.records[HOST], b"sealed").unwrap();
        self.start(HOST).unwrap();
        self.ids[HOST] = self.member(HOST).standing().me.unwrap();
        assert_ne!(self.ids[HOST], lost);
        // Its name on the network of the test is the new one.
        self.start(HOST).unwrap();
    }
}
