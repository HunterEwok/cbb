// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! How often something may be asked: so many at once, and as many an hour as they
//! come back.

use std::time::{Duration, Instant};

use sha2::{Digest as _, Sha256};

use super::shares::{Payer, Shared};

const HOUR: Duration = Duration::from_secs(3600);

/// What comes back in an hour, and the most there is at once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Rate {
    pub per_hour: f64,
    pub burst: f64,
}

impl Rate {
    /// So many an hour, all at once if need be.
    pub(super) fn hourly(n: u32) -> Rate {
        Rate { per_hour: n.into(), burst: n.into() }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Bucket {
    left: f64,
    at: Instant,
}

impl Bucket {
    /// What is left now.
    pub(super) fn fill(&mut self, rate: Rate, now: Instant) -> f64 {
        let came = now.saturating_duration_since(self.at).as_secs_f64() * rate.per_hour / HOUR.as_secs_f64();
        self.left = (self.left + came).min(rate.burst);
        self.at = now;
        self.left
    }

    /// Takes one; the wait when it is spent.
    fn take(&mut self, rate: Rate, now: Instant) -> Option<Duration> {
        if self.fill(rate, now) >= 1.0 {
            self.left -= 1.0;
            return None;
        }
        Some(Duration::from_secs_f64(((1.0 - self.left) * HOUR.as_secs_f64() / rate.per_hour).max(1.0)))
    }
}

/// Takes one from the bucket under k, filed for payer if new; the wait.
pub(super) fn take(t: &mut Shared<Bucket>, k: [u8; 32], payer: Payer, rate: Rate, now: Instant) -> Option<Duration> {
    if t.get(&k).is_none() {
        // After an hour a bucket is full again, as if it was never there.
        let full = Bucket { left: rate.burst, at: now };
        t.insert(k, full, payer, |b| now.saturating_duration_since(b.at) >= HOUR);
    }
    t.get_mut(&k).and_then(|b| b.take(rate, now))
}

/// A table's key for what parts name.
pub(super) fn key(what: &[u8], parts: &[&[u8]]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(what);
    for p in parts {
        h.update((p.len() as u32).to_be_bytes());
        h.update(p);
    }
    h.finalize().into()
}

/// The share of whoever has this hash.
pub(super) fn share(source: &[u8; 32]) -> Payer {
    let mut p = [0u8; 16];
    p.copy_from_slice(&source[..16]);
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spent_budget_comes_back_over_the_hour() {
        let (mut t, rate, start) = (Shared::new(8), Rate::hourly(3), Instant::now());
        let mut ask = |k: u8, at: u64| take(&mut t, [k; 32], [k; 16], rate, start + Duration::from_secs(at));
        for _ in 0..3 {
            assert_eq!(ask(1, 0), None);
        }
        assert_eq!(ask(1, 0), Some(Duration::from_secs(1200)), "a third of an hour for one of three");
        assert_eq!(ask(2, 0), None, "another has its own");
        assert!(ask(1, 1199).is_some() && ask(1, 1201).is_none() && ask(1, 1202).is_some());
        // However long nobody asked, there are never more than at once.
        for _ in 0..3 {
            assert_eq!(ask(1, 90_000), None);
        }
        assert!(ask(1, 90_000).is_some());
    }
}
