// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Live connections: what passes to a connected owner, and how they end.

use super::*;
use crate::gate::What;
use crate::limits::{KIB, REQUEST_MAX, WAITING_FOR_ONE};

fn passed(n: u8) -> Frame {
    Frame::Unit(None, vec![n; 3])
}

/// Units that are not kept pass to an owner who is there, and to nobody else.
#[test]
fn units_pass_to_the_owner() {
    let w = World::own();
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    assert_eq!(c.put(me, 0, &[1; 3]).code(), "mailbox/away");
    let mut c = Client::to(&s);
    let mut l = Client::to(&s).live(me);
    assert_eq!((l.any(), l.any()), (Some(Frame::Ready(40)), Some(Frame::All)));
    for n in 1..=5 {
        assert!(c.put(me, 0, &[n; 3]).connected());
    }
    for n in 1..=5 {
        assert_eq!(l.next(), Some(passed(n)));
    }
    c.put(me, 0, &vec![9; REQUEST_MAX as usize]).ok();
    for _ in 0..REQUEST_MAX as usize / UNIT {
        assert_eq!(l.next(), Some(Frame::Unit(None, vec![9; UNIT])));
    }
    assert_eq!(s.counts()[1], 0);
    c.close(me).ok();
    assert_eq!((l.next(), l.next()), (Some(Frame::End(2)), None));
    until("nothing waits", || s.gate().held(What::Waiting) == 0);
}

/// Whoever comes gets everything that lies there, the oldest first, then the
/// word that this is all, then what is put, at once. It all stays until the
/// owner erases it.
#[test]
fn an_owner_gets_what_lies_and_what_comes() {
    let w = World::own();
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    let largest = vec![5; Tier::OWN.most() as usize];
    for (life, body) in [(60, &b"one"[..]), (600, b"two"), (3600, &largest)] {
        assert!(!c.put(me, life, body).connected());
    }
    let mut l = Client::to(&s).live(me).begun();
    let all = l.lies();
    assert!(all.iter().map(|i| i.1.as_slice()).eq([&b"one"[..], b"two"].into_iter().chain(largest.chunks(UNIT))));
    // The sender learns that the owner is there and needs no push.
    assert!(c.put(me, 3600, b"four").connected());
    let four = l.kept();
    assert_eq!(four.1, b"four");
    assert_eq!(c.erase(me, all[1].0).status, 204);
    // A new connection gets it all again, but for what was erased.
    let mut l = Client::to(&s).live(me).begun();
    let again = l.lies();
    assert!(again.iter().eq(all[2..].iter().chain([&four])));
    for n in [again[1].0, four.0, four.0, u64::MAX] {
        assert_eq!(c.erase(me, n).status, 204);
    }
    assert_eq!((lies(&s, me).len(), s.counts()[1]), (0, 0));
    until("nothing waits", || s.gate().held(What::Waiting) == 0);
}

/// Without memory for what waits the owner gets a unit later, and the put is
/// done all the same.
#[test]
fn a_unit_without_memory_comes_later() {
    let mut w = World::own();
    w.totals.waiting = 256 * KIB;
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    let mut l = Client::to(&s).live(me).ready();
    let held = s.gate().take(What::Waiting, crate::budget::Source::Unknown, 256 * KIB).unwrap();
    assert!(c.put(me, 60, b"one").connected());
    assert_eq!(Client::to(&s).put(me, 0, b"two").code(), "server/full");
    drop(held);
    assert_eq!(l.kept().1, b"one");
}

/// Puts and connections in any order: each unit comes, once on each
/// connection, and before those that its sender put after it.
#[test]
fn nothing_is_missed() {
    let w = World::own();
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    std::thread::scope(|scope| {
        let putter = scope.spawn(|| {
            let mut c = Client::to(&s);
            for n in 0..60 {
                c.put(me, if n % 2 == 0 { 60 } else { 3600 }, &[n + 1]).ok();
            }
        });
        for _ in 0..5 {
            let mut l = Client::to(&s).live(me).begun();
            let mut seen: Vec<u8> = l.lies().iter().map(|i| i.1[0]).collect();
            let some = (seen.len() + 7).min(60);
            while seen.len() < some {
                seen.push(l.kept().1[0]);
            }
            assert!(seen.iter().copied().eq(1..=some as u8), "{seen:?}");
        }
        putter.join().unwrap();
    });
}

/// However many units a sender leaves, the owner gets them all, though only a
/// few of them fit into memory at a time.
#[test]
fn a_mailbox_full_of_small_things_comes_whole() {
    let mut w = World::own();
    w.totals.waiting = 256 * KIB;
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    for n in 0..3000u32 {
        // Work has a price: the address has earned it by the next request.
        w.clock.pass(20);
        c.put(me, 3600, &n.to_be_bytes()).ok();
    }
    assert!(lies(&s, me).into_iter().eq((0..3000u32).map(|n| plain(&whole(&n.to_be_bytes())))));
}

/// A unit that the disk does not give any more keeps nobody from the next
/// one, and the log says it.
#[test]
fn a_spoiled_unit_holds_nothing_up() {
    let w = World::own();
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    for body in [&b"one"[..], b"two", b"three"] {
        c.put(me, 60, body).ok();
    }
    // The place of the first is free for the fourth, and that of the third goes.
    let first = s.boxes().lies(&name_of(&me.secret())).unwrap()[0];
    c.erase(me, first).ok();
    c.put(me, 60, b"four").ok();
    let file = std::fs::OpenOptions::new().write(true).open(w.folder.0.join("units")).unwrap();
    file.set_len(2 * UNIT as u64).unwrap();
    assert_eq!(lies(&s, me), [&b"two"[..], b"four"]);
    until("the log says it", || lock(&w.said).iter().any(|l| l.contains("cannot read a unit")));
}

/// One connection for a mailbox: the new one takes the place of the old.
#[test]
fn one_live_for_a_mailbox() {
    let w = World::own();
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let mut old = Client::to(&s).live(me).ready();
    let mut new = Client::to(&s).live(me).ready();
    assert_eq!((old.next(), old.next()), (Some(Frame::End(1)), None));
    assert_eq!(s.counts()[2], 1);
    Client::to(&s).put(me, 0, &[7; 3]).ok();
    assert_eq!(new.next(), Some(passed(7)));
}

#[test]
fn live_connections_are_bounded() {
    let mut w = World::own();
    w.totals.live = 2;
    let s = w.start();
    let mut c = Client::to(&s);
    (1..=3).for_each(|n| drop(c.open(Owner(n)).ok()));
    let one = Client::to(&s).live(Owner(1)).ready();
    let _two = Client::to(&s).live(Owner(2)).ready();
    let line = format!("GET {}/live", Owner(3).path());
    assert_eq!(Client::to(&s).ask(&line, Some(&Owner(3).secret()), &[], &[]).code(), "server/full");
    // One that takes its own place needs no other.
    let one_more = Client::to(&s).live(Owner(1)).ready();
    drop((one, one_more));
    until("a place is free", || s.counts()[2] == 1);
    let _three = Client::to(&s).live(Owner(3)).ready();
}

/// A stranger cannot end the owner's connection, whatever they send.
#[test]
fn a_stranger_ends_no_live() {
    let w = World::own();
    let s = w.start();
    let (me, thief) = (Owner(1), Owner(2));
    let mut c = Client::to(&s);
    c.open(me).ok();
    c.open(thief).ok();
    let mut l = Client::to(&s).live(me).ready();
    for t in [Some(thief.secret()), Some(me.put_token()), None] {
        for line in [format!("GET {}/live", me.path()), format!("DELETE {}", me.path())] {
            assert_eq!(Client::to(&s).ask(&line, t.as_ref(), &[], &[]).code(), "access/refused");
        }
    }
    Client::to(&s).live(thief).ready();
    Client::to(&s).put(me, 0, &[4; 3]).ok();
    assert_eq!(l.next(), Some(passed(4)));
}

/// Behind a web server a live answer has its connection for itself: after a byte
/// from the owner nothing stays but the mailbox.
#[test]
fn a_byte_from_the_owner_ends_live() {
    let w = World::behind();
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let mut l = Client::to(&s).live(me).ready();
    l.c.raw(b"x").unwrap();
    assert_eq!(l.next(), None);
    until("it is forgotten", || s.counts()[2] == 0);
    assert_eq!(Client::to(&s).put(me, 0, &[1; 3]).code(), "mailbox/away");
    // The same for one that comes with the request.
    let mut c = Client::to(&s);
    let t = hex(&*me.secret());
    c.raw(format!("GET {}/live HTTP/1.1\r\nHost: a\r\nAuthorization: Bearer {t}\r\n\r\nx", me.path()).as_bytes())
        .unwrap();
    assert!(c.rest().is_empty());
    until("it is forgotten", || s.counts()[2] == 0);
    Client::to(&s).live(me).ready();
}

#[test]
fn a_dropped_live_leaves_only_the_mailbox() {
    let mut w = World::own();
    w.totals.live = 1;
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    for _ in 0..10 {
        let l = Client::to(&s).live(me).ready();
        c.put(me, 0, &[1; 3]).ok();
        drop(l);
        until("it is forgotten", || s.counts()[2] == 0 && s.gate().held(What::Waiting) == 0);
    }
    assert_eq!(s.gate().payers(What::Lives), 0);
    assert_eq!(s.counts()[0], 1);
}

/// What waits for an owner who does not read is bounded, for that owner and
/// in all; then more is dropped, and the sender knows.
#[test]
fn a_slow_owner_gets_no_more_than_waits() {
    let w = World::own();
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let mut l = Client::to(&s).live(me).ready();
    let big = vec![3; REQUEST_MAX as usize];
    let mut taken = 0;
    let r = loop {
        let r = Client::to(&s).put(me, 0, &big);
        if r.status != 200 {
            break r;
        }
        taken += 1;
        assert!(taken < 700, "it waits without an end");
    };
    assert_eq!((r.status, r.code(), r.number(4)), (429, "mailbox/busy", Some(1)));
    assert!(s.gate().held(What::Waiting) <= 2 << 20);
    for _ in 0..taken * big.len() / UNIT {
        assert_eq!(l.next(), Some(Frame::Unit(None, vec![3; UNIT])));
    }
    until("nothing waits", || s.gate().held(What::Waiting) == 0);
    Client::to(&s).put(me, 0, &[1; 3]).ok();
    assert_eq!(l.next(), Some(passed(1)));
}

/// A server without a bound of speed or size passes one transfer after
/// another, for as long as they come: together far more than ever waits.
#[test]
fn a_row_of_transfers_passes() {
    let w = World::own();
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let mut l = Client::to(&s).live(me).ready();
    let (units, row) = (REQUEST_MAX as usize / UNIT, 60usize);
    assert!((row * units * UNIT) as u64 > 4 * WAITING_FOR_ONE);
    // Each unit names its transfer and its place in it.
    let body = |n: usize| -> Vec<u8> { (0..units).flat_map(|at| whole(&[n as u8 + 1, at as u8 + 1])).collect() };
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let mut c = Client::to(&s);
            for n in 0..row {
                // An owner who reads slowly holds its senders back.
                loop {
                    let r = c.post(me, 0, &body(n));
                    if r.status == 200 {
                        break;
                    }
                    assert_eq!(r.code(), "mailbox/busy");
                    c = Client::to(&s);
                }
            }
        });
        for n in 0..row {
            for at in 0..units {
                assert_eq!(l.next(), Some(Frame::Unit(None, vec![n as u8 + 1, at as u8 + 1])));
            }
        }
    });
    assert_eq!(s.counts()[1], 0);
    until("nothing waits", || s.gate().held(What::Waiting) == 0);
}

/// A client that takes its time holds nobody else up.
#[test]
fn a_slow_client_holds_nobody_up() {
    let w = World::own();
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    let mut slow: Vec<Client> = (0..8).map(|_| Client::to(&s)).collect();
    for c in &mut slow {
        c.begin_put(me, 60, UNIT);
        c.raw(&[1; 700]).unwrap();
    }
    until("they all began", || s.gate().held(What::Bodies) == 8);
    let _lazy = Client::to(&s).live(me).ready();
    c.put(me, 3600, b"card").ok();
    assert_eq!(lies(&s, me), [b"card"]);
    for c in &mut slow {
        c.raw(&[1; UNIT - 700]).unwrap();
        assert_eq!(c.reply().unwrap().status, 200);
    }
    // They were whole after the card.
    let all = lies(&s, me);
    assert_eq!((all.len(), all[0].as_slice()), (9, &b"card"[..]));
}

#[test]
fn a_stop_tells_the_owners() {
    let w = World::own();
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let mut l = Client::to(&s).live(me).ready();
    let mut idle = Client::to(&s);
    std::thread::scope(|scope| {
        scope.spawn(|| s.stop());
        assert_eq!((l.next(), l.next()), (Some(Frame::End(3)), None));
        assert!(idle.rest().is_empty());
    });
    assert!(TcpStream::connect(("127.0.0.1", s.port())).is_err());
    assert!(s.wait().is_none());
}

/// A request that comes while the server stops learns why it is refused.
#[test]
fn a_stopping_server_says_so() {
    let w = World::own();
    let s = w.start();
    let me = Owner(1);
    s.boxes().stop();
    let r = Client::to(&s).open(me);
    assert_eq!((r.status, r.code()), (503, "server/stopping"));
}
