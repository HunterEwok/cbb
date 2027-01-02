// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The agent's side of a Windows session: the clipboard (clipboard.rs) in
//! the forms its programs use (cf_html.rs, dib.rs, drop.rs), the window with
//! the focus as the target of a remote paste (paste.rs, keys.rs, field.rs), and the
//! session's quick actions (presets.rs). What only works with bytes is built
//! for the tests and the fuzz target of every system.

pub mod cf_html;
pub mod dib;
pub mod drop;
#[cfg(any(windows, test))]
pub mod keys;
pub mod text;

#[cfg(windows)]
mod clipboard;
#[cfg(windows)]
mod field;
#[cfg(windows)]
mod paste;
#[cfg(windows)]
mod presets;
#[cfg(windows)]
pub(super) mod rights;
#[cfg(windows)]
mod system;
#[cfg(windows)]
pub use system::{cache_dir, downloads, only, open, preset};
