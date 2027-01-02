// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::*;
use crate::testing::{Folder, log};

#[test]
fn the_log_stays_small() {
    let folder = Folder::new();
    let file = folder.join("own/app.log");
    let log_ = Log::new(Some(file.clone()));
    assert_eq!(log_.file(), Some(&*file));
    log_.write("one\ntwo");
    let read = || fs::read_to_string(&file).unwrap();
    assert!(read().ends_with(" one\n  two\n"), "{}", read());
    fs::write(&file, vec![b'x'; MOST as usize + 1]).unwrap();
    log_.write("new");
    assert!(folder.join("own/app.log.old").exists());
    assert!(read().len() < 100);
    assert_eq!(log().0.file(), None);
}

#[test]
fn a_log_that_does_not_write_says_so() {
    let folder = Folder::new();
    let (_, lines) = log();
    let stuck = Log::new(Some(folder.file("file", "").join("app.log")));
    let keeps = lines.clone();
    stuck.also(move |line| keeps.borrow_mut().push(line.to_owned()));
    stuck.write("no room");
    assert_eq!(lines.borrow()[0], "no room");
    assert!(lines.borrow()[1].starts_with("the log does not write: "));
}
