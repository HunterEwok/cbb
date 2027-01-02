// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The futures of the app on the window's loop, each step guarded
//! (`cbb_desk::guard`).

pub use cbb_desk::guard::*;
use cbb_desk::model::Spawn;
use gtk::glib;

pub fn spawn() -> Spawn {
    Box::new(|future| _ = glib::spawn_future_local(guarded(future)))
}

#[cfg(test)]
mod tests;
