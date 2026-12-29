// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The deadlines: a client that trickles does not move them. The times are
//! short here, and what the tests wait for is the server's answer or the end
//! of the connection.

use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use super::*;
use crate::gate::What;
use crate::limits::{REQUEST_MAX, Speed};

const SHORT: Duration = Duration::from_millis(300);

/// Sends one byte after another until the server ends it, and returns how
/// long that took.
fn trickle(c: &mut Client, more: impl Fn(usize) -> Vec<u8>) -> Duration {
    let start = Instant::now();
    c.tcp.set_read_timeout(Some(Duration::from_millis(10))).unwrap();
    for n in 0.. {
        let gone = c.raw(&more(n)).is_err();
        // The end of it is a refusal or a close; beside a body HTTP/2 has words of
        // its own.
        let end = match c.come() {
            Came::Bytes => c.h2.is_none() || c.head.is_some(),
            came => came == Came::End,
        };
        if gone || end {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(60), "it goes on and on");
    }
    c.tcp.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    start.elapsed()
}

#[test]
fn a_trickled_handshake_is_cut() {
    let mut w = World::own();
    w.times.greeting = SHORT;
    let s = w.start();
    let hello = session(b"h2").take_outgoing();
    let tcp = TcpStream::connect(("127.0.0.1", s.port())).unwrap();
    let mut c = Client::on(tcp, None);
    let took = trickle(&mut c, |n| vec![hello[n % hello.len()]]);
    assert!(took >= SHORT - Duration::from_millis(50), "{took:?}");
    until("its place is free", || s.gate().held(What::Setups) == 0);
    // The same for a client that says nothing.
    let mut c = Client::on(TcpStream::connect(("127.0.0.1", s.port())).unwrap(), None);
    assert!(c.rest().is_empty());
}

#[test]
fn trickled_headers_are_cut() {
    let mut w = World::behind();
    w.times.greeting = SHORT;
    let s = w.start();
    let mut c = Client::to(&s);
    c.raw(b"GET /cbb/1/server HTTP/1.1\r\n").unwrap();
    trickle(&mut c, |_| b"a".to_vec());
    // The refusal says which limit it was.
    let r = c.reply().unwrap();
    assert_eq!((r.status, r.code()), (408, "request/slow"));
}

/// Over HTTP/2 a head that never ends is no request, so its connection ends when
/// nothing is asked for a while.
#[test]
fn a_trickled_head_keeps_no_connection() {
    let mut w = World::own();
    w.times.idle = SHORT;
    let s = w.start();
    let mut c = Client::to(&s);
    c.flush().unwrap();
    // HEADERS of 8,000 bytes on the stream 1, which come one by one.
    c.plain(&[0, 0x1f, 0x40, 1, 4, 0, 0, 0, 1]).unwrap();
    let start = Instant::now();
    c.tcp.set_read_timeout(Some(Duration::from_millis(10))).unwrap();
    while c.plain(b"a").is_ok() && c.come() != Came::End {
        assert!(start.elapsed() < Duration::from_secs(60), "it goes on and on");
    }
    until("its place is free", || s.gate().held(What::Setups) == 0);
}

#[test]
fn a_trickled_body_is_cut() {
    let mut w = World::own();
    w.times.window = SHORT;
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let mut c = Client::to(&s);
    c.begin_put(me, 60, 30 * UNIT);
    trickle(&mut c, |_| b"a".to_vec());
    assert_eq!(c.reply().unwrap().code(), "request/slow");
    drop(c);
    until("nothing of it stays", || s.gate().held(What::Bodies) == 0 && s.counts()[1] == 0);
    assert!(lies(&s, me).is_empty());
}

/// A body that keeps its pace still has an end.
#[test]
fn a_long_body_is_cut() {
    let mut w = World::own();
    w.times.body = SHORT;
    w.times.piece = 1;
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let mut c = Client::to(&s);
    c.begin_put(me, 0, 60 * UNIT);
    assert_eq!(c.reply().unwrap().code(), "mailbox/away");
    let _l = Client::to(&s).live(me).ready();
    let mut c = Client::to(&s);
    c.begin_put(me, 0, 60 * UNIT);
    trickle(&mut c, |_| b"a".to_vec());
    assert_eq!(c.reply().unwrap().code(), "request/slow");
}

#[test]
fn an_idle_connection_ends() {
    let mut w = World::own();
    w.times.idle = SHORT;
    let s = w.start();
    let mut c = Client::to(&s);
    c.ask("GET /cbb/1/server", None, &[], &[]).ok();
    assert!(c.rest().is_empty());
    until("its place is free", || s.gate().held(What::Setups) == 0);
}

/// An owner who reads nothing any more loses the connection and what waited.
#[test]
fn an_owner_who_does_not_read_is_cut() {
    let mut w = World::own();
    w.times.write = SHORT;
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let l = Client::to(&s).live(me).ready();
    let big = vec![3; REQUEST_MAX as usize];
    until("too much waits", || Client::to(&s).put(me, 0, &big).status != 200);
    until("it is cut", || s.counts()[2] == 0 && s.gate().held(What::Waiting) == 0);
    drop(l);
}

/// The same for one who does not read what lies there; it stays.
#[test]
fn units_that_nobody_reads_stay() {
    let mut w = World::own();
    w.times.write = SHORT;
    let s = w.start();
    let me = Owner(1);
    let mut c = Client::to(&s);
    c.open(me).ok();
    let big = vec![1; REQUEST_MAX as usize];
    (0..150).for_each(|_| drop(c.put(me, 60, &big).ok()));
    let l = Client::to(&s).live(me);
    until("some wait in memory", || s.gate().held(What::Waiting) > 0);
    until("it is cut", || {
        let waits = s.gate().held(What::Waiting);
        assert!(waits <= 64 << 10, "{waits} bytes wait in memory");
        s.counts()[2] == 0 && waits == 0
    });
    drop(l);
    assert_eq!(s.boxes().lies(&name_of(&me.secret())).unwrap().len(), 150 * big.len() / UNIT);
}

#[test]
fn a_ping_says_that_it_lives() {
    let mut w = World::own();
    w.times.ping = Duration::from_millis(20);
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let mut l = Client::to(&s).live(me).ready();
    for _ in 0..3 {
        assert_eq!(l.any(), Some(Frame::Ping));
    }
}

/// A mailbox passes its burst at once, and then only at its tier's speed.
#[test]
fn a_tier_has_its_speed() {
    let mut w = World::open();
    let one = UNIT as u64;
    let speed = Speed { rate: 8 * one, burst: 4 * one };
    w.tiers = vec![Tier { kept: speed, relay: Speed::FULL, ..Tier::NO_PASS }];
    let s = w.start();
    let me = Owner(1);
    let mut c = Client::to(&s);
    c.open(me).ok();
    (0..3).for_each(|n| drop(c.put(me, 60, &[n + 1]).ok()));
    // The tests' clock stands still, so the mailbox earns nothing: the first
    // unit goes out with what is left of the burst, the third waits an eighth of
    // a second for the second, and the word that this is all a quarter for the
    // third.
    let start = Instant::now();
    assert_eq!(lies(&s, me).len(), 3);
    assert!(start.elapsed() >= Duration::from_millis(370), "{:?}", start.elapsed());
    // What is only passed on has its own speed.
    let _l = Client::to(&s).live(me);
    until("the owner is there", || s.counts()[2] == 1);
    let start = Instant::now();
    c.put(me, 0, &vec![1; 60 * UNIT]).ok();
    assert!(start.elapsed() < Duration::from_secs(5), "{:?}", start.elapsed());
}

/// Accepting goes on after an error that passes, and an error that does not
/// ends the server and says why.
#[test]
fn accept_goes_on_after_a_failure() {
    let w = World::own();
    let s = w.start();
    let tries = AtomicU64::new(0);
    let script = |errors: Vec<std::io::Error>| {
        let mut errors = errors.into_iter();
        s.accept_from(|| {
            tries.fetch_add(1, Ordering::SeqCst);
            Err(errors.next().unwrap_or(std::io::ErrorKind::WouldBlock.into()))
        })
    };
    let passing = [std::io::Error::from_raw_os_error(libc::EMFILE), std::io::ErrorKind::ConnectionAborted.into()];
    assert!(script(passing.into()));
    assert_eq!(tries.load(Ordering::SeqCst), 3);
    assert!(lock(&w.said).iter().any(|l| l.contains("cannot accept a connection now")));
    Client::to(&s).open(Owner(1)).ok();
    assert!(!script(vec![std::io::Error::other("the listener is gone")]));
    let e = s.wait().unwrap();
    assert!(e.details().contains("the listener is gone"), "{}", e.details());
}

/// A handshake costs work, so one source cannot keep the server busy with
/// them; another still gets in.
#[test]
fn a_source_pays_for_its_handshakes() {
    let w = World::own();
    let s = w.start();
    let mut n = 0;
    loop {
        let mut tcp = TcpStream::connect(("127.0.0.1", s.port())).unwrap();
        // One that is refused is closed without a word, maybe before this
        // writes: what counts is what the gate has left.
        let _ = tcp.write_all(b"\x16").and_then(|()| tcp.shutdown(std::net::Shutdown::Write));
        let _ = tcp.read_to_end(&mut Vec::new());
        n += 1;
        let spent = s.gate().work(crate::budget::Source::at("127.0.0.1".parse().unwrap()), 1.0, w_now(&w)).is_err();
        if spent {
            break;
        }
        assert!(n < 1000, "nobody counts");
    }
    // 1,536 units: 4 for each handshake and one for each look of this test.
    assert!((300..=310).contains(&n), "{n}");
    let other = crate::budget::Source::at("192.0.2.1".parse().unwrap());
    assert!(s.gate().work(other, 4.0, w_now(&w)).is_ok());
}

fn w_now(w: &World) -> Duration {
    crate::clock::Clock::boot(&*w.clock)
}

/// A request that the disk writes down costs as much as a handshake, so an
/// answer that writes nothing still comes when the other is refused.
#[test]
fn a_lasting_request_costs_more() {
    let w = World::open();
    let s = w.start();
    let a = crate::budget::Source::at("192.0.2.7".parse().unwrap());
    let mut c = Client::to(&s).from("192.0.2.7");
    c.ask("GET /cbb/1/server", None, &[], b"").ok();
    while s.gate().work(a, 1.0, w_now(&w)).is_ok() {}
    // The address earns nearly 3 units.
    w.clock.pass(3000 / 64);
    assert_eq!(c.open(Owner(1)).code(), "share/full");
    let mut c = Client::to(&s).from("192.0.2.7");
    c.ask("GET /cbb/1/server", None, &[], b"").ok();

    // Closing is written down as well. A unit is gone after a restart, so
    // neither its put nor its erasing waits for the disk.
    w.clock.pass(60_000);
    c.open(Owner(1)).ok();
    let poor = || {
        while s.gate().work(a, 1.0, w_now(&w)).is_ok() {}
        w.clock.pass(3000 / 64);
        Client::to(&s).from("192.0.2.7")
    };
    assert_eq!(poor().close(Owner(1)).code(), "share/full");
    poor().put(Owner(1), 60, b"x").ok();
    poor().erase(Owner(1), 1).ok();
}
