// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The second level of cbb: what stands on the Ciphered Private Bus
//! (docs/bus.md).
//!
//! The bus is the first level. It proves which devices are in the group,
//! which device sent a transfer, and that nothing in it was read or changed.
//! It does no input or output and keeps nothing itself. This crate is the
//! only one that calls it, and holds what the bus leaves to an application:
//!
//! - [`node`] drives the bus: gives it [memory](memory), [records](records),
//!   time, randomness and a [transport](transport), and turns its transfers
//!   into whole messages;
//! - [`message`] is CBB's messages, one per transfer;
//! - [`clip`] is the rule of the current copy, without input or output;
//! - [`member`] puts the three together: one device of the group;
//! - [`group`] makes and changes the group, and is the one place that says
//!   what the bus cannot do yet.
//!
//! Every error of the bus reaches the caller with its code and its cause
//! ([`error`]).

#![cfg_attr(not(any(test, feature = "std")), no_std)]
#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented
    )
)]

extern crate alloc;

pub mod clip;
pub mod error;
pub mod group;
pub mod member;
pub mod memory;
pub mod message;
pub mod node;
pub mod records;
pub mod transport;

use core::fmt;

/// A device of the group: the reference of its key, which the bus proves.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeviceId(pub [u8; 32]);

impl DeviceId {
    /// The device a key reference of the bus names; None for a hash of
    /// another length, which no suite of CBB has.
    pub fn from_reference(reference: &[u8]) -> Option<DeviceId> {
        reference.try_into().ok().map(DeviceId)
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
