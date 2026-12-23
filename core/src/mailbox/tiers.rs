// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The slots of a mailbox and the tiers, which say what it may hold
//! (docs/mailbox.md, "Tiers" and "Put").

use crate::cbor::{Encoder, Value};

pub const KIB: u64 = 1 << 10;
pub const MIB: u64 = 1 << 20;
pub const HOUR: u64 = 3600;
pub const DAY: u64 = 24 * HOUR;

/// How long a mailbox is open after its last opening, in seconds.
pub const BOX_LIFE: u64 = 35 * DAY;
/// The most items that one list shows: a reader of CBOR takes 65,536 values
/// (docs/protocol.md, "Conventions").
pub const LIST_MAX: usize = 4096;
/// The largest note beside the copy of a group.
pub const NOTE_MAX: u64 = 4 * KIB;
/// The largest item in the slot `state`.
pub const STATE_MAX: u64 = 256 * KIB;

/// The slots of a mailbox.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum Slot {
    Copy,
    State,
    Card,
    Notice,
}

impl Slot {
    pub const ALL: [Slot; 4] = [Slot::Copy, Slot::State, Slot::Card, Slot::Notice];

    pub fn text(self) -> &'static str {
        match self {
            Slot::Copy => "copy",
            Slot::State => "state",
            Slot::Card => "card",
            Slot::Notice => "notice",
        }
    }

    pub fn of(s: &str) -> Option<Slot> {
        Slot::ALL.into_iter().find(|t| t.text() == s)
    }

    /// The largest item and the longest life in seconds, of a mailbox of
    /// this tier: only `copy` depends on it.
    pub fn bounds(self, tier: &Tier) -> (u64, u64) {
        match self {
            Slot::Copy => (tier.item, tier.life),
            Slot::State => (STATE_MAX, BOX_LIFE),
            Slot::Card => (64 * KIB, BOX_LIFE),
            Slot::Notice => (4 * KIB, BOX_LIFE),
        }
    }
}

/// What a mailbox may hold and pass on (docs/mailbox.md, "Tiers").
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tier {
    pub number: u8,
    /// The largest item in `copy`.
    pub item: u64,
    /// The room for `copy`.
    pub room: u64,
    /// The longest life in `copy`, in seconds.
    pub life: u64,
    /// The largest message to send.
    pub message: u64,
    /// Bytes a second, in and out together; 0 for no bound.
    pub rate: u64,
    /// The bytes at full speed before that.
    pub burst: u64,
}

impl Tier {
    /// The one tier of a hub, whose group shares it with nobody.
    pub const HUB: Tier =
        Tier { number: 0, item: 25 * MIB, room: 100 * MIB, life: HOUR, message: 256 * KIB, rate: 0, burst: 0 };
    /// Tier 0 of another server, for whoever has no pass, once a setting
    /// turns it on: a text of 64 KiB and its seal.
    pub const NO_PASS: Tier = Tier {
        number: 0,
        item: 128 * KIB,
        room: 4 * MIB,
        life: HOUR,
        message: 256 * KIB,
        rate: 64 * KIB,
        burst: 4 * MIB,
    };

    /// Writes the map that answers carry.
    pub fn encode(&self, e: &mut Encoder) {
        let all = [u64::from(self.number), self.item, self.room, self.life, self.message, self.rate, self.burst];
        let n = if self.rate > 0 { 7 } else { 5 };
        e.map(n);
        for (k, v) in all.iter().take(n).enumerate() {
            e.uint(k as u64).uint(*v);
        }
    }

    /// The tier of an answer's map; None if it lacks what every tier has.
    pub fn decode(v: &Value<'_>) -> Option<Tier> {
        let number = v.get(0)?.as_uint()?.try_into().ok()?;
        let whole = (1..5).all(|k| v.get(k).and_then(Value::as_uint).is_some_and(|n| n > 0));
        whole.then(|| Tier { number, rate: 0, burst: 0, ..Tier::HUB }.read(v))
    }

    /// Reads that map; what is absent is as in the tier it starts from.
    pub fn read(mut self, v: &Value<'_>) -> Tier {
        let get = |k: u16, or: u64| v.get(k).and_then(Value::as_uint).unwrap_or(or);
        self.item = get(1, self.item);
        self.room = get(2, self.room);
        self.life = get(3, self.life);
        self.message = get(4, self.message);
        self.rate = get(5, self.rate);
        self.burst = get(6, self.burst);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cbor::decode;

    #[test]
    fn a_tier_is_written_and_read() {
        let five = Tier { number: 5, item: 3 * MIB, room: 9 * MIB, life: 60, message: KIB, rate: 7, burst: 8 };
        for t in [Tier::HUB, Tier::NO_PASS, five] {
            let mut e = Encoder::new();
            t.encode(&mut e);
            let bytes = e.finish();
            let v = decode(&bytes).unwrap();
            assert_eq!(v.get(0).unwrap().as_uint(), Some(t.number.into()));
            assert_eq!(v.get(5).is_some(), t.rate > 0);
            assert_eq!(Tier::decode(&v), Some(t));
        }
        let some = Tier::HUB.read(&Value::Map(alloc::vec![(4, Value::Uint(9))]));
        assert_eq!(some, Tier { message: 9, ..Tier::HUB });
        for lacks in [Value::Uint(1), Value::Map(alloc::vec![(0, Value::Uint(1)), (1, Value::Uint(1))])] {
            assert_eq!(Tier::decode(&lacks), None);
        }
    }
}
