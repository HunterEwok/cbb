// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The numbers of docs/mailbox.md that are the server's alone: the totals
//! that the settings change, and how long it waits. Those that a device
//! knows too are the core's.

use std::time::Duration;

use cbb_core::error::{Error, Result};
pub use cbb_core::mailbox::tiers::{BOX_LIFE, DAY, HOUR, KIB, LIST_MAX, MIB, NOTE_MAX, STATE_MAX, Slot, Tier};

pub const GIB: u64 = 1 << 30;

/// How long a place is kept after its last *put* or *get*, in seconds.
pub const PLACE_LIFE: u64 = 365 * DAY;
/// What a place counts for beside its copy: its tokens and its notes.
pub const PLACE_CHARGE: u64 = 16 * KIB;
/// What waits for one owner, at most.
pub const WAITING_FOR_ONE: u64 = 2 * MIB;
/// The most tiers that a server has: the number of a tier on a pass tells
/// its holders apart from the others.
pub const MAX_TIERS: usize = 8;
/// Connections in their handshake or between two requests, in all.
pub const SETUPS: u64 = 256;
/// Bodies on their way, in all.
pub const BODIES: u64 = 512;

/// The two rooms of items, in a mailbox and on the disk.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Room {
    Copies = 0,
    Others = 1,
}

impl Room {
    /// The room that the items of a slot take.
    pub fn of(slot: Slot) -> Room {
        if slot == Slot::Copy { Room::Copies } else { Room::Others }
    }

    /// What an item of this size counts for: a small one for more than it
    /// is, because it takes memory too.
    pub fn charge(self, size: u64) -> u64 {
        size.max(match self {
            Room::Copies => 16 * KIB,
            Room::Others => KIB,
        })
    }
}

/// Refuses a tier that could not work as it says.
pub fn check_tier(t: &Tier) -> Result<()> {
    let n = t.number;
    let wrong = |what: &str| Err(Error::msg(format!("tier {n}: {what}")));
    if t.item == 0 || t.room == 0 || t.life == 0 || t.message == 0 {
        return wrong("item, room, life and message must be more than 0");
    }
    if Room::Copies.charge(t.item) > t.room {
        return wrong("the room must hold the largest item");
    }
    if t.message > WAITING_FOR_ONE {
        return wrong("a message may have 2 MiB at most");
    }
    if t.life > BOX_LIFE {
        return wrong("an item may live 35 days at most");
    }
    if t.rate > 0 && t.burst == 0 {
        return wrong("a rate needs a burst");
    }
    if t.rate > 0 && t.item / t.rate >= Times::PAGE.body.as_secs() {
        return wrong("the rate is too low for the largest item: a body has 15 minutes");
    }
    Ok(())
}

/// What the whole server may hold, which the settings change.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Totals {
    /// The room of one mailbox beside `copy`.
    pub others: u64,
    /// The disk for copies, and for the other slots.
    pub disk: [u64; 2],
    /// The disk for the copies of groups, and the largest of them.
    pub groups: u64,
    pub group: u64,
    pub boxes: u64,
    pub places: u64,
    pub live: u64,
    /// Bytes of messages that wait.
    pub waiting: u64,
}

impl Totals {
    pub const HUB: Totals = Totals {
        others: 8 * MIB,
        disk: [4 * GIB, 256 * MIB],
        groups: 256 * MIB,
        group: 16 * MIB,
        boxes: 1024,
        places: 16,
        live: 1024,
        waiting: 64 * MIB,
    };
    pub const OTHER: Totals = Totals {
        others: 8 * MIB,
        disk: [32 * GIB, 8 * GIB],
        groups: 8 * GIB,
        group: 16 * MIB,
        boxes: 100_000,
        places: 100_000,
        live: 16_384,
        waiting: 512 * MIB,
    };

    /// Refuses totals in which the largest item or message of a tier could
    /// never pass, for one network's share when there are shares.
    pub fn check(&self, tiers: &[Tier], shares: bool) -> Result<()> {
        let part = if shares { 64 } else { 1 };
        let item = tiers.iter().map(|t| Room::Copies.charge(t.item)).max().unwrap_or(0);
        let message = tiers.iter().map(|t| t.message).max().unwrap_or(0);
        let too_small = |what: &str, need: u64| {
            Err(Error::msg(format!("{what} must be {need} at least: the largest item of a tier would find no room")))
        };
        if self.others < STATE_MAX {
            return too_small("the room beside copies", STATE_MAX);
        }
        if self.disk[0] / part < item {
            return too_small("the disk for copies", item * part);
        }
        if self.disk[1] / part < STATE_MAX {
            return too_small("the disk for the other slots", STATE_MAX * part);
        }
        if self.waiting / part < message {
            return too_small("the bytes that wait", message * part);
        }
        if self.groups / part < self.group + PLACE_CHARGE {
            return too_small("the disk for the copies of groups", (self.group + PLACE_CHARGE) * part);
        }
        if self.boxes < part || self.live < part || self.places < part {
            return too_small("the mailboxes, the places and the live connections", part);
        }
        Ok(())
    }
}

/// How long the server waits for a client; the tests wait less.
#[derive(Clone, Copy, Debug)]
pub struct Times {
    pub handshake: Duration,
    /// The request line and the headers, all of them.
    pub head: Duration,
    /// Between two requests.
    pub idle: Duration,
    /// A body moves by `piece` bytes in each `window`, and ends within `body`.
    pub window: Duration,
    pub piece: u64,
    pub body: Duration,
    /// A write that a client does not read.
    pub write: Duration,
    /// What still comes after a refusal is thrown away for this long.
    pub drain: Duration,
    /// A live connection without another frame gets a ping.
    pub ping: Duration,
    /// How often the server looks for what is due.
    pub tick: Duration,
}

impl Times {
    pub const PAGE: Times = Times {
        handshake: Duration::from_secs(10),
        head: Duration::from_secs(10),
        idle: Duration::from_secs(60),
        window: Duration::from_secs(15),
        piece: 64 * KIB,
        body: Duration::from_secs(15 * 60),
        write: Duration::from_secs(30),
        drain: Duration::from_secs(2),
        ping: Duration::from_secs(30),
        tick: Duration::from_secs(1),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The numbers of the page's tables are those of the code.
    #[test]
    fn the_numbers_are_the_pages() {
        let page = include_str!("../../docs/mailbox.md");
        let row = |start: &str| {
            let line =
                page.lines().find(|l| l.starts_with(&format!("| {start}"))).unwrap_or_else(|| panic!("no {start}"));
            line.split('|').map(|c| c.trim().to_string()).skip(2).filter(|c| !c.is_empty()).collect::<Vec<_>>()
        };
        let size = |n: u64| match n {
            n if n >= GIB && n.is_multiple_of(GIB) => format!("{} GiB", n / GIB),
            n if n >= MIB && n.is_multiple_of(MIB) => format!("{} MiB", n / MIB),
            n if n >= KIB && n.is_multiple_of(KIB) => format!("{} KiB", n / KIB),
            n => n.to_string(),
        };
        let rate = |t: &Tier, n: u64| if t.rate == 0 { "none".to_string() } else { size(n) };
        for (key, of) in [(1u8, (|t| t.item) as fn(&Tier) -> u64), (2, |t| t.room), (4, |t| t.message)] {
            assert_eq!(
                row(&format!("{key} | the "))[1..],
                [size(of(&Tier::HUB)), size(of(&Tier::NO_PASS))],
                "key {key}"
            );
        }
        assert_eq!(row("5 | bytes")[1..], [rate(&Tier::HUB, 0), rate(&Tier::NO_PASS, Tier::NO_PASS.rate)]);
        assert_eq!(row("6 | bytes")[1..], [rate(&Tier::HUB, 0), rate(&Tier::NO_PASS, Tier::NO_PASS.burst)]);
        assert_eq!(row("3 | the longest life")[1..], ["1 hour", "1 hour"]);
        assert_eq!((Tier::HUB.life, Tier::NO_PASS.life), (HOUR, HOUR));

        let (h, o) = (Totals::HUB, Totals::OTHER);
        let comma = |n: u64| {
            let s = n.to_string();
            if n < 1000 { s } else { format!("{},{}", &s[..s.len() - 3], &s[s.len() - 3..]) }
        };
        assert_eq!(row("Mailboxes |"), [comma(h.boxes), comma(o.boxes)]);
        assert_eq!(row("Live connections"), [comma(h.live), comma(o.live)]);
        assert_eq!(row("Messages that wait, in all"), [size(h.waiting), size(o.waiting)]);
        for (i, t) in [h, o].iter().enumerate() {
            let disk = &row("Disk for copies")[i];
            assert_eq!(*disk, format!("{}, {}, {}", size(t.disk[0]), size(t.disk[1]), size(t.groups)));
        }
        assert_eq!(row("Copy of a group"), [size(h.group), size(o.group)]);
        assert_eq!(row("Places for groups"), [comma(h.places), comma(o.places)]);
        assert_eq!(row("Note beside the copy"), [size(NOTE_MAX)]);
        assert_eq!((h.others, o.others), (8 * MIB, 8 * MIB));
        assert_eq!(row("One mailbox: the slots beside"), ["8 MiB"]);
        assert_eq!(row("Messages that wait for one owner"), [size(WAITING_FOR_ONE)]);
        for s in [Slot::State, Slot::Card, Slot::Notice] {
            let (most, life) = s.bounds(&Tier::HUB);
            let cells = row(&format!("`{}`", s.text()));
            assert_eq!((cells[1].clone(), life), (size(most), BOX_LIFE), "{}", s.text());
            assert_eq!(cells[2], "35 days");
        }
        assert!(row("**Short**: handshakes").last().unwrap() == &SETUPS.to_string());
        assert!(row("**Short**: bodies").last().unwrap() == &BODIES.to_string());
        let t = Times::PAGE;
        assert_eq!(row("TLS handshake"), [format!("{} s", t.handshake.as_secs())]);
        assert_eq!(row("Request line and headers"), [format!("8 KiB, all there within {} s", t.head.as_secs())]);
        assert_eq!(row("Connection between two requests"), [format!("{} s", t.idle.as_secs())]);
        assert_eq!(row("A write that"), [format!("{} s", t.write.as_secs())]);
        let body = &row("Body in each direction")[0];
        let want = format!(
            "{} in every {} s, and all of it within {} minutes",
            size(t.piece),
            t.window.as_secs(),
            t.body.as_secs() / 60
        );
        assert_eq!(*body, want);
    }

    #[test]
    fn settings_that_cannot_work_are_refused() {
        let t = Tier::NO_PASS;
        assert!(check_tier(&t).is_ok() && check_tier(&Tier::HUB).is_ok());
        for bad in [
            Tier { item: 0, ..t },
            Tier { room: 64 * KIB, ..t },
            Tier { message: 3 * MIB, ..t },
            Tier { life: BOX_LIFE + 1, ..t },
            Tier { burst: 0, ..t },
            Tier { rate: 100, ..t },
        ] {
            assert!(check_tier(&bad).is_err(), "{bad:?}");
        }
        let (h, o) = (Totals::HUB, Totals::OTHER);
        assert!(h.check(&[Tier::HUB], false).is_ok() && o.check(&[Tier::HUB], true).is_ok());
        for bad in [
            Totals { disk: [GIB, 8 * GIB], ..o },
            Totals { disk: [32 * GIB, MIB], ..o },
            Totals { others: KIB, ..o },
            Totals { waiting: MIB, ..o },
            Totals { live: 63, ..o },
            Totals { places: 63, ..o },
            Totals { groups: GIB, ..o },
        ] {
            assert!(bad.check(&[Tier::HUB], true).is_err(), "{bad:?}");
        }
    }
}
