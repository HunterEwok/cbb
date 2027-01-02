// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::*;

#[test]
fn what_it_is_started_with() {
    let of = |args: &[&str]| Start::of(args.iter().map(OsString::from));
    assert_eq!(of(&[]), Start::default());
    assert!(of(&["--quiet"]).quiet);
    let start = of(&["--other", "CBB://join#x", "https://cbb.tools", " cbb://pair?1 "]);
    assert_eq!(start, Start { quiet: false, links: vec!["CBB://join#x".into(), "cbb://pair?1".into()] });
}

#[test]
fn where_it_keeps_its_choices_and_its_log() {
    let (settings, log) = folders();
    assert!(settings.ends_with("cbb/app.json") && settings.is_absolute());
    assert!(log.ends_with("cbb/app.log") && log.is_absolute());
}

#[test]
fn a_failure_of_the_system_has_its_cause() {
    assert!(matches!(said("text".into(), "why"), Failure::Said(text, cause) if text == "text" && cause == "why"));
}
