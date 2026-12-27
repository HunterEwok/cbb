// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The network of the device is another one (docs/mailbox-client.md, "Another
//! network"): a living connection stays, a dead one is noticed soon, and nothing
//! goes twice.

use std::collections::BTreeSet;
use std::net::TcpListener;
use std::sync::atomic::Ordering::SeqCst;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::tiers::{HOUR, Tier};
use cbb_core::mailbox::unit::UNITS_MAX;
use cbb_engine::mailbox::{Client, News};

use super::front::Front;
use super::line::Way;
use super::own::{Ears, LONG, Own, owner, unit, units};

/// The kinds of the frames.
const PING: u8 = 6;
const FILLING: u8 = 0x2a;

fn changes(c: &Client, times: usize) {
    for _ in 0..times {
        c.changed();
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The system says it many times in a row, and the server gets one ping. Its
/// length says nothing.
#[test]
fn many_changes_make_one_check() {
    let front = Front::new(b"h2");
    let c = Client::new(front.address.clone());
    let there = c.clone();
    let asks = std::thread::spawn(move || there.about().unwrap_err());
    let held = front.request();
    let mut lengths = BTreeSet::new();
    for _ in 0..12 {
        changes(&c, 20);
        std::thread::sleep(Duration::from_millis(500));
        let mut came = front.frames.try_iter().skip_while(|(kind, _)| *kind != PING);
        assert_eq!(came.next(), Some((PING, 8)));
        let Some((FILLING, len)) = came.next() else { panic!("a ping alone") };
        assert_eq!(came.next(), None);
        lengths.insert(len);
    }
    assert!(lengths.len() > 6, "{lengths:?}");
    front.answers(&held, b"\xa0");
    asks.join().unwrap();
    assert_eq!(front.count(), 1);
}

/// The network changes in the middle of a long transfer, and the connection lives:
/// it stays, with everything on it.
#[test]
fn a_living_connection_stays() {
    let own = Own::new();
    let way = Way::new(&own, Some(100_000));
    let (c, me) = (way.client(), owner(1));
    let ears = Ears::on(c.clone(), &me);
    ears.here();
    assert_eq!(ears.next(), News::All);
    let other = owner(2);
    c.open(&other).unwrap();
    let long = [(); 4].map(|()| {
        let (c, to) = (c.clone(), other.putter(&Tier::OWN));
        std::thread::spawn(move || c.put(&to, HOUR, &units(UNITS_MAX)))
    });
    std::thread::sleep(Duration::from_millis(300));
    changes(&c, 3);
    assert!(c.put(&me.putter(&Tier::OWN), 0, &unit(b"text")).unwrap());
    assert!(matches!(ears.next(), News::Unit(None, u) if u == unit(b"text")));
    assert!(!long.iter().any(|t| t.is_finished()));
    for t in long {
        t.join().unwrap().unwrap();
    }
    assert!(ears.news.try_recv().is_err());
    assert_eq!(way.count(), 1);
}

/// The line goes dead, and nobody says so. A text right after the change of the
/// network arrives, once, and the owner is connected again.
#[test]
fn a_dead_connection_is_noticed_soon() {
    let own = Own::new();
    let way = Way::new(&own, None);
    let (c, me) = (way.client(), owner(1));
    let ears = Ears::on(c.clone(), &me);
    ears.here();
    assert_eq!(ears.next(), News::All);
    way.hush.store(1, SeqCst);
    c.changed();
    let from = Instant::now();
    c.put(&me.putter(&Tier::OWN), HOUR, &unit(b"text")).unwrap();
    assert!(from.elapsed() < Duration::from_secs(7), "{:?}", from.elapsed());
    let News::Gone(f) = ears.next() else { panic!("no word of the end") };
    assert_eq!(f.details, "the server is silent");
    ears.here();
    assert!(from.elapsed() < Duration::from_secs(7), "{:?}", from.elapsed());
    let mut came = Vec::new();
    while let Ok(n) = ears.news.recv_timeout(Duration::from_secs(1)) {
        came.push(n);
    }
    let texts = came.iter().filter(|n| matches!(n, News::Unit(_, u) if *u == unit(b"text")));
    assert_eq!(texts.count(), 1, "{came:?}");
    assert_eq!(way.count(), 2);
}

/// Nobody asks for anything, and the owner still notices it within seconds.
#[test]
fn an_owner_comes_back_by_itself() {
    let own = Own::new();
    let way = Way::new(&own, None);
    let (c, me) = (way.client(), owner(1));
    let ears = Ears::on(c.clone(), &me);
    ears.here();
    way.hush.store(1, SeqCst);
    c.changed();
    let from = Instant::now();
    while !matches!(ears.next(), News::Here) {}
    assert!(from.elapsed() < Duration::from_secs(7), "{:?}", from.elapsed());
    assert_eq!(way.count(), 2);
}

/// While a request is under way, the line may be slow: it has more time. A text
/// that comes meanwhile goes over another connection, and the first request comes
/// to its end where it began, whatever that is. None of them goes twice.
fn under_way(lives: bool) {
    let front = Front::new(b"h2");
    let way = Way::to(&front.address, None);
    let c = way.client();
    let puts = |b: &'static [u8]| {
        let (c, to) = (c.clone(), owner(1).putter(&Tier::OWN));
        std::thread::spawn(move || c.put(&to, HOUR, &unit(b)))
    };
    let first = puts(b"first");
    let one = front.request();
    way.hush.store(1, SeqCst);
    c.changed();
    let from = Instant::now();
    let second = puts(b"second");
    let two = front.request();
    let waited = from.elapsed().as_secs();
    assert!((4..8).contains(&waited), "it waited {waited} s");
    assert_eq!((one.wire, two.wire), (0, 1));
    front.answers(&two, &[0xa1, 0, 1]);
    assert!(second.join().unwrap().is_ok());
    if lives {
        way.hush.store(0, SeqCst);
        front.answers(&one, &[0xa1, 0, 1]);
        assert!(first.join().unwrap().is_ok());
    } else {
        assert_eq!(first.join().unwrap().unwrap_err().details, "the server is silent");
        assert!(from.elapsed() < Duration::from_secs(25));
    }
    // Whatever went again would be here by now.
    assert!(front.requests.recv_timeout(Duration::from_secs(2)).is_err());
    assert_eq!(front.count(), 2);
}

/// What comes over a dying line may be from before it died: only the answer to the
/// ping says that it lives.
#[test]
fn an_answer_says_nothing_of_the_line() {
    let front = Front::new(b"h2");
    let way = Way::to(&front.address, None);
    let c = way.client();
    let puts = |b: &'static [u8]| {
        let (c, to) = (c.clone(), owner(1).putter(&Tier::OWN));
        std::thread::spawn(move || c.put(&to, HOUR, &unit(b)))
    };
    let first = puts(b"first");
    let one = front.request();
    way.deaf.store(1, SeqCst);
    c.changed();
    let second = puts(b"second");
    std::thread::sleep(Duration::from_millis(500));
    front.answers(&one, &[0xa1, 0, 1]);
    assert!(first.join().unwrap().is_ok());
    let two = front.request();
    assert_eq!((one.wire, two.wire), (0, 1));
    front.answers(&two, &[0xa1, 0, 1]);
    assert!(second.join().unwrap().is_ok());
}

#[test]
fn what_is_under_way_ends_where_it_began() {
    under_way(true);
}

#[test]
fn what_is_under_way_goes_once() {
    under_way(false);
}

/// The network changes while the device connects: the one that hangs is given up.
#[test]
fn who_connects_begins_anew() {
    let own = Own::new();
    let way = Way::new(&own, None);
    let (c, me) = (way.client(), owner(1));
    way.hush.store(1, SeqCst);
    let (there, mine) = (c.clone(), me.clone());
    let opens = std::thread::spawn(move || there.open(&mine));
    while way.count() == 0 {
        std::thread::sleep(Duration::from_millis(5));
    }
    let from = Instant::now();
    changes(&c, 20);
    opens.join().unwrap().unwrap();
    assert!(from.elapsed() < Duration::from_secs(3), "{:?}", from.elapsed());
    assert_eq!(way.count(), 2);
}

/// The server was away for a while, so the owner waits longer each time. With the
/// network the waits begin anew.
#[test]
fn the_waits_begin_anew() {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let to = Address::typed(&format!("127.0.0.1:{}", l.local_addr().unwrap().port())).unwrap();
    let (tell, tries) = channel();
    std::thread::spawn(move || while l.accept().is_ok_and(|_| tell.send(Instant::now()).is_ok()) {});
    let ears = Ears::new(to, &owner(1));
    let next = || tries.recv_timeout(LONG).unwrap();
    // After the third the wait is 3 seconds at least, and 6 after the next.
    let third = [next(), next(), next()][2];
    while !matches!(ears.next(), News::Gone(_)) {}
    changes(&ears.client, 5);
    let fourth = next();
    assert!(fourth - third < Duration::from_millis(2500), "{:?}", fourth - third);
    let gap = next() - fourth;
    assert!(gap >= Duration::from_millis(700) && gap < Duration::from_millis(5500), "{gap:?}");
}

/// The time that a server names holds in every network.
#[test]
fn a_named_time_holds() {
    let front = Front::new(b"h2");
    let ears = Ears::new(front.address.clone(), &owner(1));
    let r = front.request();
    front.on(r.wire, |h2| h2.respond(r.stream, 503, &[("retry-after", "4")], true).unwrap());
    let from = Instant::now();
    assert!(matches!(ears.next(), News::Gone(_)));
    changes(&ears.client, 5);
    front.request();
    assert!(from.elapsed() >= Duration::from_secs(3), "{:?}", from.elapsed());
}

/// A change sends nothing where nothing is connected.
#[test]
fn without_a_connection_a_change_says_nothing() {
    let front = Front::new(b"h2");
    let c = Client::new(front.address.clone());
    changes(&c, 5);
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(front.count(), 0);
}
