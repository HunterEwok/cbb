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
use crate::limits::KIB;

const SHORT: Duration = Duration::from_millis(300);

/// Sends one byte after another until the server ends it, and returns how
/// long that took.
fn trickle(c: &mut Client, more: impl Fn(usize) -> Vec<u8>) -> Duration {
    let start = Instant::now();
    c.tcp.set_read_timeout(Some(Duration::from_millis(10))).unwrap();
    for n in 0.. {
        let gone = c.raw(&more(n)).is_err();
        let mut b = [0u8; 1];
        // Whatever comes is the end of it: a refusal or a close.
        if gone || c.tcp.peek(&mut b).is_ok() {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(60), "it goes on and on");
    }
    c.tcp.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    start.elapsed()
}

#[test]
fn a_trickled_handshake_is_cut() {
    let mut w = World::hub();
    w.times.handshake = SHORT;
    let s = w.start();
    let hello = session(b"http/1.1").take_outgoing();
    let tcp = TcpStream::connect(("127.0.0.1", s.port())).unwrap();
    let mut c = Client { tcp, tls: None, buf: Vec::new(), source: None };
    let took = trickle(&mut c, |n| vec![hello[n % hello.len()]]);
    assert!(took >= SHORT - Duration::from_millis(50), "{took:?}");
    until("its place is free", || s.gate().held(What::Setups) == 0);
    // The same for a client that says nothing.
    let mut c =
        Client { tcp: TcpStream::connect(("127.0.0.1", s.port())).unwrap(), tls: None, buf: Vec::new(), source: None };
    assert!(c.rest().is_empty());
}

#[test]
fn trickled_headers_are_cut() {
    let mut w = World::hub();
    w.times.head = SHORT;
    let s = w.start();
    let mut c = Client::to(&s);
    c.raw(b"GET /cbb/1/server HTTP/1.1\r\n").unwrap();
    trickle(&mut c, |_| b"a".to_vec());
    // The refusal says which limit it was.
    let r = c.reply().unwrap();
    assert_eq!((r.status, r.code()), (408, "request/slow"));
}

#[test]
fn a_trickled_body_is_cut() {
    let mut w = World::hub();
    w.times.window = SHORT;
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let mut c = Client::to(&s);
    let token = format!("Bearer {}", hex(&*me.put_token()));
    let headers = [("Authorization", token.as_str()), ("CBB-Life", "60"), ("Content-Length", "60000")];
    c.head(&format!("PUT {}", me.item(Slot::Card, 1)), &headers).unwrap();
    trickle(&mut c, |_| b"a".to_vec());
    assert_eq!(c.reply().unwrap().code(), "request/slow");
    drop(c);
    until("nothing of it stays", || s.gate().held(What::Bodies) == 0 && s.counts()[1] == 0);
    assert!(Client::to(&s).list(me).is_empty());
    let half_done = w.folder.0.join("tmp").display().to_string();
    assert!(!w.folder.files().iter().any(|f| f.starts_with(&half_done)));
}

/// A body that keeps its pace still has an end.
#[test]
fn a_long_body_is_cut() {
    let mut w = World::hub();
    w.times.body = SHORT;
    w.times.piece = 1;
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let mut c = Client::to(&s);
    let token = format!("Bearer {}", hex(&*me.put_token()));
    c.head(&format!("POST {}/live", me.path()), &[("Authorization", &token), ("Content-Length", "60000")]).unwrap();
    assert_eq!(c.reply().unwrap().code(), "mailbox/away");
    let _l = Client::to(&s).live(me).ready();
    let mut c = Client::to(&s);
    c.head(&format!("POST {}/live", me.path()), &[("Authorization", &token), ("Content-Length", "60000")]).unwrap();
    trickle(&mut c, |_| b"a".to_vec());
    assert_eq!(c.reply().unwrap().code(), "request/slow");
}

#[test]
fn an_idle_connection_ends() {
    let mut w = World::hub();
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
    let mut w = World::hub();
    w.times.write = SHORT;
    w.tiers = vec![Tier { message: 1024 * KIB, ..Tier::HUB }];
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let l = Client::to(&s).live(me).ready();
    let big = vec![3; 1 << 20];
    until("too much waits", || Client::to(&s).send(me, &big).status != 204);
    until("it is cut", || s.counts()[2] == 0 && s.gate().held(What::Waiting) == 0);
    drop(l);
}

/// One who takes an item byte by byte does not keep its place either.
#[test]
fn an_item_that_nobody_reads_is_cut() {
    let mut w = World::hub();
    w.times.window = SHORT;
    let s = w.start();
    let me = Owner(1);
    let mut c = Client::to(&s);
    c.open(me).ok();
    c.put(me, Slot::Copy, 1, 60, &vec![1; 20 << 20]).ok();
    let t = format!("Bearer {}", hex(&*me.secret()));
    c.head(&format!("GET {}", me.item(Slot::Copy, 1)), &[("Authorization", &t)]).unwrap();
    until("it began", || s.gate().held(What::Bodies) == 1);
    until("it is cut", || s.gate().held(What::Bodies) == 0);
    // No error is written into the item's bytes: the connection ends.
    let got = c.rest();
    assert!(got.len() < 20 << 20 && !got.windows(12).any(|w| w == b"request/slow"));
}

#[test]
fn a_ping_says_that_it_lives() {
    let mut w = World::hub();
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
    w.tiers = vec![Tier { rate: 256 * KIB, burst: 128 * KIB, ..Tier::NO_PASS }];
    let s = w.start();
    let me = Owner(1);
    let mut c = Client::to(&s);
    c.open(me).ok();
    let b = vec![1; 128 << 10];
    c.put(me, Slot::Copy, 1, 60, &b).ok();
    // The tests' clock stands still, so the mailbox earns nothing: it waits
    // half a second for these.
    let start = Instant::now();
    assert!(c.get(me, Slot::Copy, 1).body == b);
    c.list(me);
    assert!(start.elapsed() >= Duration::from_millis(490), "{:?}", start.elapsed());
}

/// Accepting goes on after an error that passes, and an error that does not
/// ends the server and says why.
#[test]
fn accept_goes_on_after_a_failure() {
    let w = World::hub();
    let s = w.start();
    let tries = AtomicU64::new(0);
    let script = |errors: Vec<std::io::Error>| {
        let mut errors = errors.into_iter();
        s.accept_from(|| {
            tries.fetch_add(1, Ordering::SeqCst);
            Err(errors.next().unwrap_or(std::io::ErrorKind::WouldBlock.into()))
        })
    };
    let short = if cfg!(windows) { 10024 } else { 24 };
    let passing = [std::io::Error::from_raw_os_error(short), std::io::ErrorKind::ConnectionAborted.into()];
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
    let w = World::hub();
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
}
