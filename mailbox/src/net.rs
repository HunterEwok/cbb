// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! One client's connection, with TLS or without, and how long it may take:
//! every wait has an end that no trickle of bytes moves (docs/mailbox.md,
//! "Limits").

use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use cbb_core::tls::Session;

use crate::limits::Times;

/// The size of one read.
const PIECE: usize = 16 << 10;
/// A wait looks this often whether the server stops.
const LOOK: Duration = Duration::from_millis(500);

/// Why a read or a write did not come to its end.
#[derive(Debug)]
pub enum Cut {
    Time,
    Stopped,
    Gone(io::Error),
}

impl From<io::Error> for Cut {
    fn from(e: io::Error) -> Cut {
        Cut::Gone(e)
    }
}

pub struct Wire {
    tcp: TcpStream,
    tls: Option<Session>,
    /// What came and is not taken yet, without TLS.
    buf: Vec<u8>,
    stop: Arc<AtomicBool>,
}

fn timed_out(e: &io::Error) -> bool {
    matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut)
}

/// The end of a wait: the time left, but no more than the next look.
fn step(until: Instant) -> Result<Duration, Cut> {
    let left = until.saturating_duration_since(Instant::now());
    if left.is_zero() { Err(Cut::Time) } else { Ok(left.min(LOOK).max(Duration::from_millis(1))) }
}

impl Wire {
    /// Does the handshake, if there is one, all of it until then.
    pub fn accept(
        tcp: TcpStream,
        tls: Option<Arc<rustls::ServerConfig>>,
        until: Instant,
        stop: Arc<AtomicBool>,
    ) -> Result<Wire, Cut> {
        tcp.set_nodelay(true)?;
        let Some(cfg) = tls else { return Ok(Wire { tcp, tls: None, buf: Vec::new(), stop }) };
        let failed = |e: cbb_core::error::Error| Cut::Gone(io::Error::other(e.details()));
        let mut w = Wire { tcp, tls: Some(Session::server(cfg).map_err(failed)?), buf: Vec::new(), stop };
        while w.tls.as_ref().is_some_and(Session::is_handshaking) {
            if !w.more(until, true)? && w.tls.as_ref().is_some_and(Session::is_handshaking) {
                return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
            }
            w.flush(until)?;
        }
        Ok(w)
    }

    /// What came and is not taken yet.
    pub fn unread(&self) -> &[u8] {
        &self.buf
    }

    pub fn take(&mut self, n: usize) {
        self.buf.drain(..n.min(self.buf.len()));
    }

    /// Waits for more bytes to come; false at the end of what the client
    /// sends. During a handshake it returns after each read. With stoppable
    /// the wait ends when the server stops.
    pub fn more(&mut self, until: Instant, stoppable: bool) -> Result<bool, Cut> {
        let mut buf = [0u8; PIECE];
        loop {
            self.tcp.set_read_timeout(Some(step(until)?))?;
            let n = match self.tcp.read(&mut buf) {
                Ok(0) => return Ok(false),
                Ok(n) => n,
                Err(e) if timed_out(&e) || e.kind() == io::ErrorKind::Interrupted => {
                    if stoppable && self.stop.load(Ordering::Relaxed) {
                        return Err(Cut::Stopped);
                    }
                    continue;
                }
                Err(e) => return Err(e.into()),
            };
            let got = buf.get(..n).unwrap_or_default();
            let Some(s) = &mut self.tls else {
                self.buf.extend_from_slice(got);
                return Ok(true);
            };
            let first = s.is_handshaking();
            let fed = s.feed(got);
            let mut any = false;
            loop {
                let n = s.read(&mut buf);
                if n == 0 {
                    break;
                }
                any = true;
                self.buf.extend_from_slice(buf.get(..n).unwrap_or_default());
            }
            let closed = s.peer_closed();
            if let Err(e) = fed {
                // The alert that tells the client why.
                let _ = self.flush(until);
                return Err(Cut::Gone(io::Error::other(e.details())));
            }
            if any || first {
                return Ok(true);
            }
            if closed {
                return Ok(false);
            }
            self.flush(until)?;
        }
    }

    /// Sends the bytes; until is the end of all of it.
    pub fn send(&mut self, b: &[u8], until: Instant) -> Result<(), Cut> {
        match &mut self.tls {
            None => put(&self.tcp, b, until),
            Some(s) => {
                s.write(b).map_err(|e| Cut::Gone(io::Error::other(e.details())))?;
                self.flush(until)
            }
        }
    }

    /// Sends what TLS has to say.
    fn flush(&mut self, until: Instant) -> Result<(), Cut> {
        match &mut self.tls {
            Some(s) if s.wants_write() => put(&self.tcp, &s.take_outgoing(), until),
            _ => Ok(()),
        }
    }

    /// Ends the connection; a client that still sends is heard for that
    /// long, or it would lose the answer to a reset.
    pub fn end(mut self, hear: Option<Duration>) {
        let until = Instant::now() + hear.unwrap_or(Duration::from_secs(1));
        if let Some(s) = &mut self.tls
            && s.close().is_ok()
        {
            let _ = self.flush(until);
        }
        let _ = self.tcp.shutdown(Shutdown::Write);
        if hear.is_some() {
            // Its TLS need not be read any more.
            let mut buf = [0u8; PIECE];
            while let Ok(wait) = step(until) {
                let _ = self.tcp.set_read_timeout(Some(wait));
                match self.tcp.read(&mut buf) {
                    Ok(0) => return,
                    Err(e) if !timed_out(&e) && e.kind() != io::ErrorKind::Interrupted => return,
                    _ => {}
                }
            }
        }
    }

    /// The parts, for a connection that is watched from now on, and whether
    /// the client sent something already.
    pub fn split(self) -> (TcpStream, Option<Session>, bool) {
        let early = !self.buf.is_empty() || self.tls.as_ref().is_some_and(Session::readable);
        (self.tcp, self.tls, early)
    }
}

fn put(mut tcp: &TcpStream, mut b: &[u8], until: Instant) -> Result<(), Cut> {
    while !b.is_empty() {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(Cut::Time);
        }
        tcp.set_write_timeout(Some(left.max(Duration::from_millis(1))))?;
        match tcp.write(b) {
            Ok(0) => return Err(io::Error::from(io::ErrorKind::WriteZero).into()),
            Ok(n) => b = b.get(n..).unwrap_or_default(),
            Err(e) if timed_out(&e) || e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

/// The time a body may take: a piece in every window, and all of it within
/// its own time. The time that the server itself made it wait for the
/// mailbox's speed is in the whole time and in no window.
pub struct Pace {
    window: Duration,
    piece: u64,
    from: Instant,
    end: Instant,
    moved: u64,
}

impl Pace {
    pub fn start(t: &Times) -> Pace {
        let now = Instant::now();
        Pace { window: t.window, piece: t.piece, from: now, end: now + t.body, moved: 0 }
    }

    /// When the next bytes must have moved.
    pub fn until(&self) -> Instant {
        self.end.min(self.from + self.window)
    }

    pub fn moved(&mut self, n: u64) {
        self.moved += n;
        if self.moved >= self.piece {
            self.moved = 0;
            self.from = Instant::now();
        }
    }

    /// Waits for the mailbox's speed.
    pub fn wait(&mut self, d: Duration) {
        let d = d.min(self.end.saturating_duration_since(Instant::now()));
        if !d.is_zero() {
            std::thread::sleep(d);
            self.from += d;
        }
    }
}
