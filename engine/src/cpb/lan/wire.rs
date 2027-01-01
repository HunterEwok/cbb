// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the bytes of a connection go over: a socket, or the app, which carries
//! them over a link of its own (docs/bus.md, "Over the app"). The TLS and the
//! rules are the same.
//!
//! The app has one piece of a connection at a time and says when the other end
//! has it ([`Carried::took`]), so nothing piles up on a slow link and a dead one
//! shows.

use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::cpb::lock;

/// The bytes the app gets at once. The links of an app take messages of a limited size.
pub const PIECE: usize = 32 << 10;
/// What came and nobody read, after which the next piece waits, and for how long.
const MAX_CAME: usize = 256 << 10;
const ROOM: Duration = Duration::from_secs(2);

/// What carries the bytes of one connection, both ways at once.
pub(super) trait Wire: Send + Sync {
    /// The next bytes, 0 at the end.
    fn next(&self, buf: &mut [u8]) -> io::Result<usize>;
    fn put(&self, bytes: &[u8]) -> io::Result<()>;
    /// How long a read and a write may wait; None: for ever.
    fn read_limit(&self, limit: Option<Duration>) -> io::Result<()>;
    fn write_limit(&self, limit: Option<Duration>) -> io::Result<()>;
    /// Ends it at both ends.
    fn shut(&self);
}

impl Wire for TcpStream {
    fn next(&self, buf: &mut [u8]) -> io::Result<usize> {
        let mut sock = self;
        Read::read(&mut sock, buf)
    }

    fn put(&self, bytes: &[u8]) -> io::Result<()> {
        let mut sock = self;
        Write::write_all(&mut sock, bytes)
    }

    fn read_limit(&self, limit: Option<Duration>) -> io::Result<()> {
        self.set_read_timeout(limit)
    }

    fn write_limit(&self, limit: Option<Duration>) -> io::Result<()> {
        self.set_write_timeout(limit)
    }

    fn shut(&self) {
        drop(self.shutdown(Shutdown::Both));
    }
}

/// What the app does for a connection that it carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Says {
    /// Brings the bytes to the other end, then calls [`Carried::took`].
    Bytes(Vec<u8>),
    /// The connection is over at this end.
    Over,
}

/// Tells the app; it may call back at once.
pub type Out = Box<dyn Fn(Says) + Send + Sync>;

/// A connection that the app carries.
pub struct Carried {
    pipe: Mutex<Pipe>,
    turned: Condvar,
    out: Out,
}

#[derive(Default)]
struct Pipe {
    came: VecDeque<u8>,
    /// The app has a piece that the other end does not have yet.
    away: bool,
    over: bool,
    reads: Option<Duration>,
    writes: Option<Duration>,
}

impl Carried {
    pub(super) fn new(out: Out) -> Carried {
        Carried { pipe: Mutex::default(), turned: Condvar::new(), out }
    }

    /// Waits until `f` gives something, at most for `limit`.
    fn wait<T>(
        &self,
        limit: Option<Duration>,
        mut f: impl FnMut(&mut Pipe) -> Option<T>,
    ) -> Result<(MutexGuard<'_, Pipe>, T), io::Error> {
        let until = limit.map(|l| Instant::now() + l);
        let mut p = lock(&self.pipe);
        loop {
            if let Some(t) = f(&mut p) {
                return Ok((p, t));
            }
            p = match until.map(|u| u.saturating_duration_since(Instant::now())) {
                Some(Duration::ZERO) => return Err(io::ErrorKind::TimedOut.into()),
                Some(left) => self.turned.wait_timeout(p, left).unwrap_or_else(PoisonError::into_inner).0,
                None => self.turned.wait(p).unwrap_or_else(PoisonError::into_inner),
            };
        }
    }

    /// The app brought what the other end sent. False when the connection is over,
    /// also because nobody reads it for [`ROOM`].
    pub fn came(&self, bytes: &[u8]) -> bool {
        let room = self.wait(Some(ROOM), |p| (p.over || p.came.len() < MAX_CAME).then_some(p.over));
        match room {
            Ok((mut p, false)) => {
                p.came.extend(bytes);
                self.turned.notify_all();
                true
            }
            Ok((_, true)) => false,
            Err(_) => {
                self.shut();
                false
            }
        }
    }

    /// The other end has the last piece.
    pub fn took(&self) {
        lock(&self.pipe).away = false;
        self.turned.notify_all();
    }

    /// The app carries it no more.
    pub fn ended(&self) {
        self.ends();
    }

    /// True when it was not over yet.
    fn ends(&self) -> bool {
        let was = std::mem::replace(&mut lock(&self.pipe).over, true);
        self.turned.notify_all();
        !was
    }
}

impl Wire for Carried {
    fn next(&self, buf: &mut [u8]) -> io::Result<usize> {
        let limit = lock(&self.pipe).reads;
        let (mut p, ()) = self.wait(limit, |p| (p.over || !p.came.is_empty()).then_some(()))?;
        // What came before the end counts.
        let n = Read::read(&mut p.came, buf)?;
        self.turned.notify_all();
        Ok(n)
    }

    fn put(&self, bytes: &[u8]) -> io::Result<()> {
        let limit = lock(&self.pipe).writes;
        for piece in bytes.chunks(PIECE) {
            let (mut p, over) = self.wait(limit, |p| (p.over || !p.away).then_some(p.over))?;
            if over {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            p.away = true;
            drop(p);
            (self.out)(Says::Bytes(piece.to_vec()));
        }
        Ok(())
    }

    fn read_limit(&self, limit: Option<Duration>) -> io::Result<()> {
        lock(&self.pipe).reads = limit;
        Ok(())
    }

    fn write_limit(&self, limit: Option<Duration>) -> io::Result<()> {
        lock(&self.pipe).writes = limit;
        Ok(())
    }

    fn shut(&self) {
        if self.ends() {
            (self.out)(Says::Over);
        }
    }
}
