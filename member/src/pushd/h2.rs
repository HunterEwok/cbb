// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The least of HTTP/2 (RFC 9113) that the push service needs to post one
//! small request at a time to a platform's push service (APNs speaks only
//! HTTP/2): the preface and settings, one stream after another, flow
//! control both ways, PING and GOAWAY. Headers go out as HPACK literals
//! without indexing and without Huffman coding (RFC 7541, 6.2.2), and the
//! peer is told a header table of 0 bytes, so no table state is ever kept.
//! An answer's status is read from its header block; a status the block
//! codes in a way this reader does not decode (Huffman) is left to the
//! body, which every refusal of APNs carries as JSON.
//!
//! Over any Read + Write: TLS to the platform, or a plain socket to a test's
//! fake.

use std::io::{Read, Write};

use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, StreamOwned};

use crate::error::{Context, Error, Result};

/// A TLS connection to a platform's host.
pub type Tls = StreamOwned<ClientConnection, TcpStream>;

/// The way to a platform's hosts: TLS 1.3 that must agree on HTTP/2, to
/// each host's own address on port 443, or to `at` for every host (a test's
/// fake service).
#[derive(Clone)]
pub struct Reach {
    tls: Arc<ClientConfig>,
    at: Option<SocketAddr>,
}

impl Reach {
    /// The web's way, checked against `roots`.
    pub fn web(roots: rustls::RootCertStore, what: &str) -> Result<Reach> {
        let mut cfg = ClientConfig::builder_with_provider(Arc::new(cbb_core::tls::web::provider()))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .context(format!("cannot set up the TLS toward {what}"))?
            .with_root_certificates(roots)
            .with_no_client_auth();
        cfg.alpn_protocols = vec![b"h2".to_vec()];
        Ok(Reach { tls: Arc::new(cfg), at: None })
    }

    /// Every host at `at`, over `tls`.
    #[cfg(test)]
    pub fn at(tls: Arc<ClientConfig>, at: SocketAddr) -> Reach {
        Reach { tls, at: Some(at) }
    }

    /// Dials `host` and starts the HTTP/2 connection; every read and write
    /// waits at most `timeout`.
    pub fn dial(&self, host: &str, timeout: Duration) -> Result<Conn<Tls>> {
        let addr = match self.at {
            Some(a) => a,
            None => (host, 443)
                .to_socket_addrs()
                .context(format!("cannot look up {host}"))?
                .next()
                .ok_or_else(|| Error::msg(format!("{host} has no address")))?,
        };
        let tcp = TcpStream::connect_timeout(&addr, timeout).context(format!("cannot reach {host}"))?;
        let _ = tcp.set_nodelay(true);
        tcp.set_read_timeout(Some(timeout)).context("cannot set a timeout")?;
        tcp.set_write_timeout(Some(timeout)).context("cannot set a timeout")?;
        let name = ServerName::try_from(host.to_string()).map_err(|_| Error::msg("not a host name"))?;
        let conn = ClientConnection::new(self.tls.clone(), name).context(format!("cannot start TLS to {host}"))?;
        let mut tls = StreamOwned::new(conn, tcp);
        while tls.conn.is_handshaking() {
            tls.conn.complete_io(&mut tls.sock).context(format!("TLS to {host} failed"))?;
        }
        if tls.conn.alpn_protocol() != Some(b"h2") {
            return Err(Error::msg(format!("{host} does not speak HTTP/2")));
        }
        Conn::start(tls)
    }
}

/// Connections to one host, kept for the next request. A request takes a
/// free one or dials another, so requests at once never wait on each other
/// (a stream at a time on each connection, RFC 9113 allows more than one
/// connection to a host). There are never more than the requests that were
/// under way at once, which the service bounds (`connections` of its settings).
pub struct Pool {
    reach: Reach,
    pub host: &'static str,
    timeout: Duration,
    free: Mutex<Vec<Conn<Tls>>>,
}

impl Pool {
    pub fn new(reach: Reach, host: &'static str, timeout: Duration) -> Pool {
        Pool { reach, host, timeout, free: Mutex::new(Vec::new()) }
    }

    /// A free connection that still takes streams, or None.
    fn take(&self) -> Option<Conn<Tls>> {
        loop {
            let mut c = self.free.lock().unwrap_or_else(|e| e.into_inner()).pop()?;
            c.catch_up();
            if !c.gone() {
                return Some(c);
            }
        }
    }

    fn give(&self, c: Conn<Tls>) {
        if !c.gone() {
            self.free.lock().unwrap_or_else(|e| e.into_inner()).push(c);
        }
    }

    /// Posts on a kept connection or a fresh one, and once more when the host
    /// certainly did not take the request: what it may have taken is not posted
    /// again, or the phone would show it twice.
    pub fn post(&self, path: &str, headers: &[(&str, &str)], body: &[u8]) -> Result<Answer> {
        let mut last = Error::msg(format!("cannot reach {}", self.host));
        for _ in 0..2 {
            let mut c = match self.take() {
                Some(c) => c,
                None => self.reach.dial(self.host, self.timeout)?,
            };
            match c.post(self.host, path, headers, body) {
                Ok(a) => {
                    self.give(c);
                    return Ok(a);
                }
                Err(e) if c.taken => return Err(e),
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    /// Whether the next request goes on a kept connection.
    #[cfg(test)]
    pub fn ready(&self) -> bool {
        self.take().map(|c| self.give(c)).is_some()
    }

    /// The connections kept now.
    #[cfg(test)]
    pub fn kept(&self) -> usize {
        self.free.lock().unwrap().len()
    }
}

const PREFACE: &[u8] = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n";

const DATA: u8 = 0;
const HEADERS: u8 = 1;
const RST_STREAM: u8 = 3;
const SETTINGS: u8 = 4;
const PING: u8 = 6;
const GOAWAY: u8 = 7;
const WINDOW_UPDATE: u8 = 8;
const CONTINUATION: u8 = 9;

/// The error code of a stream that the peer did not look at.
const REFUSED_STREAM: u32 = 7;

const END_STREAM: u8 = 0x1;
const ACK: u8 = 0x1;
const END_HEADERS: u8 = 0x4;
const PADDED: u8 = 0x8;
const PRIORITY: u8 = 0x20;

const SETTINGS_HEADER_TABLE_SIZE: u16 = 1;
const SETTINGS_ENABLE_PUSH: u16 = 2;
const SETTINGS_INITIAL_WINDOW_SIZE: u16 = 4;
const SETTINGS_MAX_FRAME_SIZE: u16 = 5;

/// The largest frame this side takes (the protocol's default).
const MAX_FRAME: usize = 16_384;
/// The most of an answer's body kept: refusals are short JSON.
const MAX_BODY: usize = 4096;
/// The window both sides start with.
const DEFAULT_WINDOW: i64 = 65_535;

/// An answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// The status, when the header block says it in a form read here.
    pub status: Option<u16>,
    /// The body, at most 4 KiB of it.
    pub body: Vec<u8>,
}

/// One HTTP/2 connection.
pub struct Conn<S: Read + Write> {
    io: S,
    next_stream: u32,
    /// What the peer lets this side send: on the connection, and its
    /// initial window for each new stream.
    send_window: i64,
    stream_initial: i64,
    peer_max_frame: usize,
    gone: bool,
    /// Whether the peer may have taken the last request.
    taken: bool,
}

impl Conn<Tls> {
    /// Reads what came while nobody asked, so that a connection that the peer
    /// closed, or is about to, takes no request.
    fn catch_up(&mut self) {
        loop {
            let mut first = [0u8; 1];
            if self.io.sock.set_nonblocking(true).is_err() {
                self.gone = true;
                return;
            }
            let came = self.io.read(&mut first);
            if self.io.sock.set_nonblocking(false).is_err() {
                self.gone = true;
                return;
            }
            match came {
                Ok(1) => {}
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return,
                _ => {
                    self.gone = true;
                    return;
                }
            }
            let done = self.frame_after(&first).and_then(|(kind, flags, stream, p)| {
                let mut none = 0;
                self.control(kind, flags, stream, &p, &mut none, 0)
            });
            if done.is_err() || self.gone {
                self.gone = true;
                return;
            }
        }
    }
}

fn header(len: usize, kind: u8, flags: u8, stream: u32) -> [u8; 9] {
    let l = (len as u32).to_be_bytes();
    let s = (stream & 0x7fff_ffff).to_be_bytes();
    [l[1], l[2], l[3], kind, flags, s[0], s[1], s[2], s[3]]
}

/// An HPACK integer with an `n`-bit prefix and the first byte's high bits.
fn hpack_int(out: &mut Vec<u8>, first: u8, n: u8, mut v: usize) {
    let max = (1usize << n) - 1;
    if v < max {
        out.push(first | v as u8);
        return;
    }
    out.push(first | max as u8);
    v -= max;
    while v >= 128 {
        out.push((v % 128) as u8 | 0x80);
        v /= 128;
    }
    out.push(v as u8);
}

fn hpack_str(out: &mut Vec<u8>, s: &[u8]) {
    hpack_int(out, 0, 7, s.len());
    out.extend_from_slice(s);
}

/// A header block: `:method POST` and `:scheme https` from the static
/// table, the rest literals without indexing.
pub fn header_block(authority: &str, path: &str, headers: &[(&str, &str)]) -> Vec<u8> {
    let mut b = Vec::new();
    b.push(0x80 | 3); // :method POST
    b.push(0x80 | 7); // :scheme https
    hpack_int(&mut b, 0x00, 4, 4); // :path, name from the static table
    hpack_str(&mut b, path.as_bytes());
    hpack_int(&mut b, 0x00, 4, 1); // :authority
    hpack_str(&mut b, authority.as_bytes());
    for (n, v) in headers {
        b.push(0x00);
        hpack_str(&mut b, n.as_bytes());
        hpack_str(&mut b, v.as_bytes());
    }
    b
}

/// Reads an HPACK integer of an `n`-bit prefix at `b[*i]`.
fn read_int(b: &[u8], i: &mut usize, n: u8) -> Option<usize> {
    let max = (1usize << n) - 1;
    let mut v = (*b.get(*i)? as usize) & max;
    *i += 1;
    if v < max {
        return Some(v);
    }
    let mut shift = 0u32;
    loop {
        let x = *b.get(*i)? as usize;
        *i += 1;
        v = v.checked_add((x & 0x7f).checked_shl(shift)?)?;
        if x & 0x80 == 0 {
            return Some(v);
        }
        shift += 7;
        if shift > 28 {
            return None;
        }
    }
}

/// The status a header block says, if it says it as an indexed field of
/// the static table or as a literal not Huffman-coded.
pub fn status_of(block: &[u8]) -> Option<u16> {
    let mut i = 0;
    while i < block.len() {
        let first = block[i];
        if first & 0x80 != 0 {
            let idx = read_int(block, &mut i, 7)?;
            let s = match idx {
                8 => 200,
                9 => 204,
                10 => 206,
                11 => 304,
                12 => 400,
                13 => 404,
                14 => 500,
                _ => continue,
            };
            return Some(s);
        }
        if first & 0xe0 == 0x20 {
            // A table size update.
            read_int(block, &mut i, 5)?;
            continue;
        }
        let prefix = if first & 0xc0 == 0x40 { 6 } else { 4 };
        let name_idx = read_int(block, &mut i, prefix)?;
        if name_idx == 0 {
            let huff = *block.get(i)? & 0x80 != 0;
            let len = read_int(block, &mut i, 7)?;
            let name = block.get(i..i.checked_add(len)?)?;
            i += len;
            let _ = (huff, name);
        }
        let huff = *block.get(i)? & 0x80 != 0;
        let len = read_int(block, &mut i, 7)?;
        let value = block.get(i..i.checked_add(len)?)?;
        i += len;
        // Indices 8 to 14 all name `:status`.
        if (8..=14).contains(&name_idx) {
            if huff {
                return None;
            }
            return std::str::from_utf8(value).ok()?.parse().ok();
        }
    }
    None
}

impl<S: Read + Write> Conn<S> {
    /// Starts a connection: the preface and this side's settings (no
    /// header table, no server push).
    pub fn start(mut io: S) -> Result<Conn<S>> {
        let mut out = PREFACE.to_vec();
        let settings: [(u16, u32); 2] = [(SETTINGS_HEADER_TABLE_SIZE, 0), (SETTINGS_ENABLE_PUSH, 0)];
        out.extend_from_slice(&header(settings.len() * 6, SETTINGS, 0, 0));
        for (id, v) in settings {
            out.extend_from_slice(&id.to_be_bytes());
            out.extend_from_slice(&v.to_be_bytes());
        }
        io.write_all(&out).map_err(|e| Error::with("cannot start HTTP/2", e))?;
        io.flush().map_err(|e| Error::with("cannot start HTTP/2", e))?;
        Ok(Conn {
            io,
            next_stream: 1,
            send_window: DEFAULT_WINDOW,
            stream_initial: DEFAULT_WINDOW,
            peer_max_frame: MAX_FRAME,
            gone: false,
            taken: false,
        })
    }

    /// Whether the peer said it takes no new streams (GOAWAY), or the
    /// connection broke: a new one is needed.
    pub fn gone(&self) -> bool {
        self.gone || self.next_stream > 0x7fff_0000
    }

    fn read_frame(&mut self) -> Result<(u8, u8, u32, Vec<u8>)> {
        self.frame_after(&[])
    }

    /// The frame whose first bytes were read already.
    fn frame_after(&mut self, first: &[u8]) -> Result<(u8, u8, u32, Vec<u8>)> {
        let mut h = [0u8; 9];
        let (had, rest) = h.split_at_mut(first.len());
        had.copy_from_slice(first);
        self.io.read_exact(rest).map_err(|e| {
            self.gone = true;
            Error::with("the push platform closed the connection", e)
        })?;
        let len = u32::from_be_bytes([0, h[0], h[1], h[2]]) as usize;
        if len > MAX_FRAME {
            self.gone = true;
            return Err(Error::msg("the push platform sent a frame over the size agreed"));
        }
        let stream = u32::from_be_bytes([h[5], h[6], h[7], h[8]]) & 0x7fff_ffff;
        let mut p = vec![0u8; len];
        self.io.read_exact(&mut p).map_err(|e| {
            self.gone = true;
            Error::with("the push platform closed the connection", e)
        })?;
        Ok((h[3], h[4], stream, p))
    }

    fn write(&mut self, b: &[u8]) -> Result<()> {
        self.io.write_all(b).and_then(|()| self.io.flush()).map_err(|e| {
            self.gone = true;
            Error::with("cannot write to the push platform", e)
        })
    }

    /// Writes a frame that only answers the peer (an acknowledgement, a
    /// window given back). A peer that closed the connection after its
    /// answer leaves that answer readable, so a failed write only marks the
    /// connection gone: the request is not posted twice.
    fn tell(&mut self, b: &[u8]) {
        let _ = self.write(b);
    }

    /// Answers what any frame on the connection asks: settings (acknowledged,
    /// windows and frame size taken), PING, WINDOW_UPDATE, GOAWAY.
    fn control(
        &mut self,
        kind: u8,
        flags: u8,
        stream: u32,
        p: &[u8],
        stream_window: &mut i64,
        ours: u32,
    ) -> Result<()> {
        match kind {
            SETTINGS if flags & ACK == 0 => {
                for s in p.as_chunks::<6>().0 {
                    let id = u16::from_be_bytes([s[0], s[1]]);
                    let v = u32::from_be_bytes([s[2], s[3], s[4], s[5]]);
                    match id {
                        SETTINGS_INITIAL_WINDOW_SIZE => {
                            *stream_window += i64::from(v) - self.stream_initial;
                            self.stream_initial = i64::from(v);
                        }
                        SETTINGS_MAX_FRAME_SIZE => self.peer_max_frame = (v as usize).clamp(MAX_FRAME, 1 << 24),
                        _ => {}
                    }
                }
                self.tell(&header(0, SETTINGS, ACK, 0));
            }
            PING if flags & ACK == 0 && p.len() == 8 => {
                let mut out = header(8, PING, ACK, 0).to_vec();
                out.extend_from_slice(p);
                self.tell(&out);
            }
            WINDOW_UPDATE if p.len() == 4 => {
                let inc = i64::from(u32::from_be_bytes([p[0], p[1], p[2], p[3]]) & 0x7fff_ffff);
                if stream == 0 {
                    self.send_window += inc;
                } else if stream == ours {
                    *stream_window += inc;
                }
            }
            GOAWAY => self.gone = true,
            _ => {}
        }
        Ok(())
    }

    /// Posts one request and waits for its answer.
    pub fn post(&mut self, authority: &str, path: &str, headers: &[(&str, &str)], body: &[u8]) -> Result<Answer> {
        self.taken = false;
        if self.gone() {
            return Err(Error::msg("the connection to the push platform is closed"));
        }
        let id = self.next_stream;
        self.next_stream += 2;
        let block = header_block(authority, path, headers);
        if block.len() > self.peer_max_frame || body.len() > self.peer_max_frame {
            return Err(Error::msg("a request too large for one frame"));
        }
        let mut out = header(block.len(), HEADERS, END_HEADERS, id).to_vec();
        out.extend_from_slice(&block);
        self.write(&out)?;
        let mut stream_window = self.stream_initial;
        let need = body.len() as i64;
        // Wait until both windows hold the body.
        while self.send_window < need || stream_window < need {
            let (kind, flags, stream, p) = self.read_frame()?;
            if stream == id && kind == RST_STREAM {
                return Err(Error::msg("the push platform reset the request"));
            }
            self.control(kind, flags, stream, &p, &mut stream_window, id)?;
            if self.gone && kind == GOAWAY {
                return Err(Error::msg("the push platform is closing the connection"));
            }
        }
        let mut out = header(body.len(), DATA, END_STREAM, id).to_vec();
        out.extend_from_slice(body);
        self.write(&out)?;
        self.taken = true;
        self.send_window -= need;
        let mut answer = Answer { status: None, body: Vec::new() };
        let mut block = Vec::new();
        loop {
            let (kind, flags, stream, p) = self.read_frame()?;
            if stream != id {
                self.control(kind, flags, stream, &p, &mut stream_window, id)?;
                if self.gone && kind == GOAWAY {
                    // Streams below its last ID still finish; ours is
                    // answered or reset below if it is one of them.
                    let last = p.get(..4).map_or(0, |b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]) & 0x7fff_ffff);
                    if last < id {
                        self.taken = false;
                        return Err(Error::msg("the push platform is closing the connection"));
                    }
                }
                continue;
            }
            match kind {
                HEADERS | CONTINUATION => {
                    let mut p = &p[..];
                    if kind == HEADERS {
                        if flags & PADDED != 0 {
                            let pad = *p.first().unwrap_or(&0) as usize;
                            p = p.get(1..p.len().saturating_sub(pad)).unwrap_or(&[]);
                        }
                        if flags & PRIORITY != 0 {
                            p = p.get(5..).unwrap_or(&[]);
                        }
                    }
                    // `:status` comes first in a block (RFC 9113, 8.3): a
                    // frame's worth of it is kept, the rest passed over.
                    let room = MAX_FRAME.saturating_sub(block.len());
                    block.extend_from_slice(&p[..p.len().min(room)]);
                    if flags & END_HEADERS != 0 {
                        if answer.status.is_none() {
                            answer.status = status_of(&block);
                        }
                        block.clear();
                    }
                }
                DATA => {
                    let mut d = &p[..];
                    if flags & PADDED != 0 {
                        let pad = *d.first().unwrap_or(&0) as usize;
                        d = d.get(1..d.len().saturating_sub(pad)).unwrap_or(&[]);
                    }
                    let room = MAX_BODY.saturating_sub(answer.body.len());
                    answer.body.extend_from_slice(&d[..d.len().min(room)]);
                    // Give the connection's window back (the stream ends
                    // with this answer).
                    if !p.is_empty() {
                        let mut w = header(4, WINDOW_UPDATE, 0, 0).to_vec();
                        w.extend_from_slice(&(p.len() as u32).to_be_bytes());
                        self.tell(&w);
                    }
                }
                RST_STREAM => {
                    self.taken = p != REFUSED_STREAM.to_be_bytes();
                    return Err(Error::msg("the push platform reset the request"));
                }
                _ => {}
            }
            if flags & END_STREAM != 0 && (kind == HEADERS || kind == DATA) {
                return Ok(answer);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A peer that answers from a script and keeps what this side wrote.
    struct Script {
        input: std::io::Cursor<Vec<u8>>,
        out: Vec<u8>,
        broken: bool,
    }

    impl Read for Script {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            self.input.read(b)
        }
    }

    impl Write for Script {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            if self.broken {
                return Err(std::io::Error::other("broken"));
            }
            self.out.extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn frame(kind: u8, flags: u8, stream: u32, p: &[u8]) -> Vec<u8> {
        let mut f = header(p.len(), kind, flags, stream).to_vec();
        f.extend_from_slice(p);
        f
    }

    fn conn(frames: &[Vec<u8>]) -> Conn<Script> {
        let s = Script { input: std::io::Cursor::new(frames.concat()), out: Vec::new(), broken: false };
        Conn::start(s).unwrap()
    }

    /// The frames this side wrote after its preface and settings.
    fn written(c: &Conn<Script>) -> Vec<(u8, u8, u32, Vec<u8>)> {
        let mut b = &c.io.out[PREFACE.len() + 9 + 12..];
        let mut out = Vec::new();
        while b.len() >= 9 {
            let len = u32::from_be_bytes([0, b[0], b[1], b[2]]) as usize;
            let stream = u32::from_be_bytes([b[5], b[6], b[7], b[8]]);
            out.push((b[3], b[4], stream, b[9..9 + len].to_vec()));
            b = &b[9 + len..];
        }
        out
    }

    /// The peer's settings, a PING and window updates are answered on the
    /// way; a stream window of 0 holds the body back until the peer opens
    /// it; padded and continued headers and data make the answer.
    #[test]
    fn settings_ping_windows_and_an_answer() {
        let mut settings = Vec::new();
        settings.extend_from_slice(&SETTINGS_INITIAL_WINDOW_SIZE.to_be_bytes());
        settings.extend_from_slice(&0u32.to_be_bytes());
        settings.extend_from_slice(&SETTINGS_MAX_FRAME_SIZE.to_be_bytes());
        settings.extend_from_slice(&32_768u32.to_be_bytes());
        // A header block in two frames, the first padded and with a
        // priority: :status 404 as a literal of the static table's name.
        let mut first = vec![2u8]; // pad length
        first.extend_from_slice(&[0, 0, 0, 0, 0]); // priority
        first.extend_from_slice(&[0x08, 3, b'4']);
        first.extend_from_slice(&[0, 0]); // padding
        let mut body = vec![3u8];
        body.extend_from_slice(b"{}");
        body.extend_from_slice(&[0, 0, 0]);
        let c1 = [
            frame(SETTINGS, 0, 0, &settings),
            frame(SETTINGS, ACK, 0, &[]),
            frame(PING, 0, 0, b"12345678"),
            frame(WINDOW_UPDATE, 0, 0, &10u32.to_be_bytes()),
            frame(HEADERS, PADDED | PRIORITY, 1, &first),
            frame(CONTINUATION, END_HEADERS, 1, b"04"),
            frame(DATA, PADDED | END_STREAM, 1, &body),
        ];
        // The second request waits for its stream's window, which the
        // settings above made 0.
        let c2 = [
            frame(WINDOW_UPDATE, 0, 9, &5u32.to_be_bytes()),
            frame(WINDOW_UPDATE, 0, 3, &100u32.to_be_bytes()),
            frame(HEADERS, END_HEADERS | END_STREAM, 3, &[0x80 | 8]),
        ];
        let mut c = conn(&[c1.concat(), c2.concat()]);
        let a = c.post("api.push.apple.com", "/3/device/00", &[], b"{\"aps\":{}}").unwrap();
        assert_eq!(a, Answer { status: Some(404), body: b"{}".to_vec() });
        let a = c.post("api.push.apple.com", "/3/device/00", &[], b"{}").unwrap();
        assert_eq!(a.status, Some(200));
        let w = written(&c);
        assert!(w.iter().any(|f| f.0 == SETTINGS && f.1 == ACK), "the settings acknowledged");
        assert!(w.iter().any(|f| f.0 == PING && f.1 == ACK && f.3 == b"12345678"), "the PING answered");
        assert!(w.iter().any(|f| f.0 == WINDOW_UPDATE && f.2 == 0), "the connection's window given back");
        assert_eq!(c.peer_max_frame, 32_768);
        assert!(!c.gone());
    }

    /// A header block spread over many CONTINUATION frames is read for its
    /// status and kept no larger than a frame; the trailers after it change
    /// nothing.
    #[test]
    fn a_long_header_block_is_kept_to_a_frame() {
        let mut frames = vec![frame(HEADERS, 0, 1, &[0x08, 3, b'4', b'0', b'4'])];
        let filler = vec![0u8; MAX_FRAME];
        for _ in 0..64 {
            frames.push(frame(CONTINUATION, 0, 1, &filler));
        }
        frames.push(frame(CONTINUATION, END_HEADERS, 1, &[]));
        frames.push(frame(DATA, 0, 1, b"{}"));
        frames.push(frame(HEADERS, END_HEADERS | END_STREAM, 1, &[0x88]));
        let mut c = conn(&frames);
        let a = c.post("h", "/", &[], b"x").unwrap();
        assert_eq!(a, Answer { status: Some(404), body: b"{}".to_vec() });
    }

    /// A reset, a GOAWAY before or after this side's stream, a frame over
    /// the size agreed and a peer that closes end the request with why.
    #[test]
    fn what_ends_a_request() {
        let post = |frames: &[Vec<u8>]| {
            let mut c = conn(frames);
            let r = c.post("h", "/", &[], b"x").map_err(|e| e.message().to_string());
            (r, c.gone())
        };
        let (r, _) = post(&[frame(RST_STREAM, 0, 1, &[0, 0, 0, 8])]);
        assert!(r.unwrap_err().contains("reset"));
        let (r, gone) = post(&[frame(GOAWAY, 0, 0, &[0, 0, 0, 0, 0, 0, 0, 0])]);
        assert!(r.unwrap_err().contains("closing the connection") && gone);
        // A GOAWAY whose last stream is this one: the answer still comes.
        let (r, gone) = post(&[
            frame(GOAWAY, 0, 0, &[0, 0, 0, 1, 0, 0, 0, 0]),
            frame(HEADERS, END_HEADERS | END_STREAM, 1, &[0x88]),
        ]);
        assert_eq!(r.unwrap().status, Some(200));
        assert!(gone);
        let mut big = header(MAX_FRAME + 1, DATA, 0, 1).to_vec();
        big.resize(9 + MAX_FRAME + 1, 0);
        let (r, gone) = post(&[big]);
        assert!(r.unwrap_err().contains("over the size") && gone);
        let (r, gone) = post(&[]);
        assert!(r.unwrap_err().contains("closed the connection") && gone);
        let mut c = conn(&[]);
        c.gone = true;
        assert!(c.post("h", "/", &[], b"").unwrap_err().message().contains("is closed"));
        let mut c = conn(&[]);
        assert!(c.post("h", "/", &[], &vec![0; MAX_FRAME + 1]).unwrap_err().message().contains("too large"));
        let mut c = conn(&[]);
        c.io.broken = true;
        assert!(c.post("h", "/", &[], b"x").unwrap_err().message().contains("cannot write"));
        assert!(c.gone());
    }

    /// The status in each form the reader decodes, and none from one it
    /// does not.
    #[test]
    fn status_in_its_forms() {
        assert_eq!(status_of(&[0x80 | 13]), Some(404));
        assert_eq!(status_of(&[0x80 | 2, 0x80 | 14]), Some(500), "past another indexed field");
        assert_eq!(status_of(&[0x20, 0x80 | 9]), Some(204), "past a table size update");
        assert_eq!(status_of(&[0x48, 3, b'2', b'0', b'0']), Some(200), "a literal with indexing");
        assert_eq!(status_of(&[0x08, 0x83, 1, 2, 3]), None, "Huffman-coded");
        assert_eq!(status_of(&[0x00, 1, b'x', 1, b'y', 0x80 | 11]), Some(304), "past a literal of a new name");
        assert_eq!(status_of(&[0x08, 9, b'2']), None, "cut short");
        assert_eq!(status_of(&[]), None);
        // A long integer both ways.
        let mut b = Vec::new();
        hpack_int(&mut b, 0, 7, 1000);
        let mut i = 0;
        assert_eq!(read_int(&b, &mut i, 7), Some(1000));
        assert_eq!(read_int(&[0x7f, 0xff, 0xff, 0xff, 0xff, 0xff], &mut 0, 7), None, "too long");
        let long = "v".repeat(300);
        let block = header_block("h", "/", &[("apns-topic", &long)]);
        assert!(block.len() > 300);
    }
}
