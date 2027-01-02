// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the screens are made of: the views give a tree of parts for each
//! state of the app, and each app draws it in its own way, in widgets or in
//! the cells of a terminal.

use std::cell::RefCell;

pub mod menu;
pub mod node;
pub mod plan;
pub mod skin;

pub use node::*;
pub use skin::{Color, Skin, paint};

thread_local! {
    static TOUCHED: RefCell<Option<Act>> = const { RefCell::new(None) };
}

/// Something was pressed or typed: the screens are to be drawn again, also where the app's state stayed.
pub fn touch() {
    let hears = TOUCHED.with_borrow(Clone::clone);
    if let Some(hears) = hears {
        hears();
    }
}

/// Who draws the screens again.
pub fn on_touch(hears: Act) {
    TOUCHED.set(Some(hears));
}
