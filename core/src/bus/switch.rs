// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Whether this device exchanges copies, and whether it is muted. Both are
//! for good or for a while, by the person here or by another device. While
//! the exchange is off the device stays in its group and says so to the
//! others; it neither gives nor takes a copy. A muted one gives none of its
//! own.

use alloc::vec;
use alloc::vec::Vec;

use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::cbor::{self, Value};

/// The exchange is off on this device, or the device is muted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Off {
    /// When it turns on by itself, by the clock the group runs on; None until
    /// the person turns it on, and after a start until [`Off::wall`] was
    /// looked at.
    pub until: Option<u64>,
    /// The same moment as the app shows it, in milliseconds since 1970: the
    /// clock of a group does not go on over a start. 0 for no end.
    pub wall: u64,
    /// The other device that did it.
    pub by: Option<DeviceId>,
}

impl Off {
    /// Looks at the time of day after a start: from then on the end is by
    /// the clock of the group.
    pub fn look(&mut self, now: u64, wall: u64) {
        if self.wall > 0 && self.until.is_none() {
            self.until = Some(now.saturating_add(self.wall.saturating_sub(wall)));
        }
    }

    /// Whether it is over.
    pub fn over(&self, now: u64) -> bool {
        self.until.is_some_and(|t| t <= now)
    }
}

/// What the record of the switch holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Switches {
    /// The exchange is off.
    pub off: Option<Off>,
    /// The device is muted.
    pub muted: Option<Off>,
}

/// The record of the switch.
pub fn keep(s: Switches) -> Vec<u8> {
    let mut m = vec![(0, Value::Uint(1))];
    for (key, off) in [(1, &s.off), (2, &s.muted)] {
        m.extend(off.as_ref().map(|o| {
            let by = o.by.iter().map(|d| (1, Value::Bytes(&d.0)));
            (key, Value::Map([(0, Value::Uint(o.wall))].into_iter().chain(by).collect()))
        }));
    }
    Value::Map(m).encode()
}

/// What [`keep`] wrote.
pub fn read(record: &[u8]) -> Result<Switches, Error> {
    let v = cbor::decode(record).map_err(|_| Error::Broken("switch/cbor"))?;
    let broken = Error::Broken("switch/form");
    if v.get(0).and_then(Value::as_uint) != Some(1) {
        return Err(broken);
    }
    let off = |o: &Value<'_>| {
        let wall = o.get(0).and_then(Value::as_uint)?;
        let by = o.get(1).map(|d| d.as_bytes().and_then(DeviceId::from_reference));
        // A device that is there and does not read is no device.
        by.is_none_or(|d| d.is_some()).then(|| Off { until: None, wall, by: by.flatten() })
    };
    let at = |key| v.get(key).map(|o| off(o).ok_or_else(|| broken.clone())).transpose();
    Ok(Switches { off: at(1)?, muted: at(2)? })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_keeps_the_end() {
        let later = Off { until: None, wall: 1_800_000_000_000, by: Some(DeviceId([7; 32])) };
        for off in [None, Some(Off::default()), Some(later)] {
            for muted in [None, Some(Off::default()), Some(later)] {
                let s = Switches { off, muted };
                assert_eq!(read(&keep(s)).unwrap(), s);
            }
        }
        let ended = Switches { off: Some(Off { until: Some(5), wall: 7, by: None }), muted: None };
        let kept = read(&keep(ended)).unwrap().off;
        assert_eq!(kept, Some(Off { until: None, wall: 7, by: None }), "the clock is another one then");
        assert_eq!(read(b"\xff").unwrap_err(), Error::Broken("switch/cbor"));
        let form = Error::Broken("switch/form");
        assert_eq!(read(&Value::Map(vec![(0, Value::Uint(2))]).encode()).unwrap_err(), form);
        let by = Value::Map(vec![(0, Value::Uint(0)), (1, Value::Bytes(&[1; 31]))]);
        assert_eq!(read(&Value::Map(vec![(0, Value::Uint(1)), (2, by)]).encode()).unwrap_err(), form);
    }
}
