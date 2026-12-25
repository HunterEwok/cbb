// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The host is lost, and a device that was never in the group takes it with the
//! recovery key.

use cbb_core::bus::group::Recovery;
use cbb_core::bus::moving::{Copy, Means, look};
use cbb_core::bus::node::{Diagnostics, Parts};
use cbb_core::bus::owner::{OwnerKey, SEED};
use cbb_core::bus::records::{RecordName, Records as _};
use zeroize::Zeroizing;

use super::{EPOCH, Group, HOST, Owner};

/// What the owner has of the group: a copy of it, and the recovery key.
pub struct Kept {
    copy: Copy,
    key: Zeroizing<[u8; SEED]>,
}

impl Group<'_> {
    /// The group, off, gets a recovery key and a host with the records that a
    /// host of CBB has.
    pub fn recoverable(&mut self) {
        self.change_owner_key(1);
        let copy = self.desk.copies.load().unwrap().pop().unwrap().1;
        self.records[HOST].write(RecordName::GroupCopy, false, &copy).unwrap();
        self.records[HOST].write(RecordName::Owner, true, b"sealed").unwrap();
    }

    /// What the owner keeps of the group as it is now.
    pub fn kept(&mut self) -> Kept {
        let copy = Copy::of(&self.records[HOST].load().unwrap()).unwrap();
        Kept { copy, key: Owner::of(EPOCH + 2).signer().seed().unwrap() }
    }

    /// The host is lost. A new device takes its place and the group, without the
    /// lost one, and is on.
    pub fn recover(&mut self, kept: Kept) {
        let lost = self.ids[HOST];
        self.new_device(HOST);
        let means = |g: &Group<'_>| {
            let Parts { key, log, .. } = g.parts(HOST);
            Means { key, log, diagnostics: Diagnostics::Debug }
        };
        let offer = look(self.now, means(self), &[], kept.copy, kept.key).unwrap();
        let (recovery, _) = Recovery::random().unwrap();
        let owner = Box::new(OwnerKey::random().unwrap());
        let moved = offer.take(self.now, means(self), &[], owner, &recovery, &[lost], "New phone").unwrap();
        moved.keep(&mut self.records[HOST], b"sealed").unwrap();
        self.start(HOST).unwrap();
        self.ids[HOST] = self.member(HOST).standing().me.unwrap();
        assert_ne!(self.ids[HOST], lost);
        // Its name on the network of the test is the new one.
        self.start(HOST).unwrap();
    }
}
