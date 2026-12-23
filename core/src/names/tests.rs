// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::*;

#[test]
fn files_have_names_every_system_can_hold() {
    let named = |paths: &[&str]| files_ok(paths.iter().map(|p| (*p, false)));
    for ok in [
        &["a.txt", "b.txt"][..],
        &["caf\u{e9}.txt"],
        &["COM10.txt"],
        &["CONSOLE"],
        &["\u{d55c}.txt"],
        &["\u{939}\u{93f}\u{928}\u{94d}\u{926}\u{940}"],
        &["\u{643}\u{64e}\u{62a}\u{64e}"],
        &["\u{5e9}\u{5b8}\u{5c1}\u{5dc}"],
        &["q\u{301}"],
        &["\u{1100}\u{1100}"],
    ] {
        assert!(named(ok), "{ok:?}");
    }
    for bad in [
        &["con"][..],
        &["NUL.txt"],
        &["com1.tar.gz"],
        &["LPT9"],
        &["COM\u{b9}.txt"],
        &["lpt\u{b3}"],
        &["COM0"],
        &["CONIN$"],
        &["conout$.log"],
        &["CON .txt"],
        &["dir/aux.c"],
        &["A.txt", "a.txt"],
        &["\u{c9}t\u{e9}.txt", "\u{e9}t\u{e9}.txt"],
        &["cafe\u{301}.txt"],
        &["\u{212b}"],
        &["q\u{301}\u{323}"],
        &["e\u{316}\u{301}"],
        &["\u{e2}\u{325}"],
        &["\u{3c3}", "\u{3c2}"],
        &["s", "\u{17f}"],
        &["i", "\u{131}"],
        &["\u{b5}", "\u{3bc}"],
        &["\u{1e9e}", "\u{df}"],
        &["\u{ac00}\u{11a8}"],
        &["\u{1112}\u{1161}\u{11ab}.txt"],
        &["\u{304b}\u{3099}.txt"],
        &["a\u{202e}txt.exe"],
        &["a\u{2066}b"],
        &["a\u{200f}b"],
        &["Readme", "readme/x"],
    ] {
        assert!(!named(bad), "{bad:?}");
    }
    assert!(files_ok([("docs", true), ("docs/a.txt", false)]));
}

#[test]
fn devices_have_names_that_show_as_they_are() {
    assert!(device_ok("Laptop \u{1F4BB}"));
    // Emoji keep their joiners and variation selectors; what shows as
    // nothing is refused.
    assert!(device_ok("Dev \u{1F469}\u{200D}\u{1F4BB} \u{2764}\u{FE0F}"));
    for c in ['\n', '\u{9b}', '\u{200B}', '\u{00AD}', '\u{FEFF}', '\u{2060}', '\u{061C}', '\u{200E}', '\u{E0041}'] {
        assert!(!device_ok(&alloc::format!("Lap{c}top")), "{:04x}", u32::from(c));
    }
    assert!(!device_ok(""));
    assert!(device_ok(&"x".repeat(64)));
    assert!(!device_ok(&"x".repeat(65)));
}

#[test]
fn a_path_is_sent_as_every_system_takes_it() {
    for (given, sent) in [
        ("Trip/Ba\u{308}r.jpg", "Trip/B\u{e4}r.jpg"),
        ("a:b/CON/ends.", "a_b/CON_/ends._"),
        ("in\u{202e}voice.txt", "in_voice.txt"),
        ("a//..", "a/_/_"),
    ] {
        assert_eq!(sent_path(given), sent);
        assert!(files_ok([(sent, false)]) && media::check_path(sent).is_ok(), "{sent:?}");
    }
}
