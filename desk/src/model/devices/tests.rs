// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::collections::HashSet;

use super::*;

fn device(kind: DeviceKind, os: &str, form: &str, version: &str) -> Device {
    let (os, form, os_version) = (os.into(), form.into(), version.into());
    Device { kind: kind as i32, os, form, os_version, ..Device::default() }
}

fn distinct(texts: impl IntoIterator<Item = String>) -> usize {
    texts.into_iter().inspect(|t| assert!(!t.is_empty())).collect::<HashSet<_>>().len()
}

#[test]
fn what_a_device_is() {
    use DeviceKind::{Computer, Phone, Small, Unspecified, Watch};
    let named = [
        ("Laptop", Form::Laptop),
        ("desktop", Form::Desktop),
        ("phone", Form::Phone),
        ("tablet", Form::Tablet),
        ("TV", Form::Tv),
        ("board", Form::Board),
        ("server", Form::Server),
        ("router", Form::Router),
        ("console", Form::Console),
        ("watch", Form::Watch),
        ("retro", Form::Retro),
        ("other", Form::Other),
    ];
    for (name, is) in named {
        assert_eq!(form(&device(Computer, "linux", name, "")), is);
    }
    assert_eq!(distinct(named.map(|n| n.1.title())), named.len());
    for (kind, os, is) in [
        (Phone, "", Form::Phone),
        (Watch, "", Form::Watch),
        (Small, "x", Form::Board),
        (Computer, "none", Form::Board),
        (Computer, "macos", Form::Laptop),
        (Unspecified, "aurora", Form::Phone),
        (Computer, "windows", Form::Desktop),
    ] {
        assert_eq!(form(&device(kind, os, "", "")), is, "{os}");
    }
}

#[test]
fn its_system_and_its_version() {
    let of = |os, version| system_with_version(&device(DeviceKind::Computer, os, "", version));
    let systems =
        ["linux", "windows", "macos", "ios", "android", "aurora", "sailfish", "harmonyos", "watchos", "wearos"];
    assert_eq!(distinct(systems.map(|s| of(s, ""))), systems.len());
    assert_eq!(of("linux", "Debian 13"), "Debian 13");
    assert_eq!(of("macos", "27.1"), "macOS 27.1");
    assert_eq!(of("plan9", "4"), "4");
}

#[test]
fn what_the_group_says_of_it() {
    let mut d = Device { id: vec![0xab], self_: true, ..Device::default() };
    assert_eq!((d.shown(), role(&d), marks(&d)), ("ab".into(), "Member".into(), vec![Mark::This]));
    (d.name, d.admin) = ("desk".into(), true);
    assert_eq!((d.shown(), role(&d), marks(&d)), ("desk".into(), "Admin".into(), vec![Mark::This, Mark::Admin]));
    (d.display_name, d.root) = ("Desk".into(), true);
    assert_eq!((d.shown(), role(&d)), ("Desk".into(), "Main device".into()));
    assert_eq!(distinct(marks(&d).into_iter().chain([Mark::Admin]).map(Mark::title)), 3);
    assert!(is_online(&d) && !is_muted(&d) && !may(&d, "mute"));
    let one = DeviceRef { id: vec![1], ..DeviceRef::default() };
    assert_eq!((one.shown(), DeviceRef { name: "TV".into(), ..one }.shown()), ("01".into(), "TV".into()));
    assert_eq!(server(None), "cbb.tools");
    let own = Endpoint { endpoint: "https://own.example".into(), ..Endpoint::default() };
    assert_eq!(server(Some(&own)), "https://own.example");
    assert_eq!(server(Some(&Endpoint { project: true, ..own })), "cbb.tools");
}

#[test]
fn what_a_new_device_says() {
    let levels = [KeyLevel::KeyFiles, KeyLevel::KeyHardware, KeyLevel::KeyProven, KeyLevel::Unspecified];
    assert_eq!(distinct(levels.map(keys)), 4);
    let kinds =
        [DeviceKind::Computer, DeviceKind::Phone, DeviceKind::Watch, DeviceKind::Small, DeviceKind::Unspecified];
    assert_eq!(distinct(kinds.map(|k| says(k, KeyLevel::KeyFiles))), 5);
    assert_eq!(says(DeviceKind::Phone, KeyLevel::KeyProven), says(DeviceKind::Phone, KeyLevel::Unspecified));
}

#[test]
fn how_long_a_mute_lasts() {
    assert_eq!(distinct(MuteTime::ALL.map(MuteTime::title)), 4);
    assert_eq!((MuteTime::Hour.ms(), MuteTime::Eight.ms(), MuteTime::Ever.ms()), (3_600_000, 28_800_000, 0));
    let tomorrow = clock::local(clock::now_ms() + MuteTime::Tomorrow.ms());
    assert_eq!((tomorrow.hour, tomorrow.minute), (8, 0));
    assert!(!seen(clock::now_ms()).contains(' '));
}

#[test]
fn the_mark_of_the_connection() {
    let of = |mark: home_screen::Mark| {
        Connection::of(Some(&api::HomeScreen { mark: mark as i32, ..api::HomeScreen::default() }))
    };
    let all =
        [Connection::Good, of(home_screen::Mark::Local), of(home_screen::Mark::Off), of(home_screen::Mark::Trouble)];
    assert_eq!(distinct(all.map(Connection::title)), 4);
    assert_eq!(all.map(Connection::explained), [false, false, true, true]);
    assert_eq!(Connection::of(None), Connection::Good);
}
