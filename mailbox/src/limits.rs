// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The numbers of docs/mailbox.md that are the server's alone: the totals
//! that the settings change, and how long it waits. Those that a device
//! knows too are the core's.

use std::time::Duration;

use cbb_core::error::Error;
pub use cbb_core::mailbox::tiers::{BOX_LIFE, DAY, HOUR, KIB, MIB, PACKETS_MAX, Speed, Tier, UNIT_LIFE};
use cbb_core::mailbox::unit::{UNIT, UNITS_MAX};

pub const GIB: u64 = 1 << 30;

/// What waits for one owner of the units that are not kept, at most.
pub const WAITING_FOR_ONE: u64 = 2 * MIB;
/// The most bytes of one request.
pub const REQUEST_MAX: u64 = UNITS_MAX * UNIT as u64;
/// What the units of one put count for on the disk at least, all together: the
/// server remembers them in memory.
pub const PUT_LEAST: u64 = 4 * KIB;
/// The most tiers that a server has: the number of a tier on a pass tells
/// its holders apart from the others.
pub const MAX_TIERS: usize = 8;

/// A setting that cannot work, by its name in the settings file.
#[derive(Debug, PartialEq, Eq)]
pub struct Wrong {
    pub tier: Option<u8>,
    pub name: &'static str,
    pub why: String,
}

impl From<Wrong> for Error {
    fn from(w: Wrong) -> Error {
        let tier = w.tier.map(|n| format!("tier {n}: ")).unwrap_or_default();
        Error::msg(format!("{tier}{}: {}", w.name, w.why))
    }
}

/// Refuses a tier that could not work as it says.
pub fn check_tier(t: &Tier) -> Result<(), Wrong> {
    let wrong = |name, why: String| Err(Wrong { tier: Some(t.number), name, why });
    if t.packets == 0 || t.packets > PACKETS_MAX {
        return wrong("packets", format!("it is from 1 to {PACKETS_MAX}"));
    }
    let least = t.most();
    if t.room < least {
        return wrong("room", format!("it is {least} at least, for one transfer of {} packets", t.packets));
    }
    // What is passed on goes in and out.
    for (s, speed, burst, most) in
        [(t.kept, "speed", "burst", least), (t.relay, "relay-speed", "relay-burst", 2 * REQUEST_MAX)]
    {
        if s.rate > 0 && s.burst == 0 {
            return wrong(burst, "a speed needs one over 0".into());
        }
        if s.rate > 0 && most / s.rate >= Times::PAGE.body.as_secs() {
            return wrong(speed, "the longest request would take over 15 minutes".into());
        }
    }
    Ok(())
}

/// What the whole server may hold, which the settings change.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Totals {
    /// The disk for the units of all mailboxes.
    pub disk: u64,
    pub boxes: u64,
    pub live: u64,
    /// Bytes in memory for the owners who are connected.
    pub waiting: u64,
    /// Connections in their handshake or between two requests.
    pub handshakes: u64,
    /// Bodies on their way.
    pub bodies: u64,
    /// One of how many parts of what lasts a network, a wide network and a
    /// provider may have. A server that needs a link has no such shares.
    pub shares: [u64; 3],
    /// The same of handshakes and bodies, for an address, a network and a wide
    /// network.
    pub busy_shares: [u64; 3],
}

impl Totals {
    pub const OWN: Totals = Totals {
        disk: 4 * GIB,
        boxes: 1024,
        live: 1024,
        waiting: 64 * MIB,
        handshakes: 256,
        bodies: 512,
        shares: [64, 16, 4],
        busy_shares: [16, 8, 2],
    };
    pub const OTHER: Totals =
        Totals { disk: 32 * GIB, boxes: 100_000, live: 16_384, waiting: 512 * MIB, ..Totals::OWN };

    /// Refuses totals in which the longest request could never pass, for one
    /// network's share when there are shares.
    pub fn check(&self, tiers: &[Tier], shares: bool) -> Result<(), Wrong> {
        let wrong = |name, why: String| Err(Wrong { tier: None, name, why });
        for (name, parts) in [("shares", self.shares), ("busy-shares", self.busy_shares)] {
            if !parts.is_sorted_by(|a, b| a >= b) {
                return wrong(name, "each share is as large as the one before it, or larger".into());
            }
        }
        let part = if shares { self.shares[0] } else { 1 };
        let put = tiers.iter().map(|t| t.most().max(PUT_LEAST)).max().unwrap_or(0);
        for (name, is, least) in [
            ("disk", self.disk, put.saturating_mul(part)),
            ("memory", self.waiting, REQUEST_MAX.saturating_mul(part)),
            ("mailboxes", self.boxes, part),
            ("connections", self.live, part),
            ("handshakes", self.handshakes, self.busy_shares[0]),
            ("bodies", self.bodies, self.busy_shares[0]),
        ] {
            if is < least {
                return wrong(name, format!("it is {least} at least, or the longest request finds no room in a share"));
            }
        }
        Ok(())
    }
}

/// How long the server waits for a client; the tests wait less.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Times {
    /// The TLS handshake, and then the first line and the headers of a
    /// request, all of them.
    pub greeting: Duration,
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
        greeting: Duration::from_secs(10),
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
        let speed = |t: &Tier| [t.kept.rate, t.kept.burst, t.relay.rate, t.relay.burst];
        let bound = |n: u64| if n == 0 { "none".to_string() } else { size(n) };
        for (key, of) in [(1u8, (|t| t.packets) as fn(&Tier) -> u64), (2, |t| t.room)] {
            assert_eq!(
                row(&format!("{key} | the "))[1..],
                [size(of(&Tier::OWN)), size(of(&Tier::NO_PASS))],
                "key {key}"
            );
        }
        for (key, (own, other)) in (3..).zip(speed(&Tier::OWN).into_iter().zip(speed(&Tier::NO_PASS))) {
            assert_eq!(row(&format!("{key} | bytes"))[1..], [bound(own), bound(other)], "key {key}");
        }

        let (h, o) = (Totals::OWN, Totals::OTHER);
        let comma = |n: u64| {
            let s = n.to_string();
            if n < 1000 { s } else { format!("{},{}", &s[..s.len() - 3], &s[s.len() - 3..]) }
        };
        assert_eq!(row("Mailboxes |"), [comma(h.boxes), comma(o.boxes)]);
        assert_eq!(row("Live connections"), [comma(h.live), comma(o.live)]);
        assert_eq!(row("Units that wait in memory"), [size(h.waiting), size(o.waiting)]);
        assert_eq!(row("Disk for the units"), [size(h.disk), size(o.disk)]);
        assert_eq!(row("Units not kept that wait for one owner"), [size(WAITING_FOR_ONE)]);
        assert_eq!((UNIT_LIFE, BOX_LIFE), (60 * 60, 35 * DAY));
        assert_eq!(row("Life of a unit"), ["1 second to 1 hour"]);
        assert_eq!(row("The units of a put count for at least"), [size(PUT_LEAST)]);
        let parts = |all: &[u64]| all.iter().map(|n| format!("1/{n}")).collect::<Vec<_>>();
        assert_eq!(row("**Lasting**")[1..4], parts(&o.shares));
        assert_eq!(row("**Short**")[..3], parts(&o.busy_shares));
        assert!(row("**Short**: handshakes").last().unwrap() == &h.handshakes.to_string());
        assert!(row("**Short**: bodies").last().unwrap() == &h.bodies.to_string());
        let t = Times::PAGE;
        assert_eq!(row("TLS handshake"), [format!("{} s", t.greeting.as_secs())]);
        assert_eq!(row("Request line and headers"), [format!("8 KiB, all there within {} s", t.greeting.as_secs())]);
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
        assert!(check_tier(&t).is_ok() && check_tier(&Tier::OWN).is_ok());
        for (bad, name) in [
            (Tier { packets: 0, ..t }, "packets"),
            (Tier { packets: PACKETS_MAX + 1, ..t }, "packets"),
            (Tier { room: t.most() - 1, ..t }, "room"),
            (Tier { kept: Speed { burst: 0, ..t.kept }, ..t }, "burst"),
            (Tier { kept: Speed { rate: t.most() / Times::PAGE.body.as_secs(), ..t.kept }, ..t }, "speed"),
            (Tier { relay: Speed { burst: 0, ..t.relay }, ..t }, "relay-burst"),
            (
                Tier { relay: Speed { rate: 2 * REQUEST_MAX / Times::PAGE.body.as_secs(), ..t.relay }, ..t },
                "relay-speed",
            ),
        ] {
            let w = check_tier(&bad).unwrap_err();
            assert_eq!((w.tier, w.name), (Some(0), name), "{bad:?}");
        }
        let (h, o) = (Totals::OWN, Totals::OTHER);
        assert!(h.check(&[Tier::OWN], false).is_ok() && o.check(&[Tier::OWN], true).is_ok());
        for (bad, name) in [
            (Totals { disk: REQUEST_MAX * 64 - 1, ..o }, "disk"),
            (Totals { waiting: REQUEST_MAX * 64 - 1, ..o }, "memory"),
            (Totals { live: 63, ..o }, "connections"),
            (Totals { boxes: 63, ..o }, "mailboxes"),
            (Totals { handshakes: 15, ..o }, "handshakes"),
            (Totals { bodies: 15, ..o }, "bodies"),
            (Totals { shares: [16, 64, 4], ..o }, "shares"),
            (Totals { busy_shares: [16, 2, 8], ..o }, "busy-shares"),
            (Totals { shares: [u64::MAX, 1, 1], ..o }, "disk"),
        ] {
            let w = bad.check(&[Tier::OWN], true).unwrap_err();
            assert_eq!((w.tier, w.name), (None, name), "{bad:?}");
        }
    }
}
