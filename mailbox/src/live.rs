// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The live connections of the owners (docs/mailbox.md, "Live"): what waits
//! for each of them, and the few threads that write it out. A connection that
//! waits has no thread of its own, so thousands of them cost little more than
//! their sockets.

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
use cbb_core::mailbox::frames::{self, END, KEPT, MESSAGE, PING, READY};

/// Why a connection ends, as the frame `end` says it.
pub const SUPERSEDED: u64 = 1;
pub const CLOSED: u64 = 2;
pub const STOPPING: u64 = 3;

/// How many connections one thread watches.
const PER_THREAD: usize = 2048;
/// A waiting message counts for this at least: it takes memory beside its
/// bytes.
pub const LEAST: u64 = 256;
/// What one write takes from the queue at once.
const BATCH: usize = 64 << 10;
/// TLS records without a byte of their own that a client may send.
const SILENT: usize = 16 << 10;

#[derive(Default)]
struct Waiting {
    messages: VecDeque<(Vec<u8>, Held)>,
    /// What the messages count for, with those that are being written.
    bytes: u64,
    kept: bool,
    end: Option<(u64, Instant)>,
}

/// What waits for one connected owner.
pub struct Queue {
    waiting: Mutex<Waiting>,
    waker: Arc<Waker>,
}

fn count(size: u64) -> u64 {
    size.max(LEAST)
}

impl Queue {
    pub fn is_full(&self, size: u64) -> bool {
        lock(&self.waiting).bytes + count(size) > WAITING_FOR_ONE
    }

    /// Adds a message; it is dropped when too much waits already.
    pub fn push(&self, message: Vec<u8>, held: Held) -> Result<()> {
        let n = count(message.len() as u64);
        {
            let mut w = lock(&self.waiting);
            if w.end.is_some() {
                return Err(Fail::new(Code::Away));
            }
            if w.bytes + n > WAITING_FOR_ONE {
                return Err(Fail::new(Code::Busy).after(1));
            }
            w.bytes += n;
            w.messages.push_back((message, held));
        }
        self.waker.wake();
        Ok(())
    }

    /// Says that something new is kept.
    pub fn kept(&self) {
        lock(&self.waiting).kept = true;
        self.waker.wake();
    }

    /// Ends the connection after what waits already.
    pub fn end(&self, why: u64) {
        lock(&self.waiting).end.get_or_insert((why, Instant::now()));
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
    /// The messages in out, which count until it is written.
    writing: Vec<Held>,
    writing_bytes: u64,
    /// The last frame, and the last byte that the client took.
    framed: Instant,
    moved: Instant,
    silent: usize,
    ended: bool,
    /// Runs when the connection is gone.
    gone: Option<Box<dyn FnOnce() + Send>>,
}

impl Drop for Conn {
    fn drop(&mut self) {
        if let Some(f) = self.gone.take() {
            f();
        }
    }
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
        gone: impl FnOnce() + Send + 'static,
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
            gone: Some(Box::new(gone)),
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
        {
            let mut w = lock(&self.queue.waiting);
            w.bytes -= self.writing_bytes;
            self.writing_bytes = 0;
            while plain.len() < BATCH
                && let Some((m, held)) = w.messages.pop_front()
            {
                chunk(&frames::of(MESSAGE, 1, |e| e.uint(1).bytes(&m)), &mut plain);
                self.writing_bytes += count(m.len() as u64);
                self.writing.push(held);
            }
            if std::mem::take(&mut w.kept) {
                chunk(&frames::of(KEPT, 0, |e| e), &mut plain);
            }
            if w.messages.is_empty()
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

    /// When something is due although nothing happens: a ping, the end of a
    /// write that the client does not read, or of a connection that ends.
    fn deadline(&self, times: &Times) -> Instant {
        let next = if self.pending() { self.moved + times.write } else { self.framed + times.ping };
        match lock(&self.queue.waiting).end {
            Some((_, at)) => next.min(at + times.drain),
            None => next,
        }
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
