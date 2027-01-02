// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! How the window is drawn: the views give a tree of parts for each state of
//! the app (`cbb_desk::ui`), and the widgets follow it.

pub mod live;
pub mod menu;
pub mod panel;
pub mod skin;

pub use cbb_desk::ui::{Skin, node, paint};
pub use node::*;
