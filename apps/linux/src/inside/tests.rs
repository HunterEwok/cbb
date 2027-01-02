// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::*;
use crate::fakes::Folder;
use crate::testing::{Desk, desk, wait};

fn key() -> (Vec<u8>, String) {
    let (send, said) = std::sync::mpsc::channel();
    let log: core::Logs = Box::new({
        let send = std::sync::Mutex::new(send);
        move |line| _ = send.lock().unwrap().send(line.to_owned())
    });
    (folder_key(&log), said.try_recv().unwrap_or_default())
}

#[test]
fn the_key_store_gives_the_key_of_the_folder() {
    let desk = desk(Desk { secret: vec![5; 64], ..Desk::default() });
    let (mine, said) = key();
    assert_eq!((mine.len(), said), (32, String::new()));
    assert_eq!(key().0, mine);
    desk.with(|d| d.secret = vec![6; 64]);
    assert_ne!(key().0, mine);
    desk.with(|d| d.secret = vec![6; 4]);
    assert_eq!(key(), (Vec::new(), "no key store gives the key of the engine's folder: the secret has 4 bytes".into()));
    desk.with(|d| d.broken = true);
    assert!(key().1.contains("the desktop broke"));
}

#[test]
fn a_name_that_a_group_takes() {
    assert_eq!(name_of("  my\u{7} desk "), "my desk");
    assert_eq!(name_of(" \n"), "Linux");
    assert_eq!(name_of(&"\u{436}".repeat(40)), "\u{436}".repeat(32));
}

#[test]
fn the_system_of_the_computer_not_of_the_sandbox() {
    let folder = Folder::new();
    let file = folder.join("os-release");
    std::fs::write(&file, "NAME=\"Debian\"\nPRETTY_NAME=\"Debian 13\"\n").unwrap();
    assert_eq!(system_name(&file), "Debian 13");
    assert_eq!(system_name(&folder.join("none")), glib::os_info("PRETTY_NAME").map(String::from).unwrap_or_default());
}

#[test]
fn nobody_else_reads_the_folder() {
    use std::os::unix::fs::PermissionsExt;
    let folder = Folder::new();
    let mine = folder.join("a/b");
    for _ in 0..2 {
        private(&mine).unwrap();
        assert_eq!(std::fs::metadata(&mine).unwrap().permissions().mode() & 0o777, 0o700);
        std::fs::set_permissions(&mine, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
fn the_lines_of_the_engine_reach_the_log() {
    let (log, written) = crate::testing::log();
    wait(async {
        let says = lines(&log);
        std::thread::spawn(move || says("a line")).join().unwrap();
        crate::testing::until("the line", || !written.borrow().is_empty()).await;
    });
    assert!(written.borrow()[0].ends_with("a line"));
}
