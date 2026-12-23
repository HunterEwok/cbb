// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The settings of the group the bus has no place for: how long a copy and a
//! secret live, and which devices are admins. The person changes them on the
//! host, the host gives them to every device, and nobody else may
//! (docs/bus-group.md, "The settings of the group").

use alloc::vec;
use alloc::vec::Vec;

use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::cbor::{self, Value};
use crate::clip::{MAX_COPY_TTL_MS, MAX_SECRET_TTL_MS, MIN_COPY_TTL_MS, MIN_SECRET_TTL_MS};

/// The most admins of a group.
pub const MAX_ADMINS: usize = 16;
/// How long a copy lives in a group whose owner said nothing else.
pub const DEFAULT_COPY_MS: u64 = 300_000;
/// How long a secret does.
pub const DEFAULT_SECRET_MS: u64 = 60_000;

/// The settings of a group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Which ones they are; the greater number is newer. The epoch of the
    /// group stands above the count of the changes in it, so that those of a
    /// new host are newer than any of the host before. 0 before the host gave
    /// any.
    pub number: u64,
    /// How long a copy lives, in milliseconds.
    pub copy_ms: u64,
    /// How long a secret lives, in milliseconds.
    pub secret_ms: u64,
    /// The admins, each once.
    pub admins: Vec<DeviceId>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { number: 0, copy_ms: DEFAULT_COPY_MS, secret_ms: DEFAULT_SECRET_MS, admins: Vec::new() }
    }
}

const fn first(epoch: u16) -> u64 {
    (epoch as u64) << 32 | 1
}

impl Settings {
    /// The settings as the fields of a message or of the record.
    pub fn fields(&self) -> [(u16, Value<'_>); 4] {
        [
            (4, Value::Uint(self.number)),
            (5, Value::Uint(self.copy_ms)),
            (6, Value::Uint(self.secret_ms)),
            (7, Value::Array(self.admins.iter().map(|d| Value::Bytes(&d.0)).collect())),
        ]
    }

    /// What [`Settings::fields`] wrote, or the field that is not as it has to
    /// be.
    pub fn read(m: &Value<'_>) -> Result<Settings, &'static str> {
        let uint = |key| m.get(key).and_then(Value::as_uint);
        let admins = m.get(7).and_then(Value::as_array).filter(|a| a.len() <= MAX_ADMINS).ok_or("settings/admins")?;
        let mut s = Settings {
            number: uint(4).ok_or("settings/number")?,
            copy_ms: uint(5).filter(|ms| copy_ok(*ms)).ok_or("settings/copy")?,
            secret_ms: uint(6).filter(|ms| secret_ok(*ms)).ok_or("settings/secret")?,
            admins: Vec::with_capacity(admins.len()),
        };
        for a in admins {
            let d = a.as_bytes().and_then(DeviceId::from_reference).filter(|d| !s.is_admin(*d));
            s.admins.push(d.ok_or("settings/admins")?);
        }
        Ok(s)
    }

    /// The record.
    pub fn keep(&self) -> Vec<u8> {
        let mut m = vec![(0, Value::Uint(1))];
        m.extend(self.fields());
        Value::Map(m).encode()
    }

    /// The settings a record holds.
    pub fn restore(record: &[u8]) -> Result<Settings, Error> {
        let v = cbor::decode(record).map_err(|_| Error::Broken("settings/cbor"))?;
        if v.get(0).and_then(Value::as_uint) != Some(1) {
            return Err(Error::Broken("settings/version"));
        }
        Settings::read(&v).map_err(Error::Broken)
    }

    /// Whether `device` is an admin.
    pub fn is_admin(&self, device: DeviceId) -> bool {
        self.admins.contains(&device)
    }

    /// What the host of the group in `epoch` with `devices` has to change by
    /// itself: the first settings of an epoch are its own, and a device that
    /// left is no admin.
    pub fn hosted(&self, epoch: u16, devices: &[DeviceId]) -> Option<Settings> {
        let mut s = self.clone();
        s.admins.retain(|d| devices.contains(d));
        let next = self.number.saturating_add(1);
        s.number = if self.number < first(epoch) { first(epoch) } else { next };
        (self.number < first(epoch) || s.admins.len() != self.admins.len()).then_some(s)
    }

    /// The settings after the person changed the lifetimes; None keeps one, 0
    /// is the default.
    pub fn with_lifetimes(&self, copy_ms: Option<u64>, secret_ms: Option<u64>) -> Result<Settings, Error> {
        let or = |ms: Option<u64>, kept, default| match ms {
            None => kept,
            Some(0) => default,
            Some(ms) => ms,
        };
        let mut s = self.clone();
        s.copy_ms = or(copy_ms, self.copy_ms, DEFAULT_COPY_MS);
        s.secret_ms = or(secret_ms, self.secret_ms, DEFAULT_SECRET_MS);
        if !copy_ok(s.copy_ms) {
            return Err(lifetime("A copy lives from 1 minute to 1 hour."));
        }
        if !secret_ok(s.secret_ms) {
            return Err(lifetime("A secret lives from 5 seconds to 1 minute."));
        }
        Ok(s)
    }

    /// The settings after the person made `device` an admin, or took that
    /// back.
    pub fn with_admin(&self, device: DeviceId, on: bool) -> Result<Settings, Error> {
        let mut s = self.clone();
        s.admins.retain(|d| *d != device);
        let was = s.admins.len() != self.admins.len();
        if on && was {
            return Ok(self.clone());
        }
        if on {
            if s.admins.len() >= MAX_ADMINS {
                return Err(Error::Rule { code: "rights/admins", message: "A group has at most 16 admins." });
            }
            s.admins.push(device);
        } else if !was {
            return Err(Error::Rule { code: "rights/take_admin", message: "This device is no admin." });
        }
        Ok(s)
    }
}

fn copy_ok(ms: u64) -> bool {
    (MIN_COPY_TTL_MS..=MAX_COPY_TTL_MS).contains(&ms)
}

fn secret_ok(ms: u64) -> bool {
    (MIN_SECRET_TTL_MS..=MAX_SECRET_TTL_MS).contains(&ms)
}

fn lifetime(message: &'static str) -> Error {
    Error::Rule { code: "group/lifetime", message }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn device(n: u8) -> DeviceId {
        DeviceId([n; 32])
    }

    #[test]
    fn the_record_keeps_them() {
        let s = Settings { number: 7, copy_ms: 60_000, secret_ms: 5_000, admins: vec![device(2), device(1)] };
        assert_eq!(Settings::restore(&s.keep()).unwrap(), s);
        assert_eq!(Settings::restore(&Settings::default().keep()).unwrap(), Settings::default());
    }

    #[test]
    fn a_record_that_does_not_read_says_what_breaks() {
        let broken = |s: Settings| Settings::restore(&s.keep()).unwrap_err();
        let s = Settings::default;
        assert_eq!(broken(Settings { copy_ms: 59_999, ..s() }), Error::Broken("settings/copy"));
        assert_eq!(broken(Settings { copy_ms: 3_600_001, ..s() }), Error::Broken("settings/copy"));
        assert_eq!(broken(Settings { secret_ms: 4_999, ..s() }), Error::Broken("settings/secret"));
        assert_eq!(broken(Settings { secret_ms: 60_001, ..s() }), Error::Broken("settings/secret"));
        let admins = Error::Broken("settings/admins");
        assert_eq!(broken(Settings { admins: vec![device(1), device(1)], ..s() }), admins, "one twice");
        assert_eq!(broken(Settings { admins: (0..17).map(device).collect(), ..s() }), admins, "too many");
        assert_eq!(Settings::restore(b"\xff").unwrap_err(), Error::Broken("settings/cbor"));
        let other = Value::Map(vec![(0, Value::Uint(2))]).encode();
        assert_eq!(Settings::restore(&other).unwrap_err(), Error::Broken("settings/version"));
        let empty = Value::Map(vec![(0, Value::Uint(1)), (7, Value::Array(vec![]))]).encode();
        assert_eq!(Settings::restore(&empty).unwrap_err(), Error::Broken("settings/number"));
    }

    #[test]
    fn a_host_begins_each_epoch_and_forgets_who_left() {
        let s = Settings { number: 9, admins: vec![device(1), device(2)], ..Settings::default() };
        let began = s.hosted(2, &[device(1), device(2)]).unwrap();
        assert_eq!((began.number, began.admins.len()), (2 << 32 | 1, 2));
        assert_eq!(began.hosted(2, &[device(1), device(2), device(3)]), None);
        let left = began.hosted(2, &[device(2)]).unwrap();
        assert_eq!((left.number, left.admins), (2 << 32 | 2, vec![device(2)]));
    }

    #[test]
    fn a_change_stays_within_the_rules() {
        let s = Settings::default();
        let code = |r: Result<Settings, Error>| r.unwrap_err().code();
        let changed = s.with_lifetimes(Some(600_000), None).unwrap();
        assert_eq!((changed.copy_ms, changed.secret_ms), (600_000, DEFAULT_SECRET_MS));
        assert_eq!(changed.with_lifetimes(Some(0), Some(0)).unwrap(), s);
        assert_eq!(code(s.with_lifetimes(Some(10), None)), "group/lifetime");
        assert_eq!(code(s.with_lifetimes(None, Some(61_000))), "group/lifetime");
        let mut full = s.clone();
        for n in 0..16 {
            full = full.with_admin(device(n), true).unwrap();
        }
        assert_eq!(full.with_admin(device(3), true).unwrap(), full, "it is one already");
        assert_eq!(code(full.with_admin(device(16), true)), "rights/admins");
        assert!(!full.with_admin(device(3), false).unwrap().is_admin(device(3)));
        assert_eq!(code(s.with_admin(device(3), false)), "rights/take_admin");
    }
}
