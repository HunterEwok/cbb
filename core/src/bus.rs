// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The second level of cbb: what stands on the Ciphered Private Bus
//! (docs/bus.md).
//!
//! The bus is the first level. It proves which devices are in the group,
//! which device sent a transfer, and that nothing in it was read or changed.
//! It does no input or output and keeps nothing itself. This module is the
//! only one that calls it, and holds what the bus leaves to an application:
//!
//! - [`node`] drives the bus: gives it [memory](memory), [records](records),
//!   time, randomness and a [transport](transport), and turns its transfers
//!   into whole messages;
//! - [`link`] is the rules of the connections a transport over a network
//!   makes;
//! - [`joining`] is how a new device and the host of a group find each other;
//! - [`recognition`] is how devices of a group recognize each other before one
//!   says who it is, and [`local`] the secrets for it;
//! - [`sealed`] is how a store seals the records;
//! - [`message`] is CBB's application protocols, and [`limits`] how long
//!   and how large things are in them;
//! - [`mail`] is the way over a server, and [`card`] what a sender has to know
//!   of a mailbox there;
//! - [`group_time`] is the time that the devices of a group agree on;
//! - [`clip`] is the rule of the current copy, without input or output;
//! - [`settings`] is what the group owner set for the whole group, with a
//!   [`mark`] for each device;
//! - [`away`] is the way over the internet, with the mailbox of this device;
//! - [`content`] is how its images and files go from one device to another;
//! - [`command`] is what one device tells another to do;
//! - [`member`] puts them together: one device of the group;
//! - [`group`] makes and changes the group, and is the one place that says
//!   what CBB cannot do yet;
//! - [`moving`] makes another device the host with the recovery key;
//! - [`group_copy`] is what it takes the group from, and [`keeping`] how the
//!   phones and computers of the group come to have it;
//! - [`known`] is what a device remembers of the others over a restart.
//!
//! Every error of the bus reaches the caller with its code and its cause
//! ([`error`]).

pub mod away;
pub mod card;
pub mod carried;
pub mod clip;
pub mod command;
pub mod content;
pub mod error;
pub mod group;
pub mod group_copy;
pub mod group_time;
pub mod joining;
pub mod keeping;
pub mod known;
pub mod limits;
pub mod link;
pub mod local;
pub mod locks;
pub mod mail;
pub mod mark;
pub mod member;
pub mod memory;
pub mod message;
pub mod moving;
pub mod node;
pub mod owner;
pub mod recognition;
pub mod records;
pub mod sealed;
pub mod settings;
pub mod switch;
pub mod transport;
pub mod unit;
pub mod waking;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::bytes::sha256;

/// A device of the group: the reference of its key, which the bus proves.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeviceId(pub [u8; 32]);

impl DeviceId {
    /// The device a key reference of the bus names; None for a hash of
    /// another length, which no suite of CBB has.
    pub fn from_reference(reference: &[u8]) -> Option<DeviceId> {
        reference.try_into().ok().map(DeviceId)
    }

    /// The fingerprint of its key, which two people compare: six groups of five
    /// digits, as one of them reads them to the other over the telephone. A key with
    /// the same digits as another one takes some 2^99 tries.
    pub fn fingerprint(&self) -> String {
        let hash = sha256(&[b"cbb device fingerprint".as_slice(), &self.0].concat());
        let groups = hash.as_chunks::<5>().0.iter().map(|g| {
            let number = g.iter().fold(0_u64, |n, b| n << 8 | u64::from(*b));
            format!("{:05}", number % 100_000)
        });
        groups.collect::<Vec<_>>().join(" ")
    }
}

impl fmt::Debug for DeviceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Eight digits tell the devices of a group apart in a log.
        for b in self.0.iter().take(4) {
            write!(f, "{b:02x}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both devices show the same digits, and a program of another version too.
    #[test]
    fn a_fingerprint_is_six_groups_of_five_digits() {
        let one = DeviceId([7; 32]).fingerprint();
        assert_eq!(one, "95033 69295 39689 82151 53342 19187");
        assert_ne!(DeviceId([8; 32]).fingerprint(), one);
    }
}
