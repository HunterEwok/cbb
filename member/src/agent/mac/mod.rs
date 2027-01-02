// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The agent's side of a Mac's session: the pasteboard (pasteboard.rs) and
//! the session's quick actions (presets.rs). A remote paste on a Mac is the
//! app's, which the user let control the Mac (docs/design.md, "Remote
//! paste"), so the agent offers none.

pub mod presets;

#[cfg(target_os = "macos")]
mod pasteboard;
#[cfg(target_os = "macos")]
mod system;
#[cfg(target_os = "macos")]
pub use system::{cache_dir, downloads, only, open, preset};
