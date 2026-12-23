// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What a device keeps between two starts: the records of the bus and one of
//! the core. A store writes a record whole or not at all, and answers only
//! once it is on the disk: the bus sends nothing that depends on a record
//! before that.
//!
//! No record may leave the device, in a backup or a copy: a device that
//! starts from older records looks to the group like a copied key, and
//! stops (docs/bus.md).

use alloc::vec::Vec;
use core::fmt;

use zeroize::Zeroizing;

/// The name of a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RecordName {
    /// A record of the bus: its kind and its index, which the bus gives.
    Bus {
        /// The kind.
        kind: u32,
        /// Which record of that kind.
        index: u32,
    },
    /// The numbers and IDs of copies ([`crate::bus::clip::Kept`]).
    Copies,
    /// Whether the device exchanges copies ([`crate::bus::switch`]).
    Switch,
    /// The settings of the group ([`crate::bus::settings`]).
    Settings,
    /// The secrets the devices of the group recognize each other by
    /// ([`crate::bus::local`]). Secret.
    Local,
    /// The way over the internet ([`crate::bus::away`]). Secret.
    Away,
    /// On the host, the devices of the group and who of them has the present
    /// secret.
    Devices,
}

impl fmt::Display for RecordName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RecordName::Bus { kind, index } => write!(f, "record {kind}.{index} of the bus"),
            RecordName::Copies => f.write_str("record of the copies"),
            RecordName::Switch => f.write_str("record of the switch"),
            RecordName::Settings => f.write_str("record of the settings"),
            RecordName::Local => f.write_str("record of the local secret"),
            RecordName::Away => f.write_str("record of the way over the internet"),
            RecordName::Devices => f.write_str("record of the devices"),
        }
    }
}

/// Why a store could not do it: the code of the system (errno, OSStatus, a
/// Windows error).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordError {
    /// The system's code; 0 when there is none.
    pub code: i32,
    /// What the store was doing.
    pub doing: &'static str,
}

impl fmt::Display for RecordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, code {}", self.doing, self.code)
    }
}

/// A record that is kept, with its name.
pub type Stored = (RecordName, Zeroizing<Vec<u8>>);

/// Where a device keeps its records.
pub trait Records: Send {
    /// Every record, in any order.
    fn load(&mut self) -> Result<Vec<Stored>, RecordError>;

    /// Writes a record whole in place of the one of the same name, and
    /// returns once it stays after a power cut. A `secret` record holds a
    /// private key or a random seed: the store seals it with a key of the
    /// system that never leaves the device, and erases the one it replaces.
    fn write(&mut self, name: RecordName, secret: bool, bytes: &[u8]) -> Result<(), RecordError>;

    /// Deletes a record; one that is not there is no error.
    fn delete(&mut self, name: RecordName) -> Result<(), RecordError>;
}

#[cfg(feature = "std")]
pub use in_memory::MemoryRecords;

#[cfg(feature = "std")]
mod in_memory {
    use std::collections::BTreeMap;
    use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
    use std::vec::Vec;

    use zeroize::Zeroizing;

    use super::{RecordError, RecordName, Records, Stored};

    #[derive(Default)]
    struct State {
        open: BTreeMap<RecordName, Zeroizing<Vec<u8>>>,
        secret: BTreeMap<RecordName, Zeroizing<Vec<u8>>>,
        fails: Option<i32>,
    }

    /// Records in memory, for tests: every clone holds the same ones, so a
    /// device can start again from them.
    #[derive(Clone, Default)]
    pub struct MemoryRecords(Arc<Mutex<State>>);

    impl MemoryRecords {
        fn state(&self) -> MutexGuard<'_, State> {
            self.0.lock().unwrap_or_else(PoisonError::into_inner)
        }

        /// Every write fails with `code` from now on, or works again.
        pub fn fail(&self, code: Option<i32>) {
            self.state().fails = code;
        }

        /// The names of the records held as secret.
        pub fn secret(&self) -> Vec<RecordName> {
            self.state().secret.keys().copied().collect()
        }
    }

    impl Records for MemoryRecords {
        fn load(&mut self) -> Result<Vec<Stored>, RecordError> {
            let s = self.state();
            Ok(s.open.iter().chain(&s.secret).map(|(n, b)| (*n, b.clone())).collect())
        }

        fn write(&mut self, name: RecordName, secret: bool, bytes: &[u8]) -> Result<(), RecordError> {
            let mut s = self.state();
            if let Some(code) = s.fails {
                return Err(RecordError { code, doing: "write" });
            }
            let kept = if secret { &mut s.secret } else { &mut s.open };
            kept.insert(name, Zeroizing::new(bytes.to_vec()));
            Ok(())
        }

        fn delete(&mut self, name: RecordName) -> Result<(), RecordError> {
            let mut s = self.state();
            if let Some(code) = s.fails {
                return Err(RecordError { code, doing: "delete" });
            }
            s.open.remove(&name);
            s.secret.remove(&name);
            Ok(())
        }
    }
}
