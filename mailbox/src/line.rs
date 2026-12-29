// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A device's connection: HTTP/2 inside the server's own TLS (docs/mailbox.md,
//! "Requests"). All its requests and its live answer go over it side by side, and
//! none of them has the thread wait: what is not there yet has its moment, at
//! which [`crate::live`] calls again.

use std::collections::BTreeMap;
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cbb_core::http2::{Code, Connection, Event, Limits, Request};
use cbb_core::mailbox::pad;
use cbb_core::tls::Session;

use crate::budget::Source;
use crate::desk::{Asked, Desk, Does, Said, Takes};
use crate::fail::{self, Fail, Result};
use crate::gate::{Held, What};
use crate::http::{Answer, Body, HEAD_MAX, Head};
use crate::live::{Feed, Queue, Watched};
use crate::lock;
use crate::net::Pace;
use crate::sys::{Waker, keep_little_unsent};

/// What a device may have on its way at once.
const LIMITS: Limits = Limits { head: HEAD_MAX as u32, ..Limits::SERVER };
/// One read, and one write: a short answer waits for no more of a long one.
const PIECE: usize = 16 << 10;
/// How many reads and writes one connection has before the others have their turn.
const TURNS: usize = 4;

/// The end of slow work, with the number of its stream.
type Ends = Arc<Mutex<Vec<(u32, Result<Said>)>>>;

pub struct Line {
    tcp: TcpStream,
    tls: Session,
    h2: Connection,
    desk: Arc<Desk>,
    source: Source,
    waker: Arc<Waker>,
    /// The place of a connection without a live answer, which has its own.
    seat: Option<Held>,
    asked: BTreeMap<u32, Stream>,
    ends: Ends,
    /// What is on its way to the socket, and how much of it is there.
    out: Vec<u8>,
    sent: usize,
    /// When the client took the last byte.
    moved: Instant,
    /// The start of the connection's own time.
    start: Instant,
    /// Since when nothing is asked.
    idle: Instant,
    /// Set once the connection says no more: it hears the client until then, or
    /// the client would lose the last words to a reset.
    over: Option<Instant>,
    /// Whether there is more to do at once.
    again: bool,
}

/// A request under way.
struct Stream {
    asked: Asked,
    began: Instant,
    /// What came of its body, and how much more of it the client may send once it
    /// hears so.
    bytes: u64,
    owed: usize,
    /// How much of the answer waits, and when that last changed.
    left: usize,
    moved: Instant,
    does: Doing,
}

enum Doing {
    /// The body comes. At that moment the client hears that it may send more, or, if
    /// this was all, gets its answer.
    Takes {
        takes: Box<Takes>,
        pace: Pace,
        more: Instant,
        all: bool,
    },
    /// A thread works for it.
    Waits,
    /// The answer is on its way.
    Says,
    Lives(Box<Feed>),
}

impl Line {
    /// The connection after its handshake.
    pub fn new(
        tcp: TcpStream,
        tls: Session,
        desk: Arc<Desk>,
        source: Source,
        seat: Held,
        waker: Arc<Waker>,
    ) -> io::Result<Line> {
        tcp.set_nonblocking(true)?;
        keep_little_unsent(&tcp);
        let now = Instant::now();
        let mut h2 = Connection::server(LIMITS);
        h2.fills(pad::quiet);
        let mut line = Line {
            tcp,
            tls,
            h2,
            desk,
            source,
            waker,
            seat: Some(seat),
            asked: BTreeMap::new(),
            ends: Ends::default(),
            out: Vec::new(),
            sent: 0,
            moved: now,
            start: now,
            idle: now,
            over: None,
            again: false,
        };
        // What came with the end of the handshake.
        line.hear(now);
        Ok(line)
    }

    /// Takes what TLS has read.
    fn hear(&mut self, now: Instant) {
        let mut buf = [0u8; PIECE];
        while self.over.is_none() {
            let n = self.tls.read(&mut buf);
            if n == 0 {
                return;
            }
            let since = now.saturating_duration_since(self.start).as_millis() as u64;
            let fed = self.h2.feed(since, buf.get(..n).unwrap_or_default());
            while let Some(event) = self.h2.event() {
                self.happened(event, now);
            }
            if let Err(fault) = fed {
                if self.desk.debug {
                    (self.desk.log)(&cbb_core::said!("mailbox: a connection ends: {fault}"));
                }
                self.finish(now);
            }
        }
    }

    fn happened(&mut self, event: Event, now: Instant) {
        match event {
            Event::Request { stream, head } => self.ask(stream, &head, now),
            Event::Data { stream, data } => {
                // It stays nowhere here, so the other requests have their room again.
                self.h2.consumed_of_all(data.len());
                let Some(mut s) = self.asked.remove(&stream) else { return };
                s.owed += data.len();
                if let Doing::Takes { takes, pace, more, .. } = &mut s.does {
                    s.bytes += data.len() as u64;
                    pace.moved(data.len() as u64);
                    match takes.take(&data) {
                        Ok(wait) => {
                            let from = now.max(*more);
                            *more = from + pace.hold((now + wait).saturating_duration_since(from));
                        }
                        Err(f) => self.refuse(stream, &mut s, &f, false, now),
                    }
                }
                self.asked.insert(stream, s);
            }
            Event::End { stream } => {
                if let Some(Stream { does: Doing::Takes { all, .. }, .. }) = self.asked.get_mut(&stream) {
                    *all = true;
                }
            }
            Event::Reset { stream, .. } => {
                if self.asked.remove(&stream).is_some() {
                    self.idle = now;
                }
            }
            Event::Closing(_) | Event::Response { .. } | Event::Pong(_) => {}
        }
    }

    /// Begins with a request.
    fn ask(&mut self, stream: u32, request: &Request, now: Instant) {
        let arrived = self.desk.boxes.now();
        let mut head = Head::of(request);
        let stranger = head.as_mut().map_or(!self.desk.paths.is_empty(), |h| self.desk.takes_off(h));
        let mut s = Stream {
            asked: head.as_ref().map_or(Asked::ANOTHER, Asked::of),
            began: now,
            bytes: 0,
            owed: 0,
            left: 0,
            moved: now,
            does: Doing::Says,
        };
        let waker = &self.waker;
        let does = head.and_then(|h| self.desk.begin(&h, self.source, arrived, || Queue::new(waker.clone())));
        match does {
            Ok(Does::Says(said)) => self.answer(stream, &mut s, Ok(said), stranger, now),
            Ok(Does::Takes(takes)) => {
                s.does = Doing::Takes { takes, pace: Pace::start(&self.desk.times), more: now, all: false };
            }
            Ok(Does::Waits(work)) => {
                s.does = Doing::Waits;
                if let Err(f) = self.work(stream, work) {
                    self.refuse(stream, &mut s, &f, stranger, now);
                }
            }
            Ok(Does::Lives(live)) => {
                self.say(stream, &mut s, &self.desk.lives(), now);
                let (feed, first) = Feed::new(live.queue.clone(), Box::new(live), &self.desk.times, now);
                s.left = self.h2.send(stream, &first, false).unwrap_or(0);
                s.does = Doing::Lives(Box::new(feed));
                self.seat = None;
            }
            Err(f) => self.refuse(stream, &mut s, &f, stranger, now),
        }
        self.asked.insert(stream, s);
    }

    /// Has a thread do what waits for the disk.
    fn work(&self, stream: u32, work: Box<dyn FnOnce() -> Result<Said> + Send>) -> Result<()> {
        let held = self.desk.gate.take(What::Bodies, self.source, 1)?;
        let (ends, waker) = (self.ends.clone(), self.waker.clone());
        let run = move || {
            let end = work();
            drop(held);
            lock(&ends).push((stream, end));
            waker.wake();
        };
        self.desk.crew.run("disk", run).map_err(|e| Fail::why(fail::Code::ServerFull, format!("no thread: {e}")))
    }

    fn answer(&mut self, stream: u32, s: &mut Stream, end: Result<Said>, stranger: bool, now: Instant) {
        match end {
            Ok(said) => {
                let answer = self.desk.done(said);
                self.say(stream, s, &answer, now);
                self.desk.said(s.asked, s.bytes, answer.status, s.began.elapsed(), None);
            }
            Err(f) => self.refuse(stream, s, &f, stranger, now),
        }
    }

    fn refuse(&mut self, stream: u32, s: &mut Stream, f: &Fail, stranger: bool, now: Instant) {
        self.desk.note(f);
        self.say(stream, s, &self.desk.refusal(f, stranger), now);
        self.desk.said(s.asked, s.bytes, f.code.status(), s.began.elapsed(), Some(f));
    }

    fn say(&mut self, stream: u32, s: &mut Stream, answer: &Answer, now: Instant) {
        let fields = answer.fields(self.desk.clock.wall_ms());
        let fields: Vec<(&str, &str)> = fields.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
        let body: &[u8] = if let Body::Whole(_, b) = &answer.body { b } else { &[] };
        let end = body.is_empty() && !matches!(answer.body, Body::Goes(_));
        let said = self.h2.respond(stream, answer.status, &fields, end);
        if !end && said.is_ok() && !body.is_empty() {
            s.left = self.h2.send(stream, body, true).unwrap_or(0);
        }
        if said.is_err() {
            // The client takes no such head.
            self.h2.reset(stream, Code::INTERNAL_ERROR);
        }
        (s.moved, s.does) = (now, Doing::Says);
    }

    /// Moves a request on; false once it is done. `more` says that there is more to
    /// write.
    fn go_on(&mut self, stream: u32, s: &mut Stream, now: Instant, more: &mut bool) -> bool {
        let times = self.desk.times;
        match &mut s.does {
            Doing::Waits => return true,
            Doing::Takes { more: at, all: true, .. } => {
                if now >= *at
                    && let Doing::Takes { takes, .. } = std::mem::replace(&mut s.does, Doing::Says)
                {
                    self.answer(stream, s, takes.end(), false, now);
                    *more = true;
                }
                return true;
            }
            Doing::Takes { pace, more: at, .. } => {
                if s.owed > 0 && now >= *at {
                    self.h2.consumed_of_one(stream, std::mem::take(&mut s.owed));
                    *more = true;
                }
                if now >= pace.until() {
                    self.refuse(stream, s, &Fail::new(fail::Code::Slow), false, now);
                    *more = true;
                }
                return true;
            }
            Doing::Says | Doing::Lives(_) => {}
        }
        let left = self.h2.waiting(stream);
        if left.is_some_and(|n| n != s.left) {
            (s.left, s.moved) = (left.unwrap_or(0), now);
        }
        let feed = if let Doing::Lives(feed) = &mut s.does { Some(feed) } else { None };
        let cut = feed.as_ref().and_then(|f| f.cut(&times)).is_some_and(|at| now >= at);
        if left.is_some() && !cut && (s.left == 0 || now < s.moved + times.write) {
            if let Some(feed) = feed.filter(|f| s.left == 0 && !f.ended()) {
                let frames = feed.next(&times, now);
                if !frames.is_empty() {
                    s.left = self.h2.send(stream, &frames, feed.ended()).unwrap_or(0);
                    s.moved = now;
                    *more = true;
                }
            }
            return true;
        }
        // All is said, and what still comes of the body is for nobody; or the
        // client does not read.
        self.h2.reset(stream, if left.is_none() { Code::NO_ERROR } else { Code::CANCEL });
        *more = true;
        false
    }

    /// Moves all requests on; true when there is more to write.
    fn all_go_on(&mut self, now: Instant) -> bool {
        let mut more = false;
        let ends = std::mem::take(&mut *lock(&self.ends));
        for (stream, end) in ends {
            if let Some(mut s) = self.asked.remove(&stream) {
                self.answer(stream, &mut s, end, false, now);
                self.asked.insert(stream, s);
                more = true;
            }
        }
        let mut asked = std::mem::take(&mut self.asked);
        let n = asked.len();
        asked.retain(|stream, s| self.go_on(*stream, s, now, &mut more));
        if asked.len() < n {
            self.idle = now;
        }
        self.asked = asked;
        more
    }

    /// Writes what there is while the client takes it: whether something of a stream
    /// was written and then all of it, None when the connection is broken.
    fn write(&mut self, now: Instant) -> Option<(bool, bool)> {
        let mut turns = 0;
        loop {
            while self.pending() {
                match self.tcp.write(self.out.get(self.sent..).unwrap_or_default()) {
                    Ok(0) => return None,
                    Ok(n) => {
                        self.sent += n;
                        self.moved = now;
                    }
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Some((turns > 0, false)),
                    Err(_) => return None,
                }
            }
            (self.out, self.sent, self.moved) = (Vec::new(), 0, now);
            if turns == TURNS {
                self.again = true;
                return Some((true, false));
            }
            let plain = self.h2.take_outgoing(PIECE);
            if !plain.is_empty() {
                self.tls.write(&plain).ok()?;
            }
            if !self.tls.wants_write() {
                return Some((turns > 0, true));
            }
            turns += 1;
            self.out = self.tls.take_outgoing();
        }
    }

    /// Says the last words: what waits is still written, and nothing follows.
    fn finish(&mut self, now: Instant) {
        if self.over.is_some() {
            return;
        }
        self.over = Some(now + self.desk.times.drain);
        self.asked.clear();
        self.h2.close();
        let plain = self.h2.take_outgoing(LAST_WORDS);
        // A session that failed has its alert to say already.
        let _ = self.tls.write(&plain).and_then(|()| self.tls.close());
        self.out.extend(self.tls.take_outgoing());
    }

    /// Whether the connection has its place: a live answer, or a seat.
    fn seated(&mut self) -> bool {
        if self.seat.is_none() && !self.asked.values().any(|s| matches!(s.does, Doing::Lives(_))) {
            self.seat = self.desk.gate.take(What::Setups, self.source, 1).ok();
            return self.seat.is_some();
        }
        true
    }
}

/// More than ever waits at the end of a connection.
const LAST_WORDS: usize = 512 << 10;

impl Watched for Line {
    fn tcp(&self) -> &TcpStream {
        &self.tcp
    }

    fn pending(&self) -> bool {
        self.sent < self.out.len()
    }

    fn listen(&mut self, now: Instant) -> bool {
        let mut buf = [0u8; PIECE];
        for _ in 0..TURNS {
            match self.tcp.read(&mut buf) {
                Ok(0) => return false,
                Ok(_) if self.over.is_some() => {}
                Ok(n) => {
                    let fed = self.tls.feed(buf.get(..n).unwrap_or_default());
                    self.hear(now);
                    if fed.is_err() || self.tls.peer_closed() {
                        self.finish(now);
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return e.kind() == io::ErrorKind::WouldBlock,
            }
        }
        true
    }

    fn step(&mut self, now: Instant) -> bool {
        self.again = false;
        if self.over.is_none() {
            if self.desk.stopping() || !self.seated() {
                self.h2.close();
            }
            for turn in 0.. {
                if turn == TURNS {
                    self.again = true;
                    break;
                }
                let more = self.all_go_on(now);
                // What is written makes room for more.
                match self.write(now) {
                    None => return false,
                    Some((_, false)) => break,
                    Some((wrote, true)) if !wrote && !more => break,
                    Some(_) => {}
                }
            }
            let done = self.asked.is_empty() && !self.pending();
            if done && (self.h2.closing() || now >= self.idle + self.desk.times.idle) {
                self.finish(now);
            }
        }
        if let Some(until) = self.over {
            while self.pending() {
                match self.tcp.write(self.out.get(self.sent..).unwrap_or_default()) {
                    Ok(0) => return false,
                    Ok(n) => self.sent += n,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                    Err(e) => return e.kind() == io::ErrorKind::WouldBlock && now < until,
                }
            }
            let _ = self.tcp.shutdown(Shutdown::Write);
            return now < until;
        }
        !self.pending() || now < self.moved + self.desk.times.write
    }

    fn due(&self) -> Instant {
        if self.again {
            return self.moved;
        }
        if let Some(until) = self.over {
            return until;
        }
        let times = &self.desk.times;
        let of = |s: &Stream| match &s.does {
            Doing::Takes { more, all: true, .. } => *more,
            Doing::Takes { pace, more, .. } if s.owed > 0 => pace.until().min(*more),
            Doing::Takes { pace, .. } => pace.until(),
            Doing::Waits => self.moved + FAR,
            _ if s.left > 0 => s.moved + times.write,
            Doing::Says => self.moved + FAR,
            Doing::Lives(feed) => {
                let next = if feed.ended() { self.moved + FAR } else { feed.due() };
                feed.cut(times).map_or(next, |at| next.min(at))
            }
        };
        let line = self.pending().then(|| self.moved + times.write);
        let idle = self.asked.is_empty().then(|| self.idle + times.idle);
        self.asked.values().map(of).chain(line).chain(idle).min().unwrap_or(self.moved + FAR)
    }
}

/// Something else wakes the connection sooner.
const FAR: Duration = Duration::from_secs(3600);
