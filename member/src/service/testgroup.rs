// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The ready-made test group (testdata/bus) for the service's tests, and for
//! a build that reads the tests' hooks: with CBB_TEST_GROUP=host, one or two a
//! service in no group gets the records of that device of the group, and
//! starts in it from then on. The group's keys are published in this repository: never a release's.

#[path = "../../../core/tests/group/mod.rs"]
#[allow(dead_code, reason = "the tests of core/ use the rest of it")]
pub(super) mod group;

use std::path::Path;

use cbb_api::v1 as api;
use cbb_core::bus::node::Signer as _;
use cbb_core::bus::records::{RecordName, Records as _};
use cbb_engine::cpb::disk::{Disk, Vault};
use cbb_engine::cpb::owner::Safe;
use group::{Change, EPOCH, Group, HOST, Owner};

/// The keys of the group owner in the second epoch of the group: the key of
/// the first one is not kept.
pub(super) fn keys(group: &Group, vault: &dyn Vault) -> Result<Safe, api::Error> {
    let key = Owner::of(EPOCH + 1).signer();
    Safe::new(vault, key.private(), key.public_key(), &group.closure_in(EPOCH + 1))
}

/// Puts the records of the device `me` of the group into `dir`, as if it had
/// joined there; a device in a group keeps its own. The host also has the keys
/// of the group owner, whose next key has taken over; the others hear of that
/// from it.
pub(super) fn fill(dir: &Path, me: usize, vault: &dyn Vault) -> Result<(), api::Error> {
    let mut disk = Disk::create(dir, vault)?;
    let mut group = Group::new();
    if me == HOST {
        group.owner(Change::Keys(EPOCH + 1)).unwrap();
        let safe = keys(&group, vault)?.record()?;
        group.records[me].write(RecordName::Owner, true, &safe).unwrap();
    }
    let mut records = group.records[me].load().unwrap_or_default();
    records.push((RecordName::Local, group.recognizes(me)));
    for (name, bytes) in records {
        let kept = disk.write(name, true, &bytes);
        kept.map_err(|e| api::Error { code: "records/files".into(), details: e.to_string(), ..Default::default() })?;
    }
    disk.stand()
}

/// The group CBB_TEST_GROUP asks for. A device that is in it already keeps
/// its records; anything else that keeps it from the disk is logged.
#[cfg(feature = "testhooks")]
pub(super) fn asked(dir: &Path, vault: &dyn Vault, log: &dyn Fn(&str)) {
    let Some(name) = crate::testbuild::env_os("CBB_TEST_GROUP") else { return };
    if let Some(me) = ["host", "one", "two"].iter().position(|d| name == *d) {
        match fill(dir, me, vault) {
            Err(e) if e.code != "group/already" => {
                log(&cbb_core::said!("cbb: no test group: {}: {}", e.code, e.details))
            }
            _ => {}
        }
    }
}
