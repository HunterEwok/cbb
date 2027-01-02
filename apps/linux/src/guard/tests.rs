// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::cell::RefCell;
use std::rc::Rc;

use cbb_desk::engine::Failure;

use super::*;

#[gtk::test]
async fn a_defect_is_told_and_logged_and_the_rest_goes_on() {
    let (log, lines) = crate::testing::log();
    let told = Rc::new(RefCell::new(Vec::new()));
    let hears = told.clone();
    on_break(
        move |why| {
            hears.borrow_mut().push(why.to_owned());
            assert!(hears.borrow().len() < 2, "what tells it broke too");
        },
        log,
    );
    let after = Rc::new(std::cell::Cell::new(false));
    guard(|| panic!("the first"));
    (spawn())(Box::pin(async { panic!("the second") }));
    let ran = after.clone();
    (spawn())(Box::pin(async move { ran.set(true) }));
    crate::testing::until("the next future", || after.get()).await;
    rest();

    let told = told.take();
    assert!(
        told[0].contains("the first") && told[0].contains("guard/tests.rs") && told[1].contains("the second"),
        "{told:?}"
    );
    let lines = lines.take();
    assert!(lines[0].contains("the app broke: ") && lines[1].contains("the second"), "{lines:?}");
    let shown = failure(&told[0]);
    assert!(matches!(shown, Failure::Engine(e) if e.code == "app/panic" && e.details.contains("the first")));
}
