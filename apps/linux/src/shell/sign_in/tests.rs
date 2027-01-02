// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::*;
use crate::fakes::Folder;

#[test]
fn the_person_turns_it_off_and_on() {
    let folder = Folder::new();
    let sign_in = SignIn { all: vec![folder.join("none"), folder.join("all")], own: folder.join("own/autostart") };
    assert_eq!(sign_in.is_on(), None);
    fs::create_dir(folder.join("all")).unwrap();
    fs::write(folder.join("all").join(ENTRY), "[Desktop Entry]\nExec=cbb-desktop --quiet\n").unwrap();
    assert_eq!(sign_in.is_on(), Some(true));
    sign_in.set(true).unwrap();
    assert!(!sign_in.own.exists());
    sign_in.set(false).unwrap();
    assert_eq!(sign_in.is_on(), Some(false));
    sign_in.set(true).unwrap();
    assert_eq!(sign_in.is_on(), Some(true));
    assert!(!sign_in.own.join(ENTRY).exists());
}

#[test]
fn an_entry_that_the_person_wrote_stays() {
    let folder = Folder::new();
    let sign_in = SignIn { all: Vec::new(), own: folder.to_owned() };
    let file = folder.join(ENTRY);
    for (entry, turns_on) in
        [("[Desktop Entry]\nExec=mine\n", true), ("[Desktop Entry]\nName=mine\n Hidden=true \n", false)]
    {
        fs::write(&file, entry).unwrap();
        assert_eq!(sign_in.set(true).is_ok(), turns_on);
        assert_eq!(fs::read_to_string(&file).unwrap(), entry);
    }
    fs::write(&file, [0xff]).unwrap();
    assert!(sign_in.set(true).is_err());
}
