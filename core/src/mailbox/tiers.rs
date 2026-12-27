// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The tiers of the mailboxes, which say what one may hold
//! (docs/mailbox.md, "Tiers" and "Put").

use super::unit::{UNIT, units_of};
use crate::cbor::{Encoder, Value};

pub const KIB: u64 = 1 << 10;
pub const MIB: u64 = 1 << 20;
pub const HOUR: u64 = 3600;
pub const DAY: u64 = 24 * HOUR;

/// How long a mailbox is open after its last opening, in seconds.
pub const BOX_LIFE: u64 = 35 * DAY;
/// How long a unit lives at most, in seconds. What has to outlast that no
/// server keeps.
pub const UNIT_LIFE: u64 = HOUR;
/// The longest transfer of the bus, in data packets, whatever a server's
/// settings say: CBB sends none that is longer.
pub const PACKETS_MAX: u64 = 128;

/// What a mailbox takes (docs/mailbox.md, "Tiers").
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tier {
    pub number: u8,
    /// The longest transfer of the bus that lies there, in data packets.
    pub packets: u64,
    /// The room for all units together, in bytes.
    pub room: u64,
    /// The speed of what lies there.
    pub kept: Speed,
    /// The speed of what is only passed on.
    pub relay: Speed,
}

/// How fast a mailbox is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Speed {
    /// Bytes a second, in and out together; 0 for no bound.
    pub rate: u64,
    /// The bytes at full speed before that.
    pub burst: u64,
}

impl Speed {
    /// No bound.
    pub const FULL: Speed = Speed { rate: 0, burst: 0 };
}

impl Tier {
    /// The one tier of a server that serves only those who have its link.
    pub const OWN: Tier =
        Tier { number: 0, packets: PACKETS_MAX, room: 100 * MIB, kept: Speed::FULL, relay: Speed::FULL };
    /// Tier 0 of a server for everybody, for whoever has no pass, once a setting
    /// turns it on.
    pub const NO_PASS: Tier = {
        let speed = Speed { rate: 64 * KIB, burst: 4 * MIB };
        Tier { number: 0, packets: 64, room: 4 * MIB, kept: speed, relay: speed }
    };

    /// The most that one put leaves there, in bytes.
    pub fn most(&self) -> u64 {
        units_of(self.packets).saturating_mul(UNIT as u64)
    }

    /// Writes the map that answers carry.
    pub fn encode(&self, e: &mut Encoder) {
        let bounds = [(3, self.kept), (5, self.relay)].into_iter().filter(|(_, s)| s.rate > 0);
        e.map(bounds.clone().count().saturating_mul(2).saturating_add(3));
        e.uint(0).uint(self.number.into()).uint(1).uint(self.packets).uint(2).uint(self.room);
        for (k, s) in bounds {
            e.uint(k).uint(s.rate).uint(k.saturating_add(1)).uint(s.burst);
        }
    }

    /// The tier of an answer's map; None if it lacks what every tier has.
    pub fn decode(v: &Value<'_>) -> Option<Tier> {
        let get = |k: u16| v.get(k).and_then(Value::as_uint);
        let some = |k| get(k).filter(|n| *n > 0);
        Some(Tier {
            number: get(0)?.try_into().ok()?,
            packets: some(1)?.min(PACKETS_MAX),
            room: some(2)?,
            kept: Speed { rate: get(3).unwrap_or(0), burst: get(4).unwrap_or(0) },
            relay: Speed { rate: get(5).unwrap_or(0), burst: get(6).unwrap_or(0) },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cbor::decode;

    #[test]
    fn a_tier_is_written_and_read() {
        let five = Tier { number: 5, packets: 9, room: 9 * MIB, kept: Speed { rate: 7, burst: 8 }, relay: Speed::FULL };
        let six = Tier { kept: five.relay, relay: five.kept, ..five };
        for t in [Tier::OWN, Tier::NO_PASS, five, six] {
            let mut e = Encoder::new();
            t.encode(&mut e);
            let bytes = e.finish();
            let v = decode(&bytes).unwrap();
            assert_eq!(v.get(0).unwrap().as_uint(), Some(t.number.into()));
            assert_eq!([3, 5].map(|k| v.get(k).is_some()), [t.kept, t.relay].map(|s| s.rate > 0));
            assert_eq!(Tier::decode(&v), Some(t));
        }
        // A later server may take more than this device sends.
        let map = |all: &[(u16, u64)]| Value::Map(all.iter().map(|(k, n)| (*k, Value::Uint(*n))).collect());
        let more = Tier::decode(&map(&[(0, 1), (1, 5000), (2, 7)])).unwrap();
        assert_eq!(more, Tier { number: 1, packets: PACKETS_MAX, room: 7, ..Tier::OWN });
        for lacks in [Value::Uint(1), map(&[(0, 1), (1, 1)]), map(&[(0, 1), (1, 0), (2, 1)]), map(&[(1, 1), (2, 1)])] {
            assert_eq!(Tier::decode(&lacks), None);
        }
    }
}
