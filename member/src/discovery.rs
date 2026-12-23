// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Finds the devices with CBB on the local network by mDNS, and lets them
//! find this one (docs/bus.md, "Finding each other").
//!
//! A device announces its port and its addresses under a random name, a new
//! one at each start and in each network. Nothing of the device or its group
//! is in it: who is at a place shows only once the group's bus talks to it.
//!
//! The [`Finder`] of a phone of Apple's asks the system ([`bonjour`]), every
//! other one speaks mDNS itself ([`own`]).

use std::net::SocketAddr;

#[cfg(any(target_os = "ios", target_os = "watchos", all(test, target_os = "macos")))]
mod bonjour;
#[cfg(not(any(target_os = "ios", target_os = "watchos")))]
mod own;

#[cfg(any(target_os = "ios", target_os = "watchos"))]
pub use bonjour::Finder;
#[cfg(not(any(target_os = "ios", target_os = "watchos")))]
pub use own::{Finder, open_first};

/// The system has the sockets.
#[cfg(any(target_os = "ios", target_os = "watchos"))]
pub fn open_first() -> Result<(), String> {
    Ok(())
}

/// What the devices speak that announce themselves so: CBB 0.6, on the same
/// service, says 1. A place that says nothing is tried.
const VERSION: (&str, &str) = ("v", "2");

/// The places kept at once, and this device's own last names.
const MAX_PLACES: usize = 1024;
const MAX_NAMES: usize = 8;

/// What the network has, or no longer has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Found(String, Vec<SocketAddr>),
    Lost(String),
}
