// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Finds the devices with CBB on the local network by mDNS, and lets them
//! find this one (docs/bus.md, "Finding each other").
//!
//! A device announces its port and its addresses under a random name, a new
//! one at each start and in each network, and marks that only its group knows
//! ([`cbb_core::bus::recognition`]), new ones every ten minutes. To everybody
//! else nothing of the device or its group is in it. One that waits for a host
//! to find it says only that it is new.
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
/// What a device says that joins a group (docs/bus-joining.md).
const JOINS: (&str, &str) = ("j", "1");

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

/// What the announcement of a place says of its device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Says {
    Marks(Marks),
    /// The device waits for a host to let it into a group.
    New,
}

impl Says {
    /// The entry of the TXT record beside [`VERSION`].
    fn entry(&self) -> (&'static str, String) {
        match self {
            Says::Marks(m) => (SIGNS, m.text()),
            Says::New => (JOINS.0, JOINS.1.into()),
        }
    }

    /// What the record with these entries says. Marks of another form are
    /// nobody's.
    fn read<'a>(entry: impl Fn(&str) -> Option<&'a str>) -> Says {
        match entry(SIGNS) {
            None if entry(JOINS.0) == Some(JOINS.1) => Says::New,
            marks => Says::Marks(marks.and_then(Marks::read).unwrap_or(Marks([[0; MARK]; MARKS]))),
        }
    }
}

/// What a place says as things are now, and what that is of: when that
/// changes, so does what it says. None while there is nothing to say.
pub type Marker = Box<dyn Fn(&Place) -> Option<((u64, u64), Says)> + Send>;

/// What the network has, or no longer has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// A device, or the same one that says something else.
    Found(String, Vec<SocketAddr>, Place, Says),
    Lost(String),
}

impl Change {
    /// The place `name`. A name of another form is nobody's.
    fn found(name: String, addrs: Vec<SocketAddr>, port: u16, says: Says) -> Change {
        let place = Place::of(&name, port).unwrap_or(Place { name: [0; 8], port });
        Change::Found(name, addrs, place, says)
    }
}
