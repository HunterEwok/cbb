// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The locks of the admins on the keys of the group owner (docs/bus-owner.md,
//! "The locks of the admins"). The group owner may let the host take in the
//! devices that its admins bring without asking its own person. The keys of the
//! group owner open for that by a secret of the admin, which the admin sends
//! with the code and the host keeps nowhere: the host alone cannot do it.
//!
//! What a lock and a secret look like on the disk is the engine's own; here is
//! who has one, and when it goes.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::vec::Vec;
use core::fmt;

use cpb::device::names::Role;
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::bus::mark::KeyPlace;
use crate::bus::member::{Event, MAX_AGAIN_MS, Member};
use crate::bus::records::{RecordName, Stored};
use crate::bus::settings::MAX_ADMINS;
use crate::cbor::{self, Value};
use crate::secret::Redacted;

/// The version of the record of the host.
const VERSION: u64 = 1;
/// The longest lock, in bytes.
const MAX_LOCK: usize = 8 * 1024;
/// How long the secret of an admin is, in bytes.
pub const SECRET: usize = 32;

/// What opens the lock of an admin: random bytes of its own. They are on the
/// admin's device, and with the host for as long as one new device takes.
#[derive(Clone, PartialEq, Eq)]
pub struct AdminSecret(pub(crate) Zeroizing<[u8; SECRET]>);

impl AdminSecret {
    /// The secret of these bytes; None for another number of them.
    pub fn from_bytes(bytes: &[u8]) -> Option<AdminSecret> {
        bytes.try_into().ok().map(|b| AdminSecret(Zeroizing::new(b)))
    }

    /// The bytes.
    pub fn as_bytes(&self) -> &[u8; SECRET] {
        &self.0
    }
}

impl fmt::Debug for AdminSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("AdminSecret").field(&Redacted(SECRET)).finish()
    }
}

/// What a device has of the locks: the host the lock of each admin, an admin
/// its own secret as the engine sealed it.
#[derive(Default)]
pub(super) struct Locks {
    host: BTreeMap<DeviceId, Zeroizing<Vec<u8>>>,
    secret: Option<Zeroizing<Vec<u8>>>,
    /// When to try again to erase what is over.
    again: Option<u64>,
}

impl Locks {
    /// What the `records` of a device have.
    pub fn restore(records: &[Stored]) -> Result<Locks, Error> {
        let of = |name| records.iter().find(|(n, _)| *n == name).map(|(_, kept)| kept);
        let host = of(RecordName::Locks).map_or(Ok(BTreeMap::new()), |kept| read(kept))?;
        Ok(Locks { host, secret: of(RecordName::AdminSecret).cloned(), again: None })
    }

    /// When to look at it again.
    pub fn due(&self) -> Option<u64> {
        self.again
    }
}

fn keep(locks: &BTreeMap<DeviceId, Zeroizing<Vec<u8>>>) -> Zeroizing<Vec<u8>> {
    let one = |(id, lock)| {
        let (id, lock): (&'_ DeviceId, &'_ Zeroizing<Vec<u8>>) = (id, lock);
        Value::Map(Vec::from([(1, Value::Bytes(&id.0)), (2, Value::Bytes(lock))]))
    };
    let all = Value::Array(locks.iter().map(one).collect());
    Zeroizing::new(Value::Map(Vec::from([(0, Value::Uint(VERSION)), (1, all)])).encode())
}

fn read(kept: &[u8]) -> Result<BTreeMap<DeviceId, Zeroizing<Vec<u8>>>, Error> {
    const BROKEN: Error = Error::Broken("locks/record");
    let v = cbor::decode(kept).map_err(|_| BROKEN)?;
    if v.get(0).and_then(Value::as_uint) != Some(VERSION) {
        return Err(Error::Broken("locks/version"));
    }
    let Some(Value::Array(all)) = v.get(1) else { return Err(BROKEN) };
    let one = |v: &Value<'_>| {
        let id = v.get(1).and_then(Value::as_bytes)?.try_into().ok()?;
        let lock = v.get(2).and_then(Value::as_bytes).filter(|l| l.len() <= MAX_LOCK)?;
        Some((DeviceId(id), Zeroizing::new(lock.to_vec())))
    };
    let locks: Option<BTreeMap<_, _>> = all.iter().map(one).collect();
    locks.filter(|l| l.len() == all.len() && l.len() <= MAX_ADMINS).ok_or(BROKEN)
}

/// On the host.
impl Member<'_> {
    /// Whether the host may take in what `admin` brings without its person: the
    /// group owner allowed that, `admin` is an admin now, its key is in hardware,
    /// and no other device uses it too.
    pub fn trusts(&self, admin: DeviceId) -> bool {
        let known = self.with_known(self.node.peer(admin).into_iter().collect());
        let one = known.first().is_some_and(|p| !p.copied);
        let hardware = self.says_now(admin).key == KeyPlace::Hardware;
        self.settings().alone && self.may_bring(admin) && one && hardware
    }

    /// What opens the lock of `admin`, from the one that brought the code of the
    /// device that asks now. It is given once, and is nowhere here after that.
    pub fn take_secret(&mut self, admin: DeviceId) -> Option<AdminSecret> {
        self.brought.secret(admin).filter(|_| self.trusts(admin))
    }

    /// Whether `admin` gets a lock when the person lets in the device whose code
    /// it brought.
    pub fn gives_lock(&self, admin: DeviceId) -> bool {
        self.trusts(admin) && self.brought.has_secret(admin)
    }

    /// Whether `device` asks still to come into the group.
    pub fn still_asks(&self, device: DeviceId) -> bool {
        self.node.request_of(device).is_some()
    }

    /// Whether the host takes in what `admin` brings by itself now.
    pub fn adds_alone(&self, admin: DeviceId) -> bool {
        self.lock_of(admin).is_some()
    }

    /// The lock of `admin`, for a device that it brought.
    pub fn lock_of(&self, admin: DeviceId) -> Option<&Zeroizing<Vec<u8>>> {
        self.locks.host.get(&admin).filter(|_| self.trusts(admin))
    }

    /// The host has this lock of `admin` from now on. False when the host may
    /// have none of it any more.
    pub fn keep_lock(&mut self, admin: DeviceId, lock: Zeroizing<Vec<u8>>) -> Result<bool, Error> {
        if !self.trusts(admin) || lock.len() > MAX_LOCK {
            return Ok(false);
        }
        let mut locks = self.locks.host.clone();
        locks.insert(admin, lock);
        self.write_locks(locks)?;
        self.node.log(&format!("{admin:?} has a lock on the keys of the group owner"));
        Ok(true)
    }

    /// The person has the host ask them again about what `admin` brings: its
    /// lock goes. False when there is none.
    pub fn erase_lock(&mut self, admin: DeviceId) -> Result<bool, Error> {
        self.node.check_host()?;
        let mut locks = self.locks.host.clone();
        if locks.remove(&admin).is_none() {
            return Ok(false);
        }
        self.write_locks(locks)?;
        self.node.log(&format!("the lock of {admin:?} is gone"));
        Ok(true)
    }

    fn write_locks(&mut self, locks: BTreeMap<DeviceId, Zeroizing<Vec<u8>>>) -> Result<(), Error> {
        let name = RecordName::Locks;
        let records = self.node.records();
        let done = if locks.is_empty() { records.delete(name) } else { records.write(name, true, &keep(&locks)) };
        done.map_err(|error| Error::Record { name, error })?;
        self.locks.host = locks;
        self.push(Event::Devices);
        Ok(())
    }
}

/// On an admin.
impl Member<'_> {
    /// Whether this device is an admin whose devices the host may take in
    /// without its person.
    pub fn is_trusted(&self) -> bool {
        let standing = self.node.standing();
        let admin = standing.me.is_some_and(|me| self.settings().is_admin(me));
        standing.role == Role::Member && admin && self.settings().alone
    }

    /// The secret of this admin, as the engine sealed it.
    pub fn admin_secret(&self) -> Option<&Zeroizing<Vec<u8>>> {
        self.locks.secret.as_ref().filter(|_| self.is_trusted())
    }

    /// Keeps the secret of this admin, sealed. False when it needs none any more.
    pub fn keep_admin_secret(&mut self, sealed: Zeroizing<Vec<u8>>) -> Result<bool, Error> {
        if !self.is_trusted() {
            return Ok(false);
        }
        let name = RecordName::AdminSecret;
        self.node.records().write(name, true, &sealed).map_err(|error| Error::Record { name, error })?;
        self.locks.secret = Some(sealed);
        Ok(true)
    }
}

impl Member<'_> {
    /// Erases the locks of those who are not trusted any more, and the secret of
    /// a device that is no such admin. What the disk does not erase now is of no
    /// use meanwhile, and it is tried again.
    pub(super) fn tidy_locks(&mut self, now: u64) {
        // Before the settings are there nobody knows who is an admin.
        if self.locks.again.is_some_and(|at| at > now) || self.settings().number == 0 {
            return;
        }
        self.locks.again = None;
        let host = self.node.standing().role == Role::Host;
        let left = self.locks.host.iter().filter(|(d, _)| host && self.trusts(**d));
        let left: BTreeMap<_, _> = left.map(|(d, lock)| (*d, lock.clone())).collect();
        if left.len() < self.locks.host.len() {
            let gone = self.locks.host.len().saturating_sub(left.len());
            match self.write_locks(left) {
                Ok(()) => self.node.log(&format!("{gone} locks of admins are gone")),
                Err(e) => self.not_tidy(now, e),
            }
        }
        if self.locks.secret.is_some() && !self.is_trusted() {
            let name = RecordName::AdminSecret;
            match self.node.records().delete(name) {
                Ok(()) => {
                    self.locks.secret = None;
                    self.node.log("the secret of this admin is gone");
                }
                Err(error) => self.not_tidy(now, Error::Record { name, error }),
            }
        }
    }

    fn not_tidy(&mut self, now: u64, e: Error) {
        self.locks.again = Some(now.saturating_add(MAX_AGAIN_MS));
        self.problem(e);
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;
    use alloc::vec;

    use super::*;

    #[test]
    fn the_record_keeps_the_locks() {
        let lock = |n: u8| (DeviceId([n; 32]), Zeroizing::new(vec![n; 40]));
        for locks in [BTreeMap::new(), BTreeMap::from([lock(1)]), (1..=16).map(lock).collect()] {
            assert_eq!(read(&keep(&locks)).unwrap(), locks);
        }
        assert!(read(&keep(&(1..=17).map(lock).collect())).is_err(), "a group has 16 admins");
        let long = BTreeMap::from([(DeviceId([1; 32]), Zeroizing::new(vec![0; MAX_LOCK + 1]))]);
        assert!(read(&keep(&long)).is_err());
    }

    #[test]
    fn a_broken_record_says_so() {
        let one = |id: &'static [u8]| Value::Map(vec![(1, Value::Bytes(id)), (2, Value::Bytes(b"lock"))]);
        let record = |version, all| Value::Map(vec![(0, Value::Uint(version)), (1, Value::Array(all))]).encode();
        assert!(read(&record(1, vec![one(&[1; 32])])).is_ok());
        for broken in [
            b"\xff".to_vec(),
            record(2, vec![]),
            record(1, vec![one(&[1; 31])]),
            record(1, vec![one(&[1; 32]), one(&[1; 32])]),
            Value::Map(vec![(0, Value::Uint(1))]).encode(),
        ] {
            assert!(matches!(read(&broken), Err(Error::Broken(_))), "{broken:?}");
        }
    }

    #[test]
    fn a_secret_shows_nothing_of_itself() {
        let secret = AdminSecret::from_bytes(&[0xab; SECRET]).unwrap();
        let said = format!("{secret:?}").to_lowercase();
        assert!(!said.contains("ab, ") && !said.contains("abab") && !said.contains(&171.to_string()), "{said}");
        assert!(AdminSecret::from_bytes(&[1; SECRET - 1]).is_none());
    }
}
