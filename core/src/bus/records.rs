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

use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;

use zeroize::Zeroizing;

use crate::sync::Mutex;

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
    /// The newest stamp and the clock of the group ([`crate::bus::clip`]).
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
    /// What the other devices are called, which one is the host and which
    /// sealed copy of the group each keeps ([`crate::bus::known`]).
    Known,
    /// On the host, the settings of a change of the group that the group owner
    /// signs now: they become the settings with it.
    NextSettings,
    /// On the host, the copy of the group that the group owner's last change
    /// made. Another device becomes the host with it; the bus takes it back
    /// from nobody else, so it is none of the bus's records.
    GroupCopy,
    /// The copy of the group that this device keeps for the day when the host
    /// is lost ([`crate::bus::group_copy::Held`]).
    KeptCopy,
    /// On the host, the keys of the group owner, which the program around the
    /// core seals once more: they open for the person alone.
    Owner,
    /// On the host, the locks of the admins on those keys
    /// ([`crate::bus::locks`]). Secret.
    Locks,
    /// On an admin, the secret that opens its lock, which the program around the
    /// core seals once more. Secret.
    AdminSecret,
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
            RecordName::Known => f.write_str("record of the names of the devices"),
            RecordName::NextSettings => f.write_str("next settings"),
            RecordName::GroupCopy => f.write_str("copy of the group"),
            RecordName::KeptCopy => f.write_str("kept copy of the group"),
            RecordName::Owner => f.write_str("record of the group owner's keys"),
            RecordName::Locks => f.write_str("record of the admins' locks"),
            RecordName::AdminSecret => f.write_str("record of this admin's secret"),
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

impl RecordError {
    /// Whether the disk has no room left, or the user's part of it: the
    /// person can free some, and then it works. The small devices' stores
    /// have no such code.
    pub fn full(&self) -> bool {
        #[cfg(any(test, feature = "std"))]
        {
            use std::io::{Error, ErrorKind};
            matches!(Error::from_raw_os_error(self.code).kind(), ErrorKind::StorageFull | ErrorKind::QuotaExceeded)
        }
        #[cfg(not(any(test, feature = "std")))]
        false
    }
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

    /// Puts `all` in the place of every record there is, in one step: whatever
    /// fails and whenever the power goes, the device has all the records of
    /// before or all of these. After an error [`Records::load`] says which.
    /// Each of these is sealed as a secret one.
    fn replace(&mut self, all: &[Stored]) -> Result<(), RecordError>;
}

/// The records of a core that works aside: they are in memory alone and go
/// with it. Every clone holds the same ones.
#[derive(Clone, Default)]
pub(crate) struct Aside(Arc<Mutex<BTreeMap<RecordName, Zeroizing<Vec<u8>>>>>);

impl Aside {
    /// These records.
    pub(crate) fn of(records: &[Stored]) -> Aside {
        Aside(Arc::new(Mutex::new(records.iter().cloned().collect())))
    }

    /// What there is now, by name.
    pub(crate) fn all(&self) -> Vec<Stored> {
        self.0.lock().iter().map(|(name, bytes)| (*name, bytes.clone())).collect()
    }
}

impl Records for Aside {
    fn load(&mut self) -> Result<Vec<Stored>, RecordError> {
        Ok(self.all())
    }

    fn write(&mut self, name: RecordName, _: bool, bytes: &[u8]) -> Result<(), RecordError> {
        self.0.lock().insert(name, Zeroizing::new(bytes.to_vec()));
        Ok(())
    }

    fn delete(&mut self, name: RecordName) -> Result<(), RecordError> {
        self.0.lock().remove(&name);
        Ok(())
    }

    fn replace(&mut self, all: &[Stored]) -> Result<(), RecordError> {
        *self.0.lock() = all.iter().cloned().collect();
        Ok(())
    }
}

#[cfg(feature = "std")]
pub use in_memory::MemoryRecords;

#[cfg(feature = "std")]
mod in_memory {
    use std::boxed::Box;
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
        /// The change that alone fails, after so many more, and its code.
        slips: Option<(usize, i32)>,
        /// The record a disk says it wrote, and does not have.
        loses: Option<RecordName>,
        cut: Option<Cut>,
        dark: bool,
    }

    /// The power that goes at a record.
    struct Cut {
        /// The changes of records before it.
        after: usize,
        /// Whether the change it hits is on the disk.
        kept: bool,
        /// Tells the test, at that moment.
        tell: Box<dyn FnOnce() + Send>,
    }

    impl State {
        /// One change of a record: whether it is made, and what the device
        /// learns of it.
        fn change(&mut self, doing: &'static str) -> (bool, Result<(), RecordError>) {
            let failed = |code| Err(RecordError { code, doing });
            if self.dark {
                return (false, failed(0));
            }
            if let Some(code) = self.fails {
                return (false, failed(code));
            }
            match self.slips.take() {
                Some((0, code)) => return (false, failed(code)),
                Some((after, code)) => self.slips = Some((after.saturating_sub(1), code)),
                None => {}
            }
            match self.cut.take() {
                Some(Cut { after: 0, kept, tell }) => {
                    self.dark = true;
                    tell();
                    (kept, failed(0))
                }
                Some(c) => {
                    self.cut = Some(Cut { after: c.after.saturating_sub(1), ..c });
                    (true, Ok(()))
                }
                None => (true, Ok(())),
            }
        }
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

        /// One change of a record fails with `code`, after `after` more of
        /// them; the disk takes those behind it again.
        pub fn slip(&self, after: usize, code: i32) {
            self.state().slips = Some((after, code));
        }

        /// The record `name`, if it is there.
        pub fn get(&self, name: RecordName) -> Option<Zeroizing<Vec<u8>>> {
            let s = self.state();
            s.open.get(&name).or_else(|| s.secret.get(&name)).cloned()
        }

        /// The disk says that it wrote the record `name`, and does not have
        /// it, until this is None again.
        pub fn lose(&self, name: Option<RecordName>) {
            self.state().loses = name;
        }

        /// Whether the change of [`MemoryRecords::slip`] is still to come.
        pub fn slips(&self) -> bool {
            self.state().slips.is_some()
        }

        /// The power goes at a change of a record, after `after` more of them:
        /// that change is on the disk whole or not at all, as `kept` says,
        /// and none after it. `tell` hears of it at that moment and must not
        /// call these records.
        pub fn cut(&self, after: usize, kept: bool, tell: impl FnOnce() + Send + 'static) {
            self.state().cut = Some(Cut { after, kept, tell: Box::new(tell) });
        }

        /// Whether the change of [`MemoryRecords::cut`] is still to come.
        pub fn cuts(&self) -> bool {
            self.state().cut.is_some()
        }

        /// Whether the power went.
        pub fn dark(&self) -> bool {
            self.state().dark
        }

        /// The power is there, and no longer goes at a record.
        pub fn light(&self) {
            let mut s = self.state();
            (s.cut, s.dark) = (None, false);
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
            let (made, told) = s.change("write");
            if made && s.loses != Some(name) {
                let State { open, secret: sealed, .. } = &mut *s;
                let (kept, other) = if secret { (sealed, open) } else { (open, sealed) };
                kept.insert(name, Zeroizing::new(bytes.to_vec()));
                other.remove(&name);
            }
            told
        }

        fn delete(&mut self, name: RecordName) -> Result<(), RecordError> {
            let mut s = self.state();
            let (made, told) = s.change("delete");
            if made {
                s.open.remove(&name);
                s.secret.remove(&name);
            }
            told
        }

        fn replace(&mut self, all: &[Stored]) -> Result<(), RecordError> {
            let mut s = self.state();
            let (made, told) = s.change("replace");
            if made {
                let lost = s.loses;
                s.open.clear();
                s.secret = all.iter().filter(|(name, _)| lost != Some(*name)).cloned().collect();
            }
            told
        }
    }
}
