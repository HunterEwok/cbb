// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The ready-made test group (testdata/bus) for the service's tests, and for
//! a build that reads the tests' hooks: with CBB_TEST_GROUP=1 the service
//! opens as that group's host, the other three off, and its records in the
//! memory, so each start begins from the group as it was made. The group's
//! keys are published in this repository: never a release's.

#[path = "../../../core/tests/group/mod.rs"]
#[allow(dead_code, reason = "the tests of core/ use the rest of it")]
pub(super) mod group;

use std::time::Instant;

use cbb_core::bus::clip::Times;
use cbb_core::bus::memory::Room;
use cbb_engine::cpb::{Door, Start};
use group::Group;

/// What the service runs with as the device `me` of `group`.
pub(super) fn start(group: &Group, me: usize) -> Start {
    let door = Door::default();
    let parts = group.parts(me);
    assert!(group.net.wakes(group.ids[me], door.waker()), "the device is on the network");
    let since = Instant::now();
    Start {
        parts,
        room: Room::group(4),
        times: Times::default(),
        clock: Box::new(move || since.elapsed().as_millis() as u64 + 1),
        door,
    }
}

/// The start CBB_TEST_GROUP asks for.
#[cfg(feature = "testhooks")]
pub(super) fn asked() -> Option<Start> {
    let asked = crate::testbuild::env_os("CBB_TEST_GROUP")? == "1";
    asked.then(|| start(&Group::new(), group::HOST))
}
