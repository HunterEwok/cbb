// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the model decides without a window; the rest is walked with one
//! (apps/linux/tests/window).

use super::joining::{read_invitation, screen_of};
use super::*;
use crate::testing::{Folder, wait};

#[test]
fn a_link_has_its_screen() {
    for (link, screen) in [
        ("cbb://joiner?x", Some(names::AD)),
        ("CBB://Watch?x", Some(names::AD)),
        ("cbb://pair?x", Some(names::JN)),
        ("cbb://join#x", Some(names::JI)),
        ("cbb://server?x", None),
        ("cbb://join", None),
        ("https://cbb.tools", None),
        ("", None),
    ] {
        assert_eq!(screen_of(link), screen, "{link}");
    }
}

#[test]
fn a_file_with_an_invitation() {
    let folder = Folder::new();
    assert_eq!(wait(read_invitation(folder.file("i", "cbb://join#x\n"))).unwrap(), "cbb://join#x");
    let odd = folder.file("odd", "");
    std::fs::write(&odd, [0xff, 0xfe, 0]).unwrap();
    for (file, code) in [
        (folder.join("none"), "join/file"),
        (folder.file("big", &"a".repeat(4097)), "join/not_invite"),
        (odd, "join/not_invite"),
    ] {
        assert!(matches!(wait(read_invitation(file)), Err(Failure::Engine(e)) if e.code == code), "{code}");
    }
}

#[test]
fn what_can_be_allowed_here() {
    assert!(["paste_off", "enter_off", "console_off"].into_iter().all(may_allow));
    assert!(!may_allow("app_closed"));
}

#[test]
fn whom_a_screen_is_about() {
    use crate::api::{DeviceRef, DeviceScreen, PasteScreen, screen::Content};
    let with = |content| Screen { content: Some(content), ..Screen::default() };
    let device = Device { name: "Mac".into(), ..Device::default() };
    assert_eq!(about(&with(Content::Device(DeviceScreen { device: Some(device), ..Default::default() }))), "Mac");
    let to = DeviceRef { name: "TV".into(), ..DeviceRef::default() };
    assert_eq!(about(&with(Content::Paste(PasteScreen { device: Some(to), ..Default::default() }))), "TV");
    assert_eq!(about(&Screen::default()), "");
}
