// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! One connection to a server: TCP, the TLS that proves the server, and
//! requests in HTTP/1.1 one after another (docs/mailbox.md, "Requests").
//! Every wait has an end, and a [`Stop`] ends it at once.

use std::io::{self, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use cbb_core::http::{Body, Chunked};
use cbb_core::mailbox::address::{Address, Host};
use cbb_core::mailbox::answer::{Failure, Head, SMALL};
use cbb_core::mailbox::ask::Ask;
use cbb_core::tls::{Session, TlsError, rustls};

use super::trust;
use crate::cpb::lock;

/// How long one address may take, and the TLS.
const CONNECT: Duration = Duration::from_secs(5);
const HANDSHAKE: Duration = Duration::from_secs(10);
/// How long the server may be silent while a request is under way, and how
/// long it may take nothing. It lets one tier wait on purpose, and ends
/// itself what stands still for longer.
const SILENCE: Duration = Duration::from_secs(45);
/// How long a body waits for the server's word: something in between may have
/// swallowed it.
const WORD: Duration = Duration::from_secs(5);
/// A connection that waited longer for its next request is not used again:
/// the server ends it after 60 s.
const IDLE: Duration = Duration::from_secs(50);
/// The addresses tried of one name.
const MAX_ADDRESSES: usize = 6;
const PIECE: usize = 16 << 10;

/// Ends what waits, from another thread. Once it is told, it stays so.
#[derive(Clone, Default)]
pub struct Stop(Arc<Stopping>);

#[derive(Default)]
struct Stopping {
    told: AtomicBool,
    /// The connections there are.
    socks: Mutex<Vec<Weak<TcpStream>>>,
}

impl Stop {
    pub fn stop(&self) {
        self.0.told.store(true, Ordering::SeqCst);
        self.cut();
    }

    /// Ends the connections there are, and lets new ones come.
    pub fn cut(&self) {
        for s in lock(&self.0.socks).drain(..).filter_map(|s| s.upgrade()) {
            // A socket that is gone already needs no end.
            let _ = s.shutdown(Shutdown::Both);
        }
    }

    pub fn told(&self) -> bool {
        self.0.told.load(Ordering::SeqCst)
    }

    /// Takes a new connection in.
    fn holds(&self, s: &Arc<TcpStream>) -> Result<(), Failure> {
        let mut socks = lock(&self.0.socks);
        socks.retain(|s| s.strong_count() > 0);
        socks.push(Arc::downgrade(s));
        drop(socks);
        // Told before the socket was there to be ended.
        if self.told() { Err(Failure::stopped()) } else { Ok(()) }
    }
}

/// An open connection. Whatever fails on it ends it.
pub struct Conn {
    sock: Arc<TcpStream>,
    tls: Session,
    /// What came and is not taken yet.
    buf: Vec<u8>,
    used: Instant,
    /// Whether another request may follow.
    keep: bool,
}

/// An answer whose body was read.
pub struct Answer {
    pub head: Head,
    pub body: Vec<u8>,
    /// When its first part was there.
    pub at: Instant,
}

/// The end of a wait in which nothing came.
fn silent() -> Failure {
    Failure::cut("the server is silent")
}

fn cut(e: &io::Error) -> Failure {
    let slow = matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut);
    if slow { silent() } else { Failure::cut(&e.to_string()) }
}

/// Connects to the first of the addresses that answers.
fn dial(to: &Address) -> Result<TcpStream, Failure> {
    let addrs: Vec<SocketAddr> = match &to.host {
        Host::Ip(a) => vec![(*a, to.port).into()],
        Host::Name(n) => {
            let found = (n.as_str(), to.port).to_socket_addrs();
            found.map_err(|e| Failure::unreachable(&format!("the name of the server: {e}")))?.collect()
        }
    };
    let mut why = String::from("its name has no address");
    for a in addrs.iter().take(MAX_ADDRESSES) {
        match TcpStream::connect_timeout(a, CONNECT) {
            Ok(s) => return Ok(s),
            Err(e) => why = format!("{a}: {e}"),
        }
    }
    Err(Failure::unreachable(&why))
}

impl Conn {
    /// Connects and does the handshake, which fails with any server but the
    /// right one: nothing is said to it then.
    pub fn open(to: &Address, stop: &Stop) -> Result<Conn, Failure> {
        let tls = trust::config(to).and_then(|cfg| Session::client(Arc::new(cfg), trust::name(to)?));
        // Without its own trust the device takes no server.
        let tls = tls.map_err(|e| Failure::another(&e.for_log()))?;
        if stop.told() {
            return Err(Failure::stopped());
        }
        let sock = Arc::new(dial(to)?);
        stop.holds(&sock)?;
        sock.set_nodelay(true).map_err(|e| cut(&e))?;
        let mut c = Conn { sock, tls, buf: Vec::new(), used: Instant::now(), keep: true };
        c.shake().map_err(|f| if stop.told() { Failure::stopped() } else { f })?;
        Ok(c)
    }

    fn shake(&mut self) -> Result<(), Failure> {
        let until = Instant::now() + HANDSHAKE;
        loop {
            self.flush(until)?;
            if !self.tls.is_handshaking() {
                break;
            }
            if !self.more(until)? && self.tls.is_handshaking() {
                return Err(Failure::cut("it ended during the handshake"));
            }
        }
        if self.tls.alpn_protocol() != Some(trust::PROTOCOL) {
            return Err(Failure::unread("the server speaks another protocol"));
        }
        Ok(())
    }

    /// Whether it can still take a request, as far as this end sees.
    pub fn is_free(&mut self) -> bool {
        if !self.keep || !self.buf.is_empty() || self.used.elapsed() > IDLE {
            return false;
        }
        // Nothing comes between two requests but the end.
        let quiet = self.sock.set_nonblocking(true).is_ok()
            && matches!(self.sock.peek(&mut [0]), Err(e) if e.kind() == io::ErrorKind::WouldBlock);
        quiet && self.sock.set_nonblocking(false).is_ok()
    }

    /// Sends what the TLS has to say.
    fn flush(&mut self, until: Instant) -> Result<(), Failure> {
        let out = self.tls.take_outgoing();
        let mut rest = out.as_slice();
        while !rest.is_empty() {
            self.sock.set_write_timeout(Some(left(until)?)).map_err(|e| cut(&e))?;
            match (&*self.sock).write(rest) {
                Ok(0) => return Err(Failure::cut("the server takes nothing")),
                Ok(n) => rest = rest.get(n..).unwrap_or_default(),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(cut(&e)),
            }
        }
        Ok(())
    }

    fn write(&mut self, plain: &[u8]) -> Result<(), Failure> {
        for piece in plain.chunks(PIECE) {
            self.tls.write(piece).map_err(|e| Failure::cut(&e.for_log()))?;
            self.flush(Instant::now() + SILENCE)?;
        }
        Ok(())
    }

    /// Waits for more; false at the end of what the server sends. During the
    /// handshake it returns after each read.
    pub fn more(&mut self, until: Instant) -> Result<bool, Failure> {
        let mut buf = [0u8; PIECE];
        loop {
            self.sock.set_read_timeout(Some(left(until)?)).map_err(|e| cut(&e))?;
            let n = match (&*self.sock).read(&mut buf) {
                Ok(n) => n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(cut(&e)),
            };
            if n == 0 {
                // Without the TLS's own end somebody may have cut it short.
                return if self.tls.peer_closed() { Ok(false) } else { Err(Failure::cut("it ended early")) };
            }
            let shaking = self.tls.is_handshaking();
            let before = self.buf.len();
            if let Err(e) = self.tls.feed(buf.get(..n).unwrap_or_default()) {
                // The alert that tells the server why.
                let _ = self.flush(until);
                let wrong = matches!(e.find::<TlsError>(), Some(TlsError(rustls::Error::InvalidCertificate(_))));
                return Err(if wrong { Failure::another(&e.for_log()) } else { Failure::cut(&e.for_log()) });
            }
            loop {
                let n = self.tls.read(&mut buf);
                if n == 0 {
                    break;
                }
                self.buf.extend_from_slice(buf.get(..n).unwrap_or_default());
            }
            self.flush(until)?;
            if self.buf.len() > before || shaking {
                return Ok(true);
            }
            if self.tls.peer_closed() {
                return Ok(false);
            }
        }
    }

    /// What came and is not taken yet; the caller takes all of it.
    pub fn take(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.buf)
    }

    /// Reads the head of an answer.
    fn head(&mut self, until: Instant) -> Result<Head, Failure> {
        loop {
            if let Some(h) = Head::read(&self.buf)? {
                self.buf.drain(..h.http.len);
                return Ok(h);
            }
            if !self.more(until)? {
                return Err(Failure::cut("it ended before the answer"));
            }
        }
    }

    /// The head of the answer itself: words before it (1xx) are skipped.
    fn answer(&mut self) -> Result<Head, Failure> {
        let until = Instant::now() + SILENCE;
        loop {
            let h = self.head(until)?;
            if h.http.status >= 200 {
                return Ok(h);
            }
        }
    }

    /// Sends a request and reads the head of its answer.
    pub fn begin(&mut self, to: &Address, ask: &Ask, body: &[u8]) -> Result<Head, Failure> {
        // Whatever ends early leaves the connection in the middle of a
        // request.
        self.keep = false;
        self.write(ask.head(to, body.len()).as_bytes())?;
        if Ask::waits(body.len()) {
            match self.head(Instant::now() + WORD) {
                Ok(h) if h.http.status >= 200 => return Ok(h),
                Ok(_) => {}
                Err(f) if self.buf.is_empty() && f == silent() => {}
                Err(f) => return Err(f),
            }
        }
        let sent = self.write(body);
        // The server may have refused in the middle and said why.
        let head = self.answer();
        match (sent, head) {
            (_, Ok(h)) => Ok(h),
            (Err(f), Err(_)) => Err(f),
            (Ok(()), Err(f)) => Err(f),
        }
    }

    /// Reads the body of an answer into `out`, which has at most `most`
    /// bytes at its end. What came before a failure stays in `out`.
    pub fn body(&mut self, h: &Head, most: usize, out: &mut Vec<u8>) -> Result<(), Failure> {
        let long = || Failure::unread(&format!("an answer over {most} bytes"));
        let mut chunks = Chunked::default();
        let mut left = match h.http.body {
            Body::Length(n) => {
                let n = usize::try_from(n).map_err(|_| long())?;
                if out.len().saturating_add(n) > most {
                    return Err(long());
                }
                Some(n)
            }
            Body::Chunked | Body::Close => None,
        };
        loop {
            match (&mut left, h.http.body) {
                (Some(n), _) => {
                    let now = (*n).min(self.buf.len());
                    out.extend(self.buf.drain(..now));
                    *n -= now;
                    if *n == 0 {
                        break;
                    }
                }
                (None, Body::Chunked) => {
                    let b = self.take();
                    chunks.push(&b, out).map_err(|e| Failure::unread(&e.for_log()))?;
                    if chunks.done() {
                        break;
                    }
                }
                (None, _) => out.append(&mut self.buf),
            }
            if out.len() > most {
                return Err(long());
            }
            if !self.more(Instant::now() + SILENCE)? {
                if h.http.body == Body::Close {
                    out.append(&mut self.buf);
                    break;
                }
                return Err(Failure::cut("it ended in the middle of the answer"));
            }
        }
        self.keep = !h.http.close;
        self.used = Instant::now();
        Ok(())
    }

    /// Asks and reads the whole answer of at most `most` bytes, or an
    /// error's.
    pub fn ask(&mut self, to: &Address, ask: &Ask, body: &[u8], most: usize) -> Result<Answer, Failure> {
        let head = self.begin(to, ask, body)?;
        let at = Instant::now();
        let mut out = Vec::new();
        self.body(&head, if head.done() { most } else { SMALL }, &mut out)?;
        Ok(Answer { head, body: out, at })
    }
}

/// The time left until then.
fn left(until: Instant) -> Result<Duration, Failure> {
    let d = until.saturating_duration_since(Instant::now());
    if d.is_zero() { Err(silent()) } else { Ok(d) }
}
