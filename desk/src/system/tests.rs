// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::os::unix::fs::PermissionsExt;

use super::*;
use crate::testing::Folder;

#[test]
fn what_the_person_allows_is_theirs_alone() {
    let folder = Folder::new();
    let (own, file) = (folder.join("own/cbb"), folder.join("own/cbb/paste-consent.json"));
    for (enter, no_lock_check) in [(true, false), (true, true), (false, false)] {
        PasteConsent { enter, no_lock_check }.keep(&own).unwrap();
        let kept: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        assert_eq!(kept, serde_json::json!({ "enter": enter, "no_lock_check": no_lock_check }));
        assert_eq!(fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
    }
    assert_eq!(fs::read_dir(&own).unwrap().count(), 1);
    assert!(PasteConsent::default().keep(&file).is_err());
}
