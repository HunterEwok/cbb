// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! One connection for everything: requests, bodies and the live answer go side by
//! side over HTTP/2, and what a client may hold there has its limits.

use std::collections::BTreeMap;
use std::time::Instant;

use cbb_core::http2::Code;

use super::*;
use crate::gate::What;
use crate::limits::{KIB, REQUEST_MAX, Speed};

/// One request, as far as its answer came.
#[derive(Default)]
struct Answer {
    status: u16,
    body: Vec<u8>,
    over: bool,
    reset: Option<Code>,
}

/// A connection with many requests at once.
struct Many {
    c: Client,
    got: BTreeMap<u32, Answer>,
    pongs: usize,
    closing: bool,
    /// Whether what came is told as consumed.
    consumes: bool,
}

impl Many {
    fn to(s: &Server) -> Many {
        Many { c: Client::to(s), got: BTreeMap::new(), pongs: 0, closing: false, consumes: true }
    }

    fn h2(&mut self) -> &mut Connection {
        self.c.h2.as_mut().unwrap()
    }

    fn begin(&mut self, line: &str, token: &Token, more: Headers<'_>, end: bool) -> u32 {
        let stream = self.asks(line, token, more, end);
        self.c.flush().unwrap();
        stream
    }

    /// A request that goes with the next bytes that are sent.
    fn asks(&mut self, line: &str, token: &Token, more: Headers<'_>, end: bool) -> u32 {
        let (method, path) = line.split_once(' ').unwrap();
        let auth = format!("Bearer {}", hex(&**token));
        let fields: Vec<_> = [("authorization", auth.as_str())].into_iter().chain(more.iter().copied()).collect();
        let stream = self.h2().request(method, "test", path, &fields, end).unwrap();
        self.got.insert(stream, Answer::default());
        stream
    }

    /// The same for units, which follow.
    fn begin_put(&mut self, o: Owner, life: u64, size: usize) -> u32 {
        let (life, size) = (life.to_string(), size.to_string());
        let more = [("cbb-life", life.as_str()), ("content-length", size.as_str())];
        self.asks(&format!("POST {}/units", o.path()), &o.put_token(), &more, false)
    }

    fn live(&mut self, o: Owner) -> u32 {
        self.begin(&format!("GET {}/live", o.path()), &o.secret(), &[], true)
    }

    fn send(&mut self, stream: u32, b: &[u8], end: bool) {
        assert_eq!(self.h2().send(stream, b, end), Ok(b.len()));
        self.c.flush().unwrap();
    }

    /// Reads until it holds, a minute at most: pings come on a connection whose
    /// answer never does.
    #[track_caller]
    fn until(&mut self, mut holds: impl FnMut(&Many) -> bool) {
        let start = Instant::now();
        while !holds(self) {
            assert!(start.elapsed() < Duration::from_secs(60), "it never came to that");
            assert_eq!(self.c.come(), Came::Bytes, "the connection ended");
            for event in std::mem::take(&mut self.c.others) {
                match event {
                    Event::Response { stream, head } => self.got.get_mut(&stream).unwrap().status = head.status,
                    Event::Data { stream, data } => {
                        if self.consumes {
                            self.h2().consumed(stream, data.len());
                        }
                        self.got.get_mut(&stream).unwrap().body.extend(data);
                    }
                    Event::End { stream } => self.got.get_mut(&stream).unwrap().over = true,
                    Event::Reset { stream, code, .. } => self.got.get_mut(&stream).unwrap().reset = Some(code),
                    Event::Pong(_) => self.pongs += 1,
                    Event::Closing(_) => self.closing = true,
                    Event::Request { .. } => unreachable!(),
                }
            }
            self.c.flush().unwrap();
        }
    }

    /// The answer to a request that ends.
    #[track_caller]
    fn answer(&mut self, stream: u32) -> Answer {
        self.until(|m| m.got[&stream].over);
        self.got.remove(&stream).unwrap()
    }

    /// The first bytes of the units that came on a live answer.
    fn units(&self, stream: u32) -> Vec<u8> {
        let mut r = cbb_core::mailbox::frames::Reader::default();
        r.push(&self.got[&stream].body);
        std::iter::from_fn(|| r.take().unwrap())
            .filter_map(|h| if let cbb_core::mailbox::frames::Heard::Unit(_, b) = h { Some(b[0]) } else { None })
            .collect()
    }
}

/// A device hears its new mailbox and closes the one before on the same connection:
/// neither disturbs the other.
#[test]
fn a_mailbox_is_closed_beside_a_live_answer() {
    let w = World::own();
    let s = w.start();
    let (new, former, mut other) = (Owner(1), Owner(2), Client::to(&s));
    let mut m = Many::to(&s);
    for o in [new, former] {
        let open = m.begin(&format!("PUT {}", o.path()), &o.secret(), &[], true);
        assert_eq!(m.answer(open).status, 200);
    }
    let (old_live, live) = (m.live(former), m.live(new));
    until("both live", || s.counts()[2] == 2);
    until("a live answer is the connection's place", || s.gate().held(What::Setups) == 1);
    other.put(new, 0, b"1").ok();
    let close = m.begin(&format!("DELETE {}", former.path()), &former.secret(), &[], true);
    other.put(new, 0, b"2").ok();
    assert_eq!(m.answer(close).status, 204);
    m.answer(old_live);
    other.put(new, 0, b"3").ok();
    m.until(|m| m.units(live) == b"123");
    assert_eq!((s.counts()[0], s.counts()[2]), (1, 1));
    // When the last of them goes, the connection stays, in another place.
    m.h2().reset(live, Code::CANCEL);
    m.c.flush().unwrap();
    until("it has a seat", || s.gate().held(What::Setups) == 2 && s.counts()[2] == 0);
    let about = m.begin("GET /cbb/1/server", &new.secret(), &[], true);
    assert_eq!(m.answer(about).status, 200);
}

/// A long body, also one that its mailbox's speed holds back, keeps no other
/// request of the connection waiting.
#[test]
fn a_long_body_holds_no_other_request() {
    let mut w = World::own();
    // The long one takes minutes.
    let slow = Speed { rate: 4 * KIB, burst: UNIT as u64 };
    w.tiers = vec![Tier { relay: slow, ..Tier::OWN }];
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    let _l = Client::to(&s).live(me).ready();
    let mut m = Many::to(&s);
    let long = m.begin_put(me, 0, REQUEST_MAX as usize);
    m.send(long, &vec![1; 60_000], false);
    for n in 0..200 {
        let put = m.begin_put(me, 60, UNIT);
        m.send(put, &vec![n; UNIT], true);
        assert_eq!(m.answer(put).status, 200);
    }
    assert_eq!((m.got[&long].status, s.gate().held(What::Bodies)), (0, 1));
    assert_eq!(s.boxes().lies(&name_of(&me.secret())).unwrap().len(), 200);
    // What a client leaves unfinished leaves nothing.
    m.h2().reset(long, Code::CANCEL);
    m.c.flush().unwrap();
    until("its place is free", || s.gate().held(What::Bodies) == 0);
}

/// The speed of a mailbox holds the sender back, and no byte gets lost over it.
#[test]
fn a_body_goes_at_its_mailboxs_speed() {
    let mut w = World::own();
    let speed = Speed { rate: 1 << 20, burst: 64 * KIB };
    w.tiers = vec![Tier { relay: speed, ..Tier::OWN }];
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    let mut l = Client::to(&s).live(me).ready();
    // The tests' clock stands still, so every byte over the burst has its wait, in
    // and out: the next request comes after the answer.
    for (units, least) in [(REQUEST_MAX as usize / UNIT, 0.25), (100, 0.24)] {
        let start = Instant::now();
        c.post(me, 0, &vec![1; units * UNIT]).ok();
        assert!(start.elapsed().as_secs_f64() >= least, "{:?}", start.elapsed());
        (0..units).for_each(|_| assert_eq!(l.next(), Some(Frame::Unit(None, vec![1; UNIT]))));
    }
}

/// A client that takes nothing of one answer loses that answer alone.
#[test]
fn an_answer_that_nobody_takes_is_cut_alone() {
    let mut w = World::own();
    w.times.write = Duration::from_millis(300);
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    c.put(me, 60, &vec![1; REQUEST_MAX as usize]).ok();
    let mut m = Many::to(&s);
    let small = Limits { stream_window: 65_535, ..Limits::CLIENT };
    m.c.h2 = Some(Connection::client(small));
    m.consumes = false;
    let live = m.live(me);
    m.until(|m| m.got[&live].reset.is_some());
    assert_eq!((m.got[&live].reset, m.got[&live].body.len()), (Some(Code::CANCEL), 65_535));
    until("nothing waits", || s.gate().held(What::Waiting) == 0 && s.counts()[2] == 0);
    let about = m.begin("GET /cbb/1/server", &me.secret(), &[], true);
    assert_eq!(m.answer(about).status, 200);
}

/// The server takes 64 requests of a connection at once, and 32 bodies of an
/// address. Those over it get no work, and the others go on.
#[test]
fn requests_at_once_are_bounded() {
    let w = World::own();
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    let mut m = Many::to(&s);
    // The client does not know the server's bound yet.
    let all: Vec<_> = (0..80).map(|_| m.begin_put(me, 60, UNIT)).collect();
    m.c.flush().unwrap();
    let count = |m: &Many, is: &dyn Fn(&Answer) -> bool| m.got.values().filter(|a| is(a)).count();
    m.until(|m| count(m, &|a| a.reset == Some(Code::REFUSED_STREAM)) == 16 && count(m, &|a| a.status == 429) == 32);
    assert_eq!(s.gate().held(What::Bodies), 32);
    for stream in &all[..32] {
        m.send(*stream, &[2; UNIT], true);
        assert_eq!(m.answer(*stream).status, 200);
    }
    until("their places are free", || s.gate().held(What::Bodies) == 0);
}

/// A connection without a request ends after its time, and says so before: a
/// request that comes too late is certainly not taken.
#[test]
fn the_end_of_a_connection_is_told() {
    let mut w = World::own();
    w.times.idle = Duration::from_millis(300);
    let s = w.start();
    // The time of the server begins with the connection.
    let start = Instant::now();
    let mut m = Many::to(&s);
    // Signs of life are no requests.
    m.c.tcp.set_read_timeout(Some(Duration::from_millis(30))).unwrap();
    let mut said = false;
    loop {
        m.h2().ping([1; 8]);
        let gone = m.c.flush().is_err();
        let came = loop {
            match m.c.come() {
                Came::Bytes => {}
                came => break came,
            }
        };
        said |= m.c.others.drain(..).any(|e| matches!(e, Event::Closing(Code::NO_ERROR)));
        if gone || came == Came::End {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(60), "it goes on and on");
    }
    assert!(said, "{:?}", start.elapsed());
    assert!(start.elapsed() >= Duration::from_millis(300), "{:?}", start.elapsed());
    until("its place is free", || s.gate().held(What::Setups) == 0);
}

/// What is no HTTP/2 ends its connection, with a reason that the log has in debug
/// mode.
#[test]
fn a_broken_connection_has_its_reason_in_the_log() {
    let w = World::own();
    let s = w.start();
    let mut m = Many::to(&s);
    m.c.flush().unwrap();
    m.c.plain(b"GET / HTTP/1.1\r\nHost: a\r\n\r\n").unwrap();
    m.c.rest();
    until("the log says it", || lock(&w.said).iter().any(|l| l.contains("a connection ends: ")));
    until("its place is free", || s.gate().held(What::Setups) == 0);
}

/// Equal requests get answers whose lengths say nothing.
#[test]
fn equal_answers_have_no_length_of_their_own() {
    let w = World::own();
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    let mut sizes = BTreeMap::new();
    for _ in 0..1000 {
        w.clock.pass(100);
        let r = c.put(me, 60, b"a copy").ok();
        let size: usize = r.headers.iter().map(|(n, v)| n.len() + v.len()).sum();
        *sizes.entry(size).or_insert(0) += 1;
    }
    assert!(sizes.len() > 200 && sizes.values().all(|n| *n < 30), "{sizes:?}");
}
