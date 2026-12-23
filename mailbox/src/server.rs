// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The server itself: it accepts connections, answers the requests of
//! docs/mailbox.md one after another, and looks after what is due. Each
//! connection has a thread while its client asks something; one that waits
//! for messages goes to the few threads of [`crate::live`].

use std::io::{self, Read};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use cbb_core::bytes::hex;
use cbb_core::cbor::Encoder;
use cbb_core::error::{Error, Result as CoreResult};

use crate::boxes::{Arrival, Boxes, Openers, Settings, Wish};
use crate::budget::{HANDSHAKE, LASTING_REQUEST, REQUEST, Source};
use crate::clock::Clock;
use crate::disk::Disk;
use crate::fail::{Code, Fail, Result};
use crate::gate::{Gate, Held, What};
use crate::http::{Answer, BYTES, CBOR, Head, Method, Target, next};
use crate::limits::{Slot, Tier, Times, Totals, check_tier};
use crate::live::{Conn, LEAST, Lives};
use crate::net::{Cut, Pace, Wire};
use crate::places::{Given, Shown};
use crate::sys::{Waker, poll, ready, watch};
use crate::tls::{Keys, Tls};
use crate::{Log, lock};
use cbb_core::mailbox::names::{Id, Tag};
use cbb_core::mailbox::place::Note;

/// How a client reaches the server.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Front {
    /// By TLS, from the client itself.
    Tls(Keys),
    /// By a web server on this machine that ends TLS and names the client's
    /// address in this header, in lower case.
    Behind(String),
}

pub struct Config {
    /// An address without an IP address, `[::]`, means every one of the machine.
    pub listen: SocketAddr,
    pub dir: PathBuf,
    pub front: Front,
    pub openers: Openers,
    /// The lowest first.
    pub tiers: Vec<Tier>,
    pub totals: Totals,
    pub times: Times,
    /// Shows the details of errors to clients, and logs each request.
    pub debug: bool,
    pub clock: Arc<dyn Clock>,
    pub log: Log,
}

/// The files that the server needs beside those of its live connections.
const OTHER_FILES: u64 = 2048;
/// The stack of a connection's thread. The hybrid key exchange needs the most.
const STACK: usize = 512 << 10;
/// A piece of a body.
const PIECE: usize = 64 << 10;
/// An answer over this is a body on its way, with its own place.
const SMALL: usize = 16 << 10;
/// How long a stop waits for the requests under way.
const LAST: Duration = Duration::from_secs(10);

struct Shared {
    boxes: Boxes,
    gate: Arc<Gate>,
    lives: Lives,
    tls: Option<Tls>,
    /// The header that names the client, behind a web server.
    source_header: Option<String>,
    times: Times,
    debug: bool,
    clock: Arc<dyn Clock>,
    log: Log,
    stop: Arc<AtomicBool>,
    waker: Waker,
    /// Threads of connections, with a word at the end of each.
    running: Mutex<usize>,
    ended: Condvar,
    /// How often each code was the answer since the last hourly line, in the
    /// order of Code::ALL. Not an AtomicU64, which 32-bit MIPS has not.
    refused: Vec<AtomicUsize>,
    /// Whether the log has it in this hour that the disk has no room.
    full_said: AtomicBool,
    /// Why the server ended by itself.
    fatal: Mutex<Option<Error>>,
    done: Condvar,
}

/// A server that listens. It stops when it goes.
pub struct Server {
    s: Arc<Shared>,
    addr: SocketAddr,
    threads: Mutex<Vec<JoinHandle<()>>>,
}

/// Listens on address; on every address of the machine it takes IPv6 and
/// IPv4, on one socket or on two, as the system has it.
fn listen(address: SocketAddr) -> CoreResult<Vec<TcpListener>> {
    let failed = |a: SocketAddr, e| Error::with(cbb_core::en!("cannot listen on {}", a), e);
    let v4 = SocketAddr::from((Ipv4Addr::UNSPECIFIED, address.port()));
    let first = match TcpListener::bind(address) {
        // A machine without IPv6.
        Err(e) if address.ip() == Ipv6Addr::UNSPECIFIED && e.kind() != io::ErrorKind::AddrInUse => {
            TcpListener::bind(v4).map_err(|e| failed(v4, e))?
        }
        r => r.map_err(|e| failed(address, e))?,
    };
    let mut all = vec![first];
    if address.ip() == Ipv6Addr::UNSPECIFIED && all.iter().all(|l| l.local_addr().is_ok_and(|a| a.is_ipv6())) {
        let port = all.first().and_then(|l| l.local_addr().ok()).map_or(address.port(), |a| a.port());
        // Where the first socket takes IPv4 too, this one finds it in use.
        if let Ok(l) = TcpListener::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, port))) {
            all.push(l);
        }
    }
    for l in &all {
        l.set_nonblocking(true).map_err(|e| failed(address, e))?;
    }
    Ok(all)
}

/// Whether accept can succeed again after this error: the client went away,
/// or the system is short of something that comes back.
fn passes(e: &io::Error) -> bool {
    #[cfg(unix)]
    let short = [libc::EMFILE, libc::ENFILE, libc::ENOBUFS, libc::ENOMEM, libc::EPROTO, libc::EPERM];
    #[cfg(windows)]
    let short = {
        use windows_sys::Win32::Networking::WinSock as ws;
        [ws::WSAEMFILE, ws::WSAENOBUFS]
    };
    use io::ErrorKind as K;
    e.raw_os_error().is_some_and(|c| short.contains(&c))
        || matches!(
            e.kind(),
            K::ConnectionAborted
                | K::ConnectionReset
                | K::Interrupted
                | K::NetworkDown
                | K::NetworkUnreachable
                | K::HostUnreachable
                | K::TimedOut
        )
}

impl Server {
    pub fn start(cfg: Config) -> CoreResult<Server> {
        let shares = matches!(cfg.openers, Openers::Anyone);
        for t in &cfg.tiers {
            check_tier(t)?;
        }
        cfg.totals.check(&cfg.tiers, shares)?;
        let mut totals = cfg.totals;
        let files = crate::sys::open_files();
        let most = files.saturating_sub(OTHER_FILES).max(files / 2);
        if totals.live > most {
            (cfg.log)(&cbb_core::said!(
                "mailbox: {} live connections instead of {}: the system lets this program open {files} files",
                most,
                totals.live
            ));
            totals.live = most;
        }
        let disk = Disk::open(&cfg.dir)?;
        let (tls, source_header) = match cfg.front {
            Front::Tls(keys) => (Some(Tls::load(keys, &cfg.dir)?), None),
            Front::Behind(header) => {
                if !cfg.listen.ip().is_loopback() {
                    return Err(Error::msg(cbb_core::en!(
                        "behind a web server the address to listen on must be a loopback one, not {}",
                        cfg.listen
                    )));
                }
                (None, Some(header))
            }
        };
        let gate = Gate::new(&totals, shares);
        let set = Settings { openers: cfg.openers, tiers: cfg.tiers, others: totals.others, group: totals.group };
        let boxes = Boxes::open(disk, gate.clone(), cfg.clock.clone(), set, cfg.log.clone())?;
        let system = |e| Error::with(cbb_core::en!("cannot start the server"), e);
        let listeners = listen(cfg.listen)?;
        let addr = listeners.first().map(TcpListener::local_addr).transpose().map_err(system)?.unwrap_or(cfg.listen);
        let s = Arc::new(Shared {
            boxes,
            gate,
            lives: Lives::start(totals.live, cfg.times, &cfg.log).map_err(system)?,
            tls,
            source_header,
            times: cfg.times,
            debug: cfg.debug,
            clock: cfg.clock,
            log: cfg.log,
            stop: Arc::new(AtomicBool::new(false)),
            waker: Waker::new().map_err(system)?,
            running: Mutex::new(0),
            ended: Condvar::new(),
            refused: Code::ALL.iter().map(|_| AtomicUsize::new(0)).collect(),
            full_said: AtomicBool::new(false),
            fatal: Mutex::new(None),
            done: Condvar::new(),
        });
        let server = Server { s: s.clone(), addr, threads: Mutex::new(Vec::new()) };
        let (a, b) = (s.clone(), s);
        for (name, run) in [
            ("accept", Box::new(move || a.accept(&listeners)) as Box<dyn FnOnce() + Send>),
            ("due", Box::new(move || b.look_after())),
        ] {
            let t = std::thread::Builder::new().name(name.into()).spawn(run).map_err(system)?;
            lock(&server.threads).push(t);
        }
        (server.s.log)(&cbb_core::said!("mailbox: listening on {}", server.addr));
        Ok(server)
    }

    pub fn port(&self) -> u16 {
        self.addr.port()
    }

    /// The SHA-256 of the server's public key; none behind a web server.
    pub fn key(&self) -> Option<[u8; 32]> {
        self.s.tls.as_ref().map(Tls::key)
    }

    /// Takes this entry from now on, and no other.
    pub fn set_entry(&self, hash: [u8; 32]) {
        self.s.boxes.set_entry(hash);
    }

    /// The mailboxes, the bytes on the disk and the live connections.
    pub fn counts(&self) -> [u64; 3] {
        self.s.boxes.counts()
    }

    /// Waits until the server ends by itself, or until stop: then without an
    /// error.
    pub fn wait(&self) -> Option<Error> {
        let mut fatal = lock(&self.s.fatal);
        while fatal.is_none() && !self.s.stop.load(Ordering::SeqCst) {
            fatal = self.s.done.wait(fatal).unwrap_or_else(|e| e.into_inner());
        }
        fatal.take()
    }

    /// Ends the connections and the server. What is on the disk stays.
    pub fn stop(&self) {
        self.s.halt(None);
        let threads: Vec<_> = lock(&self.threads).drain(..).collect();
        if threads.is_empty() {
            return;
        }
        for t in threads {
            let _ = t.join();
        }
        self.s.boxes.stop();
        let until = Instant::now() + LAST;
        let mut n = lock(&self.s.running);
        while *n > 0 && Instant::now() < until {
            let left = until.saturating_duration_since(Instant::now());
            n = self.s.ended.wait_timeout(n, left).unwrap_or_else(|e| e.into_inner()).0;
        }
        let all = *n == 0;
        drop(n);
        self.s.lives.stop();
        if let Err(f) = self.s.boxes.save_clock() {
            self.s.note(&f);
        }
        if all {
            // Nobody writes any more: the next server may have the folder,
            // also before the last thread is quite gone.
            self.s.boxes.leave();
        }
        (self.s.log)("mailbox: stopped");
    }

    #[cfg(test)]
    pub(crate) fn boxes(&self) -> &Boxes {
        &self.s.boxes
    }

    #[cfg(test)]
    pub(crate) fn gate(&self) -> &Arc<Gate> {
        &self.s.gate
    }

    #[cfg(test)]
    pub(crate) fn accept_from(&self, accept: impl FnMut() -> Accepted) -> bool {
        self.s.take_all(accept)
    }

    #[cfg(test)]
    pub(crate) fn hourly(&self) {
        self.s.hourly();
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop();
    }
}

/// One accept, or an error of the listener.
type Accepted = io::Result<(TcpStream, SocketAddr)>;

impl Shared {
    /// Has everything stop, for this reason if it is an error.
    fn halt(&self, why: Option<Error>) {
        {
            let mut fatal = lock(&self.fatal);
            self.stop.store(true, Ordering::SeqCst);
            if fatal.is_none() {
                *fatal = why;
            }
            self.done.notify_all();
        }
        self.waker.wake();
    }

    fn stopping(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    /// Writes a bug to the log, and once an hour that the disk has no room;
    /// counts every refusal.
    fn note(&self, f: &Fail) {
        if let Some(n) = Code::ALL.iter().position(|c| *c == f.code).and_then(|i| self.refused.get(i)) {
            n.fetch_add(1, Ordering::Relaxed);
        }
        if let Some(line) = f.log_line() {
            (self.log)(&line);
        }
        if let Some(line) = f.full_disk_line().filter(|_| !self.full_said.swap(true, Ordering::Relaxed)) {
            (self.log)(&line);
        }
    }

    fn accept(self: &Arc<Shared>, listeners: &[TcpListener]) {
        loop {
            let mut fds = vec![watch(self.waker.socket(), true, false)];
            fds.extend(listeners.iter().map(|l| watch(l, true, false)));
            if let Err(e) = poll(&mut fds, Duration::from_secs(60)) {
                return self.halt(Some(Error::with(cbb_core::en!("cannot wait for connections"), e)));
            }
            self.waker.clear();
            for (l, _) in listeners.iter().zip(fds.iter().skip(1)).filter(|(_, f)| ready(f).0) {
                if !self.take_all(|| l.accept()) {
                    return;
                }
            }
            if self.stopping() {
                return;
            }
        }
    }

    /// Accepts those who wait, though not without an end, because another
    /// listener may have some too; false when this one is of no use any more.
    fn take_all(self: &Arc<Shared>, mut accept: impl FnMut() -> Accepted) -> bool {
        let mut said = false;
        for _ in 0..256 {
            if self.stopping() {
                break;
            }
            match accept() {
                Ok((tcp, from)) => self.welcome(tcp, from),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => return true,
                Err(e) if passes(&e) => {
                    if !said {
                        (self.log)(&cbb_core::said!("mailbox: cannot accept a connection now: {e}"));
                        said = true;
                    }
                    // Until a connection ends and gives its file back.
                    std::thread::sleep(self.times.tick / 10);
                }
                Err(e) => {
                    self.halt(Some(Error::with(cbb_core::en!("cannot accept connections any more"), e)));
                    return false;
                }
            }
        }
        true
    }

    /// Gives a connection its thread, if its source may have one.
    fn welcome(self: &Arc<Shared>, tcp: TcpStream, from: SocketAddr) {
        // Behind a web server the source is known with the first request.
        let source = if self.source_header.is_some() { Source::Kept } else { Source::at(from.ip()) };
        let now = self.clock.boot();
        let seat = self.gate.work(source, HANDSHAKE, now).and_then(|()| self.gate.take(What::Setups, source, 1));
        let seat = match seat {
            Ok(s) => s,
            // A handshake is what there is no room for, so there is no answer.
            Err(f) => return self.note(&f),
        };
        *lock(&self.running) += 1;
        let s = self.clone();
        let run = move || {
            let _end = End(&s);
            let _ = tcp.set_nonblocking(false);
            s.serve(tcp, source, seat);
        };
        if let Err(e) = std::thread::Builder::new().name("client".into()).stack_size(STACK).spawn(run) {
            // The closure is gone, and End with it was never made.
            *lock(&self.running) -= 1;
            self.note(&Fail::why(Code::ServerFull, format!("no thread: {e}")));
        }
    }

    /// Answers the requests of one connection.
    fn serve(self: &Arc<Shared>, tcp: TcpStream, source: Source, seat: Held) {
        let until = Instant::now() + self.times.handshake;
        let tls = self.tls.as_ref().map(Tls::config);
        let Ok(mut wire) = Wire::accept(tcp, tls, until, self.stop.clone()) else { return };
        let mut seat = Seat { gate: self.gate.clone(), source, held: Some(seat) };
        loop {
            let mut stamp = None;
            let idle = Instant::now() + self.times.idle;
            let head = next(&mut wire, idle, self.times.head, || stamp = Some(self.boxes.arrive()));
            let mut head = match head {
                Ok(Some(h)) => h,
                Ok(None) => return wire.end(None),
                Err(f) => {
                    self.note(&f);
                    self.refuse(&mut wire, &f, false);
                    return wire.end(Some(self.times.drain));
                }
            };
            let arrived = stamp.unwrap_or_else(|| self.boxes.arrive());
            let start = Instant::now();
            let mut talk = Talk {
                s: self,
                wire: &mut wire,
                left: head.length.unwrap_or(0),
                waits: head.expects,
                seat: &mut seat,
                arrived,
                bytes: 0,
                keep: head.keep && !self.stopping(),
                begun: false,
            };
            let done = talk.answer(&mut head);
            let (left, bytes, keep, begun) = (talk.left, talk.bytes, talk.keep, talk.begun);
            let status = match &done {
                Ok(Next::Answered(status)) => *status,
                Ok(Next::Live(_)) => 200,
                Err(f) => f.code.status(),
            };
            if self.debug {
                (self.log)(&said_request(&head, bytes, status, start.elapsed(), done.as_ref().err()));
            }
            match done {
                Ok(Next::Answered(_)) if keep && seat.back() => {}
                Ok(Next::Answered(_)) => return wire.end(None),
                Ok(Next::Live(live)) => return self.go_live(wire, live),
                Err(f) => {
                    self.note(&f);
                    if begun {
                        // The end of the connection is all that can still
                        // tell the client that its answer is not whole.
                        return;
                    }
                    // What still comes of the body is thrown away, and the
                    // connection with it.
                    let keep = keep && left == 0 && f.code != Code::Slow;
                    let sent = self.refuse(&mut wire, &f, keep);
                    if !(keep && sent && seat.back()) {
                        return wire.end((left > 0).then_some(self.times.drain));
                    }
                }
            }
        }
    }

    /// Sends an error; false when the client does not take it.
    fn refuse(&self, wire: &mut Wire, f: &Fail, keep: bool) -> bool {
        let body = f.body(self.debug);
        let mut a = Answer::with(f.code.status(), CBOR, body.len() as u64);
        if let Some(w) = f.wait {
            a = a.header("Retry-After", w.to_string());
        }
        let mut b = a.head(self.clock.wall_ms(), keep).into_bytes();
        b.extend_from_slice(&body);
        wire.send(&b, Instant::now() + self.times.write).is_ok()
    }

    /// Hands the connection of an owner to the threads that watch them.
    fn go_live(self: &Arc<Shared>, wire: Wire, live: Live) {
        let (tcp, tls, early) = wire.split();
        let mut a = Answer::new(200);
        a.kind = Some(BYTES);
        let head = a.head(self.clock.wall_ms(), true);
        let (s, q) = (Arc::downgrade(self), live.queue.clone());
        let gone = move || {
            if let Some(s) = s.upgrade() {
                s.boxes.detach(&live.name, &q);
            }
        };
        match Conn::new(tcp, tls, live.queue, head.as_bytes(), &self.times, gone) {
            // A byte after the request ends the connection.
            Ok(c) if early => drop(c),
            Ok(c) => self.lives.add(c),
            // The connection broke meanwhile.
            Err(_) => {}
        }
    }

    /// Does what is due, until the server stops.
    fn look_after(&self) {
        let start = Instant::now();
        let (mut minute, mut hour) = (start, start);
        loop {
            {
                let g = lock(&self.fatal);
                if self.stopping() {
                    return;
                }
                let _ = self.done.wait_timeout(g, self.times.tick);
            }
            if self.stopping() {
                return;
            }
            for r in [self.boxes.expire(), self.boxes.expire_places()] {
                if let Err(f) = r {
                    self.note(&f);
                }
            }
            if minute.elapsed() >= Duration::from_secs(60) {
                minute = Instant::now();
                self.gate.sweep(self.clock.boot());
                if let Some(t) = &self.tls {
                    t.renew(&self.log);
                }
                if let Err(f) = self.boxes.save_clock() {
                    self.note(&f);
                }
            }
            if hour.elapsed() >= Duration::from_secs(3600) {
                hour = Instant::now();
                self.hourly();
            }
        }
    }

    /// Says how the server does, and how often each limit refused, but not
    /// whom.
    fn hourly(&self) {
        self.full_said.store(false, Ordering::Relaxed);
        let [boxes, bytes, lives] = self.boxes.counts();
        (self.log)(&cbb_core::said!("mailbox: {boxes} mailboxes, {bytes} bytes on the disk, {lives} live connections"));
        let refused: Vec<String> = Code::ALL
            .iter()
            .zip(&self.refused)
            .map(|(c, n)| (c, n.swap(0, Ordering::Relaxed)))
            .filter(|(_, n)| *n > 0)
            .map(|(c, n)| format!("{} {n}", c.text()))
            .collect();
        if !refused.is_empty() {
            (self.log)(&cbb_core::said!("mailbox: refused in the last hour: {}", refused.join(", ")));
        }
    }
}

/// The end of a connection's thread.
struct End<'a>(&'a Shared);

impl Drop for End<'_> {
    fn drop(&mut self) {
        *lock(&self.0.running) -= 1;
        self.0.ended.notify_all();
    }
}

/// The line of a request in debug mode: nothing in it tells whose it was.
fn said_request(h: &Head, bytes: u64, status: u16, took: Duration, f: Option<&Fail>) -> String {
    let what = match (h.method, Target::of(&h.path).ok()) {
        (Method::Get, Some(Target::Server)) => "server",
        (Method::Put, Some(Target::Box(_))) => "open",
        (Method::Delete, Some(Target::Box(_))) => "close",
        (Method::Get, Some(Target::Live(_))) => "live",
        (Method::Post, Some(Target::Live(_))) => "send",
        (Method::Get, Some(Target::Items(_))) => "list",
        (Method::Put, Some(Target::Item(..))) => "put",
        (Method::Get, Some(Target::Item(..))) => "get",
        (Method::Delete, Some(Target::Item(..))) => "drop",
        (Method::Put, Some(Target::Group(_))) => "group put",
        (Method::Get, Some(Target::Group(_))) => "group get",
        (Method::Put, Some(Target::Note(_, Note::Began))) => "group began",
        (Method::Delete, Some(Target::Note(_, Note::Began))) => "group not begun",
        (Method::Put, Some(Target::Note(_, Note::Used))) => "group used",
        _ => "another request",
    };
    let slot = match Target::of(&h.path) {
        Ok(Target::Item(_, slot, _)) => format!(" {}", slot.text()),
        _ => String::new(),
    };
    let why = f.map_or(String::new(), |f| format!(", {} {}", f.code.text(), f.details));
    cbb_core::said!("mailbox: {what}{slot}, {bytes} bytes: {status} in {} ms{}", took.as_millis(), why.trim_end())
}

/// The place that a connection takes: one of those that wait for a request,
/// or, while a body is on its way, one of those.
struct Seat {
    gate: Arc<Gate>,
    /// The connection's own source; behind a web server the web server.
    source: Source,
    held: Option<Held>,
}

impl Seat {
    /// Takes the place of a body.
    fn body(&mut self, source: Source) -> Result<()> {
        self.held = Some(self.gate.take(What::Bodies, source, 1)?);
        Ok(())
    }

    /// Goes back to waiting for a request; false when there is no place.
    fn back(&mut self) -> bool {
        if self.held.as_ref().is_some_and(|h| h.is(What::Setups)) {
            return true;
        }
        self.held = None;
        self.held = self.gate.take(What::Setups, self.source, 1).ok();
        self.held.is_some()
    }
}

/// The head of so many bytes in CBOR, in its shortest form.
fn bytes_head(n: u64) -> Vec<u8> {
    let b = n.to_be_bytes();
    let (kind, from) = match n {
        0..24 => return vec![0x40 | b[7]],
        24..0x100 => (0x58, 7),
        0x100..0x1_0000 => (0x59, 6),
        0x1_0000..0x1_0000_0000 => (0x5a, 4),
        _ => (0x5b, 0),
    };
    let mut out = vec![kind];
    out.extend_from_slice(b.get(from..).unwrap_or_default());
    out
}

/// An owner's connection on its way to the threads that watch them.
struct Live {
    name: cbb_core::mailbox::names::Name,
    queue: Arc<crate::live::Queue>,
}

enum Next {
    /// The answer is sent, with this status.
    Answered(u16),
    Live(Live),
}

/// One request under way.
struct Talk<'a> {
    s: &'a Arc<Shared>,
    wire: &'a mut Wire,
    /// What is still to come of the body.
    left: u64,
    /// Whether the client waits for a word before the body.
    waits: bool,
    seat: &'a mut Seat,
    arrived: Arrival,
    /// The bytes that went in or out, for the log.
    bytes: u64,
    /// Whether another request may follow.
    keep: bool,
    /// Whether the answer is on its way: then no other can come.
    begun: bool,
}

impl Talk<'_> {
    fn answer(&mut self, h: &mut Head) -> Result<Next> {
        let source = self.source(h)?;
        let place = Target::of(&h.path);
        let units = match (h.method, &place) {
            (Method::Put | Method::Delete, Ok(Target::Box(_) | Target::Group(_) | Target::Note(..))) => LASTING_REQUEST,
            (Method::Put | Method::Delete, Ok(Target::Item(_, slot, _))) if *slot != Slot::Copy => LASTING_REQUEST,
            _ => REQUEST,
        };
        self.s.gate.work(source, units, self.s.clock.boot())?;
        if self.s.stopping() {
            return Err(Fail::new(Code::Stopping).after(5));
        }
        let place = place?;
        let has_body = matches!(
            (h.method, place),
            (Method::Put, Target::Item(..) | Target::Group(_) | Target::Note(..)) | (Method::Post, Target::Live(_))
        );
        match h.length {
            None if has_body => return Err(Fail::new(Code::NoLength)),
            Some(0) if has_body => return Err(Fail::why(Code::Malformed, "an empty body")),
            Some(1..) if !has_body => return Err(Fail::why(Code::Malformed, "a body where none is expected")),
            _ => {}
        }
        let size = h.length.unwrap_or(0);
        let boxes = &self.s.boxes;
        match (h.method, place) {
            (Method::Get, Target::Server) => self.cbor(self.about()),
            (Method::Put, Target::Box(name)) => {
                let tier = boxes.open_box(&name, &h.token()?, h.entry()?.as_ref(), source)?;
                let mut e = Encoder::new();
                tier.encode(&mut e);
                self.cbor(e.finish())
            }
            (Method::Delete, Target::Box(name)) => {
                boxes.close_box(&name, &h.token()?)?;
                self.empty()
            }
            (Method::Get, Target::Live(name)) => {
                let queue = self.s.lives.queue();
                boxes.attach(&name, &h.token()?, source, &queue)?;
                Ok(Next::Live(Live { name, queue }))
            }
            (Method::Post, Target::Live(name)) => {
                let token = h.token()?;
                let meter = boxes.may_send(&name, &token, size)?;
                let held = self.s.gate.take(What::Waiting, source, size.max(LEAST))?;
                self.seat.body(source)?;
                let mut message = Vec::with_capacity(usize::try_from(size).unwrap_or(0));
                // It goes in here and out to the owner.
                self.receive(&|n| meter.pass(2 * n, self.s.clock.boot()), |b| {
                    message.extend_from_slice(b);
                    Ok(())
                })?;
                boxes.send(&name, &token, message, held)?;
                self.empty()
            }
            (Method::Get, Target::Items(name)) => self.list(boxes.list(&name, &h.token()?)?, source),
            (Method::Put, Target::Item(name, slot, tag)) => {
                let (token, life) = (h.token()?, h.life()?);
                let mut put = boxes.put(&name, &token, Wish { slot, tag, size, life }, source, self.arrived)?;
                self.seat.body(source)?;
                let meter = put.meter();
                self.receive(&|n| meter.pass(n, self.s.clock.boot()), |b| put.write(b))?;
                let (id, connected) = put.done()?;
                let mut e = Encoder::new();
                e.map(1 + usize::from(connected)).uint(0).bytes(&id.0);
                if connected {
                    e.uint(1).uint(1);
                }
                self.cbor(e.finish())
            }
            (Method::Get, Target::Item(name, slot, tag)) => self.item(h, &name, slot, &tag, source),
            (Method::Delete, Target::Item(name, slot, tag)) => {
                let token = h.token()?;
                let id = h.id("if-match")?.ok_or_else(|| Fail::why(Code::Malformed, "no If-Match"))?;
                boxes.drop_item(&name, &token, slot, &tag, &id)?;
                self.empty()
            }
            (Method::Put, Target::Group(p)) => {
                let mut put = boxes.put_copy(&p, self.shown(h)?, size, source, self.arrived)?;
                self.seat.body(source)?;
                self.receive(&|_| Duration::ZERO, |b| put.write(b))?;
                self.changed(put.done()?)
            }
            (Method::Get, Target::Group(p)) => self.group(boxes.read_place(&p)?, source),
            (Method::Put, Target::Note(p, note)) => {
                let shown = self.shown(h)?;
                boxes.may_note(&p, note, &shown, size)?;
                self.seat.body(source)?;
                let mut bytes = Vec::new();
                self.receive(&|_| Duration::ZERO, |b| {
                    bytes.extend_from_slice(b);
                    Ok(())
                })?;
                self.changed(boxes.put_note(&p, note, &shown, bytes, source)?)
            }
            (Method::Delete, Target::Note(p, Note::Began)) => {
                let token = h.token()?;
                let id = h.id("if-match")?.ok_or_else(|| Fail::why(Code::Malformed, "no If-Match"))?;
                boxes.drop_began(&p, token, id, source)?;
                self.empty()
            }
            _ => Err(Fail::new(Code::Unknown)),
        }
    }

    /// What a change of a place shows of its right.
    fn shown(&self, h: &Head) -> Result<Shown> {
        Ok(Shown { token: h.token()?, other: h.other()?, entry: h.entry()?, replaces: h.replaces()? })
    }

    /// The answer to a put of a copy or of a note.
    fn changed(&mut self, id: Id) -> Result<Next> {
        let mut e = Encoder::new();
        e.map(1).uint(0).bytes(&id.0);
        self.cbor(e.finish())
    }

    /// The copy of a group and its notes. The copy goes from the disk to the
    /// client in pieces, between the head of the map and the rest of it.
    fn group(&mut self, g: Given, source: Source) -> Result<Next> {
        let notes = [(3, &g.state.began), (5, &g.state.used)];
        let notes = || notes.iter().filter_map(|(k, n)| n.as_ref().map(|n| (*k, n)));
        let mut head = Encoder::new();
        head.map(if g.copy.is_some() { 3 } else { 0 } + 2 * notes().count());
        let mut head = head.finish();
        let mut rest = Vec::new();
        let mut put = |k: u64, f: &dyn Fn(&mut Encoder)| {
            let mut e = Encoder::new();
            e.uint(k);
            f(&mut e);
            rest.append(&mut e.finish());
        };
        if let Some((i, _)) = &g.copy {
            put(1, &|e| {
                e.bytes(&i.id.0).uint(2).uint(g.lay / 1000);
            });
        }
        for (k, (id, b)) in notes() {
            put(k, &|e| {
                e.bytes(b).uint(k + 1).bytes(&id.0);
            });
        }
        let (size, file) = g.copy.map_or((0, None), |(i, f)| (i.size, Some(f)));
        if file.is_some() {
            head.push(0);
            head.append(&mut bytes_head(size));
        }
        self.seat.body(source)?;
        let all = (head.len() + rest.len()) as u64 + size;
        let mut file = file.map(|f| f.take(size));
        let none: &mut dyn Read = &mut std::io::empty();
        let file: &mut dyn Read = file.as_mut().map_or(none, |f| f);
        self.give(Answer::with(200, CBOR, all), &mut (&head[..]).chain(file).chain(&rest[..]), all, &|_| Duration::ZERO)
    }

    /// Whom the request is charged to.
    fn source(&self, h: &Head) -> Result<Source> {
        match &self.s.source_header {
            None => Ok(self.seat.source),
            Some(name) => {
                let a: Option<IpAddr> = h.one(name)?.and_then(|v| v.parse().ok());
                Ok(a.map_or(Source::Unknown, Source::at))
            }
        }
    }

    /// What the server takes.
    fn about(&self) -> Vec<u8> {
        let (boxes, mut e) = (&self.s.boxes, Encoder::new());
        let entry = boxes.needs_entry();
        e.map(2 + usize::from(entry));
        if entry {
            e.uint(0).uint(1);
        }
        e.uint(1).array(boxes.tiers().len());
        for t in boxes.tiers() {
            t.encode(&mut e);
        }
        e.uint(2).uint(self.s.boxes.group_max());
        e.finish()
    }

    /// Reads the whole body, piece by piece, no faster than wait says.
    fn receive(&mut self, wait: &dyn Fn(u64) -> Duration, mut take: impl FnMut(&[u8]) -> Result<()>) -> Result<()> {
        let mut pace = Pace::start(&self.s.times);
        if self.waits && self.wire.unread().is_empty() {
            self.wire.send(b"HTTP/1.1 100 Continue\r\n\r\n", pace.until()).map_err(broke)?;
        }
        while self.left > 0 {
            if self.wire.unread().is_empty() && !self.wire.more(pace.until(), false).map_err(broke)? {
                return Err(Fail::why(Code::Slow, "the body broke off"));
            }
            let b = self.wire.unread();
            let n = usize::try_from(self.left).unwrap_or(usize::MAX).min(b.len()).min(PIECE);
            take(b.get(..n).unwrap_or_default())?;
            self.wire.take(n);
            let n = n as u64;
            self.left -= n;
            self.bytes += n;
            pace.moved(n);
            pace.wait(wait(n));
        }
        Ok(())
    }

    fn send(&mut self, a: Answer, body: &[u8]) -> Result<Next> {
        let mut b = a.head(self.s.clock.wall_ms(), self.keep).into_bytes();
        b.extend_from_slice(body);
        self.begun = true;
        self.wire.send(&b, Instant::now() + self.s.times.write).map_err(broke)?;
        Ok(Next::Answered(a.status))
    }

    fn empty(&mut self) -> Result<Next> {
        self.send(Answer::new(204), &[])
    }

    fn cbor(&mut self, body: Vec<u8>) -> Result<Next> {
        self.send(Answer::with(200, CBOR, body.len() as u64), &body)
    }

    fn list(&mut self, (items, more): (Vec<(Slot, Tag, crate::disk::Item)>, bool), source: Source) -> Result<Next> {
        let now = self.s.boxes.now();
        let mut e = Encoder::new();
        e.map(1 + usize::from(more)).uint(0).array(items.len());
        for (slot, tag, i) in items {
            e.map(6).uint(0).text(slot.text()).uint(1).bytes(&tag.0).uint(2).bytes(&i.id.0).uint(3).uint(i.size);
            e.uint(4).uint(now.saturating_sub(i.arrived)).uint(5).uint(i.until.saturating_sub(now));
        }
        if more {
            e.uint(1).uint(1);
        }
        let body = e.finish();
        if body.len() <= SMALL {
            return self.cbor(body);
        }
        self.seat.body(source)?;
        let a = Answer::with(200, CBOR, body.len() as u64);
        self.give(a, &mut &body[..], body.len() as u64, &|_| Duration::ZERO)
    }

    fn item(
        &mut self,
        h: &Head,
        name: &cbb_core::mailbox::names::Name,
        slot: Slot,
        tag: &Tag,
        source: Source,
    ) -> Result<Next> {
        let boxes = &self.s.boxes;
        let (item, meter) = boxes.item(name, &h.token()?, slot, tag)?;
        let from = h.range().filter(|(from, id)| *id == item.id && *from < item.size).map(|(from, _)| from);
        self.seat.body(source)?;
        let start = from.unwrap_or(0);
        let mut file = boxes.read(name, slot, tag, &item.id, start)?;
        let left = item.size - start;
        let lay = boxes.now().saturating_sub(item.arrived);
        let mut a = Answer::with(if from.is_some() { 206 } else { 200 }, BYTES, left)
            .header("ETag", format!("\"{}\"", hex(&item.id.0)))
            .header("CBB-Lay", lay.to_string());
        if from.is_some() {
            a = a.header("Content-Range", format!("bytes {start}-{}/{}", item.size - 1, item.size));
        }
        self.give(a, &mut file, left, &|n| meter.pass(n, self.s.clock.boot()))
    }

    /// Sends an answer with a long body.
    fn give(&mut self, a: Answer, from: &mut dyn Read, mut left: u64, wait: &dyn Fn(u64) -> Duration) -> Result<Next> {
        let mut pace = Pace::start(&self.s.times);
        let status = a.status;
        let mut out = a.head(self.s.clock.wall_ms(), self.keep).into_bytes();
        self.begun = true;
        let mut buf = vec![0; PIECE];
        while left > 0 {
            let n = usize::try_from(left).unwrap_or(usize::MAX).min(PIECE);
            let piece = buf.get_mut(..n).unwrap_or_default();
            if let Err(e) = from.read_exact(piece) {
                return Err(Fail::disk("cannot read an item", e));
            }
            out.extend_from_slice(piece);
            self.wire.send(&out, pace.until().min(Instant::now() + self.s.times.write)).map_err(broke)?;
            out.clear();
            let n = n as u64;
            left -= n;
            self.bytes += n;
            pace.moved(n);
            pace.wait(wait(n));
        }
        Ok(Next::Answered(status))
    }
}

/// A connection that broke, or took too long.
fn broke(c: Cut) -> Fail {
    match c {
        Cut::Time | Cut::Stopped => Fail::new(Code::Slow),
        Cut::Gone(e) => Fail::why(Code::Slow, format!("the connection broke: {e}")),
    }
}
