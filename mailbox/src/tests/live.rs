// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Live connections: what passes to a connected owner, and how they end.

use super::*;
use crate::gate::What;
use crate::limits::KIB;

fn message(n: u8) -> Frame {
    Frame::Message(vec![n; 3])
}

#[test]
fn messages_pass_to_the_owner() {
    let w = World::hub();
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    assert_eq!(c.send(me, &[1; 3]).code(), "mailbox/away");
    let mut c = Client::to(&s);
    let mut l = Client::to(&s).live(me);
    assert_eq!(l.any(), Some(Frame::Ready(30)));
    for n in 1..=5 {
        assert_eq!(c.send(me, &[n; 3]).status, 204);
    }
    for n in 1..=5 {
        assert_eq!(l.next(), Some(message(n)));
    }
    // The sender learns that the owner is there and needs no push.
    assert_eq!(c.put(me, Slot::Card, 1, 60, b"card").ok().number(1), Some(1));
    assert_eq!(l.next(), Some(Frame::Kept));
    let most = vec![9; 256 << 10];
    c.send(me, &most).ok();
    assert_eq!(l.next(), Some(Frame::Message(most)));
    c.close(me).ok();
    assert_eq!((l.next(), l.next()), (Some(Frame::End(2)), None));
    until("nothing waits", || s.gate().held(What::Waiting) == 0);
}

/// What is put after ready makes a kept, and what was put before is in the
/// list, so nothing is missed, in whatever order it happens.
#[test]
fn nothing_kept_is_missed() {
    let w = World::hub();
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    std::thread::scope(|scope| {
        let putter = scope.spawn(|| {
            let mut c = Client::to(&s);
            for tag in 0..60 {
                c.put(me, Slot::Notice, tag, 60, b"notice").ok();
            }
        });
        let mut c = Client::to(&s);
        let mut l = Client::to(&s).live(me).ready();
        let mut seen = c.list(me).len();
        while seen < 60 {
            assert_eq!(l.next(), Some(Frame::Kept));
            seen = c.list(me).len();
        }
        putter.join().unwrap();
    });
}

/// One connection for a mailbox: the new one takes the place of the old.
#[test]
fn one_live_for_a_mailbox() {
    let w = World::hub();
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let mut old = Client::to(&s).live(me).ready();
    let mut new = Client::to(&s).live(me).ready();
    assert_eq!((old.next(), old.next()), (Some(Frame::End(1)), None));
    assert_eq!(s.counts()[2], 1);
    Client::to(&s).send(me, &[7; 3]).ok();
    assert_eq!(new.next(), Some(message(7)));
}

#[test]
fn live_connections_are_bounded() {
    let mut w = World::hub();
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
    let w = World::hub();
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
    Client::to(&s).send(me, &[4; 3]).ok();
    assert_eq!(l.next(), Some(message(4)));
}

/// After a byte from the owner nothing stays but the mailbox.
#[test]
fn a_byte_from_the_owner_ends_live() {
    let w = World::hub();
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let mut l = Client::to(&s).live(me).ready();
    l.c.raw(b"x").unwrap();
    assert_eq!(l.next(), None);
    until("it is forgotten", || s.counts()[2] == 0);
    assert_eq!(Client::to(&s).send(me, &[1; 3]).code(), "mailbox/away");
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
    let mut w = World::hub();
    w.totals.live = 1;
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    for _ in 0..10 {
        let l = Client::to(&s).live(me).ready();
        c.send(me, &[1; 3]).ok();
        drop(l);
        until("it is forgotten", || s.counts()[2] == 0 && s.gate().held(What::Waiting) == 0);
    }
    assert_eq!(s.gate().payers(What::Lives), 0);
    assert_eq!(s.counts()[0], 1);
}

/// What waits for an owner who does not read is bounded, for that owner and
/// in all; then messages are dropped, and the sender knows.
#[test]
fn a_slow_owner_gets_no_more_than_waits() {
    let mut w = World::hub();
    w.tiers = vec![Tier { message: 1024 * KIB, ..Tier::HUB }];
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let mut l = Client::to(&s).live(me).ready();
    let big = vec![3; 1 << 20];
    let mut taken = 0;
    let r = loop {
        let r = Client::to(&s).send(me, &big);
        if r.status != 204 {
            break r;
        }
        taken += 1;
        assert!(taken < 100, "it waits without an end");
    };
    assert_eq!((r.status, r.code(), r.number(4)), (429, "mailbox/busy", Some(1)));
    assert!(s.gate().held(What::Waiting) <= 2 << 20);
    for _ in 0..taken {
        assert_eq!(l.next(), Some(Frame::Message(big.clone())));
    }
    until("nothing waits", || s.gate().held(What::Waiting) == 0);
    Client::to(&s).send(me, &[1; 3]).ok();
    assert_eq!(l.next(), Some(message(1)));
}

/// A client that takes its time holds nobody else up.
#[test]
fn a_slow_client_holds_nobody_up() {
    let w = World::hub();
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    let token = format!("Bearer {}", hex(&*me.put_token()));
    let mut slow: Vec<Client> = (0..8).map(|_| Client::to(&s)).collect();
    for (i, c) in slow.iter_mut().enumerate() {
        let line = format!("PUT {}", me.item(Slot::State, i as u8));
        let headers = [("Authorization", token.as_str()), ("CBB-Life", "60"), ("Content-Length", "2")];
        c.head(&line, &headers).unwrap();
        c.raw(b"a").unwrap();
    }
    until("they all began", || s.gate().held(What::Bodies) == 8);
    let _lazy = Client::to(&s).live(me).ready();
    c.put(me, Slot::Card, 1, 60, b"card").ok();
    assert_eq!(c.get(me, Slot::Card, 1).body, b"card");
    for c in &mut slow {
        c.raw(b"b").unwrap();
        assert_eq!(c.reply().unwrap().status, 200);
    }
    assert_eq!(c.list(me).len(), 9);
}

#[test]
fn a_stop_tells_the_owners() {
    let w = World::hub();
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
    let w = World::hub();
    let s = w.start();
    let me = Owner(1);
    s.boxes().stop();
    let r = Client::to(&s).open(me);
    assert_eq!((r.status, r.code()), (503, "server/stopping"));
}
