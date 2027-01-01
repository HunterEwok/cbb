// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The way of a group over the local network: TCP with TLS 1.3 between any two
//! of its devices. The rules are the core's ([`cbb_core::bus::link`]); here
//! are the sockets, the threads and the TLS.
//!
//! A thread of each connection reads and another writes; one more has the
//! clock of the rules, and each open port one that waits for connections. The
//! certificates are made for this one use and say nothing; that the other end
//! is of the group shows inside the connection, before the bus says anything
//! ([`cbb_core::bus::recognition`]).
//!
//! The app may carry a connection itself in place of a socket ([`Lan::carry`]).

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use cbb_core::bus::DeviceId;
use cbb_core::bus::link::{Act, Conn, Links, Tag, Way, Why};
use cbb_core::bus::recognition::{EXPORTER, Exported, Marks, Place, Shared as Recognized};
use cbb_core::bus::transport::{Address, Door, Guest, Path, SendError, To, Transport};
use cbb_core::bytes::sha256;
use cbb_core::certs::{new_key, self_signed, signing_key};
use cbb_core::error::{Context, Error, Result};
use cbb_core::tls::rustls::pki_types::UnixTime;
use cbb_core::tls::rustls::time_provider::TimeProvider;
use cbb_core::tls::{self, Session, rustls};

use super::{Clock, Waker, lock, show};
use crate::Log;
use crate::mailbox::this_device;

pub mod copies;
pub mod wire;

use wire::{Carried, Out, Wire};

/// What the two ends of a connection speak, as ALPN names it: the messages
/// of the bus in frames ([`cbb_core::bus::link`]). Another version of them
/// gets another name.
const PROTOCOL: &[u8] = b"cbb/5";
/// The same between a new device and the host ([`Way::Door`]), which prove
/// nothing to each other before the bus does.
const JOINING: &[u8] = b"cbb-join/1";

/// The name of a way in the TLS.
fn protocol(way: Way) -> &'static [u8] {
    match way {
        Way::Group => PROTOCOL,
        Way::Door => JOINING,
    }
}

/// The port, where nothing else is set and it is free.
pub const PORT: u16 = 8764;

/// How long one address, the TLS and a write may take.
const CONNECT: Duration = Duration::from_secs(5);
const HANDSHAKE: Duration = Duration::from_secs(10);
const WRITE: Duration = Duration::from_secs(15);
/// The addresses tried of one place.
const MAX_ADDRESSES: usize = 8;
/// What one line of the log about a stranger or a place says once in this
/// time, and how many of them are remembered.
const QUIET: Duration = Duration::from_secs(600);
const MAX_QUIET: usize = 256;
/// How long the return keys of the devices that are not up to date are tried
/// on unknown places in one step, and how long at once: the connections wait
/// meanwhile. The next step goes on with the devices after them.
const SEARCH: Duration = Duration::from_millis(250);
const SLICE: Duration = Duration::from_millis(10);
/// How long the clock of the rules sleeps at most: somebody may set the time.
const NAP: Duration = Duration::from_secs(60);

/// Which connections the device takes and makes.
pub trait Gate: Send + Sync {
    /// Whether a connection from `remote` that arrived at `local` may stay.
    /// On a port of both kinds an IPv4 address comes as IPv6 ([`plain`]).
    fn takes(&self, local: SocketAddr, remote: SocketAddr) -> bool;

    /// Whether this device may connect to `remote`.
    fn dials(&self, remote: IpAddr) -> bool;
}

/// Every address of a local network, and those of this device itself.
pub struct Home {
    /// Whether 100.64.0.0/10 is one: some providers and tunnels use it.
    pub cgnat: bool,
}

impl Gate for Home {
    fn takes(&self, _: SocketAddr, remote: SocketAddr) -> bool {
        self.dials(remote.ip())
    }

    fn dials(&self, remote: IpAddr) -> bool {
        match plain(remote) {
            IpAddr::V4(a) => {
                let shared = a.octets()[0] == 100 && a.octets()[1] & 0xc0 == 64;
                a.is_private() || a.is_link_local() || a.is_loopback() || (self.cgnat && shared)
            }
            IpAddr::V6(a) => a.is_unique_local() || a.is_unicast_link_local() || a.is_loopback(),
        }
    }
}

/// An IPv4 address that arrives as IPv6 (`::ffff:a.b.c.d`), as IPv4.
pub fn plain(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(a) => a.to_ipv4_mapped().map_or(ip, IpAddr::V4),
        v4 @ IpAddr::V4(_) => v4,
    }
}

/// One connection's way out. Its writer thread alone writes to the wire.
struct Line {
    wire: Box<dyn Wire>,
    session: Mutex<Session>,
    queue: Mutex<Queue>,
    ready: Condvar,
}

#[derive(Default)]
struct Queue {
    frames: VecDeque<Vec<u8>>,
    /// The TLS has something to say itself.
    flush: bool,
    ends: bool,
}

impl Line {
    fn push(&self, f: impl FnOnce(&mut Queue)) {
        f(&mut lock(&self.queue));
        self.ready.notify_all();
    }

    /// The next bytes to encrypt; None at the end.
    fn next(&self) -> Option<Vec<u8>> {
        let mut q = lock(&self.queue);
        while q.frames.is_empty() && !q.flush && !q.ends {
            q = self.ready.wait(q).unwrap_or_else(PoisonError::into_inner);
        }
        if q.frames.is_empty() && !std::mem::take(&mut q.flush) {
            return None;
        }
        Some(q.frames.pop_front().unwrap_or_default())
    }
}

/// The lines of the log said lately.
#[derive(Default)]
struct Said(HashMap<String, Instant>);

impl Said {
    fn is_new(&mut self, line: &str) -> bool {
        let now = Instant::now();
        self.0.retain(|_, at| now.duration_since(*at) < QUIET);
        if self.0.contains_key(line) || self.0.len() >= MAX_QUIET {
            return false;
        }
        self.0.insert(line.to_owned(), now);
        true
    }
}

/// An open port.
struct Port {
    number: u16,
    /// The threads that wait there, and where to knock so that they look up.
    ears: Vec<(SocketAddr, JoinHandle<()>)>,
}

#[derive(Default)]
struct State {
    links: Links,
    lines: BTreeMap<Conn, Arc<Line>>,
    /// The addresses of the connections, for the log.
    addrs: BTreeMap<Conn, SocketAddr>,
    port: Option<Port>,
    /// Counts the ports opened: a thread of an earlier one ends.
    opened: u64,
    /// The step of the marks, and how long the return keys were tried in it.
    searched: (u64, Duration),
    /// The group takes no further step, or the engine closes.
    over: bool,
}

struct Shared {
    state: Mutex<State>,
    /// The clock of the rules has something new to look at.
    due: Condvar,
    /// The bus took messages, so a reader may go on.
    room: Condvar,
    clock: Clock,
    waker: Waker,
    gate: Box<dyn Gate>,
    log: Log,
    said: Mutex<Said>,
    /// Held while the port opens.
    opening: Mutex<()>,
    /// The copy of the group for whoever has its recovery key, and who had it.
    gives: Mutex<Option<copies::Gives>>,
    given: Mutex<copies::Given>,
    /// The connections that the app carries, by its names for them.
    wires: Mutex<HashMap<String, Arc<Carried>>>,
}

/// This end of a connection that the app carries. The app forgets it with the
/// connection.
struct Ours {
    lan: Lan,
    name: String,
    wire: Arc<Carried>,
}

impl Drop for Ours {
    fn drop(&mut self) {
        self.shut();
    }
}

impl Wire for Ours {
    fn next(&self, buf: &mut [u8]) -> io::Result<usize> {
        self.wire.next(buf)
    }

    fn put(&self, bytes: &[u8]) -> io::Result<()> {
        self.wire.put(bytes)
    }

    fn read_limit(&self, limit: Option<Duration>) -> io::Result<()> {
        self.wire.read_limit(limit)
    }

    fn write_limit(&self, limit: Option<Duration>) -> io::Result<()> {
        self.wire.write_limit(limit)
    }

    fn shut(&self) {
        let mut wires = lock(&self.lan.0.wires);
        // Another one may have the name by now.
        if wires.get(&self.name).is_some_and(|w| Arc::ptr_eq(w, &self.wire)) {
            wires.remove(&self.name);
        }
        drop(wires);
        self.wire.shut();
    }
}

/// The way over the local network; every copy is the same one.
#[derive(Clone)]
pub struct Lan(Arc<Shared>);

#[derive(Debug)]
struct SystemClock;

impl TimeProvider for SystemClock {
    fn current_time(&self) -> Option<UnixTime> {
        SystemTime::now().duration_since(UNIX_EPOCH).ok().map(UnixTime::since_unix_epoch)
    }
}

/// The system's clock for a TLS.
pub fn tls_clock() -> tls::Clock {
    Arc::new(SystemClock)
}

/// The addresses of a place in the order they are tried. A link-local one
/// comes last: it works on one interface only.
fn in_order(mut addrs: Vec<SocketAddr>) -> Vec<SocketAddr> {
    addrs.sort_by_key(|a| {
        let turn = match a.ip() {
            IpAddr::V4(_) => 0,
            IpAddr::V6(v) if !v.is_unicast_link_local() => 1,
            IpAddr::V6(_) => 2,
        };
        (turn, *a)
    });
    addrs.dedup();
    addrs.truncate(MAX_ADDRESSES);
    addrs
}

/// A certificate for one use, and its key.
fn throw_away() -> Result<(Vec<u8>, Vec<u8>)> {
    let key = new_key()?;
    Ok((self_signed("cbb", &signing_key(&key)?)?, key))
}

/// What this device offers whoever connects to it.
fn serves() -> Result<rustls::ServerConfig> {
    let (cert, key) = throw_away()?;
    let mut config = tls::server(&cert, &key, PROTOCOL, &tls_clock())?;
    config.alpn_protocols.push(JOINING.to_vec());
    Ok(config)
}

/// The TLS of a connection that this device makes, and what it calls it.
fn calls(way: Way) -> Result<(Session, Tag)> {
    let (cert, key) = throw_away()?;
    let config = tls::client(&cert, &key, protocol(way), &tls_clock())?;
    Ok((Session::exporting_client(config, tls::server_name())?, sha256(&cert)))
}

/// Whom a connection is with, for the log: one that the app carries has no address.
fn whom(at: Option<SocketAddr>) -> String {
    at.map_or_else(|| "a device that the app reaches".into(), |a| plain(a.ip()).to_string())
}

/// Does the handshake, all of it before `limit` is over: a peer that sends a
/// byte now and then gets no longer.
fn shake(s: &mut Session, wire: &dyn Wire, limit: Duration) -> Result<()> {
    let until = Instant::now() + limit;
    let what = "the TLS connection failed";
    let mut buf = vec![0u8; 16 << 10];
    loop {
        let left = until.saturating_duration_since(Instant::now()).max(Duration::from_millis(1));
        wire.write_limit(Some(left)).context(what)?;
        wire.read_limit(Some(left)).context(what)?;
        wire.put(&s.take_outgoing()).context(what)?;
        if !s.is_handshaking() {
            break;
        }
        let n = match wire.next(&mut buf) {
            _ if Instant::now() >= until => Err(io::ErrorKind::TimedOut.into()),
            Ok(0) => Err(io::ErrorKind::UnexpectedEof.into()),
            read => read,
        };
        let read = buf.get(..n.context(what)?).unwrap_or_default();
        if let Err(e) = s.feed(read) {
            // The alert that tells the other end why.
            drop(wire.put(&s.take_outgoing()));
            return Err(e);
        }
    }
    wire.read_limit(None).context(what)?;
    wire.write_limit(Some(WRITE)).context(what)
}

impl Lan {
    /// The way with nobody on it yet. `waker` tells the group's thread that
    /// something came; `clock` is the group's own.
    pub fn new(clock: Clock, waker: Waker, gate: Box<dyn Gate>, log: Log) -> io::Result<Lan> {
        let shared = Arc::new(Shared {
            state: Mutex::default(),
            due: Condvar::new(),
            room: Condvar::new(),
            clock,
            waker,
            gate,
            log,
            said: Mutex::default(),
            opening: Mutex::default(),
            gives: Mutex::default(),
            given: Mutex::default(),
            wires: Mutex::default(),
        });
        let lan = Lan(shared);
        let me = lan.clone();
        std::thread::Builder::new().name("cbb-lan".into()).spawn(move || me.keep_time())?;
        Ok(lan)
    }

    /// What the group sends and gets over it.
    pub fn transport(&self) -> Box<dyn Transport> {
        Box::new(self.clone())
    }

    fn now(&self) -> u64 {
        (self.0.clock)()
    }

    fn state(&self) -> MutexGuard<'_, State> {
        lock(&self.0.state)
    }

    fn log(&self, line: &str) {
        (self.0.log)(line);
    }

    /// Logs what may repeat all day once in a while.
    pub(super) fn log_once(&self, line: &str) {
        if lock(&self.0.said).is_new(line) {
            self.log(line);
        }
    }

    /// The state, with the rules told what time it is.
    fn timed(&self) -> MutexGuard<'_, State> {
        let mut s = self.state();
        self.tell_time(&mut s);
        s
    }

    fn tell_time(&self, s: &mut State) {
        s.links.time_of_day(self.now(), show::time_of_day().map(|ms| ms / 1000));
    }

    /// The marks this device announces itself with at `place`, and what they
    /// are of: when that is another one, there are others. None while it does
    /// not know the time.
    pub fn marks(&self, place: &Place) -> Option<((u64, u64), Marks)> {
        self.timed().links.marks(self.now(), place)
    }

    /// Whether this device is in no group yet and waits for a host to find it.
    pub fn is_new(&self) -> bool {
        self.state().links.is_new()
    }

    /// A place whose clock is off, or else the one here, and by how many
    /// minutes it is ahead.
    pub fn clock_off(&self) -> Option<(String, i64)> {
        self.state().links.clock_off().map(|(name, off)| (name.to_owned(), off))
    }

    /// The places a person or the app named that did not prove to be of the
    /// group.
    pub fn unproven(&self) -> Vec<String> {
        self.state().links.unproven()
    }

    /// How many places on the network are of nobody this device knows.
    pub fn strange(&self) -> usize {
        self.state().links.strange()
    }

    /// The places on the network that this device knows and may connect to now, each by
    /// its addresses.
    pub fn places(&self) -> Vec<Vec<SocketAddr>> {
        let port = self.port();
        let places = self.state().links.places(port);
        places.iter().map(|p| self.allowed(p)).filter(|p| !p.is_empty()).collect()
    }

    /// The device `name` is at `addrs`, as a person or the app says. The
    /// addresses the device may not connect to are left out.
    pub fn found(&self, name: &str, addrs: &[SocketAddr]) {
        self.find(name, addrs, None);
    }

    /// Somebody announced themselves on the network as `name`, at `addrs`:
    /// with marks of the group, it is a place to connect to.
    pub fn announced(&self, name: &str, addrs: &[SocketAddr], place: Place, marks: Marks) {
        self.find(name, addrs, Some((place, marks)));
    }

    /// A new device announced itself on the network as `name`, at `addrs`: a
    /// place to look for the device whose digits a person typed.
    pub fn announced_new(&self, name: &str, addrs: &[SocketAddr]) {
        let addrs = self.allowed(addrs);
        if !addrs.is_empty() && !self.state().links.found_new(self.now(), name, addrs) {
            self.log_once("too many new devices on the network: the last ones are passed over");
        }
        self.0.due.notify_all();
    }

    /// The addresses this device may connect to, in the order it tries them.
    fn allowed(&self, addrs: &[SocketAddr]) -> Vec<SocketAddr> {
        in_order(addrs.iter().copied().filter(|a| self.0.gate.dials(a.ip())).collect())
    }

    fn find(&self, name: &str, addrs: &[SocketAddr], marked: Option<(Place, Marks)>) {
        let addrs = self.allowed(addrs);
        if addrs.is_empty() {
            return self.log_once(&cbb_core::said!("{} has no address of the local network", name));
        }
        let mut s = self.timed();
        if !s.links.found(self.now(), name, addrs, marked) {
            self.log_once("too many devices on the network: the new ones are passed over");
        }
        self.0.due.notify_all();
    }

    /// The network no longer has `name`.
    pub fn lost(&self, name: &str) {
        self.state().links.lost(name);
    }

    /// Has the port open: `port`, or another one when that is taken. One that
    /// is open already stays.
    pub fn open(&self, port: u16) -> io::Result<u16> {
        let _held = lock(&self.0.opening);
        if let Some(open) = self.port() {
            return Ok(open);
        }
        self.listen(port).or_else(|e| {
            self.log(&cbb_core::said!("port {} is not free, so another one opens: {}", port, e));
            self.listen(0)
        })
    }

    /// Opens `port`, or with 0 any free one, on every address; the gate says
    /// from where. An open one closes first. The answer is its number.
    pub fn listen(&self, port: u16) -> io::Result<u16> {
        self.close_port();
        let (mut ears, port) = match TcpListener::bind((Ipv6Addr::UNSPECIFIED, port)) {
            Ok(six) => {
                let port = six.local_addr()?.port();
                (vec![six], port)
            }
            // A system without IPv6.
            Err(_) => (Vec::new(), port),
        };
        match TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)) {
            Ok(four) => ears.push(four),
            // On most systems the first one has the IPv4 addresses as well.
            Err(e) if e.kind() == io::ErrorKind::AddrInUse && !ears.is_empty() && BOTH => {}
            Err(e) => return Err(e),
        }
        let mut config = serves().map_err(|e| io::Error::other(e.for_log()))?;
        config.alpn_protocols.push(copies::COPIES.to_vec());
        let mut s = self.state();
        if s.over {
            return Err(io::Error::other("the group stopped"));
        }
        s.opened = s.opened.wrapping_add(1);
        let turn = s.opened;
        let mut waits = Vec::new();
        let mut number = port;
        for ear in ears {
            let at = ear.local_addr()?;
            number = at.port();
            let knock = if at.is_ipv4() { Ipv4Addr::LOCALHOST.into() } else { Ipv6Addr::LOCALHOST.into() };
            let (me, config) = (self.clone(), config.clone());
            let wait = std::thread::Builder::new().name("cbb-port".into());
            waits.push((SocketAddr::new(knock, number), wait.spawn(move || me.wait(&ear, turn, &config))?));
        }
        s.port = Some(Port { number, ears: waits });
        Ok(number)
    }

    /// Whether both are the way of the same group.
    pub fn is(&self, other: &Lan) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// The number of the open port.
    pub fn port(&self) -> Option<u16> {
        self.state().port.as_ref().map(|p| p.number)
    }

    /// Closes the port; the connections stay.
    pub fn close_port(&self) {
        let port = {
            let mut s = self.state();
            s.opened = s.opened.wrapping_add(1);
            s.port.take()
        };
        for (to, thread) in port.into_iter().flat_map(|p| p.ears) {
            if TcpStream::connect_timeout(&to, CONNECT).is_ok() {
                // The next one may open the same port.
                drop(thread.join());
            }
        }
    }

    /// Closes every connection and makes and takes none until
    /// [`Lan::resume`]. The port stays, closed to everybody.
    pub fn pause(&self) {
        let mut s = self.state();
        s.links.turn_off(self.now());
        self.act(&mut s);
    }

    /// Goes on after [`Lan::pause`], and tries every place at once.
    pub fn resume(&self) {
        let mut s = self.state();
        if !s.over {
            s.links.turn_on(self.now());
            s.links.try_again(self.now());
            self.0.due.notify_all();
        }
    }

    /// This device is on another network, or it slept: tries every place at once,
    /// and what is connected has to show that it lives. Nothing while it is paused.
    pub fn moved(&self) {
        let mut s = self.state();
        s.links.network_changed(self.now());
        self.act(&mut s);
        self.0.due.notify_all();
    }

    /// Whether it is closed for good.
    pub fn is_over(&self) -> bool {
        self.state().over
    }

    /// Closes everything for good.
    pub fn close(&self) {
        let mut s = self.state();
        s.over = true;
        s.links.turn_off(self.now());
        self.act(&mut s);
        self.0.due.notify_all();
        drop(s);
        self.close_port();
    }

    /// Does what the rules say. None of it waits.
    fn act(&self, s: &mut State) {
        let mut gone = false;
        while let Some(a) = s.links.act() {
            match a {
                Act::Dial(c, addrs, way) => {
                    let me = self.clone();
                    let dial = std::thread::Builder::new().name("cbb-dial".into());
                    if let Err(e) = dial.spawn(move || me.dial(c, &addrs, way)) {
                        self.log_once(&cbb_core::said!("cannot connect: {}", e));
                        s.links.closed(self.now(), c);
                    }
                }
                Act::Write(c, bytes) => {
                    if let Some(l) = s.lines.get(&c) {
                        l.push(|q| q.frames.push_back(bytes));
                    }
                }
                Act::Close(c, why) => {
                    gone = true;
                    let at = s.addrs.remove(&c);
                    let Some(l) = s.lines.remove(&c) else { continue };
                    let line = cbb_core::said!("the connection with {} is closed: {}", whom(at), why.word());
                    if why == Why::Stranger {
                        self.log_once(&line)
                    } else {
                        self.log(&line)
                    }
                    if why == Why::Silent {
                        // Nobody takes what is left.
                        l.wire.shut();
                    }
                    l.push(|q| q.ends = true);
                }
            }
        }
        if s.links.turned() || gone {
            self.0.room.notify_all();
            (self.0.waker)();
        }
    }

    /// Calls the rules when they are due.
    fn keep_time(&self) {
        let mut s = self.state();
        while !s.over {
            self.tell_time(&mut s);
            let mut next = s.links.tick(self.now());
            let before = s.links.strange();
            let more = self.search(&mut s);
            if s.links.strange() != before {
                next = s.links.tick(self.now());
            }
            self.act(&mut s);
            if more {
                // The others get their turn between two slices.
                drop(s);
                std::thread::sleep(Duration::from_millis(1));
                s = self.state();
                continue;
            }
            self.log_strange(&s);
            s = match next {
                Some(at) => {
                    let wait = Duration::from_millis(at.saturating_sub(self.now())).min(NAP);
                    self.0.due.wait_timeout(s, wait).unwrap_or_else(PoisonError::into_inner).0
                }
                None => self.0.due.wait(s).unwrap_or_else(PoisonError::into_inner),
            };
        }
    }

    /// Tries return keys for a slice of time; true when there is more to do
    /// in this step.
    fn search(&self, s: &mut State) -> bool {
        let now = self.now();
        let Some((step, _)) = s.links.marks_of(now) else { return false };
        if s.searched.0 != step {
            s.searched = (step, Duration::ZERO);
        }
        if s.searched.1 >= SEARCH {
            return false;
        }
        let since = Instant::now();
        let more = s.links.search(now, &mut || since.elapsed() < SLICE);
        s.searched.1 += since.elapsed();
        more
    }

    fn log_strange(&self, s: &State) {
        let count = s.links.strange();
        if count == 0 {
            return;
        }
        if let Some((name, ahead)) = s.links.clock_off() {
            self.log_once(&cbb_core::said!(
                "a device of the group at {} is not recognized: its clock is {} min ahead of the one here",
                name,
                ahead
            ));
        }
        // One line whatever their number is.
        if lock(&self.0.said).is_new("strange places") {
            self.log(&cbb_core::said!("places on the network that are not of this group: {}", count));
        }
    }

    /// Takes the connections of one port, until it is closed.
    fn wait(&self, ear: &TcpListener, turn: u64, config: &rustls::ServerConfig) {
        loop {
            let came = ear.accept();
            if self.state().opened != turn {
                return;
            }
            let (sock, remote) = match came {
                Ok(c) => c,
                Err(e) => {
                    self.log_once(&cbb_core::said!("the port takes no connection: {}", e));
                    std::thread::sleep(Duration::from_millis(100));
                    continue;
                }
            };
            if !sock.local_addr().is_ok_and(|local| self.0.gate.takes(local, remote)) {
                self.log_once(&cbb_core::said!(
                    "a connection from {} is closed: it comes from no network this device takes any from",
                    plain(remote.ip())
                ));
                continue;
            }
            let Some(c) = self.state().links.accepted(plain(remote.ip())) else { continue };
            let (me, config) = (self.clone(), config.clone());
            let serve = std::thread::Builder::new().name("cbb-link".into()).spawn(move || {
                let session = Session::exporting_server(config);
                // Without it a small message may wait for the next one.
                let sent = sock.set_nodelay(true).context("the connection broke off");
                me.serve(c, Box::new(sock), Some(remote), sent.and(session), None);
            });
            if serve.is_err() {
                self.state().links.closed(self.now(), c);
            }
        }
    }

    /// Connects to the first address that answers. When nobody of the group is there,
    /// the rules begin with another one the next time.
    fn dial(&self, c: Conn, addrs: &[SocketAddr], way: Way) {
        let mut why = String::new();
        for a in addrs {
            match TcpStream::connect_timeout(a, CONNECT) {
                Ok(sock) => {
                    self.state().links.answered(c, *a);
                    let sent = sock.set_nodelay(true).context("the connection broke off");
                    let (session, tag) = match sent.and_then(|()| calls(way)) {
                        Ok((s, tag)) => (Ok(s), Some(tag)),
                        Err(e) => (Err(e), None),
                    };
                    return self.serve(c, Box::new(sock), Some(*a), session, tag);
                }
                Err(e) => why = cbb_core::said!("no connection to {}: {}", a, e),
            }
        }
        self.log_once(&why);
        let mut s = self.state();
        s.links.closed(self.now(), c);
        self.0.due.notify_all();
    }

    /// The app carries a connection under a name of its own, which no other one has
    /// now: what `out` gives it goes to the other end, and what comes back it says
    /// with [`Lan::carried`]. `dials` is what for, when this end is the one that
    /// dials. False when this device takes none now.
    pub fn carry(&self, name: &str, dials: Option<Way>, out: Out) -> Result<bool> {
        let made = match dials {
            Some(way) => calls(way).map(|(s, tag)| (s, Some(tag))),
            None => serves().and_then(|config| Ok((Session::exporting_server(config)?, None))),
        };
        let (session, tag) = made?;
        let wire = Arc::new(Carried::new(out));
        let c = {
            let mut wires = lock(&self.0.wires);
            let mut s = self.state();
            if s.over || wires.contains_key(name) {
                return Ok(false);
            }
            let Some(c) = s.links.carried(dials) else { return Ok(false) };
            wires.insert(name.to_owned(), wire.clone());
            c
        };
        let ours = Ours { lan: self.clone(), name: name.to_owned(), wire };
        let me = self.clone();
        let serve = std::thread::Builder::new().name("cbb-link".into());
        let run = move || me.serve(c, Box::new(ours), None, Ok(session), tag);
        serve.spawn(run).map(|_| true).map_err(|e| {
            self.state().links.closed(self.now(), c);
            Error::with("the connection of the app does not begin", e)
        })
    }

    /// The connection that the app carries under `name`.
    pub fn carried(&self, name: &str) -> Option<Arc<Carried>> {
        lock(&self.0.wires).get(name).cloned()
    }

    /// Runs a connection from its TLS to its end. `tag` is what this end
    /// calls it when it dialed; the other end's certificate gives it
    /// otherwise.
    fn serve(&self, c: Conn, wire: Box<dyn Wire>, at: Option<SocketAddr>, session: Result<Session>, tag: Option<Tag>) {
        let up = session.and_then(|mut s| {
            shake(&mut s, &*wire, HANDSHAKE)?;
            Ok(s)
        });
        let ended = up.and_then(|mut session| {
            if session.alpn_protocol() == Some(copies::COPIES) {
                return self.give(session, &*wire, &whom(at));
            }
            let theirs = session.peer_certificates().and_then(|p| p.first()).map(|p| sha256(p));
            let tag = tag.or(theirs).unwrap_or_default();
            let exported = session.exported(EXPORTER);
            let exported = exported.ok_or_else(|| Error::msg("the TLS connection gave no exporter"))?;
            let way = if session.alpn_protocol() == Some(JOINING) { Way::Door } else { Way::Group };
            self.read(c, wire, at, session, (tag, exported, way)).context("the connection broke off")
        });
        if let Err(e) = ended {
            self.log_once(&cbb_core::said!("the connection with {}: {}", whom(at), e.for_log()));
        }
        let mut s = self.state();
        let whose = s.links.device(c);
        s.links.closed(self.now(), c);
        s.addrs.remove(&c);
        if let Some(l) = s.lines.remove(&c) {
            l.push(|q| q.ends = true);
            if let Some(d) = whose {
                self.log(&cbb_core::said!("the connection to {} ended", format!("{d:?}")));
            }
        }
        self.0.due.notify_all();
        drop(s);
        (self.0.waker)();
    }

    /// `of` is what both ends call the connection, what its TLS gave them, and
    /// what it is for.
    fn read(
        &self,
        c: Conn,
        wire: Box<dyn Wire>,
        at: Option<SocketAddr>,
        session: Session,
        of: (Tag, Exported, Way),
    ) -> io::Result<()> {
        let line =
            Arc::new(Line { wire, session: Mutex::new(session), queue: Mutex::default(), ready: Condvar::new() });
        let (me, writes) = (self.clone(), line.clone());
        std::thread::Builder::new().name("cbb-write".into()).spawn(move || me.write(c, &writes))?;
        {
            let mut s = self.state();
            if !s.links.opened(self.now(), c, of.0, of.1, of.2) {
                line.push(|q| q.ends = true);
                return Ok(());
            }
            s.lines.insert(c, line.clone());
            if let Some(at) = at {
                s.addrs.insert(c, at);
            }
            self.act(&mut s);
            self.0.due.notify_all();
        }
        if of.2 == Way::Door {
            // Whoever dialed speaks first.
            (self.0.waker)();
        }
        let (mut sealed, mut clear) = (vec![0u8; 16 << 10], Vec::new());
        // What came behind the last byte of the handshake is in the session.
        let mut n = 0;
        loop {
            let over = {
                let mut tls = lock(&line.session);
                let fed = tls.feed(sealed.get(..n).unwrap_or_default());
                clear.clear();
                let mut part = [0u8; 4 << 10];
                while let got @ 1.. = tls.read(&mut part) {
                    clear.extend_from_slice(part.get(..got).unwrap_or_default());
                }
                if tls.wants_write() {
                    line.push(|q| q.flush = true);
                }
                fed.map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.for_log()))?;
                tls.peer_closed()
            };
            if !clear.is_empty() {
                let mut s = self.state();
                s.links.came(self.now(), c, &clear);
                self.act(&mut s);
                (self.0.waker)();
                while s.links.is_full(c) {
                    s = self.0.room.wait(s).unwrap_or_else(PoisonError::into_inner);
                }
            } else if n > 0 {
                let mut s = self.state();
                s.links.feeds(self.now(), c);
                self.act(&mut s);
            }
            if over {
                return Ok(());
            }
            n = loop {
                match line.wire.next(&mut sealed) {
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                    // This end closed it, and said why.
                    Ok(0) | Err(_) if lock(&line.queue).ends => return Ok(()),
                    Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
                    read => break read?,
                }
            };
        }
    }

    /// Encrypts and writes what the connection has to say. A failed write
    /// ends the reader as well, which tells the rules.
    fn write(&self, c: Conn, line: &Line) {
        while let Some(bytes) = line.next() {
            let sealed = {
                let mut tls = lock(&line.session);
                let sealed = if bytes.is_empty() { Ok(()) } else { tls.write(&bytes) };
                sealed.map(|()| tls.take_outgoing())
            };
            if !sealed.is_ok_and(|s| line.wire.put(&s).is_ok()) {
                break;
            }
            self.state().links.written(c, bytes.len());
        }
        let bye = {
            let mut tls = lock(&line.session);
            tls.close().map(|()| tls.take_outgoing())
        };
        if let Ok(bye) = bye {
            drop(line.wire.put(&bye));
        }
        line.wire.shut();
    }
}

/// Whether a port on every IPv6 address takes the IPv4 ones too.
const BOTH: bool = !cfg!(any(windows, target_os = "freebsd", target_os = "openbsd"));

impl Transport for Lan {
    fn recognizes(&mut self, by: &Recognized) {
        self.state().links.recognize(by);
        self.0.due.notify_all();
    }

    fn send(&mut self, to: To, message: &[u8]) -> Result<(), SendError> {
        let mut s = self.state();
        let sent = s.links.send(self.now(), to, message);
        self.act(&mut s);
        sent
    }

    fn receive(&mut self) -> Option<(Address, Vec<u8>)> {
        let mut s = self.state();
        let got = s.links.receive(self.now());
        self.act(&mut s);
        self.0.room.notify_all();
        got
    }

    fn reached(&self) -> Vec<Path> {
        self.state().links.reached()
    }

    fn is_settled(&self, device: &DeviceId) -> bool {
        self.state().links.is_settled(self.now(), device)
    }

    fn connection(&self, device: &DeviceId) -> Option<u64> {
        self.state().links.way(device)
    }

    fn asks(&self, from: &Address) -> bool {
        self.state().links.asks(from)
    }

    fn whose(&mut self, from: &Address, device: DeviceId, proven: bool) -> bool {
        let mut s = self.state();
        let new = s.links.whose(self.now(), from, device, proven);
        if new {
            let conn = from.as_bytes().try_into().ok().map(Conn::from_be_bytes);
            let device = format!("{device:?}");
            self.log(&match conn.and_then(|c| s.addrs.get(&c)) {
                Some(at) => cbb_core::said!("connected to {} at {}", device, at),
                None => cbb_core::said!("connected to {} over the app", device),
            });
        }
        self.act(&mut s);
        self.0.due.notify_all();
        new
    }

    fn door(&mut self, door: Door) {
        let door = match door {
            Door::To(addrs) => Door::To(self.allowed(&addrs)),
            Door::Named(addrs) => Door::To(self.allowed(&addrs).into_iter().filter(|a| !this_device(*a)).collect()),
            other => other,
        };
        let mut s = self.state();
        s.links.set_door(self.now(), door);
        self.act(&mut s);
        self.0.due.notify_all();
    }

    fn guests(&self) -> Vec<Guest> {
        self.state().links.guests()
    }

    fn searches(&self) -> bool {
        self.state().links.searches()
    }

    fn dismiss(&mut self, guest: &Address) {
        let mut s = self.state();
        s.links.dismiss(self.now(), guest);
        self.act(&mut s);
        self.0.due.notify_all();
    }

    fn end(&mut self, device: DeviceId) {
        let mut s = self.state();
        s.links.end(self.now(), device);
        self.act(&mut s);
        self.0.due.notify_all();
    }

    fn turn_off(&mut self) {
        // It waits for the threads of the port, and this one is the group's.
        let me = self.clone();
        drop(std::thread::spawn(move || me.close()));
    }
}

#[cfg(test)]
mod tests;
