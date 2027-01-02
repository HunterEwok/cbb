// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::*;
use crate::testing::{Desk, desk, wait};

fn asks(portal: &str, method: &str) -> Result<glib::VariantDict, Refused> {
    wait(async { ask(&bus().await?, portal, method, Vec::new(), None, glib::VariantDict::new(None)).await })
}

#[test]
fn the_desktop_answers_a_request() {
    let desk = desk(Desk { autostart: true, ..Desk::default() });
    let results = wait(async {
        let first = vec!["window".to_variant()];
        ask(&bus().await?, "Background", "RequestBackground", first, None, glib::VariantDict::new(None)).await
    });
    assert_eq!(results.unwrap().lookup::<bool>("autostart").unwrap(), Some(true));
    desk.with(|d| d.answer = 1);
    assert!(matches!(asks("Camera", "AccessCamera"), Err(Refused::Declined)));
    desk.with(|d| d.answer = 2);
    let broke = asks("Camera", "AccessCamera").err().unwrap().to_string();
    assert!(broke.starts_with("Camera.AccessCamera: (uint32 2"), "{broke}");
    desk.with(|d| d.broken = true);
    assert!(asks("Camera", "AccessCamera").err().unwrap().to_string().contains("the desktop broke"));
    assert_eq!(Refused::Declined.to_string(), "the person did not allow it");
}

#[test]
fn what_a_desktop_has() {
    let _desk = desk(Desk::default());
    assert_eq!(property("Camera", "IsCameraPresent").and_then(|v| v.get()), Some(true));
    assert!(property("Nothing", "version").is_none());
}
