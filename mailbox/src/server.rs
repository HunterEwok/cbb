// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The server itself: it accepts connections and looks after what is due. A
//! device's connection has a thread for its handshake, then the few threads of
//! [`crate::live`] watch it. The requests of a web server in front are answered
//! here, on a thread of each connection.

use std::io;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use cbb_core::error::{Error, Result as CoreResult};
use cbb_core::mailbox::address::SecretPath;

use crate::boxes::{Boxes, Settings};
use crate::budget::{HANDSHAKE, Source};
use crate::clock::Clock;
use crate::desk::{Asked, Desk, Does, Hour, Said, Takes};
use crate::disk::Disk;
use crate::fail::{Code, Fail, Result};
use crate::gate::{Gate, Held, What};
use crate::http::{Answer, next};
use crate::limits::{Tier, Times, Totals, check_tier};
use crate::line::Line;
use crate::live::{Conn, Lives, Queue};
use crate::net::{Cut, Pace, Wire, greet};
use crate::sys::{Waker, poll, ready, watch};
use crate::tls::{Keys, Tls};
use crate::{Log, lock};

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
    /// The words with which a path begins; without any the server answers
    /// everybody.
    pub paths: Vec<SecretPath>,
    /// The server is for everybody: no source may take more than its share of
    /// what lasts.
    pub shares: bool,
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
/// How long a stop waits for the requests under way.
pub const LAST: Duration = Duration::from_secs(10);

struct Shared {
    desk: Arc<Desk>,
    lives: Lives,
    tls: Option<Tls>,
    waker: Waker,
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
    let short = [libc::EMFILE, libc::ENFILE, libc::ENOBUFS, libc::ENOMEM, libc::EPROTO, libc::EPERM];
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
        let shares = cfg.shares;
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
        let set = Settings { tiers: cfg.tiers };
        let boxes = Boxes::open(disk, gate.clone(), cfg.clock.clone(), set, &cfg.log)?;
        let system = |e| Error::with(cbb_core::en!("cannot start the server"), e);
        let listeners = listen(cfg.listen)?;
        let addr = listeners.first().map(TcpListener::local_addr).transpose().map_err(system)?.unwrap_or(cfg.listen);
        let desk = Desk {
            boxes: Arc::new(boxes),
            gate,
            paths: cfg.paths,
            source_header,
            times: cfg.times,
            debug: cfg.debug,
            clock: cfg.clock,
            log: cfg.log,
            crew: Arc::default(),
            stop: Arc::default(),
            hour: Hour::default(),
        };
        let s = Arc::new(Shared {
            lives: Lives::start(totals.live.saturating_add(totals.handshakes), &desk.log).map_err(system)?,
            desk: Arc::new(desk),
            tls,
            waker: Waker::new().map_err(system)?,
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
        (server.s.desk.log)(&cbb_core::said!("mailbox: listening on {}", server.addr));
        Ok(server)
    }

    pub fn port(&self) -> u16 {
        self.addr.port()
    }

    /// The SHA-256 of the server's public key; none behind a web server.
    pub fn key(&self) -> Option<[u8; 32]> {
        self.s.tls.as_ref().map(Tls::key)
    }

    /// The mailboxes, the bytes on the disk and the live connections.
    pub fn counts(&self) -> [u64; 3] {
        self.s.desk.boxes.counts()
    }

    /// Waits until the server ends by itself, or until stop: then without an
    /// error.
    pub fn wait(&self) -> Option<Error> {
        let mut fatal = lock(&self.s.fatal);
        while fatal.is_none() && !self.s.desk.stopping() {
            fatal = self.s.done.wait(fatal).unwrap_or_else(|e| e.into_inner());
        }
        fatal.take()
    }

    /// Ends the connections and the server. What is on the disk stays.
    pub fn stop(&self) {
        self.s.halt(None);
        // Held to the end: whoever else stops it waits until the folder is free.
        let mut threads = lock(&self.threads);
        if threads.is_empty() {
            return;
        }
        for t in threads.drain(..) {
            let _ = t.join();
        }
        let desk = &self.s.desk;
        desk.boxes.stop();
        self.s.lives.wake();
        let all = desk.crew.wait(Instant::now() + LAST);
        self.s.lives.stop();
        if let Err(f) = desk.boxes.save_clock() {
            desk.note(&f);
        }
        if all {
            // Nobody writes any more: the next server may have the folder,
            // also before the last thread is quite gone.
            desk.boxes.leave();
        }
        (desk.log)("mailbox: stopped");
    }

    #[cfg(test)]
    pub(crate) fn boxes(&self) -> &Boxes {
        &self.s.desk.boxes
    }

    #[cfg(test)]
    pub(crate) fn gate(&self) -> &Arc<Gate> {
        &self.s.desk.gate
    }

    #[cfg(test)]
    pub(crate) fn accept_from(&self, accept: impl FnMut() -> Accepted) -> bool {
        self.s.take_all(accept)
    }

    #[cfg(test)]
    pub(crate) fn hourly(&self) {
        self.s.desk.hourly();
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
            self.desk.stop.store(true, Ordering::SeqCst);
            if fatal.is_none() {
                *fatal = why;
            }
            self.done.notify_all();
        }
        self.waker.wake();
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
            if self.desk.stopping() {
                return;
            }
        }
    }

    /// Accepts those who wait, though not without an end, because another
    /// listener may have some too; false when this one is of no use any more.
    fn take_all(self: &Arc<Shared>, mut accept: impl FnMut() -> Accepted) -> bool {
        let mut said = false;
        for _ in 0..256 {
            if self.desk.stopping() {
                break;
            }
            match accept() {
                Ok((tcp, from)) => self.welcome(tcp, from),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => return true,
                Err(e) if passes(&e) => {
                    if !said {
                        (self.desk.log)(&cbb_core::said!("mailbox: cannot accept a connection now: {e}"));
                        said = true;
                    }
                    // Until a connection ends and gives its file back.
                    std::thread::sleep(self.desk.times.tick / 10);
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
        let desk = &self.desk;
        // Behind a web server the source is known with the first request.
        let source = if desk.source_header.is_some() { Source::Kept } else { Source::at(from.ip()) };
        let now = desk.clock.boot();
        let seat = desk.gate.work(source, HANDSHAKE, now).and_then(|()| desk.gate.take(What::Setups, source, 1));
        let seat = match seat {
            Ok(s) => s,
            // A handshake is what there is no room for, so there is no answer.
            Err(f) => return desk.note(&f),
        };
        let s = self.clone();
        let run = move || {
            if tcp.set_nonblocking(false).is_err() {
                return;
            }
            match &s.tls {
                Some(tls) => s.greet(tcp, tls, source, seat),
                None => s.serve(tcp, source, seat),
            }
        };
        if let Err(e) = desk.crew.run("client", run) {
            desk.note(&Fail::why(Code::ServerFull, format!("no thread: {e}")));
        }
    }

    /// Does the handshake of a device and hands its connection to the threads that
    /// watch them.
    fn greet(&self, tcp: TcpStream, tls: &Tls, source: Source, seat: Held) {
        let desk = &self.desk;
        let until = Instant::now() + desk.times.greeting;
        let Ok(session) = greet(&tcp, tls.config(), until, &desk.stop) else { return };
        let l = self.lives.least();
        // Else the connection broke meanwhile.
        if let Ok(line) = Line::new(tcp, session, desk.clone(), source, seat, l.waker()) {
            l.add(Box::new(line));
        }
    }

    /// Answers the requests of a web server in front, one after another.
    fn serve(&self, tcp: TcpStream, own: Source, seat: Held) {
        let desk = &self.desk;
        let Ok(mut wire) = Wire::new(tcp, desk.stop.clone()) else { return };
        let mut seat = Some(seat);
        loop {
            let mut stamp = None;
            let idle = Instant::now() + desk.times.idle;
            let head = next(&mut wire, idle, desk.times.greeting, || stamp = Some(desk.boxes.now()));
            let mut head = match head {
                Ok(Some(h)) => h,
                Ok(None) => return wire.end(None),
                Err(f) => {
                    desk.note(&f);
                    self.send(&mut wire, &desk.refusal(&f, !desk.paths.is_empty()), false);
                    return wire.end(Some(desk.times.drain));
                }
            };
            let arrived = stamp.unwrap_or_else(|| desk.boxes.now());
            let start = Instant::now();
            let stranger = desk.takes_off(&mut head);
            let asked = Asked::of(&head);
            let mut left = head.length.unwrap_or(0);
            let l = self.lives.least();
            let done = match desk.begin(&head, own, arrived, || Queue::new(l.waker())) {
                Ok(Does::Says(said)) => Ok(said),
                Ok(Does::Waits(work)) => work(),
                Ok(Does::Takes(takes)) => {
                    // A body has a place of its own.
                    seat = None;
                    self.receive(&mut wire, *takes, &mut left, head.expects)
                }
                Ok(Does::Lives(live)) => {
                    desk.said(asked, 0, 200, start.elapsed(), None);
                    let (tcp, early) = wire.split();
                    let head = desk.lives().text(desk.clock.wall_ms(), true);
                    // Else the connection broke meanwhile, or a byte after the
                    // request ended it.
                    if let Ok(c) = Conn::new(tcp, head, live.queue.clone(), Box::new(live), desk.times)
                        && !early
                    {
                        l.add(Box::new(c));
                    }
                    return;
                }
                Err(f) => Err(f),
            };
            let bytes = head.length.unwrap_or(0) - left;
            let f = done.as_ref().err();
            // What still comes of the body is thrown away, and the connection
            // with it.
            let mut keep = head.keep && !desk.stopping() && left == 0 && f.is_none_or(|f| f.code != Code::Slow);
            if keep && seat.is_none() {
                seat = desk.gate.take(What::Setups, own, 1).ok();
                keep = seat.is_some();
            }
            let status = f.map_or(200, |f| f.code.status());
            desk.said(asked, bytes, status, start.elapsed(), f);
            let answer = match done {
                Ok(said) => desk.done(said),
                Err(f) => {
                    desk.note(&f);
                    desk.refusal(&f, stranger)
                }
            };
            if !self.send(&mut wire, &answer, keep) || !keep {
                return wire.end((left > 0).then_some(desk.times.drain));
            }
        }
    }

    /// Sends an answer; false when the client does not take it.
    fn send(&self, wire: &mut Wire, a: &Answer, keep: bool) -> bool {
        let text = a.text(self.desk.clock.wall_ms(), keep);
        wire.send(&text, Instant::now() + self.desk.times.write).is_ok()
    }

    /// Reads a whole body, no faster than its mailbox takes it.
    fn receive(&self, wire: &mut Wire, mut takes: Takes, left: &mut u64, waits: bool) -> Result<Said> {
        let mut pace = Pace::start(&self.desk.times);
        if waits && wire.unread().is_empty() {
            wire.send(b"HTTP/1.1 100 Continue\r\n\r\n", pace.until()).map_err(broke)?;
        }
        while *left > 0 {
            if wire.unread().is_empty() && !wire.more(pace.until(), false).map_err(broke)? {
                break;
            }
            let b = wire.unread();
            let n = usize::try_from(*left).unwrap_or(usize::MAX).min(b.len());
            let wait = takes.take(b.get(..n).unwrap_or_default())?;
            wire.take(n);
            *left -= n as u64;
            pace.moved(n as u64);
            std::thread::sleep(pace.hold(wait));
        }
        takes.end()
    }

    /// Does what is due, until the server stops.
    fn look_after(&self) {
        let start = Instant::now();
        let (mut minute, mut hour) = (start, start);
        loop {
            {
                let g = lock(&self.fatal);
                if self.desk.stopping() {
                    return;
                }
                let _ = self.done.wait_timeout(g, self.desk.times.tick);
            }
            if self.desk.stopping() {
                return;
            }
            if let Err(f) = self.desk.boxes.expire() {
                self.desk.note(&f);
            }
            if minute.elapsed() >= Duration::from_secs(60) {
                minute = Instant::now();
                self.desk.gate.sweep(self.desk.clock.boot());
                if let Some(t) = &self.tls {
                    t.renew(&self.desk.log);
                }
                if let Err(f) = self.desk.boxes.save_clock() {
                    self.desk.note(&f);
                }
            }
            if hour.elapsed() >= Duration::from_secs(3600) {
                hour = Instant::now();
                self.desk.hourly();
            }
        }
    }
}

/// A connection that broke, or took too long.
fn broke(c: Cut) -> Fail {
    match c {
        Cut::Time | Cut::Stopped => Fail::new(Code::Slow),
        Cut::Gone(e) => Fail::why(Code::Slow, format!("the connection broke: {e}")),
    }
}
