// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The connections that a thread serves, and how long they may take: the
//! handshake of a device, and the requests of a web server in front. Every wait
//! has an end that no trickle of bytes moves (docs/mailbox.md, "Limits").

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

/// The connection of a web server in front, which ends TLS.
pub struct Wire {
    tcp: TcpStream,
    /// What came and is not taken yet.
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

/// Reads what comes until then; none at the end of what the client sends. With
/// `stop` the wait ends when the server stops.
fn read(mut tcp: &TcpStream, buf: &mut [u8], until: Instant, stop: Option<&AtomicBool>) -> Result<usize, Cut> {
    loop {
        tcp.set_read_timeout(Some(step(until)?))?;
        match tcp.read(buf) {
            Ok(n) => return Ok(n),
            Err(e) if timed_out(&e) || e.kind() == io::ErrorKind::Interrupted => {
                if stop.is_some_and(|s| s.load(Ordering::Relaxed)) {
                    return Err(Cut::Stopped);
                }
            }
            Err(e) => return Err(e.into()),
        }
    }
}

/// Does the handshake of TLS, all of it until then.
pub fn greet(
    tcp: &TcpStream,
    cfg: Arc<rustls::ServerConfig>,
    until: Instant,
    stop: &AtomicBool,
) -> Result<Session, Cut> {
    tcp.set_nodelay(true)?;
    let failed = |e: cbb_core::error::Error| Cut::Gone(io::Error::other(e.details()));
    let mut tls = Session::server(cfg).map_err(failed)?;
    let mut buf = [0u8; PIECE];
    while tls.is_handshaking() {
        let n = read(tcp, &mut buf, until, Some(stop))?;
        if n == 0 {
            return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
        }
        let fed = tls.feed(buf.get(..n).unwrap_or_default());
        // With an error it is the alert that tells the client why.
        put(tcp, &tls.take_outgoing(), until)?;
        fed.map_err(failed)?;
    }
    Ok(tls)
}

impl Wire {
    pub fn new(tcp: TcpStream, stop: Arc<AtomicBool>) -> io::Result<Wire> {
        tcp.set_nodelay(true)?;
        Ok(Wire { tcp, buf: Vec::new(), stop })
    }

    /// What came and is not taken yet.
    pub fn unread(&self) -> &[u8] {
        &self.buf
    }

    pub fn take(&mut self, n: usize) {
        self.buf.drain(..n.min(self.buf.len()));
    }

    /// Waits for more bytes to come; false at the end of what the client sends.
    /// With stoppable the wait ends when the server stops.
    pub fn more(&mut self, until: Instant, stoppable: bool) -> Result<bool, Cut> {
        let mut buf = [0u8; PIECE];
        let n = read(&self.tcp, &mut buf, until, stoppable.then_some(&*self.stop))?;
        self.buf.extend_from_slice(buf.get(..n).unwrap_or_default());
        Ok(n > 0)
    }

    /// Sends the bytes; until is the end of all of it.
    pub fn send(&mut self, b: &[u8], until: Instant) -> Result<(), Cut> {
        put(&self.tcp, b, until)
    }

    /// Ends the connection; a client that still sends is heard for that
    /// long, or it would lose the answer to a reset.
    pub fn end(self, hear: Option<Duration>) {
        let _ = self.tcp.shutdown(Shutdown::Write);
        if let Some(hear) = hear {
            let until = Instant::now() + hear;
            while matches!(read(&self.tcp, &mut [0u8; PIECE], until, None), Ok(1..)) {}
        }
    }

    /// The socket, for a connection that is watched from now on, and whether
    /// the client sent something already.
    pub fn split(self) -> (TcpStream, bool) {
        (self.tcp, !self.buf.is_empty())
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

    /// Counts a wait for the mailbox's speed, which is no fault of the client,
    /// and says how long it is.
    pub fn hold(&mut self, d: Duration) -> Duration {
        let d = d.min(self.end.saturating_duration_since(Instant::now()));
        self.from += d;
        d
    }
}
