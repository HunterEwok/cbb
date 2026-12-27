// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The threads that work for clients: a stop waits for them.

use std::io;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;

use crate::lock;

/// The stack of a thread. The hybrid key exchange needs the most.
const STACK: usize = 512 << 10;

#[derive(Default)]
pub struct Crew {
    running: Mutex<usize>,
    ended: Condvar,
}

/// The end of a thread, also of one that panics or never began.
struct End(Arc<Crew>);

impl Drop for End {
    fn drop(&mut self) {
        *lock(&self.0.running) -= 1;
        self.0.ended.notify_all();
    }
}

impl Crew {
    /// Does the work on a thread of its own.
    pub fn run(self: &Arc<Crew>, name: &str, work: impl FnOnce() + Send + 'static) -> io::Result<()> {
        *lock(&self.running) += 1;
        let end = End(self.clone());
        let run = move || {
            let _end = end;
            work();
        };
        std::thread::Builder::new().name(name.into()).stack_size(STACK).spawn(run).map(drop)
    }

    /// Waits until all have ended; false when some have not by then.
    pub fn wait(&self, until: Instant) -> bool {
        let mut n = lock(&self.running);
        while *n > 0 && Instant::now() < until {
            let left = until.saturating_duration_since(Instant::now());
            n = self.ended.wait_timeout(n, left).unwrap_or_else(|e| e.into_inner()).0;
        }
        *n == 0
    }
}
