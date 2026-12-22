// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The clocks of the server: one that runs on while the machine sleeps, and
//! the system's date, which is asked only across a restart (docs/mailbox.md,
//! "Time").

use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Where the server takes the time from; the tests move their own.
pub trait Clock: Send + Sync {
    /// The time since boot, the time asleep included. It never goes back.
    fn boot(&self) -> Duration;
    /// The system's date in milliseconds since 1970.
    fn wall_ms(&self) -> u64;
}

/// The system's clocks.
pub struct System;

impl Clock for System {
    fn boot(&self) -> Duration {
        crate::sys::since_boot()
    }

    fn wall_ms(&self) -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
    }
}

/// A duration in whole milliseconds.
pub fn ms(d: Duration) -> u64 {
    u64::try_from(d.as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
pub mod testing {
    use super::*;
    use std::sync::Mutex;

    /// A clock that stands still until a test moves it.
    pub struct Hand(Mutex<(u64, u64)>);

    impl Default for Hand {
        fn default() -> Hand {
            Hand(Mutex::new((1_000_000, 1_700_000_000_000)))
        }
    }

    impl Hand {
        /// Lets ms milliseconds pass.
        pub fn pass(&self, ms: u64) {
            let mut t = crate::lock(&self.0);
            t.0 += ms;
            t.1 += ms;
        }

        /// Sets the system's date by ms, back when it is negative.
        pub fn set_date(&self, ms: i64) {
            let mut t = crate::lock(&self.0);
            t.1 = t.1.saturating_add_signed(ms);
        }
    }

    impl Clock for Hand {
        fn boot(&self) -> Duration {
            Duration::from_millis(crate::lock(&self.0).0)
        }

        fn wall_ms(&self) -> u64 {
            crate::lock(&self.0).1
        }
    }

    #[test]
    fn the_systems_clocks_run() {
        let (a, w) = (System.boot(), System.wall_ms());
        std::thread::sleep(Duration::from_millis(20));
        assert!(System.boot() > a && System.wall_ms() >= w && w > 1_700_000_000_000);
    }
}
