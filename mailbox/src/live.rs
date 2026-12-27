// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The live answers of the owners (docs/mailbox.md, "Live"): what waits for each
//! of them, and the few threads that watch the connections. A connection that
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

use crate::fail::{Code, Fail, Result};
use crate::gate::Held;
use crate::limits::{Times, WAITING_FOR_ONE};
use crate::server::LAST;
use crate::sys::{PollFd, Waker, poll, ready, watch};
use crate::{Log, lock};
use cbb_core::bytes::random_bytes;
use cbb_core::mailbox::frames::{self, ALL, END, READY};
use cbb_core::mailbox::pad;
use cbb_core::mailbox::unit::UNIT;

/// Why a connection ends, as the frame `end` says it.
pub const SUPERSEDED: u64 = 1;
pub const CLOSED: u64 = 2;
pub const STOPPING: u64 = 3;

/// How many connections one thread watches.
const PER_THREAD: usize = 2048;
/// What one write takes from the queue at once.
const BATCH: usize = 32 << 10;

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
    /// The passed units of long requests: they take turns with the others, so a
    /// short text does not wait behind a picture.
    long: VecDeque<Word>,
    /// Whose turn it is.
    turn: bool,
    /// The passed units, with those that are being written.
    bytes: u64,
    end: Option<(u64, Instant)>,
}

/// What waits for one connected owner.
pub struct Queue {
    waiting: Mutex<Waiting>,
    waker: Arc<Waker>,
}

impl Waiting {
    fn is_empty(&self) -> bool {
        self.words.is_empty() && self.long.is_empty()
    }

    fn next(&mut self) -> Option<Word> {
        self.turn = !self.turn;
        let (first, second) =
            if self.turn { (&mut self.words, &mut self.long) } else { (&mut self.long, &mut self.words) };
        first.pop_front().or_else(|| second.pop_front())
    }
}

impl Queue {
    pub fn is_full(&self, size: u64) -> bool {
        lock(&self.waiting).bytes + size > WAITING_FOR_ONE
    }

    /// Passes whole units on, of a long request or a short one; they are dropped
    /// when too much waits already.
    pub fn pass(&self, bytes: Vec<u8>, held: Held, long: bool) -> Result<()> {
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
            let of = if long { &mut w.long } else { &mut w.words };
            of.push_back(Word::Passed(bytes, held));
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

impl Queue {
    /// What waits for a connection whose thread wakes by `waker`.
    pub fn new(waker: Arc<Waker>) -> Arc<Queue> {
        Arc::new(Queue { waiting: Mutex::default(), waker })
    }
}

/// The frames of one live answer, in their order.
pub struct Feed {
    queue: Arc<Queue>,
    owner: Box<dyn Owner>,
    /// The units in the last frames, which count until those are written.
    writing: Vec<Held>,
    writing_bytes: u64,
    /// When a ping is due if nothing else is said.
    ping: Instant,
    ended: bool,
    /// Before this moment no unit follows: the mailbox has its speed.
    paced: Instant,
}

/// The longest time between two pings. Each comes sooner by chance.
fn longest(times: &Times) -> Duration {
    times.ping * 4 / 3
}

/// The time until the next ping.
fn until_ping(times: &Times) -> Duration {
    let part = f64::from(u16::from_be_bytes(random_bytes())) / f64::from(u16::MAX);
    times.ping * 2 / 3 + (times.ping * 2 / 3).mul_f64(part)
}

impl Feed {
    /// The frames for this owner, and the first of them.
    pub fn new(queue: Arc<Queue>, owner: Box<dyn Owner>, times: &Times, now: Instant) -> (Feed, Vec<u8>) {
        let ping = now + until_ping(times);
        let feed = Feed { queue, owner, writing: Vec::new(), writing_bytes: 0, ping, ended: false, paced: now };
        let most = longest(times).as_millis().div_ceil(1000) as u64;
        (feed, frames::of(READY, 1, |e| e.uint(1).uint(most)))
    }

    /// Whether the last frame was given.
    pub fn ended(&self) -> bool {
        self.ended
    }

    /// The next frames, once those before them are written; empty when there is
    /// nothing to say.
    pub fn next(&mut self, times: &Times, now: Instant) -> Vec<u8> {
        let mut out = Vec::new();
        self.writing.clear();
        lock(&self.queue.waiting).bytes -= std::mem::take(&mut self.writing_bytes);
        while out.len() < BATCH {
            let word = {
                let mut w = lock(&self.queue.waiting);
                // What is left at the end does not wait for its pace.
                if self.paced > now && w.end.is_none() {
                    break;
                }
                w.next()
            };
            match word {
                None => break,
                Some(Word::Passed(b, held)) => {
                    out.extend(b.chunks(UNIT).flat_map(|u| frames::unit(None, u)));
                    self.writing_bytes += b.len() as u64;
                    self.writing.push(held);
                }
                Some(Word::All) => out.extend(frames::of(ALL, 0, |e| e)),
                Some(Word::Kept(from, to)) => {
                    let next = match self.owner.give(from, to) {
                        Given::Unit(n, b, held, wait) => {
                            out.extend(frames::unit(Some(n), &b));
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
        if !out.is_empty() {
            // Nobody on the way counts the units by the length.
            out.extend(frames::ping(pad::beside_units()));
        }
        {
            let w = lock(&self.queue.waiting);
            if w.is_empty()
                && let Some((why, _)) = w.end
            {
                out.extend(frames::of(END, 1, |e| e.uint(1).uint(why)));
                self.ended = true;
            }
        }
        if out.is_empty() && now >= self.ping {
            out = frames::ping(pad::quiet());
        }
        if !out.is_empty() {
            self.ping = now + until_ping(times);
        }
        out
    }

    /// When something is due although nothing happens: a ping, or the next unit.
    pub fn due(&self) -> Instant {
        let w = lock(&self.queue.waiting);
        if w.is_empty() { self.ping } else { self.paced.min(self.ping) }
    }

    /// When an answer that ends is cut.
    pub fn cut(&self, times: &Times) -> Option<Instant> {
        lock(&self.queue.waiting).end.map(|(_, at)| at + times.drain)
    }
}

/// A connection that a thread watches with others.
pub trait Watched: Send {
    fn tcp(&self) -> &TcpStream;
    /// Whether something waits until the client takes more.
    fn pending(&self) -> bool;
    /// Reads what the client sent; false at the end.
    fn listen(&mut self, now: Instant) -> bool;
    /// Moves the connection on; false when it is over.
    fn step(&mut self, now: Instant) -> bool;
    /// When something is due although nothing happens.
    fn due(&self) -> Instant;
}

/// The connection of an owner behind a web server: it carries this answer and
/// nothing else.
pub struct Conn {
    tcp: TcpStream,
    feed: Feed,
    /// What is on its way to the socket, and how much of it is there.
    out: Vec<u8>,
    sent: usize,
    /// When the client took the last byte.
    moved: Instant,
    times: Times,
}

/// Wraps frames as a chunk of HTTP's body.
fn chunk(frames: &[u8], out: &mut Vec<u8>) {
    out.extend_from_slice(format!("{:x}\r\n", frames.len()).as_bytes());
    out.extend_from_slice(frames);
    out.extend_from_slice(b"\r\n");
}

impl Conn {
    /// The connection after its request; `head` is the answer's.
    pub fn new(
        tcp: TcpStream,
        head: Vec<u8>,
        queue: Arc<Queue>,
        owner: Box<dyn Owner>,
        times: Times,
    ) -> io::Result<Conn> {
        let now = Instant::now();
        tcp.set_nonblocking(true)?;
        let (feed, first) = Feed::new(queue, owner, &times, now);
        let mut c = Conn { tcp, feed, out: head, sent: 0, moved: now, times };
        chunk(&first, &mut c.out);
        Ok(c)
    }
}

impl Watched for Conn {
    fn tcp(&self) -> &TcpStream {
        &self.tcp
    }

    fn pending(&self) -> bool {
        self.sent < self.out.len()
    }

    /// A byte of the client ends the connection, and so does its end.
    fn listen(&mut self, _: Instant) -> bool {
        matches!(self.tcp.read(&mut [0u8; 1]), Err(e)
            if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted))
    }

    fn step(&mut self, now: Instant) -> bool {
        loop {
            while self.pending() {
                match self.tcp.write(self.out.get(self.sent..).unwrap_or_default()) {
                    Ok(0) => return false,
                    Ok(n) => {
                        self.sent += n;
                        self.moved = now;
                    }
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => return self.due() > now,
                    Err(_) => return false,
                }
            }
            self.out.clear();
            self.sent = 0;
            self.moved = now;
            if self.feed.ended() {
                let _ = self.tcp.shutdown(Shutdown::Write);
                return false;
            }
            let frames = self.feed.next(&self.times, now);
            if frames.is_empty() {
                return true;
            }
            chunk(&frames, &mut self.out);
            if self.feed.ended() {
                self.out.extend_from_slice(b"0\r\n\r\n");
            }
        }
    }

    fn due(&self) -> Instant {
        let next = if self.pending() { self.moved + self.times.write } else { self.feed.due() };
        self.feed.cut(&self.times).map_or(next, |at| next.min(at))
    }
}

/// One thread that watches connections.
pub struct Loop {
    new: Mutex<Vec<Box<dyn Watched>>>,
    waker: Arc<Waker>,
    conns: AtomicUsize,
}

impl Loop {
    pub fn waker(&self) -> Arc<Waker> {
        self.waker.clone()
    }

    /// Watches the connection until it ends.
    pub fn add(&self, c: Box<dyn Watched>) {
        self.conns.fetch_add(1, Ordering::Relaxed);
        lock(&self.new).push(c);
        self.waker.wake();
    }
}

/// The threads that watch the connections.
pub struct Lives {
    loops: Vec<Arc<Loop>>,
    threads: Mutex<Vec<JoinHandle<()>>>,
    stop: Arc<AtomicBool>,
}

impl Lives {
    /// Starts as many threads as most connections need.
    pub fn start(most: u64, log: &Log) -> io::Result<Lives> {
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
            threads.push(std::thread::Builder::new().name("live".into()).spawn(move || run(&l2, &stop, &log))?);
            loops.push(l);
        }
        Ok(Lives { loops, threads: Mutex::new(threads), stop })
    }

    /// The thread with the fewest connections.
    pub fn least(&self) -> Arc<Loop> {
        // There is one at least.
        let all = self.loops.iter().min_by_key(|l| l.conns.load(Ordering::Relaxed));
        all.unwrap_or(&self.loops[0]).clone()
    }

    /// Has the connections look again whether the server stops.
    pub fn wake(&self) {
        self.loops.iter().for_each(|l| l.waker.wake());
    }

    /// Waits until the connections have ended; what still goes on after a
    /// while is cut.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        self.wake();
        for t in lock(&self.threads).drain(..) {
            let _ = t.join();
        }
    }
}

fn run(l: &Loop, stop: &AtomicBool, log: &Log) {
    let mut conns: Vec<Box<dyn Watched>> = Vec::new();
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
            (!heard || c.listen(now)) && c.step(now)
        });
        l.conns.fetch_sub(before - conns.len(), Ordering::Relaxed);
        if stop.load(Ordering::SeqCst) {
            let since = *stopped.get_or_insert(now);
            if conns.is_empty() || now >= since + LAST {
                return;
            }
        }
        let next = conns.iter().map(|c| c.due()).min().unwrap_or(now + Duration::from_secs(60));
        let next = stopped.map_or(next, |s| next.min(s + LAST));
        fds.clear();
        fds.push(watch(l.waker.socket(), true, false));
        fds.extend(conns.iter().map(|c| watch(c.tcp(), true, c.pending())));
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

    /// A live answer that goes on only when the test says so.
    struct Still {
        feed: Feed,
        frames: Reader,
        gate: Arc<Gate>,
        says: Says,
    }

    impl Still {
        fn new(now: Instant) -> Still {
            let (gate, says) = (Gate::new(&Totals::OWN, false), Says::default());
            let owner = Box::new(Mailbox(says.clone(), gate.clone()));
            let queue = Queue::new(Arc::new(Waker::new().unwrap()));
            let (feed, first) = Feed::new(queue, owner, &Times::PAGE, now);
            let mut frames = Reader::default();
            frames.push(&first);
            assert_eq!(frames.take().unwrap(), Some(Heard::Ready(40)));
            Still { feed, frames, gate, says }
        }

        fn pass(&self, bytes: &[u8], long: bool) -> Result<()> {
            let held = self.gate.take(What::Waiting, Source::Unknown, bytes.len() as u64).unwrap();
            self.feed.queue.pass(bytes.to_vec(), held, long)
        }

        fn waits(&self) -> (u64, u64) {
            (self.gate.held(What::Waiting), lock(&self.feed.queue.waiting).bytes)
        }

        /// Everything that is due at this moment, as the owner hears it: the first
        /// byte of each unit, and 255 for the word that this is all. After units
        /// there is a ping, which hides how many they are.
        fn heard(&mut self, now: Instant) -> Vec<u8> {
            let mut all = Vec::new();
            loop {
                let frames = self.feed.next(&Times::PAGE, now);
                if frames.is_empty() {
                    return all;
                }
                self.frames.push(&frames);
                let mut last = None;
                while let Some(h) = self.frames.take().unwrap() {
                    match &h {
                        Heard::Ping => {}
                        Heard::All => all.push(255),
                        Heard::Unit(n, b) => {
                            assert!(n.is_none_or(|n| n == u64::from(b[0])));
                            all.push(b[0]);
                        }
                        h => panic!("{h:?}"),
                    }
                    last = Some(h);
                }
                assert_eq!(last, Some(Heard::Ping));
            }
        }
    }

    fn unit(n: u8) -> Vec<u8> {
        vec![n; UNIT]
    }

    /// Everything goes out in the order in which it came, whether it is kept
    /// or passed on, and what is gone by its turn is left out.
    #[test]
    fn one_order_for_everything() {
        let now = Instant::now();
        let mut s = Still::new(now);
        s.feed.queue.begin(Some(4));
        s.pass(&[unit(5), unit(6)].concat(), false).unwrap();
        s.feed.queue.kept(7);
        s.feed.queue.kept(8);
        s.pass(&unit(9), false).unwrap();
        s.feed.queue.kept(10);
        lock(&s.says).extend([(2, Say::Gone), (4, Say::Unread), (10, Say::Gone)]);
        assert_eq!(s.waits(), (3 * UNIT as u64, 3 * UNIT as u64));
        assert_eq!(s.heard(now), [1, 3, 255, 5, 6, 7, 8, 9]);
        assert_eq!((s.waits(), s.heard(now).len()), ((0, 0), 0));
    }

    /// What comes while a long transfer waits has the next turn, and the transfer
    /// goes on after it.
    #[test]
    fn a_long_transfer_lets_the_others_pass() {
        let now = Instant::now();
        let mut s = Still::new(now);
        s.feed.queue.begin(None);
        (10..14).for_each(|n| s.pass(&unit(n), true).unwrap());
        s.feed.queue.kept(1);
        s.pass(&unit(2), false).unwrap();
        assert_eq!(s.heard(now), [255, 10, 1, 11, 2, 12, 13]);
        assert_eq!(s.waits(), (0, 0));
    }

    /// The mailbox's speed and a lack of memory hold what follows back, and
    /// nothing overtakes it.
    #[test]
    fn what_waits_for_its_time_keeps_its_place() {
        let start = Instant::now();
        let mut s = Still::new(start);
        lock(&s.says).extend([(1, Say::Wait(10)), (2, Say::Later)]);
        s.feed.queue.begin(Some(2));
        s.pass(&unit(3), false).unwrap();
        let at = |s| start + Duration::from_secs(s);
        assert_eq!(s.heard(start), [1]);
        assert_eq!(s.feed.due(), at(10));
        assert!(s.heard(at(9)).is_empty());
        assert!(s.heard(at(10)).is_empty(), "there was no memory for it");
        assert_eq!(s.feed.due(), at(11));
        assert_eq!(s.heard(at(11)), [2, 255, 3]);
        assert!((at(31)..=at(51)).contains(&s.feed.due()), "the next is a ping");
    }

    /// The time between two pings and their length are never the same for long.
    #[test]
    fn pings_keep_no_beat() {
        let mut now = Instant::now();
        let mut s = Still::new(now);
        let (mut waits, mut sizes) = (Vec::new(), Vec::new());
        for _ in 0..200 {
            let wait = s.feed.due() - now;
            assert!((20.0..=40.0).contains(&wait.as_secs_f64()), "{wait:?}");
            assert!(s.feed.next(&Times::PAGE, now + wait / 2).is_empty());
            now += wait;
            waits.push(wait);
            sizes.push(s.feed.next(&Times::PAGE, now).len());
        }
        for (all, least) in
            [(&mut waits.iter().map(|w| w.as_millis() as usize).collect::<Vec<_>>(), 150), (&mut sizes, 80)]
        {
            all.sort_unstable();
            all.dedup();
            assert!(all.len() > least, "{}", all.len());
        }
    }

    /// At the end only what is kept nowhere still goes, at once.
    #[test]
    fn an_end_leaves_what_is_kept() {
        let now = Instant::now();
        let mut s = Still::new(now);
        lock(&s.says).push((1, Say::Wait(10)));
        s.feed.queue.begin(Some(2));
        assert_eq!(s.heard(now), [1]);
        s.pass(&unit(3), false).unwrap();
        s.pass(&unit(4), true).unwrap();
        s.feed.queue.end(STOPPING);
        assert_eq!(s.pass(&unit(5), false).unwrap_err().code, Code::Away);
        s.frames.push(&s.feed.next(&Times::PAGE, now));
        for n in [4, 3] {
            assert_eq!(s.frames.take().unwrap(), Some(Heard::Unit(None, unit(n))));
        }
        assert_eq!(s.frames.take().unwrap(), Some(Heard::Ping));
        assert_eq!(s.frames.take().unwrap(), Some(Heard::End(frames::End::Stops)));
        assert!(s.feed.ended());
    }

    /// What waits in memory for a slow owner is bounded; what is kept does
    /// not count there.
    #[test]
    fn passed_units_that_wait_are_bounded() {
        let now = Instant::now();
        let mut s = Still::new(now);
        let units = 100;
        let big = vec![9; units * UNIT];
        let fit = WAITING_FOR_ONE as usize / big.len();
        (0..fit).for_each(|n| s.pass(&big, n % 2 == 0).unwrap());
        assert_eq!(s.pass(&big, true).unwrap_err().code, Code::Busy);
        s.feed.queue.kept(1);
        let bytes = (fit * big.len()) as u64;
        assert_eq!(s.waits(), (bytes, bytes));
        let heard = s.heard(now);
        assert_eq!((heard.len(), heard.contains(&1)), (fit * units + 1, true));
        assert_eq!(s.waits(), (0, 0));
        s.pass(&big, true).unwrap();
    }
}
