// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The tests of the whole server. A small client speaks the format of
//! docs/mailbox.md, over HTTP/2 and real TLS, or as a web server in front does;
//! the clock is the tests' own, and nothing
//! waits for a fixed time.

mod boxes;
mod line;
mod live;
mod program;
mod requests;
mod times;

use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cbb_core::bytes::hex;
use cbb_core::cbor::{Value, decode};
use cbb_core::certs::Cert;
use cbb_core::http2::{Connection, Event, Limits};
use cbb_core::tls::Session;

use crate::Log;
use crate::clock::testing::Hand;
use crate::disk::tests::Folder;
use crate::limits::{Tier, Times, Totals};
use crate::lock;
use crate::server::{Config, Front, Server};
use crate::tls::Keys;
use cbb_core::mailbox::address::SecretPath;
use cbb_core::mailbox::names::{Token, name_of, put_token_of};
use cbb_core::mailbox::unit::UNIT;

/// Whole units with these bytes: what is missing of the last one is zeros.
pub fn whole(bytes: &[u8]) -> Vec<u8> {
    let mut b = bytes.to_vec();
    b.resize(b.len().next_multiple_of(UNIT), 0);
    b
}

/// The bytes of a unit without the zeros after them.
pub fn plain(unit: &[u8]) -> Vec<u8> {
    assert_eq!(unit.len(), UNIT);
    let n = unit.iter().rposition(|b| *b > 0).map_or(0, |at| at + 1);
    unit[..n].to_vec()
}

/// Headers as a test names them.
pub type Headers<'a> = &'a [(&'a str, &'a str)];

/// The owner of one mailbox.
#[derive(Clone, Copy)]
pub struct Owner(pub u8);

impl Owner {
    pub fn secret(self) -> Token {
        Token::new([self.0; 32])
    }

    pub fn put_token(self) -> Token {
        put_token_of(&self.secret())
    }

    pub fn path(self) -> String {
        format!("/cbb/1/box/{}", hex(&name_of(&self.secret()).0))
    }

    pub fn upto(self, number: u64) -> String {
        format!("{}/units/{number:016x}", self.path())
    }

    /// The headers of a put, for a test that sends its body in pieces.
    pub fn put_headers(self, life: u64, size: usize) -> Vec<(&'static str, String)> {
        let token = format!("Bearer {}", hex(&*self.put_token()));
        vec![("Authorization", token), ("CBB-Life", life.to_string()), ("Content-Length", size.to_string())]
    }
}

/// A server's surroundings: they stay when it stops.
pub struct World {
    pub folder: Folder,
    pub clock: Arc<Hand>,
    pub said: Arc<Mutex<Vec<String>>>,
    pub front: Front,
    pub paths: Vec<SecretPath>,
    pub shares: bool,
    pub tiers: Vec<Tier>,
    pub totals: Totals,
    pub times: Times,
    pub debug: bool,
}

impl World {
    pub fn own() -> World {
        World {
            folder: Folder::new(),
            clock: Arc::default(),
            said: Arc::default(),
            front: Front::Tls(Keys::Own),
            paths: Vec::new(),
            shares: false,
            tiers: vec![Tier::OWN],
            totals: Totals::OWN,
            times: Times { tick: Duration::from_millis(5), ..Times::PAGE },
            debug: true,
        }
    }

    /// The same behind a web server, which speaks HTTP/1.1.
    pub fn behind() -> World {
        World { front: Front::Behind("x-source".into()), ..World::own() }
    }

    /// A server for everybody, behind a web server, so that each request can
    /// name its source.
    pub fn open() -> World {
        World { shares: true, tiers: vec![Tier::NO_PASS], totals: Totals::OTHER, ..World::behind() }
    }

    pub fn log(&self) -> Log {
        let said = self.said.clone();
        Arc::new(move |s: &str| lock(&said).push(s.to_string()))
    }

    pub fn config(&self) -> Config {
        Config {
            listen: "127.0.0.1:0".parse().unwrap(),
            dir: self.folder.0.clone(),
            front: self.front.clone(),
            paths: self.paths.clone(),
            shares: self.shares,
            tiers: self.tiers.clone(),
            totals: self.totals,
            times: self.times,
            debug: self.debug,
            clock: self.clock.clone(),
            log: self.log(),
        }
    }

    /// The bytes of the file of units.
    pub fn units(&self) -> u64 {
        std::fs::metadata(self.folder.0.join("units")).unwrap().len()
    }

    pub fn start(&self) -> Server {
        Server::start(self.config()).unwrap()
    }
}

#[derive(Debug)]
pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Reply {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }

    pub fn cbor(&self) -> Value<'_> {
        decode(&self.body).unwrap()
    }

    /// The code of an error; nothing for an answer that is none.
    pub fn code(&self) -> &str {
        if self.status < 400 {
            return "";
        }
        self.cbor().get(0).unwrap().as_text().unwrap()
    }

    /// The error's key, as a number.
    pub fn number(&self, key: u16) -> Option<u64> {
        self.cbor().get(key).and_then(Value::as_uint)
    }

    /// What a put says of the owner: whether it is connected.
    #[track_caller]
    pub fn connected(self) -> bool {
        self.ok().number(0) == Some(1)
    }

    #[track_caller]
    pub fn ok(self) -> Reply {
        assert!(self.status < 300, "{} {}", self.status, self.code());
        self
    }
}

/// A client of the format, on one connection.
pub struct Client {
    pub tcp: TcpStream,
    tls: Option<Session>,
    /// The connection to a server that ends TLS itself, and its last request.
    h2: Option<Connection>,
    stream: u32,
    /// What is still to come of that request's body.
    left: usize,
    /// The head of its answer, and whether the answer has ended.
    head: Option<Reply>,
    over: bool,
    /// What happened to its other requests.
    others: Vec<Event>,
    buf: Vec<u8>,
    /// What each request says of its source, behind a web server.
    pub source: Option<String>,
    /// The word before each path.
    pub word: Option<String>,
}

/// What a read brought.
#[derive(PartialEq, Eq, Debug)]
pub enum Came {
    Bytes,
    /// Nothing in the time that the socket waits.
    Nothing,
    End,
}

/// Date of TLS, which nobody checks here.
#[derive(Debug)]
struct NoDate;

impl rustls::time_provider::TimeProvider for NoDate {
    fn current_time(&self) -> Option<rustls::pki_types::UnixTime> {
        Some(rustls::pki_types::UnixTime::since_unix_epoch(Duration::from_secs(1_700_000_000)))
    }
}

pub fn session(protocol: &[u8]) -> Session {
    let key = cbb_core::certs::new_key().unwrap();
    let cert = cbb_core::certs::self_signed("client", &cbb_core::certs::signing_key(&key).unwrap()).unwrap();
    let clock: cbb_core::tls::Clock = Arc::new(NoDate);
    let cfg = cbb_core::tls::client(&cert, &key, protocol, &clock).unwrap();
    Session::client(Arc::new(cfg), cbb_core::tls::server_name()).unwrap()
}

impl Client {
    pub fn on(tcp: TcpStream, tls: Option<Session>) -> Client {
        tcp.set_nodelay(true).unwrap();
        // Only a test that would hang for ever meets it.
        tcp.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
        Client {
            tcp,
            tls,
            h2: None,
            stream: 0,
            left: 0,
            head: None,
            over: false,
            others: Vec::new(),
            buf: Vec::new(),
            source: None,
            word: None,
        }
    }

    pub fn to(s: &Server) -> Client {
        let tcp = TcpStream::connect(("127.0.0.1", s.port())).unwrap();
        let mut c = Client::on(tcp, s.key().map(|_| session(b"h2")));
        if let Some(key) = s.key() {
            assert!(c.shake(), "the handshake ended");
            let t = c.tls.as_ref().unwrap();
            assert_eq!(Cert::parse(&t.peer_certificates().unwrap()[0]).unwrap().key_hash(), key);
            assert_eq!(t.alpn_protocol(), Some(&b"h2"[..]));
            c.h2 = Some(Connection::client(Limits::CLIENT));
        } else {
            c.source = Some("192.0.2.1".into());
        }
        c
    }

    pub fn from(mut self, source: &str) -> Client {
        self.source = Some(source.into());
        self
    }

    pub fn through(mut self, word: &str) -> Client {
        self.word = Some(word.into());
        self
    }

    /// Does the handshake; false when the server ends the connection.
    fn shake(&mut self) -> bool {
        loop {
            let t = self.tls.as_mut().unwrap();
            let out = t.take_outgoing();
            self.tcp.write_all(&out).unwrap();
            let t = self.tls.as_mut().unwrap();
            if !t.is_handshaking() {
                return true;
            }
            let mut b = [0u8; 8192];
            let n = self.tcp.read(&mut b).unwrap_or(0);
            if n == 0 || t.feed(&b[..n]).is_err() {
                return false;
            }
        }
    }

    /// Sends bytes as they are, inside TLS if there is TLS; an error when the server
    /// is gone.
    pub fn plain(&mut self, b: &[u8]) -> std::io::Result<()> {
        match &mut self.tls {
            None => self.tcp.write_all(b),
            Some(t) => {
                t.write(b).unwrap();
                let out = t.take_outgoing();
                self.tcp.write_all(&out)
            }
        }
    }

    /// Writes what HTTP/2 has to say.
    fn flush(&mut self) -> std::io::Result<()> {
        while let Some(b) = self.h2.as_mut().map(|h| h.take_outgoing(16 << 10)).filter(|b| !b.is_empty()) {
            self.plain(&b)?;
        }
        Ok(())
    }

    /// Sends bytes of a body, or any where there is no HTTP/2. A server that
    /// refused already takes no more of them, which is no error.
    pub fn raw(&mut self, b: &[u8]) -> std::io::Result<()> {
        if self.h2.is_none() {
            return self.plain(b);
        }
        let mut b = b;
        self.left -= b.len();
        loop {
            let h2 = self.h2.as_mut().unwrap();
            let Ok(n) = h2.send(self.stream, b, self.left == 0) else { return Ok(()) };
            b = &b[n..];
            self.flush()?;
            if b.is_empty() && self.h2.as_ref().unwrap().waiting(self.stream).is_none_or(|n| n == 0) {
                return Ok(());
            }
            // The server says when it takes more.
            if self.come() == Came::End {
                return Err(std::io::ErrorKind::BrokenPipe.into());
            }
        }
    }

    /// Reads once.
    pub fn come(&mut self) -> Came {
        let mut b = [0u8; 16384];
        let n = match self.tcp.read(&mut b) {
            Ok(n) => n,
            Err(e) if matches!(e.kind(), ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted) => 0,
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => return Came::Nothing,
            Err(e) => panic!("{e}"),
        };
        if n == 0 {
            return Came::End;
        }
        let Some(t) = &mut self.tls else {
            self.buf.extend_from_slice(&b[..n]);
            return Came::Bytes;
        };
        t.feed(&b[..n]).unwrap();
        loop {
            let n = self.tls.as_mut().unwrap().read(&mut b);
            if n == 0 {
                break;
            }
            match &mut self.h2 {
                None => self.buf.extend_from_slice(&b[..n]),
                Some(h2) => h2.feed(0, &b[..n]).unwrap(),
            }
        }
        while let Some(event) = self.h2.as_mut().and_then(Connection::event) {
            let mine = |s| s == self.stream;
            match event {
                Event::Response { stream, head } if mine(stream) => {
                    let text = |b: &[u8]| String::from_utf8(b.to_vec()).unwrap();
                    let headers = head.fields.iter().map(|(n, v)| (text(n), text(v))).collect();
                    self.head = Some(Reply { status: head.status, headers, body: Vec::new() });
                }
                Event::Data { stream, data } if mine(stream) => {
                    self.h2.as_mut().unwrap().consumed(stream, data.len());
                    self.buf.extend(data);
                }
                Event::End { stream } if mine(stream) => self.over = true,
                Event::Reset { stream, .. } if mine(stream) => self.over = true,
                other => self.others.push(other),
            }
        }
        let _ = self.flush();
        if self.tls.as_ref().unwrap().peer_closed() { Came::End } else { Came::Bytes }
    }

    /// Reads more; false at the end of the connection, or of the answer.
    fn more(&mut self) -> bool {
        if self.over {
            return false;
        }
        let before = self.buf.len();
        let came = self.come();
        assert_ne!(came, Came::Nothing, "the server says nothing");
        came == Came::Bytes || self.buf.len() > before
    }

    /// Waits for the end of the connection, and returns what came before.
    pub fn rest(&mut self) -> Vec<u8> {
        loop {
            match self.come() {
                Came::Bytes => {}
                Came::End => return std::mem::take(&mut self.buf),
                Came::Nothing => panic!("the server does not end it"),
            }
        }
    }

    /// Sends the head of a request; the body follows with raw.
    pub fn head(&mut self, line: &str, headers: Headers<'_>) -> std::io::Result<()> {
        let line = match &self.word {
            Some(w) => line.replacen('/', &format!("/{w}/"), 1),
            None => line.to_string(),
        };
        if let Some(h2) = &mut self.h2 {
            let (method, path) = line.split_once(' ').unwrap();
            let fields: Vec<_> = headers.iter().map(|(n, v)| (n.to_ascii_lowercase(), *v)).collect();
            let fields: Vec<_> = fields.iter().map(|(n, v)| (n.as_str(), *v)).collect();
            let length = headers.iter().find(|h| h.0 == "Content-Length");
            self.left = length.map_or(0, |h| h.1.parse().unwrap());
            (self.head, self.over) = (None, false);
            self.stream = h2.request(method, "test", path, &fields, self.left == 0).map_err(std::io::Error::other)?;
            return self.flush();
        }
        let mut s = format!("{line} HTTP/1.1\r\nHost: test\r\n");
        if let Some(a) = &self.source {
            s += &format!("X-Source: {a}\r\n");
        }
        for (n, v) in headers {
            s += &format!("{n}: {v}\r\n");
        }
        self.raw((s + "\r\n").as_bytes())
    }

    /// Reads the head of an answer; None when the connection ended.
    pub fn reply_head(&mut self) -> Option<Reply> {
        if self.h2.is_some() {
            while self.head.is_none() {
                if !self.more() && self.head.is_none() {
                    return None;
                }
            }
            let r = self.head.take();
            assert_eq!(r.as_ref().unwrap().header("cache-control"), Some("no-store"));
            return r;
        }
        let at = loop {
            if let Some(at) = self.buf.windows(4).position(|w| w == b"\r\n\r\n") {
                break at;
            }
            if !self.more() {
                return None;
            }
        };
        let text = String::from_utf8(self.buf.drain(..at + 4).collect()).unwrap();
        let mut lines = text.trim_end_matches("\r\n").split("\r\n");
        let status = lines.next().unwrap().split(' ').nth(1).unwrap().parse().unwrap();
        let headers = lines.map(|l| l.split_once(": ").unwrap()).map(|(n, v)| (n.into(), v.into())).collect();
        let r = Reply { status, headers, body: Vec::new() };
        assert_eq!(r.header("cache-control").or((status == 100).then_some("no-store")), Some("no-store"));
        Some(r)
    }

    pub fn reply(&mut self) -> Option<Reply> {
        let mut r = self.reply_head()?;
        let n = r.header("content-length").map_or(0, |n| n.parse().unwrap());
        while self.buf.len() < n {
            if !self.more() && self.buf.len() < n {
                return None;
            }
        }
        r.body = self.buf.drain(..n).collect();
        Some(r)
    }

    pub fn try_ask(&mut self, line: &str, token: Option<&Token>, headers: Headers<'_>, body: &[u8]) -> Option<Reply> {
        let (auth, n) = (token.map(|t| format!("Bearer {}", hex(&**t))), body.len().to_string());
        let mut all = headers.to_vec();
        if let Some(a) = &auth {
            all.push(("Authorization", a));
        }
        if !body.is_empty() {
            all.push(("Content-Length", &n));
        }
        // The server may refuse before the body, and close.
        let _ = self.head(line, &all).and_then(|()| self.raw(body));
        self.reply()
    }

    #[track_caller]
    pub fn ask(&mut self, line: &str, token: Option<&Token>, headers: Headers<'_>, body: &[u8]) -> Reply {
        self.try_ask(line, token, headers, body).expect("an answer")
    }

    // The requests of the page.

    pub fn open(&mut self, o: Owner) -> Reply {
        self.ask(&format!("PUT {}", o.path()), Some(&o.secret()), &[], &[])
    }

    pub fn close(&mut self, o: Owner) -> Reply {
        self.ask(&format!("DELETE {}", o.path()), Some(&o.secret()), &[], &[])
    }

    /// Keeps units with these bytes, or passes them on if their life is 0.
    pub fn put(&mut self, o: Owner, life: u64, bytes: &[u8]) -> Reply {
        self.post(o, life, &whole(bytes))
    }

    /// A put with this body.
    pub fn post(&mut self, o: Owner, life: u64, body: &[u8]) -> Reply {
        let line = format!("POST {}/units", o.path());
        self.ask(&line, Some(&o.put_token()), &[("CBB-Life", &life.to_string())], body)
    }

    pub fn erase(&mut self, o: Owner, upto: u64) -> Reply {
        self.ask(&format!("DELETE {}", o.upto(upto)), Some(&o.secret()), &[], &[])
    }

    /// The head of a put, whose body follows with raw.
    pub fn begin_put(&mut self, o: Owner, life: u64, size: usize) {
        let all = o.put_headers(life, size);
        let all: Vec<_> = all.iter().map(|(n, v)| (*n, v.as_str())).collect();
        self.head(&format!("POST {}/units", o.path()), &all).unwrap();
    }

    /// Asks for the live connection; its first frame is not read yet.
    pub fn live(mut self, o: Owner) -> LiveClient {
        let t = format!("Bearer {}", hex(&*o.secret()));
        self.head(&format!("GET {}/live", o.path()), &[("Authorization", &t)]).unwrap();
        let r = self.reply_head().expect("an answer");
        let chunked = self.h2.is_none().then_some("chunked");
        assert_eq!((r.status, r.header("transfer-encoding")), (200, chunked));
        // Without it an Apple Watch gets the answer only when it ends.
        assert_eq!(r.header("content-type"), Some("application/octet-stream"));
        LiveClient { c: self, body: Vec::new() }
    }
}

/// The frames of a live connection.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Frame {
    Ready(u64),
    /// What a unit holds, with its number if it is kept.
    Unit(Option<u64>, Vec<u8>),
    /// Everything that lay there has come.
    All,
    Ping,
    End(u64),
}

pub struct LiveClient {
    pub c: Client,
    body: Vec<u8>,
}

impl LiveClient {
    /// The next frame, pings too; None at the end of the connection.
    pub fn any(&mut self) -> Option<Frame> {
        loop {
            if self.body.len() >= 4 {
                let n = u32::from_be_bytes(self.body[..4].try_into().unwrap()) as usize;
                if self.body.len() >= 4 + n {
                    let map: Vec<u8> = self.body.drain(..4 + n).skip(4).collect();
                    let v = decode(&map).unwrap();
                    let key = |k| v.get(k).unwrap();
                    return Some(match key(0).as_uint().unwrap() {
                        1 => Frame::Ready(key(1).as_uint().unwrap()),
                        2 => {
                            let number = v.get(1).map(|n| n.as_uint().unwrap());
                            Frame::Unit(number, plain(key(2).as_bytes().unwrap()))
                        }
                        3 => Frame::All,
                        4 => Frame::Ping,
                        5 => Frame::End(key(1).as_uint().unwrap()),
                        k => panic!("a frame of kind {k}"),
                    });
                }
            }
            if self.c.h2.is_some() {
                if self.c.buf.is_empty() && !self.c.more() && self.c.buf.is_empty() {
                    return None;
                }
                self.body.append(&mut self.c.buf);
                continue;
            }
            // The next chunk of HTTP's body.
            let line = loop {
                if let Some(at) = self.c.buf.windows(2).position(|w| w == b"\r\n") {
                    break at;
                }
                if !self.c.more() {
                    return None;
                }
            };
            let n = usize::from_str_radix(std::str::from_utf8(&self.c.buf[..line]).unwrap(), 16).unwrap();
            while self.c.buf.len() < line + 2 + n + 2 {
                assert!(self.c.more(), "a chunk broke off");
            }
            let chunk: Vec<u8> = self.c.buf.drain(..line + 2 + n + 2).skip(line + 2).take(n).collect();
            if n == 0 {
                assert!(!self.c.more(), "something after the last chunk");
                return None;
            }
            self.body.extend(chunk);
        }
    }

    /// The next frame, which is a kept unit.
    #[track_caller]
    pub fn kept(&mut self) -> (u64, Vec<u8>) {
        match self.next() {
            Some(Frame::Unit(Some(n), b)) => (n, b),
            f => panic!("no kept unit: {f:?}"),
        }
    }

    /// What lay there when the owner came, in its order.
    #[track_caller]
    pub fn lies(&mut self) -> Vec<(u64, Vec<u8>)> {
        let mut all = Vec::new();
        loop {
            match self.next() {
                Some(Frame::Unit(Some(n), b)) => all.push((n, b)),
                Some(Frame::All) => return all,
                f => panic!("no kept unit and no end of them: {f:?}"),
            }
        }
    }

    /// The next frame that is no ping. A minute of pings alone fails the
    /// test: what it waits for never comes.
    #[track_caller]
    pub fn next(&mut self) -> Option<Frame> {
        let start = std::time::Instant::now();
        loop {
            match self.any() {
                Some(Frame::Ping) => assert!(start.elapsed() < Duration::from_secs(60), "nothing but pings"),
                f => return f,
            }
        }
    }

    /// Past the first frame.
    #[track_caller]
    pub fn begun(mut self) -> LiveClient {
        assert!(matches!(self.next(), Some(Frame::Ready(_))));
        self
    }

    /// Past what lay there, which is nothing.
    #[track_caller]
    pub fn ready(self) -> LiveClient {
        let mut l = self.begun();
        assert_eq!(l.lies(), []);
        l
    }
}

/// What an owner who comes now gets, the oldest first.
#[track_caller]
pub fn lies(s: &Server, o: Owner) -> Vec<Vec<u8>> {
    Client::to(s).live(o).begun().lies().into_iter().map(|(_, b)| b).collect()
}

/// Waits until it holds, however long the machine needs.
#[track_caller]
pub fn until(what: &str, mut holds: impl FnMut() -> bool) {
    let start = std::time::Instant::now();
    while !holds() {
        assert!(start.elapsed() < Duration::from_secs(60), "never: {what}");
        std::thread::sleep(Duration::from_millis(1));
    }
}
