// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Bytes that say nothing and hide a length (docs/mailbox.md, "Random lengths"):
//! nobody on the way knows a request, an answer or a ping by its size. Each time
//! there is another number of them.

use alloc::string::String;
use alloc::vec::Vec;

use super::unit::UNIT;
use crate::bytes::random_bytes;

/// The field of a request without a body, and of an answer.
pub const FIELD: &str = "cbb-pad";
/// The most characters of the field, and the most bytes of a ping while nothing
/// else comes.
pub const MOST: usize = 255;

/// The value of the field. HTTP/2 packs this character into as many bits as it
/// has, so the length on the way is the one that chance gave.
pub fn text() -> String {
    "X".repeat(quiet())
}

/// How many bytes a ping has when nothing goes with it.
pub fn quiet() -> usize {
    usize::from(random_bytes::<1>()[0])
}

/// How many bytes follow units, always fewer than a unit: a reader knows them by
/// that.
pub fn beside_units() -> usize {
    usize::from(u16::from_be_bytes(random_bytes())) % UNIT
}

/// The bytes after the units of a body.
pub fn after_units() -> Vec<u8> {
    let mut all = random_bytes::<UNIT>().to_vec();
    all.truncate(beside_units());
    all
}

#[cfg(test)]
mod tests {
    use alloc::collections::BTreeSet;

    use super::*;

    #[test]
    fn a_length_is_another_each_time() {
        let many = |f: fn() -> usize| (0..1000).map(|_| f()).collect::<BTreeSet<_>>();
        for (all, most) in [(many(|| text().len()), MOST), (many(|| after_units().len()), UNIT - 1)] {
            assert!(all.len() > 200 && all.last().is_some_and(|n| *n <= most), "{all:?}");
            assert!(all.first().is_some_and(|n| *n < most / 10) && all.last().is_some_and(|n| *n > most / 10 * 9));
        }
    }
}
