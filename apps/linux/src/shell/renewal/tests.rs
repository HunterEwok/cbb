// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::cell::Cell;

use super::*;
use crate::fakes::Folder;
use crate::testing::log;

#[test]
fn it_goes_on_as_the_new_program_when_nobody_uses_the_window() {
    let folder = Folder::new();
    let program = folder.join("cbb-desktop");
    let (log, lines) = log();
    let (used, ended) = (Rc::new(Cell::new((true, true))), Rc::new(Cell::new(0)));
    let (uses, ends) = (used.clone(), ended.clone());
    let new = || {
        let (uses, ends) = (uses.clone(), ends.clone());
        Renewal::of(program.clone(), move || uses.get(), move || ends.set(ends.get() + 1), log.clone())
    };
    assert!(new().is_none());
    fs::write(&program, "one").unwrap();
    let renewal = new().unwrap();
    renewal.look(true);
    assert_eq!(renewal.next(), None);
    // While the installer moves it there is none.
    fs::remove_file(&program).unwrap();
    renewal.look(true);
    fs::write(&program, "the second").unwrap();
    renewal.look(false);
    assert_eq!((renewal.next(), ended.get()), (None, 0));
    used.set((true, false));
    renewal.look(false);
    assert_eq!(renewal.next(), Some(Next { program: program.clone(), quiet: false }));
    used.set((false, false));
    renewal.look(false);
    assert!(renewal.next().unwrap().quiet);
    renewal.look(true);
    assert!(!renewal.next().unwrap().quiet);
    assert_eq!((ended.get(), lines.borrow().len()), (3, 3));
    // What does not start says why.
    assert_eq!(Next { program: folder.join("none"), quiet: true }.run().kind(), std::io::ErrorKind::NotFound);
}

#[gtk::test]
fn it_looks_at_its_own_program() {
    assert_eq!(Renewal::new(|| (false, false), || {}, log().0).unwrap().next(), None);
}
