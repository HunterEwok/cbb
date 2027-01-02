// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! One connection to a server for everything (docs/mailbox-client.md, "One
//! connection"): what shares it, how often there is a new one, and what goes
//! again when it ends.

use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::mpsc::{TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cbb_core::http2::Code as H2;
use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::frames;
use cbb_core::mailbox::tiers::{HOUR, Tier};
use cbb_core::mailbox::unit::{UNIT, UNITS_MAX};
use cbb_engine::mailbox::{Client, News};

use super::front::Front;
use super::own::{Ears, LONG, Own, owner, unit, units};

/// The line between the device and the server.
pub struct Way {
    pub address: Address,
    /// The connections so far, those that are there, and the most at once.
    count: Arc<AtomicUsize>,
    most: Arc<AtomicUsize>,
    open: Arc<Mutex<Vec<(TcpStream, TcpStream)>>>,
    /// Over so many of the first connections nothing passes, and nothing ends.
    pub hush: Arc<AtomicUsize>,
    /// The same for what goes to the server; its answers still come.
    pub deaf: Arc<AtomicUsize>,
    /// The bytes that went to the server.
    carried: Arc<AtomicUsize>,
}

impl Way {
    /// Passes `speed` bytes a second at most to the server.
    pub fn new(own: &Own, speed: Option<usize>) -> Way {
        Way::to(&own.address(), speed)
    }

    pub fn to(server: &Address, speed: Option<usize>) -> Way {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = Address { port: l.local_addr().unwrap().port(), ..server.clone() };
        if speed.is_some() {
            // The line itself holds little.
            socket2::SockRef::from(&l).set_recv_buffer_size(8 << 10).unwrap();
        }
        let way = Way {
            address,
            count: Arc::default(),
            most: Arc::default(),
            open: Arc::default(),
            hush: Arc::default(),
            deaf: Arc::default(),
            carried: Arc::default(),
        };
        let (count, most, open, hush, deaf, port) =
            (way.count.clone(), way.most.clone(), way.open.clone(), way.hush.clone(), way.deaf.clone(), server.port);
        let carried = way.carried.clone();
        let now = Arc::new(AtomicUsize::new(0));
        std::thread::spawn(move || {
            while let Ok((client, _)) = l.accept() {
                let Ok(server) = TcpStream::connect(("127.0.0.1", port)) else { continue };
                let n = count.fetch_add(1, SeqCst);
                most.fetch_max(now.fetch_add(1, SeqCst) + 1, SeqCst);
                let two = || (client.try_clone().unwrap(), server.try_clone().unwrap());
                open.lock().unwrap().push(two());
                let (up, down) = (two(), two());
                let (hush, back, deaf, now) = (hush.clone(), hush.clone(), deaf.clone(), now.clone());
                let carried = carried.clone();
                std::thread::spawn(move || {
                    passes(down.1, down.0, None, || back.load(SeqCst) > n, &AtomicUsize::new(0))
                });
                std::thread::spawn(move || {
                    passes(up.0, up.1, speed, || hush.load(SeqCst).max(deaf.load(SeqCst)) > n, &carried);
                    now.fetch_sub(1, SeqCst);
                });
            }
        });
        way
    }

    pub fn client(&self) -> Client {
        Client::new(self.address.clone())
    }

    pub fn count(&self) -> usize {
        self.count.load(SeqCst)
    }

    /// Breaks off what is there.
    fn cut(&self) {
        for (a, b) in self.open.lock().unwrap().drain(..) {
            for s in [a, b] {
                // It may have ended already.
                let _ = s.shutdown(Shutdown::Both);
            }
        }
    }
}

fn passes(
    mut from: TcpStream,
    mut to: TcpStream,
    speed: Option<usize>,
    hush: impl Fn() -> bool,
    carried: &AtomicUsize,
) {
    let mut buf = [0; 4096];
    while let Ok(n @ 1..) = from.read(&mut buf) {
        while hush() {
            std::thread::sleep(Duration::from_millis(20));
        }
        if let Some(speed) = speed {
            std::thread::sleep(Duration::from_secs_f64(n as f64 / speed as f64));
        }
        if to.write_all(&buf[..n]).is_err() {
            break;
        }
        carried.fetch_add(n, SeqCst);
    }
    for s in [from, to] {
        let _ = s.shutdown(Shutdown::Both);
    }
}

/// The live answer, texts, erasing and the closing of a former mailbox go side by
/// side over one connection, and none ends another.
#[test]
fn everything_shares_one_connection() {
    let own = Own::new();
    let way = Way::new(&own, None);
    let (c, me, former) = (way.client(), owner(1), owner(2));
    c.open(&former).unwrap();
    let ears = Ears::on(c.clone(), &me);
    ears.here();
    assert_eq!(ears.next(), News::All);
    let (to, gone) = (me.putter(&Tier::OWN), former.putter(&Tier::OWN));
    let putting = |c: Client, to| {
        std::thread::spawn(move || {
            for _ in 0..100 {
                assert!(c.put(&to, HOUR, &unit(b"text")).unwrap());
            }
        })
    };
    let putting = [putting(c.clone(), to.clone()), putting(c.clone(), to.clone())];
    c.close(&former).unwrap();
    let mut last = 0;
    for _ in 0..200 {
        let News::Unit(Some(n), _) = ears.next() else { panic!("something else than the texts") };
        last = last.max(n);
    }
    putting.into_iter().for_each(|t| t.join().unwrap());
    c.erase(&me, last).unwrap();
    assert!(c.put(&gone, HOUR, &unit(b"x")).is_err(), "the former mailbox is there still");
    assert!(matches!(ears.news.try_recv(), Err(TryRecvError::Empty)));
    assert_eq!(way.count(), 1);
}

/// A start, a break, and texts in a row during all of it: whoever watches the line
/// sees few handshakes, a second apart, and never more than two connections.
#[test]
fn there_are_few_handshakes() {
    let own = Own::new();
    let way = Way::new(&own, None);
    let (c, me) = (way.client(), owner(1));
    // Before the first connection, whose time counts.
    let (from, ears) = (Instant::now(), Ears::on(c.clone(), &me));
    ears.here();
    let to = me.putter(&Tier::OWN);
    for round in 1..=3 {
        for _ in 0..100 {
            // One fails while there is no connection, and does not go again.
            let _ = c.put(&to, 0, &unit(b"text"));
        }
        assert_eq!(way.count(), round);
        way.cut();
        // A text brings the connection back at once, and the owner uses it too.
        while c.put(&to, HOUR, &unit(b"text")).is_err() {}
        loop {
            match ears.next() {
                News::Here => break,
                News::Gone(f) => assert_eq!(f.code, "server/cut"),
                _ => {}
            }
        }
    }
    assert_eq!(way.count(), 4);
    assert!(way.most.load(SeqCst) <= 2);
    assert!(from.elapsed() >= Duration::from_secs(3), "a handshake a second at most");
}

/// A server that does not answer costs a text one try, and no pause of the keeper
/// holds it up.
#[test]
fn a_text_tries_at_once_and_once() {
    let mut own = Own::new();
    let way = Way::new(&own, None);
    let (c, me) = (way.client(), owner(1));
    let ears = Ears::on(c.clone(), &me);
    ears.here();
    own.stop();
    way.cut();
    // By now the keeper waits longer each time.
    let gone = |ears: &Ears| loop {
        if let News::Gone(f) = ears.next() {
            break f;
        }
    };
    gone(&ears);
    gone(&ears);
    let from = Instant::now();
    c.put(&me.putter(&Tier::OWN), HOUR, &unit(b"text")).unwrap_err();
    assert!(from.elapsed() < Duration::from_secs(5), "it waited for the keeper: {:?}", from.elapsed());
}

/// The connection dies while the server works on a text: nobody knows whether it
/// arrived, so it does not go again.
#[test]
fn what_the_server_may_have_goes_once() {
    let front = Front::new(b"h2");
    let (c, to) = (Client::new(front.address.clone()), owner(1).putter(&Tier::OWN));
    let there = c.clone();
    let asks = std::thread::spawn(move || there.put(&to, 0, &unit(b"text")).unwrap_err());
    front.cut(front.request().wire);
    let f = asks.join().unwrap();
    assert_eq!(f.code, "server/cut", "{f}");
    // The next one is the next request that the server sees.
    let next = std::thread::spawn(move || c.about().unwrap_err());
    let r = front.request();
    assert_eq!((r.wire, r.method.as_str(), r.path.as_str()), (1, "GET", "/cbb/1/server"));
    front.cut(r.wire);
    next.join().unwrap();
}

/// The server ends the connection and says that it did not take a request: that one
/// goes over another connection, once.
#[test]
fn what_the_server_did_not_take_goes_again_once() {
    let front = Front::new(b"h2");
    let c = Client::new(front.address.clone());
    let there = c.clone();
    let first = std::thread::spawn(move || there.about());
    let held = front.request();
    let to = owner(1).putter(&Tier::OWN);
    let text = std::thread::spawn(move || c.put(&to, 0, &unit(b"text")));
    let refuses = |wire| {
        let r = front.request();
        assert_eq!((r.wire, r.method.as_str()), (wire, "POST"));
        front.on(wire, |h2| {
            h2.close();
            h2.reset(r.stream, H2::REFUSED_STREAM);
        });
    };
    refuses(0);
    refuses(1);
    assert_eq!(text.join().unwrap().unwrap_err().code, "server/cut");
    assert_eq!(front.count(), 2);
    // What the server had begun comes to its end.
    front.answers(&held, b"\xa0");
    assert_eq!(first.join().unwrap().unwrap_err().code, "server/unread");
}

/// A web server ends a connection after some time or some requests. The owner goes
/// on over the next one, and reads the one before to its end.
#[test]
fn a_live_answer_moves_to_the_next_connection() {
    let front = Front::new(b"h2");
    let ears = Ears::new(front.address.clone(), &owner(1));
    let mut tier = cbb_core::cbor::Encoder::new();
    Tier::OWN.encode(&mut tier);
    front.answers(&front.request(), &tier.finish());
    assert_eq!(ears.next(), News::Open(Tier::OWN));
    let says = |r: &super::front::Request, all: &[Vec<u8>], end| {
        front.on(r.wire, |h2| h2.send(r.stream, &all.concat(), end).unwrap());
    };
    let lives = || {
        let r = front.request();
        front.on(r.wire, |h2| h2.respond(r.stream, 200, &[], false).unwrap());
        says(&r, &[frames::of(frames::READY, 1, |e| e.uint(1).uint(40)), frames::of(frames::ALL, 0, |e| e)], false);
        r
    };
    let one = lives();
    assert_eq!([ears.next(), ears.next()], [News::Here, News::All]);
    front.on(one.wire, |h2| h2.close());
    let two = lives();
    assert_eq!((one.wire, two.wire), (0, 1));
    assert_eq!(ears.next(), News::All);
    says(&two, &[frames::unit(None, &unit(b"new"))], false);
    assert_eq!(ears.next(), News::Unit(None, unit(b"new")));
    says(&one, &[frames::unit(None, &unit(b"old")), frames::of(frames::END, 1, |e| e.uint(1).uint(1))], true);
    assert_eq!(ears.next(), News::Unit(None, unit(b"old")));
    says(&two, &[frames::unit(None, &unit(b"more"))], false);
    assert_eq!(ears.next(), News::Unit(None, unit(b"more")));
    // The app never heard that the owner was away.
    front.cut(two.wire);
    assert!(matches!(ears.next(), News::Gone(_)));
    assert_eq!(front.count(), 2);
}

/// A server that stops says so on the live answer, and takes no other connection.
/// Whichever comes first, that it stops is the reason, and the time that it names
/// holds.
#[test]
fn a_server_that_stops_is_the_reason() {
    for refused_first in [true, false] {
        let front = Front::new(b"h2");
        let ears = Ears::new(front.address.clone(), &owner(1));
        let mut tier = cbb_core::cbor::Encoder::new();
        Tier::OWN.encode(&mut tier);
        front.answers(&front.request(), &tier.finish());
        let one = front.request();
        front.on(one.wire, |h2| h2.respond(one.stream, 200, &[], false).unwrap());
        let ready = frames::of(frames::READY, 1, |e| e.uint(1).uint(40));
        front.on(one.wire, |h2| h2.send(one.stream, &ready, false).unwrap());
        ears.here();
        front.on(one.wire, |h2| h2.close());
        let two = front.request();
        assert_eq!((one.wire, two.wire), (0, 1));
        let stops = || {
            let end = frames::of(frames::END, 1, |e| e.uint(1).uint(3));
            front.on(one.wire, |h2| h2.send(one.stream, &end, true).unwrap());
        };
        let refuses = || front.on(two.wire, |h2| h2.respond(two.stream, 503, &[("retry-after", "4")], true).unwrap());
        // Nothing says that the first of them was heard.
        let then = || std::thread::sleep(Duration::from_millis(200));
        if refused_first {
            refuses();
            then();
            stops();
        } else {
            stops();
            then();
            refuses();
        }
        let News::Gone(f) = ears.next() else { panic!("no word of the end") };
        assert_eq!((f.details.as_str(), f.wait), ("the server stops", Some(4)), "refused first: {refused_first}");
    }
}

/// A line that carries 100 KB a second and four transfers of 165 KB on it, each
/// followed by another one: a text that comes last is there long before them, and so
/// is what comes for the owner.
#[test]
fn a_text_passes_long_transfers_on_a_slow_line() {
    let own = Own::new();
    let way = Way::new(&own, Some(100_000));
    let (c, me, other) = (way.client(), owner(1), owner(2));
    c.open(&other).unwrap();
    let ears = Ears::on(c.clone(), &me);
    ears.here();
    assert_eq!(ears.next(), News::All);
    let (tell, done) = channel();
    let enough = Arc::new(AtomicBool::new(false));
    let began = way.carried.load(SeqCst);
    let transfers = [(); 4].map(|()| {
        let (c, to, tell, enough) = (c.clone(), other.putter(&Tier::OWN), tell.clone(), enough.clone());
        std::thread::spawn(move || {
            while !enough.load(SeqCst) {
                let from = Instant::now();
                c.put(&to, HOUR, &units(UNITS_MAX)).unwrap();
                tell.send(from.elapsed()).unwrap();
            }
        })
    });
    let start = Instant::now();
    while way.carried.load(SeqCst) - began < 50_000 {
        assert!(start.elapsed() < LONG, "they do not fill the line");
        std::thread::sleep(Duration::from_millis(5));
    }
    let mut worst = Duration::ZERO;
    for _ in 0..5 {
        let (to, text) = (me.putter(&Tier::OWN), unit(b"text"));
        let asked = Instant::now();
        assert!(c.put(&to, 0, &text).unwrap());
        assert_eq!(ears.next(), News::Unit(None, text));
        worst = worst.max(asked.elapsed());
    }
    enough.store(true, SeqCst);
    let long = done.recv_timeout(LONG).unwrap();
    assert!(worst < long / 3, "a text took {worst:?}, a transfer {long:?}");
    transfers.into_iter().for_each(|t| t.join().unwrap());
    assert_eq!(way.count(), 1);
}

/// A line that carries 12 KB a second: for a long time nothing comes back, and the
/// transfer arrives all the same, together with a text that began after it.
#[test]
fn a_very_slow_line_is_not_a_dead_one() {
    let own = Own::new();
    let way = Way::new(&own, Some(12_000));
    let (c, me) = (way.client(), owner(1));
    c.open(&me).unwrap();
    let (there, to) = (c.clone(), me.putter(&Tier::OWN));
    let long = std::thread::spawn(move || there.put(&to, HOUR, &units(UNITS_MAX)));
    std::thread::sleep(Duration::from_secs(1));
    c.put(&me.putter(&Tier::OWN), HOUR, &unit(b"text")).unwrap();
    assert!(!long.is_finished());
    long.join().unwrap().unwrap();
    assert_eq!(way.count(), 1);
}

/// Nothing came for a while, and the connection is dead: a text notices that before
/// it goes, so it arrives over another one, and once.
#[test]
fn a_dead_connection_costs_no_text() {
    let own = Own::new();
    let way = Way::new(&own, None);
    let (c, me) = (way.client(), owner(1));
    c.open(&me).unwrap();
    way.hush.store(1, SeqCst);
    std::thread::sleep(Duration::from_secs(11));
    c.put(&me.putter(&Tier::OWN), HOUR, &unit(b"text")).unwrap();
    assert_eq!(way.count(), 2);
    assert_eq!(super::lies(&own, &me).len(), 1);
}

/// Nobody knows a request by its length.
#[test]
fn equal_requests_have_no_equal_length() {
    let front = Front::new(b"h2");
    let (c, me) = (Client::new(front.address.clone()), owner(1));
    let (there, to) = (c.clone(), me.putter(&Tier::OWN));
    let asks = std::thread::spawn(move || {
        for _ in 0..500 {
            there.put(&to, 0, &unit(b"text")).unwrap();
            there.close(&owner(1)).unwrap();
        }
    });
    let (mut heads, mut bodies) = (BTreeSet::new(), BTreeSet::new());
    for _ in 0..1000 {
        let r = front.request();
        let body = front.bodies.recv_timeout(LONG).unwrap().len();
        if r.method == "DELETE" {
            heads.insert(r.size);
        } else {
            bodies.insert(body);
        }
        front.answers(&r, b"\xa0");
    }
    asks.join().unwrap();
    assert!(heads.len() > 150 && bodies.len() > 300, "{} heads, {} bodies", heads.len(), bodies.len());
    assert!(bodies.iter().all(|n| (UNIT..2 * UNIT).contains(n)));
    assert_eq!(front.count(), 1);
}
