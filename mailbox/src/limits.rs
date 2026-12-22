// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The numbers of docs/mailbox.md: what the format fixes, the tiers of the
//! mailboxes, and the totals that the settings change.

use std::time::Duration;

use cbb_core::cbor::{Encoder, Value};
use cbb_core::error::{Error, Result};

pub const KIB: u64 = 1 << 10;
pub const MIB: u64 = 1 << 20;
pub const GIB: u64 = 1 << 30;
pub const HOUR: u64 = 3600;
pub const DAY: u64 = 24 * HOUR;

/// How long a mailbox is open after its last opening, in seconds.
pub const BOX_LIFE: u64 = 35 * DAY;
/// The largest item in the slot `state`.
pub const STATE_MAX: u64 = 256 * KIB;
/// What waits for one owner, at most.
pub const WAITING_FOR_ONE: u64 = 2 * MIB;
/// The most tiers that a server has: the number of a tier on a pass tells
/// its holders apart from the others.
pub const MAX_TIERS: usize = 8;
/// Connections in their handshake or between two requests, in all.
pub const SETUPS: u64 = 256;
/// Bodies on their way, in all.
pub const BODIES: u64 = 512;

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

    /// The room that its items take.
    pub fn room(self) -> Room {
        if self == Slot::Copy { Room::Copies } else { Room::Others }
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

/// The two rooms of items, in a mailbox and on the disk.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Room {
    Copies = 0,
    Others = 1,
}

impl Room {
    /// What an item of this size counts for: a small one for more than it
    /// is, because it takes memory too.
    pub fn charge(self, size: u64) -> u64 {
        size.max(match self {
            Room::Copies => 16 * KIB,
            Room::Others => KIB,
        })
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

    /// Refuses a tier that could not work as it says.
    pub fn check(&self) -> Result<()> {
        let n = self.number;
        let wrong = |what: &str| Err(Error::msg(format!("tier {n}: {what}")));
        if self.item == 0 || self.room == 0 || self.life == 0 || self.message == 0 {
            return wrong("item, room, life and message must be more than 0");
        }
        if Room::Copies.charge(self.item) > self.room {
            return wrong("the room must hold the largest item");
        }
        if self.message > WAITING_FOR_ONE {
            return wrong("a message may have 2 MiB at most");
        }
        if self.life > BOX_LIFE {
            return wrong("an item may live 35 days at most");
        }
        if self.rate > 0 && self.burst == 0 {
            return wrong("a rate needs a burst");
        }
        if self.rate > 0 && self.item / self.rate >= Times::PAGE.body.as_secs() {
            return wrong("the rate is too low for the largest item: a body has 15 minutes");
        }
        Ok(())
    }

    /// Writes the map that answers carry.
    pub fn encode(&self, e: &mut Encoder) {
        let all = [u64::from(self.number), self.item, self.room, self.life, self.message, self.rate, self.burst];
        let n = if self.rate > 0 { 7 } else { 5 };
        e.map(n);
        for (k, v) in all.iter().take(n).enumerate() {
            e.uint(k as u64).uint(*v);
        }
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

/// What the whole server may hold, which the settings change.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Totals {
    /// The room of one mailbox beside `copy`.
    pub others: u64,
    /// The disk for copies, and for the other slots.
    pub disk: [u64; 2],
    pub boxes: u64,
    pub live: u64,
    /// Bytes of messages that wait.
    pub waiting: u64,
}

impl Totals {
    pub const HUB: Totals =
        Totals { others: 8 * MIB, disk: [4 * GIB, 256 * MIB], boxes: 1024, live: 1024, waiting: 64 * MIB };
    pub const OTHER: Totals =
        Totals { others: 8 * MIB, disk: [32 * GIB, 8 * GIB], boxes: 100_000, live: 16_384, waiting: 512 * MIB };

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
        if self.boxes < part || self.live < part {
            return too_small("the mailboxes and the live connections", part);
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
    use cbb_core::cbor::decode;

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
            assert!(disk.starts_with(&format!("{}, {}, ", size(t.disk[0]), size(t.disk[1]))), "{disk}");
        }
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
    fn a_tier_is_written_and_read() {
        let five = Tier { number: 5, item: 3 * MIB, room: 9 * MIB, life: 60, message: KIB, rate: 7, burst: 8 };
        for t in [Tier::HUB, Tier::NO_PASS, five] {
            let mut e = Encoder::new();
            t.encode(&mut e);
            let bytes = e.finish();
            let v = decode(&bytes).unwrap();
            assert_eq!(v.get(0).unwrap().as_uint(), Some(t.number.into()));
            assert_eq!(v.get(5).is_some(), t.rate > 0);
            let from = Tier { number: t.number, rate: 0, burst: 0, ..Tier::NO_PASS };
            assert_eq!(from.read(&v), t);
        }
    }

    #[test]
    fn settings_that_cannot_work_are_refused() {
        let t = Tier::NO_PASS;
        assert!(t.check().is_ok() && Tier::HUB.check().is_ok());
        for bad in [
            Tier { item: 0, ..t },
            Tier { room: 64 * KIB, ..t },
            Tier { message: 3 * MIB, ..t },
            Tier { life: BOX_LIFE + 1, ..t },
            Tier { burst: 0, ..t },
            Tier { rate: 100, ..t },
        ] {
            assert!(bad.check().is_err(), "{bad:?}");
        }
        let (h, o) = (Totals::HUB, Totals::OTHER);
        assert!(h.check(&[Tier::HUB], false).is_ok() && o.check(&[Tier::HUB], true).is_ok());
        for bad in [
            Totals { disk: [GIB, 8 * GIB], ..o },
            Totals { disk: [32 * GIB, MIB], ..o },
            Totals { others: KIB, ..o },
            Totals { waiting: MIB, ..o },
            Totals { live: 63, ..o },
        ] {
            assert!(bad.check(&[Tier::HUB], true).is_err(), "{bad:?}");
        }
    }
}
