// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Makes the test group (testdata/bus/README.md), as a person makes one: the
//! host creates it, three devices come to it, and it moves on by two owner key
//! updates.

#[allow(dead_code, reason = "the other tests of the bus use the rest of it")]
mod group;
#[allow(dead_code, reason = "the tests of the joining use the rest of it")]
mod home;

use cbb_core::bus::group::Came;
use cbb_core::bus::node::Signer;
use cbb_core::bus::records::{MemoryRecords, RecordName, Records as _};
use cbb_core::random::testing::Repeats;
use group::{Change, Desk, EPOCH, Element, FILE, Group, HOST, Made, Owner};
use home::Home;

fn made() -> Vec<u8> {
    let _repeats = Repeats::from(4);
    let (host, mut desk) = (MemoryRecords::default(), Desk::default());
    desk.create(&host, 1).unwrap();
    let mut home = Home::of(&host, Owner::of(0).signer());
    for name in ["device 1", "device 2", "device 3"] {
        home.outside = (name == "device 3").then(|| Box::new(Element::default()) as Box<dyn Signer>);
        let (at, shown) = home.new_device(name, None);
        home.take(Came::Link(&shown.link));
        let (device, _) = home.asks();
        home.admit(device, name);
        home.is_in(at);
    }
    let ids = std::array::from_fn(|d| home.devices[d].id());
    let records: [MemoryRecords; 4] = std::array::from_fn(|d| home.devices[d].records.clone());
    drop(home);
    // The tests of the group begin on the local network: no device of it uses the
    // internet before a test turns that on.
    for r in &records {
        r.clone().delete(RecordName::Away).unwrap();
    }

    // The settings that the devices agreed on do not go into the file, so the last
    // group state names none.
    desk.settings = Some([0; 32]);
    assert!(desk.change(&records[HOST], 1, Change::Keys(EPOCH)).unwrap());
    let mut g = Group::of(Made { ids, records });
    for d in 0..4 {
        g.start(d).unwrap();
    }
    g.pass(60_000);
    for d in 0..4 {
        assert_eq!(g.member(d).standing().group, (EPOCH, 1), "{}", g.log(d));
    }
    Made { ids: g.ids, records: g.records }.written()
}

/// The file is what this makes. After a change of the bus or of the core that
/// makes it another one, CBB_WRITE_GROUP_OF_FOUR=1 writes it anew.
#[test]
fn the_file_of_the_test_group_is_made_here() {
    let made = made();
    if std::env::var_os("CBB_WRITE_GROUP_OF_FOUR").is_some() {
        std::fs::write("../testdata/bus/group-of-four.bin", &made).unwrap();
        return;
    }
    assert!(made == FILE, "the bus makes another group now: write the file anew");
}
