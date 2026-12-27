// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What strangers may make the server hold and do, charged to whoever pays
//! for it (docs/relay-budget.md, "Payers"). A source pays at each of its
//! levels at once: the address itself, its network (an IPv4 /24 or an IPv6
//! /64), its wide network (an IPv4 /16 or an IPv6 /48) and, for IPv6, its
//! provider (a /32); all sources together pay at one more. What is full
//! refuses the new: nothing that a source holds is taken from it to make
//! room for another.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::time::Duration;

/// Who a thing is charged to.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Source {
    At(IpAddr),
    /// A request whose source is not known: all of them are one network.
    Unknown,
    /// What the server found on its disk at a start: it counts in the total
    /// alone, because the disk does not say who brought it.
    Kept,
}

impl Source {
    /// The source of an address; an IPv4 address mapped into IPv6 is an
    /// IPv4 address.
    pub fn at(a: IpAddr) -> Source {
        Source::At(match a {
            IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(a, IpAddr::V4),
            a => a,
        })
    }
}

/// The level of a network, among the address, its network, its wide network
/// and its provider.
const NETWORK: usize = 1;
const LEVELS: usize = 4;

/// The prefix lengths of each level. An IPv4 /16 is its own provider: IPv4
/// addresses are too scarce for one source to hold many of them.
const BITS4: [u8; 3] = [32, 24, 16];
const BITS6: [u8; LEVELS] = [128, 64, 48, 32];

/// One payer: its level and its prefix; none for the sources not known.
type Payer = (usize, Option<IpAddr>);

fn mask(a: IpAddr, bits: u8) -> IpAddr {
    match a {
        IpAddr::V4(v4) => {
            IpAddr::V4(Ipv4Addr::from(u32::from(v4) & u32::MAX.checked_shl(32 - u32::from(bits)).unwrap_or(0)))
        }
        IpAddr::V6(v6) => {
            IpAddr::V6(Ipv6Addr::from(u128::from(v6) & u128::MAX.checked_shl(128 - u32::from(bits)).unwrap_or(0)))
        }
    }
}

/// Who pays for a source, one payer at each of its levels.
fn payers(s: Source) -> Vec<Payer> {
    match s {
        Source::Kept => Vec::new(),
        Source::Unknown => vec![(NETWORK, None)],
        Source::At(a) => {
            let bits: &[u8] = if a.is_ipv4() { &BITS4 } else { &BITS6 };
            bits.iter().enumerate().map(|(l, b)| (l, Some(mask(a, *b)))).collect()
        }
    }
}

/// What one payer of each level may hold, and all together; zero leaves a
/// level without a cap.
#[derive(Clone, Copy, Default, Debug)]
pub struct Caps {
    pub each: [u64; LEVELS],
    pub all: u64,
}

impl Caps {
    /// Only the total, as on a server that needs a link.
    pub fn total(all: u64) -> Caps {
        Caps { each: [0; LEVELS], all }
    }

    /// The shares of what lasts: of a network, a wide network and a provider,
    /// each as the number of parts that one of them is.
    pub fn lasting(all: u64, [network, wide, provider]: &[u64; 3]) -> Caps {
        let part = |n: &u64| (all / n.max(&1)).max(1);
        Caps { each: [0, part(network), part(wide), part(provider)], all }
    }

    /// The shares of what is short: of an address, a network and a wide
    /// network, which stands for a provider too.
    pub fn short(all: u64, [address, network, wide]: &[u64; 3]) -> Caps {
        let part = |n: &u64| (all / n.max(&1)).max(1);
        Caps { each: [part(address), part(network), part(wide), part(wide)], all }
    }
}

/// Which part has no room.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Full {
    /// The source's share.
    Share,
    /// The total of all sources.
    All,
}

/// What each source holds now. A payer that holds nothing is forgotten, so
/// the count takes memory only for what is held.
#[derive(Debug)]
pub struct Count {
    caps: Caps,
    held: HashMap<Payer, u64>,
    all: u64,
}

impl Count {
    pub fn new(caps: Caps) -> Count {
        Count { caps, held: HashMap::new(), all: 0 }
    }

    /// Charges n to s at every level, or charges nothing and says what is
    /// full. What was kept over a restart is taken whatever the total says.
    pub fn take(&mut self, s: Source, n: u64) -> Result<(), Full> {
        for p in payers(s) {
            let cap = self.caps.each[p.0];
            if cap > 0 && self.held.get(&p).copied().unwrap_or(0).saturating_add(n) > cap {
                return Err(Full::Share);
            }
        }
        if self.caps.all > 0 && self.all.saturating_add(n) > self.caps.all && s != Source::Kept {
            return Err(Full::All);
        }
        self.put_back(s, n);
        Ok(())
    }

    /// Charges s with n that it held a moment ago, whatever the caps say.
    pub fn put_back(&mut self, s: Source, n: u64) {
        // Who has no cap need not be remembered.
        for p in payers(s).into_iter().filter(|p| self.caps.each[p.0] > 0) {
            *self.held.entry(p).or_default() += n;
        }
        self.all += n;
    }

    /// Gives back n that s took.
    pub fn give(&mut self, s: Source, n: u64) {
        for p in payers(s) {
            match self.held.get_mut(&p) {
                Some(h) if *h > n => *h -= n,
                _ => {
                    self.held.remove(&p);
                }
            }
        }
        self.all = self.all.saturating_sub(n);
    }

    /// What all sources hold.
    pub fn all(&self) -> u64 {
        self.all
    }

    /// How many payers hold something.
    pub fn payers(&self) -> usize {
        self.held.len()
    }
}

/// The units that a handshake costs, the opening and the closing of a mailbox,
/// which the disk has to write down before the answer, and every other request.
pub const HANDSHAKE: f64 = 4.0;
pub const LASTING_REQUEST: f64 = 4.0;
pub const REQUEST: f64 = 1.0;

/// What a payer of each level earns a second, and the most it saves.
const RATES: [(f64, f64); LEVELS] = [(64.0, 1536.0), (256.0, 4096.0), (1024.0, 8192.0), (2048.0, 16384.0)];

/// How many payers Work holds before it looks for ones to forget.
const MIN_SWEEP: usize = 4096;

/// The work that each source may still start: units that a payer earns by
/// the second.
pub struct Work {
    buckets: HashMap<Payer, (f64, Duration)>,
    sweep_at: usize,
}

impl Default for Work {
    fn default() -> Work {
        Work { buckets: HashMap::new(), sweep_at: MIN_SWEEP }
    }
}

impl Work {
    /// Charges n units to s at every level, or charges nothing and returns
    /// false when one lacks them. A payer that is refused stays known, so
    /// asking again does not start it over with all its savings.
    pub fn take(&mut self, s: Source, n: f64, now: Duration) -> bool {
        if self.buckets.len() >= self.sweep_at {
            self.sweep(now);
        }
        let ps = payers(s);
        let mut ok = true;
        for p in &ps {
            let (earns, most) = RATES[p.0];
            let b = self.buckets.entry(*p).or_insert((most, now));
            b.0 = most.min(b.0 + now.saturating_sub(b.1).as_secs_f64() * earns);
            b.1 = now;
            ok &= b.0 >= n;
        }
        if ok {
            for p in &ps {
                if let Some(b) = self.buckets.get_mut(p) {
                    b.0 -= n;
                }
            }
        }
        ok
    }

    /// Forgets the payers whose savings are full again: a new one starts
    /// with the same.
    pub fn sweep(&mut self, now: Duration) {
        self.buckets.retain(|p, b| {
            let (earns, most) = RATES[p.0];
            b.0 + now.saturating_sub(b.1).as_secs_f64() * earns < most
        });
        self.sweep_at = MIN_SWEEP.max(2 * self.buckets.len());
    }

    pub fn payers(&self) -> usize {
        self.buckets.len()
    }
}

/// The speed of one mailbox: bytes that pass at full speed, and what it
/// earns a second after them.
#[derive(Debug)]
pub struct Speed {
    left: f64,
    at: Duration,
}

impl Speed {
    pub fn new(burst: u64, now: Duration) -> Speed {
        Speed { left: burst as f64, at: now }
    }

    /// Lets n bytes pass and returns how long to wait before the next ones.
    pub fn pass(&mut self, n: u64, rate: u64, burst: u64, now: Duration) -> Duration {
        let earned = now.saturating_sub(self.at).as_secs_f64() * rate as f64;
        self.left = (burst as f64).min(self.left + earned) - n as f64;
        self.at = now;
        if self.left >= 0.0 || rate == 0 {
            return Duration::ZERO;
        }
        Duration::try_from_secs_f64(-self.left / rate as f64).unwrap_or(Duration::MAX)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use proptest::prelude::*;

    pub fn at(s: &str) -> Source {
        Source::at(s.parse().unwrap())
    }

    /// An address drawn from a few networks of a few providers, IPv4 and
    /// IPv6, so that they share payers often.
    pub fn some_source() -> impl Strategy<Value = Source> {
        prop_oneof![
            (0u8..12, 0u8..4, 1u8..9).prop_map(|(w, n, h)| at(&format!("10.{w}.{n}.{h}"))),
            (0u8..3, 0u8..6, 0u8..3, 1u8..5).prop_map(|(p, w, n, h)| at(&format!("2001:{p:x}:{w:x}:{n:x}::{h:x}"))),
            Just(Source::Unknown),
        ]
    }

    #[test]
    fn each_level_pays() {
        let text = |s| payers(at(s)).iter().map(|p| p.1.unwrap().to_string()).collect::<Vec<_>>();
        assert_eq!(text("192.0.2.7"), ["192.0.2.7", "192.0.2.0", "192.0.0.0"]);
        assert_eq!(text("::ffff:192.0.2.7"), text("192.0.2.7"));
        assert_eq!(text("2001:db8:1:2::9"), ["2001:db8:1:2::9", "2001:db8:1:2::", "2001:db8:1::", "2001:db8::"]);
        assert_eq!(payers(Source::Unknown).len(), 1);
        assert!(payers(Source::Kept).is_empty());
    }

    /// The shares that a server has without settings.
    const PARTS: [u64; 3] = [64, 16, 4];

    proptest! {
        /// Whatever a few sources take in whatever order, no payer passes
        /// its share, a refusal charges nothing, and a source from another
        /// network finds room as long as the total is not full.
        #[test]
        fn shares_leave_room(all in 64u64..4096, asks in proptest::collection::vec((some_source(), 1u64..64), 1..400)) {
            let caps = Caps::lasting(all, &PARTS);
            let mut c = Count::new(caps);
            let mut taken = Vec::new();
            for (s, n) in asks {
                let before = (c.all(), c.payers());
                match c.take(s, n) {
                    Ok(()) => taken.push((s, n)),
                    Err(_) => prop_assert_eq!(before, (c.all(), c.payers())),
                }
                for (p, h) in &c.held {
                    prop_assert!(*h <= caps.each[p.0] || caps.each[p.0] == 0);
                }
                prop_assert!(c.all() <= all);
            }
            if c.all() < all {
                prop_assert_eq!(c.take(at("203.0.113.9"), 1), Ok(()));
                c.give(at("203.0.113.9"), 1);
            }
            for (s, n) in taken {
                c.give(s, n);
            }
            prop_assert_eq!((c.all(), c.payers()), (0, 0));
        }
    }

    /// The wide networks of one IPv6 provider, however many, take no more
    /// than a quarter between them.
    #[test]
    fn a_provider_leaves_room() {
        let mut c = Count::new(Caps::lasting(640, &PARTS));
        let mut got = 0;
        for w in 0..64 {
            for n in 0..8 {
                got += u64::from(c.take(at(&format!("2001:db8:{w:x}:{n:x}::1")), 1).is_ok());
            }
        }
        assert_eq!(got, 160);
        assert_eq!(c.take(at("2001:db8:ff::1"), 1), Err(Full::Share));
        assert_eq!(c.take(at("2001:db9::1"), 1), Ok(()));
    }

    /// Requests without a known source share what one network has.
    #[test]
    fn unknown_sources_pay_as_one_network() {
        let mut c = Count::new(Caps::lasting(640, &PARTS));
        assert_eq!((0..100).filter(|_| c.take(Source::Unknown, 1).is_ok()).count(), 10);
        assert_eq!(c.take(at("192.0.2.1"), 1), Ok(()));
        let mut w = Work::default();
        assert_eq!((0..9000).filter(|_| w.take(Source::Unknown, 1.0, Duration::ZERO)).count(), 4096);
    }

    #[test]
    fn what_a_restart_kept_counts_in_the_total_alone() {
        let mut c = Count::new(Caps::lasting(64, &PARTS));
        assert_eq!(c.take(Source::Kept, 100), Ok(()));
        assert_eq!((c.all(), c.payers()), (100, 0));
        assert_eq!(c.take(at("192.0.2.1"), 1), Err(Full::All));
        c.give(Source::Kept, 60);
        assert_eq!(c.take(at("192.0.2.1"), 1), Ok(()));
    }

    #[test]
    fn work_is_paid_by_its_source() {
        let mut w = Work::default();
        let (a, b, t) = (at("192.0.2.1"), at("192.0.2.2"), Duration::from_secs(9));
        assert_eq!((0..2000).filter(|_| w.take(a, REQUEST, t)).count(), 1536);
        // Its neighbours still work, up to what the network has.
        assert!(w.take(b, HANDSHAKE, t));
        // A second later the address has earned 64 more, and no more.
        let t = t + Duration::from_secs(1);
        assert_eq!((0..2000).filter(|_| w.take(a, REQUEST, t)).count(), 64);
        w.sweep(t);
        assert!(w.payers() > 0);
        w.sweep(t + Duration::from_secs(3600));
        assert_eq!(w.payers(), 0);
    }

    /// Sources that come once and never again are forgotten.
    #[test]
    fn work_forgets_strangers() {
        let mut w = Work::default();
        for i in 0..200_000u32 {
            let a = Source::At(IpAddr::V4(Ipv4Addr::from(0x0a00_0000 + i * 7)));
            w.take(a, HANDSHAKE, Duration::from_millis(u64::from(i) * 10));
        }
        assert!(w.payers() < 3 * MIN_SWEEP, "{}", w.payers());
    }

    #[test]
    fn a_mailbox_has_its_speed() {
        let s = |n| Duration::from_secs(n);
        let mut v = Speed::new(1000, s(0));
        assert_eq!(v.pass(1000, 100, 1000, s(0)), s(0));
        assert_eq!(v.pass(500, 100, 1000, s(0)), s(5));
        assert_eq!(v.pass(100, 100, 1000, s(5)), s(1));
        // It saves the burst again, and never more.
        assert_eq!(v.pass(1000, 100, 1000, s(500)), s(0));
        assert_eq!(v.pass(100, 100, 1000, s(500)), s(1));
        assert_eq!(v.pass(1 << 40, 0, 1000, s(500)), s(0), "no rate, no wait");
    }
}
