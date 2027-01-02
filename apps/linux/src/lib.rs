// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The CBB app of Linux in GTK 4 (docs/apps.md, "The Linux app"). What it
//! shows and does is in desk/; here is how it looks (`ui`), its screens
//! (`views`) and what it asks of the desktop (`shell`).

pub mod guard;
#[cfg(feature = "inside")]
pub mod inside;
pub mod shell;
pub mod ui;
pub mod views;

/// What stands in for the system and the engine, the same as in the tests of the window.
#[cfg(test)]
#[allow(dead_code)]
#[path = "../tests/window/fakes.rs"]
mod fakes;
#[cfg(test)]
mod testing;
