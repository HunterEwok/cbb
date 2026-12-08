// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The hub order (docs/protocol.md, section 11, "Several hubs"): the
//! root's hubs record first, in its order, then the root's own device,
//! the computers with an admin key and the other computers, each by device
//! ID; frozen devices and devices that do not declare CAP_HUB (a phone, a
//! watch or a light device never does) left out.

use crate::format::{DeviceId, KeyHash};
use crate::records::body::{CAP_HUB, ROLE_LEAF, ROLE_MEMBER, ROLE_PHONE, ROLE_WATCH};
use crate::records::eval::{DeviceState, State};

/// A device as its app declares it: a computer can be a hub, a phone, a
/// watch and a light device cannot.
fn device(n: u8, role: u64, admin: bool) -> DeviceState {
    let k = crate::records::Key::es256(vec![n; 65]);
    DeviceState {
        id: DeviceId([n; 16]),
        key: k,
        name: format!("d{n}"),
        role,
        rights: 3,
        skip: 0,
        caps: if role == ROLE_MEMBER { CAP_HUB } else { 0 },
        os: 1,
        store: 1,
        proof: 0,
        admin: admin.then_some(KeyHash([n; 32])),
        powers: 0,
        commands: 0,
        frozen: false,
        replaces: None,
        guarded: false,
        by_root: true,
    }
}

#[test]
fn the_hub_order() {
    let id = |n: u8| DeviceId([n; 16]);
    let mut st = State {
        devices: vec![
            device(1, ROLE_PHONE, true),
            device(2, ROLE_MEMBER, true),
            device(3, ROLE_MEMBER, false),
            device(4, ROLE_MEMBER, true),
            device(5, ROLE_PHONE, true),
            device(6, ROLE_MEMBER, false),
            device(7, ROLE_MEMBER, true),
            device(8, ROLE_PHONE, false),
        ],
        root_device: Some(id(5)),
        ..State::default()
    };
    // No hubs record: the admin computers, then the other computers; the
    // phones are no hubs, admin or root.
    assert_eq!(st.hub_order(), vec![id(2), id(4), id(7), id(3), id(6)]);
    // The hubs record comes first, in its order; a device it names that is
    // not in the group is left out, and nobody comes twice.
    st.hubs = vec![id(6), id(7), id(9)];
    assert_eq!(st.hub_order(), vec![id(6), id(7), id(2), id(4), id(3)]);
    assert!(st.may_be_hub(&id(6)) && st.may_be_hub(&id(3)) && !st.may_be_hub(&id(9)));
    assert!(!st.may_be_hub(&id(1)) && !st.may_be_hub(&id(5)));
    // A frozen device is no hub, wherever it was.
    st.devices[5].frozen = true;
    st.devices[3].frozen = true;
    assert_eq!(st.hub_order(), vec![id(7), id(2), id(3)]);
    assert!(!st.may_be_hub(&id(6)));
}

// A hub is a device that declares it can be one (a computer, a router or a
// board): a phone is none, not even the root's phone, nor a watch or a
// leaf with an admin key, nor one the hubs record names, nor a computer
// that does not declare it; every other computer is one, the root's first,
// then those with an admin key.
#[test]
fn only_devices_that_declare_it_are_hubs() {
    let id = |n: u8| DeviceId([n; 16]);
    let mut st = State {
        devices: vec![
            device(1, ROLE_PHONE, true),
            device(2, ROLE_MEMBER, true),
            device(3, ROLE_WATCH, true),
            device(4, ROLE_PHONE, false),
            device(5, ROLE_LEAF, true),
            device(6, ROLE_MEMBER, false),
        ],
        root_device: Some(id(4)),
        hubs: vec![id(1), id(3)],
        ..State::default()
    };
    for n in [1, 3, 4, 5] {
        assert!(!st.may_be_hub(&id(n)), "d{n} is no hub");
    }
    assert_eq!(st.hub_order(), vec![id(2), id(6)]);
    st.root_device = Some(id(6));
    assert_eq!(st.hub_order(), vec![id(6), id(2)]);
    st.devices[5].frozen = true;
    assert_eq!(st.hub_order(), vec![id(2)]);
    // A rootless install is none, unless it only passes copies on.
    let mut rootless = device(7, ROLE_MEMBER, false);
    rootless.store = crate::records::body::STORE_ROOTLESS;
    st.devices.push(rootless);
    assert!(!st.may_be_hub(&id(7)), "a rootless install is no hub");
    st.devices[6].rights = crate::records::body::RIGHT_HUB;
    assert!(st.may_be_hub(&id(7)), "a rootless install that only passes copies on is one");
    st.devices.pop();
    // A computer that does not declare the cap is none, whatever names it.
    st.devices[1].caps = 0;
    st.hubs = vec![id(2)];
    assert!(!st.may_be_hub(&id(2)));
    assert!(st.hub_order().is_empty());
}
