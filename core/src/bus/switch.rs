// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Whether this device exchanges copies: the person turns it off for good or
//! for a while. While it is off the device stays in its group and says so to
//! the others; it neither gives nor takes a copy.

use alloc::vec;
use alloc::vec::Vec;

use crate::bus::error::Error;
use crate::cbor::{self, Value};

/// The exchange is off on this device.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Off {
    /// When it turns on by itself, by the clock the group runs on; None until
    /// the person turns it on, and after a start until [`Off::wall`] was
    /// looked at.
    pub until: Option<u64>,
    /// The same moment as the app shows it, in milliseconds since 1970: the
    /// clock of a group does not go on over a start. 0 for no end.
    pub wall: u64,
}

/// The record of the switch.
pub fn keep(off: Option<Off>) -> Vec<u8> {
    let end = off.map_or(0, |o| o.wall);
    Value::Map(vec![(0, Value::Uint(1)), (1, Value::Uint(u64::from(off.is_some()))), (2, Value::Uint(end))]).encode()
}

/// What [`keep`] wrote.
pub fn read(record: &[u8]) -> Result<Option<Off>, Error> {
    let v = cbor::decode(record).map_err(|_| Error::Broken("switch/cbor"))?;
    let at = |key| v.get(key).and_then(Value::as_uint);
    match (at(0), at(1), at(2)) {
        (Some(1), Some(0), Some(0)) => Ok(None),
        (Some(1), Some(1), Some(wall)) => Ok(Some(Off { until: None, wall })),
        _ => Err(Error::Broken("switch/form")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_keeps_the_end() {
        for off in [None, Some(Off::default()), Some(Off { until: None, wall: 1_800_000_000_000 })] {
            assert_eq!(read(&keep(off)).unwrap(), off);
        }
        let ended = Some(Off { until: Some(5), wall: 7 });
        assert_eq!(read(&keep(ended)).unwrap(), Some(Off { until: None, wall: 7 }), "the clock is another one then");
        assert_eq!(read(b"\xff").unwrap_err(), Error::Broken("switch/cbor"));
        assert_eq!(read(&Value::Map(vec![(0, Value::Uint(2))]).encode()).unwrap_err(), Error::Broken("switch/form"));
    }
}
