// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The live connections of the owners (docs/mailbox.md, "Live"): what waits
//! for each of them, and the few threads that write it out. A connection that
//! waits has no thread of its own, so thousands of them cost little more than
//! their sockets. The units that the server keeps wait by their numbers alone:
//! their bytes are read when their turn comes.

use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use cbb_core::tls::Session;

use crate::fail::{Code, Fail, Result};
use crate::gate::Held;
use crate::limits::{Times, WAITING_FOR_ONE};
use crate::sys::{PollFd, Waker, poll, ready, watch};
use crate::{Log, lock};
use cbb_core::mailbox::frames::{self, ALL, END, PING, READY};
use cbb_core::mailbox::unit::UNIT;

/// Why a connection ends, as the frame `end` says it.
pub const SUPERSEDED: u64 = 1;
pub const CLOSED: u64 = 2;
pub const STOPPING: u64 = 3;

/// How many connections one thread watches.
const PER_THREAD: usize = 2048;
/// What one write takes from the queue at once.
const BATCH: usize = 64 << 10;
/// TLS records without a byte of their own that a client may send.
const SILENT: usize = 16 << 10;

/// What waits to be said.
enum Word {
    /// Whole units that nobody keeps.
    Passed(Vec<u8>, Held),
    /// The units of the mailbox from this number to that one.
    Kept(u64, u64),
    /// Everything that lay there when the owner came has been said.
    All,
}

/// What the mailbox gives when the turn of its units comes.
pub enum Given {
    /// The first of them by its number, and how long to wait after it.
    Unit(u64, Vec<u8>, Held, Duration),
    /// The first of them cannot be read now. It stays for another connection.
    Unread(u64),
    /// None is left: they were erased, or their life ended.
    Nothing,
    /// There is no memory for one now: ask again after this time.
    Later(Duration),
}

/// Whose connection it is. It goes when the connection does.
pub trait Owner: Send {
    /// Asks for the first unit from one number to another.
    fn give(&mut self, from: u64, to: u64) -> Given;
}

#[derive(Default)]
struct Waiting {
    words: VecDeque<Word>,
    /// The passed units, with those that are being written.
    bytes: u64,
    end: Option<(u64, Instant)>,
}

/// What waits for one connected owner.
pub struct Queue {
    waiting: Mutex<Waiting>,
    waker: Arc<Waker>,
}

impl Queue {
    pub fn is_full(&self, size: u64) -> bool {
        lock(&self.waiting).bytes + size > WAITING_FOR_ONE
    }

    /// Passes whole units on; they are dropped when too much waits already.
    pub fn pass(&self, bytes: Vec<u8>, held: Held) -> Result<()> {
        let n = bytes.len() as u64;
        {
            let mut w = lock(&self.waiting);
            if w.end.is_some() {
                return Err(Fail::new(Code::Away));
            }
            if w.bytes + n > WAITING_FOR_ONE {
                return Err(Fail::new(Code::Busy).after(1));
            }
            w.bytes += n;
            w.words.push_back(Word::Passed(bytes, held));
        }
        self.waker.wake();
        Ok(())
    }

    /// Says what lies in the mailbox, up to this number, and that this is all.
    pub fn begin(&self, last: Option<u64>) {
        lock(&self.waiting).words.extend(last.map(|n| Word::Kept(0, n)).into_iter().chain([Word::All]));
        self.waker.wake();
    }

    /// Says that a unit of this number was put. The numbers grow.
    pub fn kept(&self, number: u64) {
        {
            let mut w = lock(&self.waiting);
            match w.words.back_mut() {
                Some(Word::Kept(_, to)) => *to = number,
                _ => w.words.push_back(Word::Kept(number, number)),
            }
        }
        self.waker.wake();
    }

    /// Ends the connection after what waits already and is kept nowhere.
    pub fn end(&self, why: u64) {
        {
            let mut w = lock(&self.waiting);
            w.words.retain(|w| matches!(w, Word::Passed(..)));
            w.end.get_or_insert((why, Instant::now()));
        }
        self.waker.wake();
    }
}

/// A connection that a thread watches.
pub struct Conn {
    tcp: TcpStream,
    tls: Option<Session>,
    queue: Arc<Queue>,
    /// What is on its way to the socket, and how much of it is there.
    out: Vec<u8>,
    sent: usize,
    /// The units in out, which count until it is written.
    writing: Vec<Held>,
    writing_bytes: u64,
    /// The last frame, and the last byte that the client took.
    framed: Instant,
    moved: Instant,
    silent: usize,
    ended: bool,
    /// Before this moment no unit follows: the mailbox has its speed.
    paced: Instant,
    owner: Box<dyn Owner>,
}

/// Wraps a frame as a chunk of HTTP's body.
fn chunk(frame: &[u8], out: &mut Vec<u8>) {
    out.extend_from_slice(format!("{:x}\r\n", frame.len()).as_bytes());
    out.extend_from_slice(frame);
    out.extend_from_slice(b"\r\n");
}

impl Conn {
    /// The connection after its request; head is the answer's, before the
    /// first frame.
    pub fn new(
        tcp: TcpStream,
        tls: Option<Session>,
        queue: Arc<Queue>,
        head: &[u8],
        times: &Times,
        owner: Box<dyn Owner>,
    ) -> cbb_core::error::Result<Conn> {
        let now = Instant::now();
        let mut c = Conn {
            tcp,
            tls,
            queue,
            out: Vec::new(),
            sent: 0,
            writing: Vec::new(),
            writing_bytes: 0,
            framed: now,
            moved: now,
            silent: 0,
            ended: false,
            paced: now,
            owner,
        };
        c.tcp.set_nonblocking(true).map_err(|e| cbb_core::error::Error::with("cannot watch a connection", e))?;
        let mut first = head.to_vec();
        let ping = times.ping.as_secs();
        chunk(&frames::of(READY, 1, |e| e.uint(1).uint(ping)), &mut first);
        c.write(&first, now)?;
        Ok(c)
    }

    fn write(&mut self, plain: &[u8], now: Instant) -> cbb_core::error::Result<()> {
        match &mut self.tls {
            None => self.out.extend_from_slice(plain),
            Some(s) => {
                s.write(plain)?;
                self.out.append(&mut s.take_outgoing());
            }
        }
        self.framed = now;
        Ok(())
    }

    fn pending(&self) -> bool {
        self.sent < self.out.len()
    }

    /// Reads what the client sent. A byte of it ends the connection, and so
    /// does its end.
    fn listen(&mut self) -> bool {
        let mut buf = [0u8; 4096];
        loop {
            let n = match self.tcp.read(&mut buf) {
                Ok(0) => return false,
                Ok(n) => n,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => return true,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => return false,
            };
            let Some(s) = &mut self.tls else { return false };
            self.silent += n;
            let fed = buf.get(..n).is_some_and(|b| s.feed(b).is_ok());
            if !fed || s.readable() || s.peer_closed() || self.silent > SILENT {
                return false;
            }
            self.out.append(&mut s.take_outgoing());
        }
    }

    /// Moves the connection on; false when it is over.
    fn step(&mut self, times: &Times, now: Instant) -> bool {
        loop {
            while self.pending() {
                match self.tcp.write(self.out.get(self.sent..).unwrap_or_default()) {
                    Ok(0) => return false,
                    Ok(n) => {
                        self.sent += n;
                        self.moved = now;
                    }
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                        return self.deadline(times) > now;
                    }
                    Err(_) => return false,
                }
            }
            self.out.clear();
            self.sent = 0;
            self.moved = now;
            self.writing.clear();
            if self.ended {
                let _ = self.tcp.shutdown(Shutdown::Write);
                return false;
            }
            let more = self.fill(times, now);
            match more {
                Ok(true) => {}
                Ok(false) => return true,
                Err(_) => return false,
            }
        }
    }

    /// Takes the next frames; false when there is nothing to say.
    fn fill(&mut self, times: &Times, now: Instant) -> cbb_core::error::Result<bool> {
        let mut plain = Vec::new();
        lock(&self.queue.waiting).bytes -= std::mem::take(&mut self.writing_bytes);
        while plain.len() < BATCH {
            let word = {
                let mut w = lock(&self.queue.waiting);
                // What is left at the end does not wait for its pace.
                if self.paced > now && w.end.is_none() {
                    break;
                }
                w.words.pop_front()
            };
            match word {
                None => break,
                Some(Word::Passed(b, held)) => {
                    let frames: Vec<u8> = b.chunks(UNIT).flat_map(|u| frames::unit(None, u)).collect();
                    chunk(&frames, &mut plain);
                    self.writing_bytes += b.len() as u64;
                    self.writing.push(held);
                }
                Some(Word::All) => chunk(&frames::of(ALL, 0, |e| e), &mut plain),
                Some(Word::Kept(from, to)) => {
                    let next = match self.owner.give(from, to) {
                        Given::Unit(n, b, held, wait) => {
                            chunk(&frames::unit(Some(n), &b), &mut plain);
                            self.writing.push(held);
                            self.paced = now + wait;
                            n + 1
                        }
                        Given::Unread(n) => n + 1,
                        Given::Nothing => continue,
                        Given::Later(wait) => {
                            self.paced = now + wait;
                            from
                        }
                    };
                    let mut w = lock(&self.queue.waiting);
                    if next <= to && w.end.is_none() {
                        w.words.push_front(Word::Kept(next, to));
                    }
                }
            }
        }
        {
            let w = lock(&self.queue.waiting);
            if w.words.is_empty()
                && let Some((why, _)) = w.end
            {
                chunk(&frames::of(END, 1, |e| e.uint(1).uint(why)), &mut plain);
                plain.extend_from_slice(b"0\r\n\r\n");
                self.ended = true;
            }
        }
        if plain.is_empty() && now >= self.framed + times.ping {
            chunk(&frames::of(PING, 0, |e| e), &mut plain);
        }
        if plain.is_empty() {
            return Ok(false);
        }
        self.write(&plain, now)?;
        if self.ended
            && let Some(s) = &mut self.tls
        {
            s.close()?;
            self.out.append(&mut s.take_outgoing());
        }
        Ok(true)
    }

    /// When something is due although nothing happens: a ping, the next unit, the
    /// end of a write that the client does not read, or of a connection that
    /// ends.
    fn deadline(&self, times: &Times) -> Instant {
        let w = lock(&self.queue.waiting);
        let next = match (self.pending(), w.words.is_empty()) {
            (true, _) => self.moved + times.write,
            (false, true) => self.framed + times.ping,
            (false, false) => self.paced.min(self.framed + times.ping),
        };
        w.end.map_or(next, |(_, at)| next.min(at + times.drain))
    }
}

struct Loop {
    new: Mutex<Vec<Conn>>,
    waker: Arc<Waker>,
    conns: AtomicUsize,
}

/// The threads that watch the connections.
pub struct Lives {
    loops: Vec<Arc<Loop>>,
    threads: Mutex<Vec<JoinHandle<()>>>,
    stop: Arc<AtomicBool>,
}

impl Lives {
    /// Starts as many threads as most connections need.
    pub fn start(most: u64, times: Times, log: &Log) -> io::Result<Lives> {
        let n = usize::try_from(most).unwrap_or(usize::MAX).div_ceil(PER_THREAD).clamp(1, 64);
        let stop = Arc::new(AtomicBool::new(false));
        let (mut loops, mut threads) = (Vec::new(), Vec::new());
        for _ in 0..n {
            let l = Arc::new(Loop {
                new: Mutex::new(Vec::new()),
                waker: Arc::new(Waker::new()?),
                conns: AtomicUsize::new(0),
            });
            let (l2, stop, log) = (l.clone(), stop.clone(), log.clone());
            threads.push(std::thread::Builder::new().name("live".into()).spawn(move || run(&l2, &times, &stop, &log))?);
            loops.push(l);
        }
        Ok(Lives { loops, threads: Mutex::new(threads), stop })
    }

    /// The thread with the fewest connections, by its number.
    fn least(&self) -> &Arc<Loop> {
        // There is one at least.
        let all = self.loops.iter().min_by_key(|l| l.conns.load(Ordering::Relaxed));
        all.unwrap_or(&self.loops[0])
    }

    /// A queue for a connection, which [`Lives::add`] takes with it.
    pub fn queue(&self) -> Arc<Queue> {
        Arc::new(Queue { waiting: Mutex::default(), waker: self.least().waker.clone() })
    }

    /// Watches the connection until it ends.
    pub fn add(&self, c: Conn) {
        let l = self.loops.iter().find(|l| Arc::ptr_eq(&l.waker, &c.queue.waker));
        if let Some(l) = l {
            l.conns.fetch_add(1, Ordering::Relaxed);
            lock(&l.new).push(c);
            l.waker.wake();
        }
    }

    /// Waits until the connections have ended; what still goes on after a
    /// while is cut.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        for l in &self.loops {
            l.waker.wake();
        }
        for t in lock(&self.threads).drain(..) {
            let _ = t.join();
        }
    }
}

fn run(l: &Loop, times: &Times, stop: &AtomicBool, log: &Log) {
    let mut conns: Vec<Conn> = Vec::new();
    let mut fds: Vec<PollFd> = Vec::new();
    let mut stopped: Option<Instant> = None;
    loop {
        let now = Instant::now();
        let old = conns.len();
        conns.append(&mut lock(&l.new));
        let fresh = conns.len() - old;
        // What poll said about each, by its place; the new ones were not asked.
        let mut at = 0;
        let before = conns.len();
        conns.retain_mut(|c| {
            let heard = fds.get(at + 1).is_some_and(|f| at < before - fresh && ready(f).0);
            at += 1;
            (!heard || c.listen()) && c.step(times, now)
        });
        l.conns.fetch_sub(before - conns.len(), Ordering::Relaxed);
        if stop.load(Ordering::SeqCst) {
            let since = *stopped.get_or_insert(now);
            if conns.is_empty() || now >= since + times.drain {
                return;
            }
        }
        let next = conns.iter().map(|c| c.deadline(times)).min().unwrap_or(now + Duration::from_secs(60));
        let next = stopped.map_or(next, |s| next.min(s + times.drain));
        fds.clear();
        fds.push(watch(l.waker.socket(), true, false));
        fds.extend(conns.iter().map(|c| watch(&c.tcp, true, c.pending())));
        if let Err(e) = poll(&mut fds, next.saturating_duration_since(Instant::now())) {
            // Without it nothing is heard; the next round asks again.
            log(&cbb_core::said!("mailbox: cannot watch the live connections: {e}"));
            fds.clear();
            std::thread::sleep(Duration::from_millis(100));
        }
        l.waker.clear();
    }
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;

    use cbb_core::mailbox::frames::{Heard, Reader};

    use super::*;
    use crate::budget::Source;
    use crate::gate::{Gate, What};
    use crate::limits::Totals;

    /// What the mailbox says of a unit by its number, set by the test: each word
    /// once, and then it gives the unit.
    type Says = Arc<Mutex<Vec<(u64, Say)>>>;

    #[derive(Clone, Copy)]
    enum Say {
        Wait(u64),
        Gone,
        Unread,
        Later,
    }

    struct Mailbox(Says, Arc<Gate>);

    impl Owner for Mailbox {
        fn give(&mut self, from: u64, to: u64) -> Given {
            let mut says = lock(&self.0);
            for n in from.max(1)..=to {
                let at = says.iter().position(|s| s.0 == n);
                let wait = match at.map(|at| says.remove(at).1) {
                    Some(Say::Gone) => continue,
                    Some(Say::Unread) => return Given::Unread(n),
                    Some(Say::Later) => return Given::Later(Duration::from_secs(1)),
                    Some(Say::Wait(s)) => s,
                    None => 0,
                };
                let held = self.1.take(What::Waiting, Source::Unknown, UNIT as u64).unwrap();
                return Given::Unit(n, unit(n as u8), held, Duration::from_secs(wait));
            }
            Given::Nothing
        }
    }

    /// A connection that moves only when the test says so.
    struct Still {
        conn: Conn,
        client: TcpStream,
        frames: Reader,
        gate: Arc<Gate>,
        says: Says,
        lives: Lives,
    }

    impl Still {
        fn new() -> Still {
            let log: Log = Arc::new(|_: &str| {});
            let lives = Lives::start(1, Times::PAGE, &log).unwrap();
            let l = TcpListener::bind("127.0.0.1:0").unwrap();
            let client = TcpStream::connect(l.local_addr().unwrap()).unwrap();
            let tcp = l.accept().unwrap().0;
            let (gate, says) = (Gate::new(&Totals::HUB, false), Says::default());
            let owner = Box::new(Mailbox(says.clone(), gate.clone()));
            let conn = Conn::new(tcp, None, lives.queue(), &[], &Times::PAGE, owner).unwrap();
            Still { conn, client, frames: Reader::default(), gate, says, lives }
        }

        fn pass(&self, bytes: &[u8]) -> Result<()> {
            let held = self.gate.take(What::Waiting, Source::Unknown, bytes.len() as u64).unwrap();
            self.conn.queue.pass(bytes.to_vec(), held)
        }

        fn waits(&self) -> (u64, u64) {
            (self.gate.held(What::Waiting), lock(&self.conn.queue.waiting).bytes)
        }

        /// Writes everything that is due at this moment, and returns what the
        /// owner hears of it after `ready`: the first byte of each unit, and
        /// 255 for the word that this is all.
        fn heard(&mut self, now: Instant) -> Vec<u8> {
            let mut all = Vec::new();
            let mut buf = vec![0; 1 << 16];
            loop {
                assert!(self.conn.step(&Times::PAGE, now));
                let done = !self.conn.pending();
                if done {
                    // Nothing more is written: what is on its way comes at
                    // once.
                    self.client.set_read_timeout(Some(Duration::from_millis(100))).unwrap();
                }
                match self.client.read(&mut buf) {
                    Ok(n) => self.frames.push(&buf[..n]).unwrap(),
                    Err(e) if done && matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                        self.client.set_read_timeout(None).unwrap();
                        return all;
                    }
                    Err(e) => panic!("{e}"),
                }
                while let Some(h) = self.frames.take().unwrap() {
                    match h {
                        Heard::Ready(_) => {}
                        Heard::All => all.push(255),
                        Heard::Unit(n, b) => {
                            assert!(n.is_none_or(|n| n == u64::from(b[0])));
                            all.push(b[0]);
                        }
                        h => panic!("{h:?}"),
                    }
                }
            }
        }
    }

    impl Drop for Still {
        fn drop(&mut self) {
            self.lives.stop();
        }
    }

    fn unit(n: u8) -> Vec<u8> {
        vec![n; UNIT]
    }

    /// Everything goes out in the order in which it came, whether it is kept
    /// or passed on, and what is gone by its turn is left out.
    #[test]
    fn one_order_for_everything() {
        let mut s = Still::new();
        s.conn.queue.begin(Some(4));
        s.pass(&[unit(5), unit(6)].concat()).unwrap();
        s.conn.queue.kept(7);
        s.conn.queue.kept(8);
        s.pass(&unit(9)).unwrap();
        s.conn.queue.kept(10);
        lock(&s.says).extend([(2, Say::Gone), (4, Say::Unread), (10, Say::Gone)]);
        assert_eq!(s.waits(), (3 * UNIT as u64, 3 * UNIT as u64));
        let now = Instant::now();
        assert_eq!(s.heard(now), [1, 3, 255, 5, 6, 7, 8, 9]);
        assert_eq!((s.waits(), s.heard(now).len()), ((0, 0), 0));
    }

    /// The mailbox's speed and a lack of memory hold what follows back, and
    /// nothing overtakes it.
    #[test]
    fn what_waits_for_its_time_keeps_its_place() {
        let mut s = Still::new();
        lock(&s.says).extend([(1, Say::Wait(10)), (2, Say::Later)]);
        s.conn.queue.begin(Some(2));
        s.pass(&unit(3)).unwrap();
        let start = Instant::now();
        let at = |s| start + Duration::from_secs(s);
        assert_eq!(s.heard(start), [1]);
        assert_eq!(s.conn.deadline(&Times::PAGE), at(10));
        assert!(s.heard(at(9)).is_empty());
        assert!(s.heard(at(10)).is_empty(), "there was no memory for it");
        assert_eq!(s.conn.deadline(&Times::PAGE), at(11));
        assert_eq!(s.heard(at(11)), [2, 255, 3]);
        assert_eq!(s.conn.deadline(&Times::PAGE), at(41), "the next is a ping");
    }

    /// At the end only what is kept nowhere still goes, at once.
    #[test]
    fn an_end_leaves_what_is_kept() {
        let mut s = Still::new();
        lock(&s.says).push((1, Say::Wait(10)));
        s.conn.queue.begin(Some(2));
        let now = Instant::now();
        assert_eq!(s.heard(now), [1]);
        s.pass(&unit(3)).unwrap();
        s.conn.queue.end(STOPPING);
        assert_eq!(s.pass(&unit(4)).unwrap_err().code, Code::Away);
        assert!(!s.conn.step(&Times::PAGE, now));
        let mut b = Vec::new();
        s.client.read_to_end(&mut b).unwrap();
        s.frames.push(&b).unwrap();
        assert_eq!(s.frames.take().unwrap(), Some(Heard::Unit(None, unit(3))));
        assert_eq!(s.frames.take().unwrap(), Some(Heard::End(frames::End::Stops)));
        assert!(s.frames.over());
    }

    /// What waits in memory for a slow owner is bounded; what is kept does
    /// not count there.
    #[test]
    fn passed_units_that_wait_are_bounded() {
        let mut s = Still::new();
        let units = 100;
        let big = vec![9; units * UNIT];
        let fit = WAITING_FOR_ONE as usize / big.len();
        (0..fit).for_each(|_| s.pass(&big).unwrap());
        assert_eq!(s.pass(&big).unwrap_err().code, Code::Busy);
        s.conn.queue.kept(1);
        let bytes = (fit * big.len()) as u64;
        assert_eq!(s.waits(), (bytes, bytes));
        let heard = s.heard(Instant::now());
        assert_eq!((heard.len(), heard.last()), (fit * units + 1, Some(&1)));
        assert_eq!(s.waits(), (0, 0));
        s.pass(&big).unwrap();
    }
}
