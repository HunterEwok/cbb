// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! One deadline for all that a connection to the push service reads and
//! writes.

use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

/// A connection with one deadline for all it reads and writes, as Go's
/// SetDeadline: each read or write waits only for the time left, so a peer
/// that sends or takes a byte now and then still runs out of time.
pub struct Deadline {
    pub s: TcpStream,
    until: Option<Instant>,
}

impl Deadline {
    pub fn new(s: TcpStream, d: Duration) -> Deadline {
        Deadline { s, until: Some(Instant::now() + d) }
    }

    /// Ends the deadline: the connection waits as long as it needs from now.
    pub fn clear(&mut self) {
        self.until = None;
        let _ = self.s.set_read_timeout(None);
        let _ = self.s.set_write_timeout(None);
    }

    /// The time left, or an error once it is up.
    fn left(&self) -> io::Result<Option<Duration>> {
        let Some(until) = self.until else { return Ok(None) };
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::Error::new(io::ErrorKind::TimedOut, "the deadline passed"));
        }
        Ok(Some(left))
    }
}

impl Read for Deadline {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let left = self.left()?;
        self.s.set_read_timeout(left)?;
        self.s.read(buf)
    }
}

impl Write for Deadline {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let left = self.left()?;
        self.s.set_write_timeout(left)?;
        self.s.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.s.flush()
    }
}
