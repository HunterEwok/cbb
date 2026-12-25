// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The unit that a server works with (docs/mailbox.md, "Put"): a packet of the
//! bus under its wrapper. All units have one length, so the server learns only
//! how many there are, and a sender hides that too for what lies in a mailbox.

use super::tiers::PACKETS_MAX;

/// The bytes of a unit: a full data packet of 1,073 bytes, the setup packet
/// before the first one, and the wrapper around them.
pub const UNIT: usize = 1280;
/// What a transfer may need beside its data packets: the line and the card of a
/// sender that the receiver has not heard of since the group changed.
pub const BESIDE: u64 = 4;
/// The most units of one request, whatever a server's settings say.
pub const UNITS_MAX: u64 = units_of(PACKETS_MAX);

/// Whether a sender hides how long the things are that lie in a mailbox, by
/// empty units after them. This is the one place that says so.
const HIDES: bool = true;

/// The units of a transfer of so many data packets.
pub const fn units_of(packets: u64) -> u64 {
    packets.saturating_add(BESIDE)
}

/// How many units a thing of `n` has in a mailbox that keeps transfers of so
/// many packets: the next power of two, or the most it takes. None when it does
/// not take so many.
pub fn filled(n: u64, packets: u64) -> Option<u64> {
    let packets = packets.min(PACKETS_MAX);
    let most = units_of(packets);
    if n > most {
        return None;
    }
    let step = n.checked_next_power_of_two().unwrap_or(n);
    Some(match (HIDES, n <= packets) {
        (false, _) => n,
        (true, true) => step.min(packets),
        (true, false) => most,
    })
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use super::*;
    use crate::mailbox::tiers::Tier;

    /// Of a thing in a mailbox the server learns the power of two and no more.
    #[test]
    fn a_thing_has_few_lengths() {
        let steps = |packets| {
            let mut all: Vec<_> = (1..=units_of(packets)).map(|n| filled(n, packets).unwrap()).collect();
            all.dedup();
            all
        };
        assert_eq!(steps(Tier::NO_PASS.packets), [1, 2, 4, 8, 16, 32, 64, 68]);
        assert_eq!(steps(PACKETS_MAX), [1, 2, 4, 8, 16, 32, 64, 128, 132]);
        assert_eq!(steps(40), [1, 2, 4, 8, 16, 32, 40, 44], "a server that takes another number");
        for n in 1..=64 {
            let all = filled(n, 64).unwrap();
            assert!((n..2 * n).contains(&all), "{n} never becomes twice as long");
        }
        assert_eq!([filled(69, 64), filled(133, 1000)], [None, None]);
    }

    #[test]
    fn the_numbers_are_the_pages() {
        let page = include_str!("../../../docs/mailbox.md");
        for line in ["| Bytes of a unit | 1,280 |", "| Units of a put that stays | 1, 2, 4, 8, 16, 32, 64 "] {
            assert!(page.contains(line), "{line}");
        }
        assert_eq!((UNIT, UNITS_MAX), (1280, 132));
    }
}
