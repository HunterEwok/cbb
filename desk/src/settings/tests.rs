// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::*;
use crate::testing::{Folder, log};

fn on(file: &Path) -> (Settings, Rc<RefCell<Vec<String>>>) {
    let (log, lines) = log();
    (Settings::new(Some(file.to_owned()), log), lines)
}

#[test]
fn the_settings_are_kept() {
    let folder = Folder::new();
    let file = folder.join("own/app.json");
    let (s, log) = on(&file);
    let texts = |s: &Settings| [s.appearance(), s.theme(), s.language(), s.layout(), s.tile_size(), s.device_name()];
    let flags = |s: &Settings| {
        [s.skips_join_notice(), s.advanced(), s.lost_phone_closed(), s.agreed_internet(), s.opens_at_sign_in()]
    };
    assert_eq!(texts(&s), ["system", THEMES[0].name, "", "tiles", "auto", ""]);
    assert_eq!((flags(&s), s.error_details()), ([false; 5], None));
    s.set_appearance("dark");
    s.set_theme("paper");
    s.set_language("ru");
    s.set_layout("orbit");
    s.set_tile_size("large");
    s.set_device_name("Desk");
    s.set_skips_join_notice(true);
    s.set_advanced(true);
    s.set_lost_phone_closed(true);
    s.set_agreed_internet(true);
    s.set_opens_at_sign_in(true);
    s.set_error_details(Some(false));
    s.set_closed_notices(vec!["a".into()]);
    s.set_notified_refusals(vec!["b".into(), String::new(), "c".into()]);
    // What it is already is not written again.
    let written = fs::metadata(&file).unwrap().modified().unwrap();
    s.set_advanced(true);
    assert_eq!(fs::metadata(&file).unwrap().modified().unwrap(), written);

    let (again, _) = on(&file);
    assert_eq!(texts(&again), ["dark", "paper", "ru", "orbit", "large", "Desk"]);
    assert_eq!((flags(&again), again.error_details()), ([true; 5], Some(false)));
    assert_eq!((again.closed_notices(), again.notified_refusals()), (vec!["a".into()], vec!["b".into(), "c".into()]));
    again.set_error_details(None);
    assert_eq!(on(&file).0.error_details(), None);
    assert!(log.borrow().is_empty());
}

#[test]
fn settings_that_do_not_read_or_write() {
    let folder = Folder::new();
    for text in ["{ broken", "[]"] {
        let (s, log) = on(&folder.file("app.json", text));
        assert_eq!(s.appearance(), "system");
        assert!(log.borrow()[0].starts_with("the settings of the app do not read: "));
    }
    // A file where its folder should be.
    let (s, log) = on(&folder.file("file", "").join("app.json"));
    log.borrow_mut().clear();
    s.set_theme("soft");
    assert_eq!(s.theme(), "soft");
    assert!(log.borrow()[0].starts_with("the settings of the app are not kept, "));
}
