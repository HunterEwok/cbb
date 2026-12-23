// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Finds the devices with CBB on the local network by mDNS, and lets them
//! find this one (docs/bus.md, "Finding each other").
//!
//! A device announces its port and its addresses under a random name, a new
//! one at each start and in each network, and marks that only its group knows
//! ([`cbb_core::bus::recognition`]), new ones every ten minutes. To everybody
//! else nothing of the device or its group is in it.
//!
//! The [`Finder`] of a phone of Apple's asks the system ([`bonjour`]), every
//! other one speaks mDNS itself ([`own`]).

use std::net::SocketAddr;

use cbb_core::bus::recognition::{MARK, MARKS, Marks, Place};

use crate::networks::Interface;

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

/// What the devices speak that announce themselves so. Whoever says another
/// version, or none, is not looked at.
const VERSION: (&str, &str) = ("v", "3");
/// The key of the marks.
const SIGNS: &str = "m";

/// The places kept at once, and this device's own last names.
const MAX_PLACES: usize = 1024;
const MAX_NAMES: usize = 8;

/// Where a device looks for the others, where it announces itself, and the
/// port it does that with: none announces nothing. It looks wherever it
/// announces.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct At {
    pub looks: Vec<Interface>,
    pub serves: Vec<Interface>,
    pub port: Option<u16>,
}

impl At {
    /// Where the announcement goes out.
    fn announces(&self) -> Option<(u16, &[Interface])> {
        self.port.filter(|_| !self.serves.is_empty()).map(|p| (p, self.serves.as_slice()))
    }
}

/// The marks of a place as they are now, and what they are of: when that
/// changes, the marks do. None while nobody knows the time.
pub type Marker = Box<dyn Fn(&Place) -> Option<((u64, u64), Marks)> + Send>;

/// What the network has, or no longer has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// A device, or the same one with other marks.
    Found(String, Vec<SocketAddr>, Place, Marks),
    Lost(String),
}

impl Change {
    /// The place `name` with the marks `text`. A name or marks of another form
    /// are nobody's.
    fn found(name: String, addrs: Vec<SocketAddr>, port: u16, text: Option<&str>) -> Change {
        let place = Place::of(&name, port).unwrap_or(Place { name: [0; 8], port });
        let marks = text.and_then(Marks::read).unwrap_or(Marks([[0; MARK]; MARKS]));
        Change::Found(name, addrs, place, marks)
    }
}
