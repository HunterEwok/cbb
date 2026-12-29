// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The device's side of the mailboxes against the real server
//! (docs/mailbox.md), over TLS on this machine, and against servers that
//! answer what they should not. The server does not run on Windows.

#![cfg(not(windows))]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use cbb_core::bytes::hex;
use cbb_core::http2::Code as H2;
use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::answer::Failure;
use cbb_core::mailbox::code::{Code, Kind};
use cbb_core::mailbox::tiers::{HOUR, Tier};
use cbb_core::mailbox::unit::{UNIT, UNITS_MAX, units_of};
use cbb_engine::mailbox::{Client, News, api_error};
use cbb_mailbox::limits::Times;

#[path = "mailbox/changes.rs"]
mod changes;
#[path = "mailbox/front.rs"]
mod front;
#[path = "mailbox/line.rs"]
mod line;
#[path = "mailbox/own.rs"]
mod own;

use front::Front;
use own::{Ears, Own, lies, owner, unit, units};

#[test]
fn a_mailbox_from_its_opening_to_its_end() {
    let own = Own::new();
    let (me, c) = (owner(1), own.client());
    let (about, _) = c.about().unwrap();
    assert_eq!(about.tiers, [Tier::OWN]);
    assert_eq!(c.open(&me), Ok(Tier::OWN));

    let (sender, to) = (own.client(), me.putter(&Tier::OWN));
    // As much as a request may have, and more than one read.
    let many = units(UNITS_MAX);
    assert!(!sender.put(&to, 60, &many).unwrap());
    assert!(!sender.put(&to, HOUR, &unit(b"card")).unwrap());
    let lie = lies(&own, &me);
    assert!(lie.iter().map(|u| &u.1[..]).eq(many.chunks(UNIT).chain([&unit(b"card")[..]])));
    let last = lie[lie.len() - 1].0;
    // Erasing what is gone is as good.
    for n in [last - 1, last - 1, 0] {
        c.erase(&me, n).unwrap();
    }
    assert!(lies(&own, &me) == [(last, unit(b"card"))]);
    // The server may still count on the connection of the last look.
    let end = Instant::now() + Duration::from_secs(60);
    while let Ok(passed) = sender.put(&to, 0, &unit(b"hello")) {
        assert!(passed && Instant::now() < end, "a unit that may not lie goes to nobody");
    }
    assert!(sender.put(&to, 0, &unit(b"hello")).unwrap_err().is(Code::Away));
    c.close(&me).unwrap();
    assert!(c.erase(&me, last).unwrap_err().is(Code::Closed));
    assert_eq!(c.address(), &own.address());
}

/// The server refuses a body before it comes, says why, and closes: the next
/// request gets a new connection.
#[test]
fn a_refusal_before_the_body_says_why() {
    let own = Own::set(Times::PAGE, "[tier 0]\npackets = 32\n");
    let (me, c) = (owner(1), own.client());
    c.open(&me).unwrap();
    let f = c.put(&me.putter(&Tier::OWN), 60, &units(UNITS_MAX)).unwrap_err();
    assert!(f.is(Code::TooLarge) && f.kind == Kind::Refused, "{f}");
    let e = api_error(&f);
    assert_eq!((e.code.as_str(), e.message.as_str()), ("request/too_large", "The body is too large."));
    c.put(&me.putter(&Tier::OWN), HOUR, &unit(b"small")).unwrap();
    assert_eq!(lies(&own, &me).len(), 1);
}

/// How much a mailbox takes is the number in the server's settings, whatever
/// it is: the device hears it from the server, does not send more, and a
/// sender that has another number meets the server's.
#[test]
fn the_servers_number_holds_for_both() {
    let one = Own::set(Times::PAGE, "[tier 0]\npackets = 32\n");
    let other = Own::set(Times::PAGE, "[tier 0]\npackets = 100\n");
    for (own, packets) in [(&one, 32), (&other, 100)] {
        let (me, c) = (owner(1), own.client());
        let tier = c.open(&me).unwrap();
        assert_eq!(tier.packets, packets);
        let (to, most) = (me.putter(&tier), units(units_of(packets)));
        assert!(!c.put(&to, 60, &most).unwrap());
        let more = [&most[..], &unit(b"x")].concat();
        let f = c.put(&to, 60, &more).unwrap_err();
        assert_eq!((f.code.as_str(), f.kind), ("unit/too_long", Kind::Refused));
        assert!(f.details.contains(&units_of(packets).to_string()), "{f}");
        // The number of a sender that never heard the server's.
        let f = c.put(&me.putter(&Tier::OWN), 60, &more).unwrap_err();
        assert!(f.is(Code::TooLarge), "{f}");
        assert!(lies(own, &me).iter().map(|u| &u.1[..]).eq(most.chunks(UNIT)));
        // The server heard of two puts, not of the one that the device kept.
        let said = own.said("mailbox: put, ", 2);
        assert_eq!(said.matches("mailbox: put, ").count(), 2, "{said}");
    }
}

#[test]
fn another_server_hears_nothing() {
    let own = Own::new();
    let to = Address { key: Some([1; 32]), ..own.address() };
    let f = Client::new(to).open(&owner(1)).unwrap_err();
    assert_eq!((f.code.as_str(), f.kind), ("server/another", Kind::Refused), "{f}");
    // Nor does one that no public CA knows.
    let to = Address { key: None, ..own.address() };
    let f = Client::new(to).open(&owner(1)).unwrap_err();
    assert_eq!(f.code, "server/another", "{f}");
    // The server answers this after the two above.
    own.client().about().unwrap();
    let said = own.said("mailbox: server, ", 1);
    assert!(!said.contains("open"), "{said}");
}

/// The server ended the connection meanwhile: nobody notices.
#[test]
fn a_dead_connection_is_replaced() {
    let mut own = Own::new();
    let (me, c) = (owner(1), own.client());
    c.open(&me).unwrap();
    own.stop();
    assert_eq!(c.erase(&me, 1).unwrap_err().code, "server/unreachable");
    own.start();
    c.put(&me.putter(&Tier::OWN), HOUR, &unit(b"card")).unwrap();
    assert_eq!(lies(&own, &me).len(), 1);
    own.stop();
    own.start();
    assert_eq!(lies(&own, &me).len(), 0, "a restart keeps the mailbox alone");
    own.stop();
    own.start();
    assert!(c.put(&me.putter(&Tier::OWN), 0, &unit(b"x")).unwrap_err().is(Code::Away));
}

#[test]
fn an_owner_hears_what_comes() {
    let mut own = Own::new();
    let me = owner(1);
    let ears = Ears::new(own.address(), &me);
    assert_eq!(ears.next(), News::Open(Tier::OWN));
    assert_eq!(ears.next(), News::Here);
    assert_eq!(ears.next(), News::All);
    let (c, to) = (own.client(), me.putter(&Tier::OWN));
    for n in [1, 3, UNITS_MAX] {
        assert!(c.put(&to, 0, &units(n)).unwrap());
        for u in units(n).chunks(UNIT) {
            assert_eq!(ears.next(), News::Unit(None, u.to_vec()));
        }
    }
    let mut last = 0;
    for (life, n) in [(60, 5), (HOUR, 1)] {
        assert!(c.put(&to, life, &units(n)).unwrap());
        for u in units(n).chunks(UNIT) {
            let News::Unit(Some(number), b) = ears.next() else { panic!("no kept unit") };
            assert!(b == u && number > last);
            last = number;
        }
    }
    c.erase(&me, last - 1).unwrap();
    assert_eq!(lies(&own, &me).len(), 1);
    // That was another connection of the owner, and the keeper takes the
    // mailbox back.
    let News::Gone(f) = ears.next() else { panic!("no word of the other") };
    assert_eq!(f.details, "another connection took its place");
    ears.client.changed();
    ears.here();
    assert!(matches!(ears.next(), News::Unit(Some(n), _) if n == last));
    assert_eq!(ears.next(), News::All);

    // The server comes back with the mailbox, and the keeper to it.
    own.stop();
    let News::Gone(f) = ears.next() else { panic!("no word of the end") };
    assert_eq!((f.code.as_str(), f.details.as_str()), ("server/cut", "the server stops"));
    own.start();
    ears.client.changed();
    ears.here();
    assert_eq!(ears.next(), News::All, "a restart of the server keeps the mailbox alone");
    c.put(&to, 0, &unit(b"back")).unwrap();
    assert_eq!(ears.next(), News::Unit(None, unit(b"back")));

    // A closing from elsewhere: the owner's device wants it open.
    c.close(&me).unwrap();
    let News::Gone(f) = ears.next() else { panic!("no word of the end") };
    assert_eq!(f.details, "the mailbox closed");
    ears.here();
    drop(ears.keeper);
    let said: Vec<String> = ears.said.iter().collect();
    let at = |l: &str| l.starts_with(&format!("mailbox: connected to 127.0.0.1:{}", own.port));
    assert_eq!(said.iter().filter(|l| at(l)).count(), 4, "{said:?}");
    assert!(said.iter().any(|l| l.contains("server/cut")), "{said:?}");
    let name = hex(&to.name.0);
    assert!(!said.iter().any(|l| l.contains(&name)), "{said:?}");
}

/// A network that swallows everything: no end comes, only silence.
#[test]
fn an_owner_notices_silence() {
    let own = Own::with(Times { ping: Duration::from_secs(1), ..Times::PAGE });
    let me = owner(1);
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let to = Address { port: l.local_addr().unwrap().port(), ..own.address() };
    let own_port = own.port;
    let (hush, hushed) = channel::<()>();
    let way = std::thread::spawn(move || {
        let (client, _) = l.accept().unwrap();
        let server = TcpStream::connect(("127.0.0.1", own_port)).unwrap();
        let (mut from, mut to) = (client.try_clone().unwrap(), server.try_clone().unwrap());
        let up = std::thread::spawn(move || std::io::copy(&mut from, &mut to));
        let mut buf = [0; 4096];
        // From the test's word on nothing passes, and nothing ends.
        while hushed.try_recv().is_err() {
            let n = (&server).read(&mut buf).unwrap();
            (&client).write_all(&buf[..n]).unwrap();
        }
        let _ = up.join();
    });
    let ears = Ears::new(to, &me);
    ears.here();
    assert_eq!(ears.next(), News::All);
    hush.send(()).unwrap();
    let News::Gone(f) = ears.next() else { panic!("no word of the end") };
    assert_eq!(f.details, "the server is silent");
    drop(ears.keeper);
    drop(own);
    way.join().unwrap();
}

#[test]
fn an_answer_that_is_none_is_a_failure() {
    let me = owner(1);
    let put = |front: &Front| {
        let c = Client::new(front.address.clone());
        let to = me.putter(&Tier::OWN);
        std::thread::spawn(move || c.put(&to, 60, &unit(b"x")).unwrap_err())
    };
    let long = vec![0; 100_000];
    let wait = [("retry-after", "9")];
    for (status, fields, body, end, code) in [
        (502, &[][..], &b"<html>"[..], true, "server/between"),
        (503, &wait[..], b"<html>", true, "server/between"),
        (200, &[], b"{}", true, "server/unread"),
        (200, &[], &long, false, "server/unread"),
        (200, &[], b"short", false, "server/cut"),
        (200, &[], b"", true, "server/unread"),
    ] {
        let front = Front::new(b"h2");
        let asks = put(&front);
        let request = front.request();
        front.on(request.wire, |h2| {
            h2.respond(request.stream, status, fields, false).unwrap();
            h2.send(request.stream, body, end).unwrap();
        });
        if !end && body.len() < 100 {
            front.cut(request.wire);
        }
        let f = asks.join().unwrap();
        assert_eq!(f.code, code, "{status} {fields:?}: {f}");
        assert_eq!(f.wait, (!fields.is_empty()).then_some(9));
    }
    // What is no HTTP/2, a stream that ends, and nothing at all.
    let front = Front::new(b"h2");
    let asks = put(&front);
    let request = front.request();
    front.raw(request.wire, b"SSH-2.0-x\r\n and more\r\n");
    assert_eq!(asks.join().unwrap().code, "server/unread");
    let asks = put(&front);
    let request = front.request();
    front.on(request.wire, |h2| h2.reset(request.stream, H2::INTERNAL_ERROR));
    assert_eq!(asks.join().unwrap().code, "server/cut");
    let asks = put(&front);
    front.cut(front.request().wire);
    assert_eq!(asks.join().unwrap().code, "server/cut");
}

/// A web server in front that knows only the older HTTP: it refuses the connection,
/// or takes it and chooses no protocol.
#[test]
fn a_server_without_http_2_says_so() {
    for (protocol, why) in [(&b"http/1.1"[..], "NoApplicationProtocol"), (b"", "the server chose no protocol")] {
        let front = Front::new(protocol);
        let f = Client::new(front.address.clone()).about().unwrap_err();
        assert_eq!((f.code.as_str(), f.kind), ("server/old_http", Kind::Failed), "{f}");
        assert!(f.message.contains("turn on HTTP/2") && f.details.contains(why), "{f}");
    }
}

/// A server that names no tier for the mailbox.
#[test]
fn an_answer_that_lacks_something_is_refused() {
    let front = Front::new(b"h2");
    let ears = Ears::new(front.address.clone(), &owner(1));
    front.answers(&front.request(), b"\xa1\x00");
    let News::Gone(f) = ears.next() else { panic!("it took no tier for one") };
    assert_eq!(f.code, "server/unread");
}

/// A server that takes the connection and says nothing.
#[test]
fn a_stop_ends_what_waits() {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let to = Address::typed(&l.local_addr().unwrap().to_string()).unwrap();
    let c = Client::new(Address { key: Some([0; 32]), ..to.clone() });
    let there = c.clone();
    let waits = std::thread::spawn(move || there.about().unwrap_err());
    let (mut tcp, _) = l.accept().unwrap();
    // The hello is there, so the client waits for the answer to it.
    tcp.read_exact(&mut [0; 5]).unwrap();
    c.cut();
    assert_eq!(waits.join().unwrap(), Failure::stopped());
    let nobody = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let f = Client::new(Address { port: nobody, ..to }).about().unwrap_err();
    assert!(f.code == "server/unreachable" && f.details.contains(&nobody.to_string()), "{f}");
}
