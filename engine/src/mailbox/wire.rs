// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! One connection to a server: TCP, the TLS that proves the server, and HTTP/2,
//! over which all requests go side by side (docs/mailbox-client.md, "One
//! connection"). A thread reads and another writes; the second one keeps the
//! times too. Every wait has an end.

use std::collections::BTreeMap;
use std::io::{self, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::{Arc, Condvar, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant, SystemTime};

use cbb_core::http2::{Code, Connection, Denied, Event, Limits};
use cbb_core::mailbox::address::{Address, Host};
use cbb_core::mailbox::answer::{Failure, Head, SMALL};
use cbb_core::mailbox::ask::Ask;
use cbb_core::mailbox::pad;
use cbb_core::tls::{Session, TlsError, rustls};

use super::link::{Changes, Link};
use super::trust;
use crate::cpb::lock;

/// How long one address may take, and the TLS.
const CONNECT: Duration = Duration::from_secs(5);
const HANDSHAKE: Duration = Duration::from_secs(10);
/// How long the server may be silent about a request, and how long it may take
/// nothing. It lets one tier wait on purpose.
pub(super) const SILENCE: Duration = Duration::from_secs(45);
/// A connection on which nothing came for so long may be dead: it has to answer a
/// ping before a request goes, or one under way goes on.
const QUIET: Duration = Duration::from_secs(10);
const PONG: Duration = Duration::from_secs(5);
/// The same while requests are under way: on a slow line the ping waits behind
/// them.
const SLOW_PONG: Duration = Duration::from_secs(20);
/// After so long the thread that writes looks what else is due.
const WRITE: Duration = Duration::from_secs(1);
/// A connection stays open this long after its last request.
const IDLE: Duration = Duration::from_secs(30);
/// The addresses tried of one name.
const MAX_ADDRESSES: usize = 6;
/// One read, and one write.
const PIECE: usize = 16 << 10;
/// What may wait in the system for a slow line: a short request passes only what
/// waits here.
const UNSENT: u32 = 32 << 10;
/// Something else wakes the writer sooner.
const FAR: Duration = Duration::from_secs(24 * 3600);

/// Gets the end of a request, once, on a thread of the connection.
pub type Done<T> = Box<dyn FnOnce(Result<T, Failure>) + Send>;

/// An answer whose body was read.
#[derive(Clone, Debug)]
pub struct Answer {
    pub head: Head,
    pub body: Vec<u8>,
    /// How long its first part took.
    pub took: Duration,
}

/// A request on its way to a connection.
pub struct Question {
    pub ask: Ask,
    pub body: Vec<u8>,
    pub wants: Wants,
    /// Whether it is worth a new connection.
    pub opens: bool,
    /// How many connections it went to: none of them took it.
    pub tried: u8,
    /// Which cut of its link it came after.
    pub since: Option<u64>,
}

pub enum Wants {
    /// The whole answer.
    Whole(Done<Answer>),
    /// The answer that goes on. The first word is called whenever there is
    /// something to take.
    Live(Box<dyn Fn() + Send + Sync>, Done<Live>),
}

/// A request that the connection does not take. Without a reason another one may.
pub type Back = Box<(Question, Option<Failure>)>;

impl Wants {
    pub fn fails(self, f: Failure) {
        match self {
            Wants::Whole(done) => done(Err(f)),
            Wants::Live(_, done) => done(Err(f)),
        }
    }
}

/// What came of a live answer and is not taken yet.
pub(super) struct Flow {
    came: Mutex<Came>,
    wake: Box<dyn Fn() + Send + Sync>,
}

impl Flow {
    pub(super) fn new(wake: Box<dyn Fn() + Send + Sync>) -> Flow {
        Flow { came: Mutex::default(), wake }
    }

    /// How much waits to be read.
    pub(super) fn waits(&self) -> usize {
        lock(&self.came).bytes.len()
    }

    pub(super) fn brings(&self, b: &[u8]) {
        lock(&self.came).bytes.extend_from_slice(b);
        (self.wake)();
    }

    pub(super) fn ends(&self, f: Failure) {
        lock(&self.came).end.get_or_insert(f);
        (self.wake)();
    }
}

#[derive(Default)]
pub struct Came {
    pub bytes: Vec<u8>,
    /// The connection takes no new requests: the next live answer comes on another.
    pub closing: bool,
    /// Why nothing follows.
    pub end: Option<Failure>,
}

/// Where a live answer comes from. The number says which one it is there.
pub(super) trait Source: Send + Sync {
    /// So many bytes of it were read.
    fn took(&self, number: u64, bytes: usize);
    /// Nothing came for longer than the server promised.
    fn is_silent(&self, number: u64);
    /// Nobody reads it any more.
    fn goes(&self, number: u64);
}

/// A live answer. It ends when it goes.
pub struct Live {
    of: Arc<dyn Source>,
    number: u64,
    flow: Arc<Flow>,
}

impl Live {
    pub(super) fn new(of: Arc<dyn Source>, number: u64, flow: Arc<Flow>) -> Live {
        Live { of, number, flow }
    }

    /// What came since the last look.
    pub fn take(&self) -> Came {
        let came = {
            let mut c = lock(&self.flow.came);
            Came { bytes: std::mem::take(&mut c.bytes), closing: c.closing, end: c.end.clone() }
        };
        if !came.bytes.is_empty() {
            self.of.took(self.number, came.bytes.len());
        }
        came
    }

    /// Nothing came for longer than the server promised, so the connection is dead.
    pub fn is_silent(&self) {
        self.of.is_silent(self.number);
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        self.of.goes(self.number);
    }
}

/// The number of a live answer is that of its stream.
impl Source for Wire {
    fn took(&self, stream: u64, bytes: usize) {
        self.change(|a| a.h2.consumed(stream as u32, bytes));
    }

    fn is_silent(&self, _: u64) {
        self.fails(&silent());
    }

    fn goes(&self, stream: u64) {
        let stream = stream as u32;
        self.change(|a| {
            if a.asked.remove(&stream).is_some() {
                a.h2.reset(stream, Code::CANCEL);
                a.free = Instant::now();
            }
        });
    }
}

/// An open connection.
pub struct Wire {
    sock: TcpStream,
    to: Address,
    link: Weak<Link>,
    at: Mutex<At>,
    /// There is something to write, or a new time to keep.
    moves: Condvar,
}

struct At {
    tls: Session,
    h2: Connection,
    asked: BTreeMap<u32, Asked>,
    /// Requests that wait for a sign of life.
    held: Vec<Question>,
    start: Instant,
    /// The last sign of life, and when something came last.
    alive: Alive,
    heard: Instant,
    /// Since when a ping waits for its answer.
    ping: Option<Instant>,
    /// The network changed, and a ping goes once that is over.
    changes: Option<Changes>,
    /// Where this device has the connection, and whether that address was gone when
    /// the answer to the ping was late.
    local: SocketAddr,
    gone: Option<bool>,
    /// New requests go over another connection; what is under way may still come to
    /// its end here.
    aside: bool,
    /// Since when nothing is asked.
    free: Instant,
    over: bool,
}

/// When the line moved last: something came, or the system took something, which
/// it does only while the server takes it from there.
#[derive(Clone, Copy)]
struct Alive {
    at: Instant,
    /// The clock of [`Instant`] stands while the machine sleeps, and the date does
    /// not. One that somebody set costs a ping.
    date: SystemTime,
}

impl Alive {
    fn now() -> Alive {
        Alive { at: Instant::now(), date: SystemTime::now() }
    }

    fn is_long_ago(&self) -> bool {
        self.at.elapsed() >= QUIET || self.date.elapsed().is_ok_and(|d| d >= QUIET)
    }
}

/// A request under way.
struct Asked {
    /// None once its live answer began.
    question: Option<Question>,
    began: Instant,
    /// How much of the body waits, and when that or the answer moved.
    left: usize,
    moved: Instant,
    head: Option<(Head, Duration)>,
    body: Vec<u8>,
    flow: Option<Arc<Flow>>,
}

/// What follows from a change, once the connection is free again.
enum Then {
    Fails(Wants, Failure),
    Answers(Done<Answer>, Answer),
    Lives(Done<Live>, Result<Live, Failure>),
    /// The server did not take it: another connection may.
    Again(Question),
    Wakes(Arc<Flow>),
    /// The connection takes no more.
    Closes,
}

/// When something is due next; or the connection ends, without a failure when
/// nobody needs it.
type Next = Result<Instant, Option<Failure>>;

/// The end of a wait in which nothing came.
pub(super) fn silent() -> Failure {
    Failure::cut("the server is silent")
}

/// The end of an answer that had none of its own.
pub(super) fn ended() -> Failure {
    Failure::cut("the answer ended")
}

/// The server as a request names it.
pub(super) fn authority(to: &Address) -> String {
    let port = if to.port == 443 { String::new() } else { format!(":{}", to.port) };
    format!("{}{port}", to.host)
}

/// Whether the address is one of this device's own: only on those it can open a
/// port.
pub(crate) fn this_device(mut at: SocketAddr) -> bool {
    at.set_port(0);
    UdpSocket::bind(at).is_ok()
}

fn waits(e: &io::Error) -> bool {
    matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut)
}

fn cut(e: &io::Error) -> Failure {
    if waits(e) { silent() } else { Failure::cut(&e.to_string()) }
}

/// The addresses of the server.
fn addresses(to: &Address) -> Result<Vec<SocketAddr>, Failure> {
    #[cfg(feature = "testkit")]
    if *to == Address::project() {
        return Err(Failure::unreachable("no test asks the project's server"));
    }
    match &to.host {
        Host::Ip(a) => Ok(vec![(*a, to.port).into()]),
        Host::Name(n) => {
            let found = (n.as_str(), to.port).to_socket_addrs();
            let found = found.map_err(|e| Failure::unreachable(&format!("the name of the server: {e}")))?;
            Ok(found.take(MAX_ADDRESSES).collect())
        }
    }
}

/// Does `shakes` at the first of the addresses where it succeeds: somebody else may
/// answer at one of them, or nothing after the connection. The failure is that of the
/// first one that answered.
fn first<T>(addrs: &[SocketAddr], mut shakes: impl FnMut(TcpStream) -> Result<T, Failure>) -> Result<T, Failure> {
    let (mut nobody, mut failed) = (String::from("its name has no address"), None);
    for a in addrs {
        match TcpStream::connect_timeout(a, CONNECT) {
            Ok(sock) => match shakes(sock) {
                Ok(done) => return Ok(done),
                Err(f) => drop(failed.get_or_insert(f)),
            },
            Err(e) => nobody = format!("{a}: {e}"),
        }
    }
    Err(failed.unwrap_or_else(|| Failure::unreachable(&nobody)))
}

/// Has the system keep little of what waits for the line. Where it does not, a
/// short request waits longer behind a long one, and nothing else is lost.
fn keep_little_unsent(sock: &TcpStream) {
    let sock = socket2::SockRef::from(sock);
    #[cfg(any(target_os = "linux", target_os = "android"))]
    let _ = sock.set_tcp_notsent_lowat(UNSENT);
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    let _ = sock.set_send_buffer_size(6 * UNSENT as usize);
}

/// The handshake, on the thread that connects.
struct Shake<'a> {
    sock: &'a TcpStream,
    tls: Session,
    until: Instant,
}

impl Shake<'_> {
    fn left(&self) -> Result<Duration, Failure> {
        let d = self.until.saturating_duration_since(Instant::now());
        if d.is_zero() { Err(silent()) } else { Ok(d) }
    }

    fn flush(&mut self) -> Result<(), Failure> {
        let out = self.tls.take_outgoing();
        let mut rest = out.as_slice();
        while !rest.is_empty() {
            self.sock.set_write_timeout(Some(self.left()?)).map_err(|e| cut(&e))?;
            match self.sock.write(rest) {
                Ok(0) => return Err(Failure::cut("the server takes nothing")),
                Ok(n) => rest = rest.get(n..).unwrap_or_default(),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(cut(&e)),
            }
        }
        Ok(())
    }

    fn does(mut self) -> Result<Session, Failure> {
        let mut buf = [0u8; PIECE];
        loop {
            self.flush()?;
            if !self.tls.is_handshaking() {
                break;
            }
            self.sock.set_read_timeout(Some(self.left()?)).map_err(|e| cut(&e))?;
            let n = match self.sock.read(&mut buf) {
                Ok(0) => return Err(Failure::cut("it ended during the handshake")),
                Ok(n) => n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(cut(&e)),
            };
            if let Err(e) = self.tls.feed(buf.get(..n).unwrap_or_default()) {
                // The alert that tells the server why.
                let _ = self.flush();
                let details = e.for_log();
                return Err(match e.find::<TlsError>() {
                    Some(TlsError(rustls::Error::InvalidCertificate(_))) => Failure::another(&details),
                    Some(TlsError(rustls::Error::AlertReceived(rustls::AlertDescription::NoApplicationProtocol))) => {
                        Failure::old_http(&details)
                    }
                    _ => Failure::cut(&details),
                });
            }
        }
        if self.tls.alpn_protocol() != Some(trust::PROTOCOL) {
            return Err(Failure::old_http("the server chose no protocol"));
        }
        Ok(self.tls)
    }
}

impl Wire {
    /// Connects and does the handshake, which fails with any server but the
    /// right one: nothing is said to it then. `dialed` gets each socket, by which
    /// another thread can end the wait, and says whether it still lasts.
    pub fn open(to: &Address, link: &Weak<Link>, dialed: impl Fn(&TcpStream) -> bool) -> Result<Arc<Wire>, Failure> {
        // Without its own trust the device takes no server.
        let cfg = Arc::new(trust::config(to).map_err(|e| Failure::another(&e.for_log()))?);
        first(&addresses(to)?, |sock| {
            if !dialed(&sock) {
                return Err(Failure::stopped());
            }
            Wire::on(sock, to, &cfg, link.clone())
        })
    }

    /// The same on a socket that is connected.
    fn on(
        sock: TcpStream,
        to: &Address,
        cfg: &Arc<rustls::ClientConfig>,
        link: Weak<Link>,
    ) -> Result<Arc<Wire>, Failure> {
        let tls = trust::name(to).and_then(|name| Session::client(cfg.clone(), name));
        let tls = tls.map_err(|e| Failure::another(&e.for_log()))?;
        sock.set_nodelay(true).map_err(|e| cut(&e))?;
        let tls = Shake { sock: &sock, tls, until: Instant::now() + HANDSHAKE }.does()?;
        keep_little_unsent(&sock);
        sock.set_read_timeout(None).and_then(|()| sock.set_write_timeout(Some(WRITE))).map_err(|e| cut(&e))?;
        let local = sock.local_addr().map_err(|e| cut(&e))?;
        let at = Mutex::new(At::new(tls, local));
        Ok(Arc::new(Wire { sock, to: to.clone(), link, at, moves: Condvar::new() }))
    }

    /// Runs `f` on the connection, and has the writer look what is new.
    fn change<T>(&self, f: impl FnOnce(&mut At) -> T) -> T {
        let r = f(&mut lock(&self.at));
        self.moves.notify_all();
        r
    }

    /// Sends a request, or gives it back: the connection takes none, or with a
    /// reason not this one.
    pub fn ask(&self, q: Question) -> Result<(), Back> {
        self.change(|a| {
            let now = Instant::now();
            if a.over || a.aside || a.h2.closing() {
                return Err(Box::new((q, None)));
            }
            if a.ping.is_none() && a.changes.is_none() && !a.alive.is_long_ago() {
                return a.begin(&self.to, q, now);
            }
            // Nobody waits for the network to be calm.
            a.held.push(q);
            a.pings(now);
            Ok(())
        })
    }

    /// Whether the connection has ended.
    pub fn is_over(&self) -> bool {
        lock(&self.at).over
    }

    /// The network of this device is another one, or the device slept: before
    /// anything else goes, the server gives a sign of life, or the connection ends.
    pub fn doubt(&self) {
        // The answer to a ping from before may be here already, unread, so another
        // ping goes after it.
        self.change(|a| Changes::one(&mut a.changes));
    }

    /// Reads until the connection ends.
    pub fn reads(self: Arc<Self>) {
        // What came with the end of the handshake.
        let mut n = 0;
        let mut buf = vec![0u8; PIECE];
        loop {
            let (then, end) = self.change(|a| a.hears(&self, buf.get(..n).unwrap_or_default()));
            self.does(then);
            if let Some(f) = end {
                return self.fails(&f);
            }
            n = loop {
                match (&self.sock).read(&mut buf) {
                    Ok(0) => return self.fails(&Failure::cut("it ended early")),
                    Ok(n) => break n,
                    Err(e) if waits(&e) || e.kind() == io::ErrorKind::Interrupted => {}
                    Err(e) => return self.fails(&cut(&e)),
                }
            };
        }
    }

    /// Writes, and keeps the times, until the connection ends.
    pub fn writes(self: Arc<Self>) {
        let mut a = lock(&self.at);
        while !a.over {
            let now = Instant::now();
            let (then, due) = a.due(now);
            let due = match due {
                Ok(due) => due,
                Err(end) => {
                    drop(a);
                    self.does(then);
                    return match end {
                        Some(f) => self.fails(&f),
                        None => self.ends(),
                    };
                }
            };
            let plain = a.h2.take_outgoing(PIECE);
            // A session that failed has nothing to say but its alert.
            let _ = a.tls.write(&plain);
            let out = a.tls.take_outgoing();
            if then.is_empty() && out.is_empty() {
                let wait = due.saturating_duration_since(now);
                a = self.moves.wait_timeout(a, wait).unwrap_or_else(PoisonError::into_inner).0;
                continue;
            }
            drop(a);
            self.does(then);
            if let Err(f) = self.put(&out) {
                return self.fails(&f);
            }
            a = lock(&self.at);
        }
    }

    /// Writes all of it, for as long as the server takes something.
    fn put(&self, mut b: &[u8]) -> Result<(), Failure> {
        let mut moved = Instant::now();
        while !b.is_empty() {
            match (&self.sock).write(b) {
                Ok(0) => return Err(Failure::cut("the server takes nothing")),
                Ok(n) => {
                    b = b.get(n..).unwrap_or_default();
                    moved = Instant::now();
                    lock(&self.at).alive = Alive::now();
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) if waits(&e) && moved.elapsed() < SILENCE => {
                    let (then, over) = {
                        let (mut a, now) = (lock(&self.at), Instant::now());
                        (a.steps_aside(now), a.ping_ends(now).is_some_and(|end| now >= end))
                    };
                    self.does(then);
                    if over {
                        return Err(silent());
                    }
                }
                Err(e) => return Err(cut(&e)),
            }
        }
        Ok(())
    }

    /// Ends a connection that nobody needs, and says so.
    fn ends(&self) {
        let out = {
            let mut a = lock(&self.at);
            let plain = a.h2.take_outgoing(PIECE);
            let _ = a.tls.write(&plain).and_then(|()| a.tls.close());
            a.tls.take_outgoing()
        };
        // It is over, whether the server hears it or not.
        let _ = self.put(&out);
        self.fails(&Failure::cut("nobody asked for anything"));
    }

    /// Ends the connection. Whatever is under way fails with this, and nothing of
    /// it is asked again; what never went out goes to another connection.
    pub fn fails(&self, f: &Failure) {
        let (asked, held) = {
            let mut a = lock(&self.at);
            a.over = true;
            (std::mem::take(&mut a.asked), std::mem::take(&mut a.held))
        };
        self.moves.notify_all();
        // A socket that is gone already needs no end.
        let _ = self.sock.shutdown(Shutdown::Both);
        let mut then = vec![Then::Closes];
        for a in asked.into_values() {
            match a.flow {
                Some(flow) => {
                    lock(&flow.came).end.get_or_insert_with(|| f.clone());
                    then.push(Then::Wakes(flow));
                }
                None => then.extend(a.question.map(|q| Then::Fails(q.wants, f.clone()))),
            }
        }
        then.extend(held.into_iter().map(Then::Again));
        self.does(then);
    }

    fn does(&self, all: Vec<Then>) {
        for then in all {
            match then {
                Then::Fails(wants, f) => wants.fails(f),
                Then::Answers(done, answer) => done(Ok(answer)),
                Then::Lives(done, live) => done(live),
                Then::Again(q) => match self.link.upgrade() {
                    Some(link) => link.ask(q),
                    None => q.wants.fails(Failure::stopped()),
                },
                Then::Wakes(flow) => (flow.wake)(),
                Then::Closes => {
                    if let Some(link) = self.link.upgrade() {
                        link.closes(self);
                    }
                }
            }
        }
    }
}

impl At {
    fn new(tls: Session, local: SocketAddr) -> At {
        let mut h2 = Connection::client(Limits::CLIENT);
        h2.fills(pad::quiet);
        let now = Instant::now();
        At {
            tls,
            h2,
            asked: BTreeMap::new(),
            held: Vec::new(),
            start: now,
            alive: Alive::now(),
            heard: now,
            ping: None,
            changes: None,
            local,
            gone: None,
            aside: false,
            free: now,
            over: false,
        }
    }

    fn pings(&mut self, now: Instant) {
        if self.ping.is_none() {
            self.h2.ping([0; 8]);
            (self.ping, self.changes, self.gone) = (Some(now), None, None);
        }
    }

    /// Whether requests are under way, behind which a ping may wait.
    fn is_busy(&self) -> bool {
        self.asked.values().any(|a| a.flow.is_none())
    }

    /// Until when a sign of life has to be there, if a ping asked for one.
    fn ping_ends(&mut self, now: Instant) -> Option<Instant> {
        let since = self.ping?;
        let moved = since.max(self.alive.at);
        if !self.is_busy() {
            return Some(moved + PONG);
        }
        let late = since.max(self.heard) + PONG;
        if now < late {
            return Some(late);
        }
        // Without its address the line is dead, however much of it the system took.
        let gone = *self.gone.get_or_insert_with(|| !this_device(self.local));
        Some(if gone { late } else { moved + SLOW_PONG })
    }

    /// What waits behind a ping goes over another connection when the answer is
    /// late, and what is under way has more time.
    fn steps_aside(&mut self, now: Instant) -> Vec<Then> {
        let late = self.ping.is_some_and(|since| now >= since.max(self.heard) + PONG);
        if !late || self.held.is_empty() || !self.is_busy() {
            return Vec::new();
        }
        self.aside = true;
        let mut then = self.leaves();
        then.extend(std::mem::take(&mut self.held).into_iter().map(Then::Again));
        then
    }

    /// The connection takes no more: the owner goes on over the next one.
    fn leaves(&self) -> Vec<Then> {
        let mut then = vec![Then::Closes];
        for flow in self.asked.values().filter_map(|a| a.flow.as_ref()) {
            lock(&flow.came).closing = true;
            then.push(Then::Wakes(flow.clone()));
        }
        then
    }

    fn begin(&mut self, to: &Address, mut q: Question, now: Instant) -> Result<(), Back> {
        let mut body = q.body.clone();
        if q.ask.units {
            body.extend(pad::after_units());
        }
        let fields = q.ask.fields(body.len());
        let fields: Vec<(&str, &str)> = fields.iter().map(|(n, v)| (*n, v.as_str())).collect();
        let (authority, path) = (authority(to), q.ask.path_at(to));
        let stream = match self.h2.request(q.ask.method, &authority, &path, &fields, body.is_empty()) {
            Ok(stream) => stream,
            Err(Denied::Closing) => return Err(Box::new((q, None))),
            Err(e) => return Err(Box::new((q, Some(Failure::cut(&e.to_string()))))),
        };
        if !body.is_empty() && self.h2.send(stream, &body, true) != Ok(body.len()) {
            self.h2.reset(stream, Code::CANCEL);
            return Err(Box::new((q, Some(Failure::cut("the body is too long for the connection")))));
        }
        q.tried += 1;
        let (left, head, flow) = (body.len(), None, None);
        self.asked
            .insert(stream, Asked { question: Some(q), began: now, left, moved: now, head, body: Vec::new(), flow });
        Ok(())
    }

    /// Takes what came, and says what follows, and why the connection ends if it
    /// does.
    fn hears(&mut self, wire: &Arc<Wire>, b: &[u8]) -> (Vec<Then>, Option<Failure>) {
        let mut then = Vec::new();
        if self.over {
            return (then, None);
        }
        let now = Instant::now();
        if !b.is_empty() {
            (self.alive, self.heard) = (Alive::now(), now);
        }
        if let Err(e) = self.tls.feed(b) {
            return (then, Some(Failure::cut(&e.for_log())));
        }
        let mut buf = [0u8; PIECE];
        loop {
            let n = self.tls.read(&mut buf);
            if n == 0 {
                break;
            }
            let since = now.saturating_duration_since(self.start).as_millis() as u64;
            let fed = self.h2.feed(since, buf.get(..n).unwrap_or_default());
            while let Some(event) = self.h2.event() {
                self.happened(wire, event, now, &mut then);
            }
            if let Err(fault) = fed {
                return (then, Some(Failure::unread(&fault.to_string())));
            }
        }
        if self.tls.peer_closed() {
            return (then, Some(Failure::cut("the server ended the connection")));
        }
        let proven = self.ping.is_none() && self.changes.is_none();
        for q in if proven { std::mem::take(&mut self.held) } else { Vec::new() } {
            match self.begin(&wire.to, q, now) {
                Ok(()) => {}
                Err(back) => then.push(match *back {
                    (q, None) => Then::Again(q),
                    (q, Some(f)) => Then::Fails(q.wants, f),
                }),
            }
        }
        (then, None)
    }

    fn happened(&mut self, wire: &Arc<Wire>, event: Event, now: Instant, then: &mut Vec<Then>) {
        match event {
            Event::Response { stream, head } => {
                let Some(a) = self.asked.get_mut(&stream) else { return };
                a.moved = now;
                let head = Head::of(head.status, |name| head.field(name));
                let live = |q: &mut Question| head.done() && matches!(q.wants, Wants::Live(..));
                if let Some(Question { wants: Wants::Live(wake, done), .. }) = a.question.take_if(live) {
                    let flow = Arc::new(Flow::new(wake));
                    a.flow = Some(flow.clone());
                    return then.push(Then::Lives(done, Ok(Live::new(wire.clone(), stream.into(), flow))));
                }
                a.head = Some((head, now.saturating_duration_since(a.began)));
            }
            Event::Data { stream, data } => {
                let Some(a) = self.asked.get_mut(&stream) else { return self.h2.consumed(stream, data.len()) };
                a.moved = now;
                if let Some(flow) = &a.flow {
                    lock(&flow.came).bytes.extend(data);
                    return then.push(Then::Wakes(flow.clone()));
                }
                a.body.extend_from_slice(&data);
                self.h2.consumed(stream, data.len());
                if a.body.len() > SMALL {
                    self.h2.reset(stream, Code::CANCEL);
                    let f = Failure::unread(&format!("an answer over {SMALL} bytes"));
                    self.answers(stream, Some(f), now, then);
                }
            }
            Event::End { stream } => {
                if self.h2.waiting(stream).is_some() {
                    // The answer is there, so nobody needs the rest of the body.
                    self.h2.reset(stream, Code::CANCEL);
                }
                self.answers(stream, None, now, then);
            }
            Event::Reset { stream, code, untaken } => {
                if untaken && let Some(q) = self.asked.remove(&stream).and_then(|a| a.question) {
                    self.free = now;
                    return then.push(Then::Again(q));
                }
                let f = Failure::cut(&format!("the server ended the request: {code}"));
                self.answers(stream, Some(f), now, then);
            }
            Event::Closing(_) => then.extend(self.leaves()),
            // Only this is news of the line: anything else may have waited here since
            // before it died.
            Event::Pong(_) => self.ping = None,
            Event::Request { .. } => {}
        }
    }

    /// The end of a request: its answer is there, or it failed.
    fn answers(&mut self, stream: u32, f: Option<Failure>, now: Instant, then: &mut Vec<Then>) {
        let Some(a) = self.asked.remove(&stream) else { return };
        self.free = now;
        if let Some(flow) = a.flow {
            lock(&flow.came).end = Some(f.unwrap_or_else(ended));
            return then.push(Then::Wakes(flow));
        }
        let Some(q) = a.question else { return };
        then.push(match (f, a.head, q.wants) {
            (Some(f), _, wants) => Then::Fails(wants, f),
            (None, None, wants) => Then::Fails(wants, ended()),
            (None, Some((head, took)), Wants::Whole(done)) => Then::Answers(done, Answer { head, body: a.body, took }),
            (None, Some((head, _)), Wants::Live(_, done)) => Then::Lives(done, Err(head.failure(&a.body))),
        });
    }

    /// What is due now, and what is next.
    fn due(&mut self, now: Instant) -> (Vec<Then>, Next) {
        let mut then = Vec::new();
        if self.ping_ends(now).is_some_and(|end| now >= end) {
            return (then, Err(Some(silent())));
        }
        then.extend(self.steps_aside(now));
        let calm = self.changes.map(|c| c.end()).filter(|_| self.ping.is_none());
        if calm.is_some_and(|end| now >= end) {
            self.pings(now);
        }
        let mut late = Vec::new();
        let mut next = now + FAR;
        let quiet = self.alive.at + QUIET;
        for (stream, a) in self.asked.iter_mut().filter(|(_, a)| a.flow.is_none()) {
            let left = self.h2.waiting(*stream).unwrap_or(0);
            if left != a.left {
                (a.left, a.moved) = (left, now);
            }
            if now >= a.moved + SILENCE {
                late.push(*stream);
                continue;
            }
            next = next.min(a.moved + SILENCE);
            // Something is under way, so the line has to move.
            if self.ping.is_none() {
                next = next.min(quiet);
            }
        }
        if next == quiet && now >= quiet {
            self.pings(now);
        }
        for stream in late {
            self.h2.reset(stream, Code::CANCEL);
            self.answers(stream, Some(silent()), now, &mut then);
        }
        if self.asked.is_empty() && self.held.is_empty() {
            let end = self.free + IDLE;
            if self.aside || self.h2.closing() || now >= end {
                // Whoever asks from now on gets another connection.
                self.h2.close();
                return (then, Err(None));
            }
            next = next.min(end);
        }
        next = [self.ping_ends(now), calm].into_iter().flatten().fold(next, Instant::min);
        (then, Ok(next))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_connection_from_before_a_sleep_has_to_answer_first() {
        let now = Alive::now();
        assert!(!now.is_long_ago());
        // The machine slept: only the date went on.
        assert!(Alive { date: now.date - QUIET, ..now }.is_long_ago());
        // Somebody set the date back.
        assert!(!Alive { date: now.date + QUIET, ..now }.is_long_ago());
    }

    /// Whoever answers at one address of a server and is not the server keeps nobody
    /// from the next one, and the reason is that of the first who answered.
    #[test]
    fn a_wrong_answer_at_one_address_leads_to_the_next() {
        let there = [(); 3].map(|()| std::net::TcpListener::bind("127.0.0.1:0").unwrap());
        let at = there.each_ref().map(|l| l.local_addr().unwrap());
        let [wrong, silent, right] = at;
        let to = |good: Option<SocketAddr>| {
            move |sock: TcpStream| {
                let at = sock.peer_addr().unwrap();
                if Some(at) == good { Ok(at) } else { Err(Failure::another(&at.to_string())) }
            }
        };
        assert_eq!(first(&at, to(Some(right))).ok(), Some(right));
        let f = first(&[wrong, silent], to(None)).unwrap_err();
        assert!(format!("{f:?}").contains(&wrong.to_string()), "{f:?}");
        drop(there);
        assert_eq!(first(&at, to(Some(right))).unwrap_err().code, Failure::unreachable("").code);
        assert!(first(&[], to(None)).is_err());
    }

    /// How long a connection has for its answer to a ping: a line that takes what
    /// goes out may be slow, but not when the address of this device is gone.
    #[test]
    fn a_line_without_its_address_is_not_slow() {
        let to = Address::typed("192.0.2.1:443").unwrap();
        let ends = |local: &str, busy: bool| {
            let tls = Session::client(Arc::new(trust::config(&to).unwrap()), trust::name(&to).unwrap()).unwrap();
            let mut a = At::new(tls, local.parse().unwrap());
            if busy {
                let ask = Question {
                    ask: Ask::about(),
                    body: Vec::new(),
                    wants: Wants::Whole(Box::new(drop)),
                    opens: true,
                    tried: 0,
                    since: None,
                };
                assert!(a.begin(&to, ask, Instant::now()).is_ok());
            }
            let since = Instant::now();
            a.pings(since);
            // The system took something three seconds later.
            a.alive.at = since + Duration::from_secs(3);
            let first = a.ping_ends(since).unwrap();
            [first, a.ping_ends(first).unwrap()].map(|end| (end - since).as_secs())
        };
        assert_eq!(ends("127.0.0.1:4000", false), [8, 8]);
        assert_eq!(ends("127.0.0.1:4000", true), [5, 23]);
        assert_eq!(ends("203.0.113.77:4000", true), [5, 5]);
    }
}
