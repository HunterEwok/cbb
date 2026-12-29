// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The host takes in what an admin brings without asking its person
//! (docs/bus-owner.md, "The locks of the admins"). The core keeps the locks and
//! the secrets for as long as they are good; what opens them is the engine's.

use cbb_core::bus::locks::{AdminSecret, SECRET};
use cbb_core::bus::mark::KeyPlace;
use cbb_core::bus::records::RecordName;
use zeroize::Zeroizing;

use super::*;

const LOCK: &[u8] = b"a lock of the engine";

fn secret() -> AdminSecret {
    AdminSecret::from_bytes(&[0xa7; SECRET]).unwrap()
}

impl Home {
    /// The group owner says whether what admins bring comes in alone.
    fn set_alone(&mut self, on: bool) {
        let (now, owner) = (self.now, self.owner());
        self.host().set_alone(now, owner, on).unwrap();
        self.run();
    }

    fn admin(&mut self, device: DeviceId, on: bool) {
        let (now, owner) = (self.now, self.owner());
        self.host().set_admin(now, owner, device, on).unwrap();
        self.run();
    }

    /// The host has a lock of the admin `at` from now on, if it may.
    fn locks(&mut self, at: usize) -> bool {
        let id = self.devices[at].id();
        self.host().keep_lock(id, Zeroizing::new(LOCK.to_vec())).unwrap()
    }

    fn has_lock(&mut self, at: usize) -> bool {
        let id = self.devices[at].id();
        self.host().lock_of(id).is_some()
    }

    /// The device `at` keeps its secret, as the engine sealed it, if it may.
    fn keeps_secret(&mut self, at: usize) -> bool {
        self.devices[at].member.keep_admin_secret(Zeroizing::new(b"sealed".to_vec())).unwrap()
    }

    /// The admin `at` brings the code of a new device, with its secret.
    fn brings(&mut self, at: usize, name: &'static str) -> DeviceId {
        let (_, shown) = self.new_device(name, None);
        let now = self.now;
        self.devices[at].member.carry(now, &link(&shown), Some(secret())).unwrap();
        self.run();
        let (new, by) = self.asked();
        assert_eq!(by, Some(self.devices[at].id()));
        new
    }

    /// Whether a record of the device `at` has these bytes.
    fn keeps(&self, at: usize, bytes: &[u8]) -> bool {
        let kept = self.devices[at].records.clone().load().unwrap();
        kept.iter().any(|(_, r)| r.windows(bytes.len()).any(|w| w == bytes))
    }

    fn has_record(&self, at: usize, name: RecordName) -> bool {
        self.devices[at].records.clone().load().unwrap().iter().any(|(n, _)| *n == name)
    }
}

/// Only the group owner allows it, and until then nobody has a lock or a secret.
#[test]
fn nobody_has_a_lock_before_the_group_owner_allows_it() {
    let mut home = Home::with_admins(&["Admin"]);
    let admin = home.devices[1].id();
    assert!(!home.host().settings().alone && !home.host().trusts(admin));
    assert!(!home.locks(1) && !home.keeps_secret(1));
    // A secret that comes nevertheless opens nothing.
    home.brings(1, "Phone");
    assert!(!home.host().gives_lock(admin));
    assert_eq!(home.host().take_secret(admin), None);
    home.refuse();

    let (now, owner) = (home.now, home.owner());
    assert!(home.devices[1].member.set_alone(now, owner, true).is_err(), "a member sets nothing");
    home.set_alone(true);
    for at in [HOST, 1] {
        assert!(home.devices[at].member.settings().alone, "every device knows it");
    }
    assert!(home.host().trusts(admin) && home.devices[1].member.is_trusted());
    assert!(!home.has_lock(1), "the person at the host lets its first device in");
    assert!(home.keeps_secret(1) && home.locks(1) && home.has_lock(1));
    assert!(!home.devices[1].member.keep_lock(admin, Zeroizing::new(LOCK.to_vec())).unwrap(), "only on the host");
}

/// The secret is with the host for one device, is given once, and goes with the
/// code however that ends.
#[test]
fn the_host_has_the_secret_for_one_device() {
    let mut home = Home::with_admins(&["Admin", "Other"]);
    home.set_alone(true);
    let (admin, other) = (home.devices[1].id(), home.devices[2].id());
    let new = home.brings(1, "Phone");
    assert!(home.host().gives_lock(admin) && !home.host().gives_lock(other));
    assert_eq!(home.host().take_secret(other), None, "it is of another admin");
    assert_eq!(home.host().take_secret(admin), Some(secret()));
    assert_eq!(home.host().take_secret(admin), None);
    assert!(home.host().still_asks(new));
    home.admit(new, "Phone");
    assert!(!home.host().still_asks(new));

    // The person refuses the next one, and it is late for another one.
    home.wait(3_000);
    home.brings(1, "Watch");
    home.refuse();
    assert_eq!(home.host().take_secret(admin), None);
    home.wait(3_000);
    home.brings(1, "Tablet");
    home.wait(LIVES + 60_000);
    assert_eq!(home.host().take_secret(admin), None);

    for at in 0..home.devices.len() {
        assert!(!home.keeps(at, secret().as_bytes()), "{at} wrote it down");
    }
    assert!(!home.said().contains("a7a7") && !home.said().contains("167, 167"));
}

/// A lock goes by itself with what it rests on.
#[test]
fn a_lock_goes_with_the_trust() {
    let begin = || {
        let mut home = Home::with_admins(&["Admin", "Other"]);
        home.set_alone(true);
        assert!(home.locks(1) && home.locks(2) && home.keeps_secret(1));
        assert!(home.has_record(HOST, RecordName::Locks) && home.has_record(1, RecordName::AdminSecret));
        home
    };
    // The one is no admin any more.
    let mut home = begin();
    let admin = home.devices[1].id();
    home.admin(admin, false);
    assert!(!home.has_lock(1) && home.has_lock(2));
    assert!(!home.has_record(1, RecordName::AdminSecret));
    // An admin again, it begins anew.
    home.admin(admin, true);
    assert!(!home.has_lock(1) && home.devices[1].member.admin_secret().is_none());

    // It is removed.
    let mut home = begin();
    let (now, owner, admin) = (home.now, home.owner(), home.devices[1].id());
    home.host().remove(now, owner, &[admin]).unwrap();
    home.run();
    assert!(home.host().lock_of(admin).is_none() && home.has_lock(2));

    // The group owner wants every question again.
    let mut home = begin();
    home.set_alone(false);
    assert!(!home.has_lock(1) && !home.has_lock(2));
    assert!(!home.keeps(HOST, LOCK), "nothing of them is on the disk");
    assert!(!home.has_record(HOST, RecordName::Locks) && !home.has_record(1, RecordName::AdminSecret));
    home.set_alone(true);
    assert!(!home.has_lock(1), "they do not come back");
}

/// The person at the host has it ask about one admin again.
#[test]
fn the_host_erases_a_lock_at_any_time() {
    let mut home = Home::with_admins(&["Admin", "Other"]);
    home.set_alone(true);
    assert!(home.locks(1) && home.locks(2));
    let admin = home.devices[1].id();
    assert!(home.host().erase_lock(admin).unwrap());
    assert!(!home.has_lock(1) && home.has_lock(2));
    assert!(!home.host().erase_lock(admin).unwrap(), "there is none");
    assert!(home.devices[1].member.erase_lock(admin).is_err(), "a member has none");
    // The next device it brings gives it one again.
    home.brings(1, "Phone");
    assert!(home.host().gives_lock(admin));
}

#[test]
fn the_locks_outlive_a_restart() {
    let mut home = Home::with_admins(&["Admin"]);
    home.set_alone(true);
    assert!(home.locks(1) && home.keeps_secret(1));
    home.restart(HOST, "host");
    home.restart(1, "Admin");
    home.wait(30_000);
    assert!(home.has_lock(1), "{}", home.said());
    assert!(home.devices[1].member.admin_secret().is_some());
}

/// An admin whose key can be copied off its disk has the person asked each time.
#[test]
fn an_admin_with_its_key_in_a_file_has_no_lock() {
    let mut home = Home::new();
    home.about = phone(KeyPlace::File);
    let at = home.member("Admin");
    let admin = home.devices[at].id();
    home.admin(admin, true);
    home.set_alone(true);
    home.devices[HOST].steps();
    assert!(!home.host().trusts(admin) && !home.locks(at));
    home.brings(at, "Phone");
    assert!(!home.host().gives_lock(admin));
    assert_eq!(home.host().take_secret(admin), None);
}
