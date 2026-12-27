// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The device's side of the mailboxes against the real server
//! (docs/mailbox.md), over TLS on this machine, and against servers that
//! answer what they should not. The server does not run on Windows.

#![cfg(not(windows))]

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cbb_core::bytes::{hex, random_bytes, sha256};
use cbb_core::certs::{Cert, new_key, self_signed, signing_key};
use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::answer::Failure;
use cbb_core::mailbox::ask::Owner;
use cbb_core::mailbox::code::{Code, Kind};
use cbb_core::mailbox::names::Token;
use cbb_core::mailbox::tiers::{HOUR, Tier};
use cbb_core::mailbox::unit::{UNIT, UNITS_MAX, units_of};
use cbb_core::tls::{Session, provider, rustls};
use cbb_engine::Log;
use cbb_engine::cpb::lan::tls_clock;
use cbb_engine::mailbox::{Client, Keeper, News, Start, Stop, api_error};
use cbb_mailbox::boxes::Openers;
use cbb_mailbox::limits::Times;
use cbb_mailbox::server::{Config, Front, Server};
use cbb_mailbox::settings::{self, Settings};
use cbb_mailbox::tls::Keys;

const ENTRY: [u8; 32] = [0xe1; 32];
/// A test that waits so long has failed.
const LONG: Duration = Duration::from_secs(60);

fn entry() -> Option<Token> {
    Some(Token::new(ENTRY))
}

/// A hub's server and its folder.
struct Hub {
    dir: PathBuf,
    said: Arc<Mutex<Vec<String>>>,
    times: Times,
    /// The lines of the settings file, as on a hub.
    settings: &'static str,
    server: Option<Server>,
    port: u16,
}

impl Hub {
    fn new() -> Hub {
        Hub::with(Times::PAGE)
    }

    fn with(times: Times) -> Hub {
        Hub::set(times, "")
    }

    fn set(times: Times, settings: &'static str) -> Hub {
        let dir = std::env::temp_dir().join(format!("cbb-hub-{}", hex(&random_bytes::<8>())));
        let mut h = Hub { dir, said: Arc::default(), times, settings, server: None, port: 0 };
        h.start();
        h
    }

    fn start(&mut self) {
        let said = self.said.clone();
        std::fs::create_dir_all(&self.dir).unwrap();
        std::fs::write(self.dir.join(settings::FILE), self.settings).unwrap();
        let set = Settings::read_hub(&self.dir).unwrap();
        let server = Server::start(Config {
            listen: ([127, 0, 0, 1], self.port).into(),
            dir: self.dir.clone(),
            front: Front::Tls(Keys::Own),
            paths: Vec::new(),
            openers: Openers::Group(sha256(&ENTRY)),
            tiers: set.tiers,
            totals: set.totals,
            times: self.times,
            debug: true,
            clock: Arc::new(cbb_mailbox::clock::System),
            log: Arc::new(move |s: &str| said.lock().unwrap().push(s.into())),
        });
        let server = server.unwrap();
        self.port = server.port();
        self.server = Some(server);
    }

    fn stop(&mut self) {
        self.server.take();
    }

    fn address(&self) -> Address {
        let key = self.server.as_ref().unwrap().key();
        Address { key, ..Address::typed(&format!("127.0.0.1:{}", self.port)).unwrap() }
    }

    fn client(&self) -> Client {
        Client::new(self.address(), Stop::default())
    }

    /// The log once it has `line` as often as that: the server writes the
    /// line of a request after its answer.
    fn said(&self, line: &str, times: usize) -> String {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            let said = self.said.lock().unwrap().join("\n");
            if said.matches(line).count() >= times {
                return said;
            }
            assert!(Instant::now() < end, "no {line:?} {times} times: {said}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Drop for Hub {
    fn drop(&mut self) {
        self.stop();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn owner(n: u8) -> Owner {
    Owner::new(Token::new([n; 32]))
}

/// So many units with bytes in them.
fn units(n: u64) -> Vec<u8> {
    (0..n as usize * UNIT).map(|i| (i.wrapping_mul(7) >> 3) as u8).collect()
}

/// One unit that begins with these bytes.
fn unit(b: &[u8]) -> Vec<u8> {
    let mut u = b.to_vec();
    u.resize(UNIT, 0);
    u
}

#[test]
fn a_mailbox_from_its_opening_to_its_end() {
    let hub = Hub::new();
    let (me, mut c) = (owner(1), hub.client());
    let (about, _) = c.about().unwrap();
    assert_eq!((about.entry, about.tiers), (true, vec![Tier::HUB]));
    assert!(c.open(&me, None).unwrap_err().is(Code::Entry));
    assert_eq!(c.open(&me, entry().as_ref()), Ok(Tier::HUB));

    let (mut sender, to) = (hub.client(), me.putter(&Tier::HUB));
    // As much as a request may have, and more than one read.
    let many = units(UNITS_MAX);
    assert!(!sender.put(&to, 60, &many).unwrap());
    assert!(!sender.put(&to, HOUR, &unit(b"card")).unwrap());
    let lie = lies(&hub, &me);
    assert!(lie.iter().map(|u| &u.1[..]).eq(many.chunks(UNIT).chain([&unit(b"card")[..]])));
    let last = lie[lie.len() - 1].0;
    // Erasing what is gone is as good.
    for n in [last - 1, last - 1, 0] {
        c.erase(&me, n).unwrap();
    }
    assert!(lies(&hub, &me) == [(last, unit(b"card"))]);
    // The server may still count on the connection of the last look.
    let end = Instant::now() + Duration::from_secs(60);
    while let Ok(passed) = sender.put(&to, 0, &unit(b"hello")) {
        assert!(passed && Instant::now() < end, "a unit that may not lie goes to nobody");
    }
    assert!(sender.put(&to, 0, &unit(b"hello")).unwrap_err().is(Code::Away));
    c.close(&me).unwrap();
    assert!(c.erase(&me, last).unwrap_err().is(Code::Closed));
    assert_eq!(c.address(), &hub.address());
}

/// The server refuses a body before it comes, says why, and closes: the next
/// request gets a new connection.
#[test]
fn a_refusal_before_the_body_says_why() {
    let hub = Hub::set(Times::PAGE, "[tier 0]\npackets = 32\n");
    let (me, mut c) = (owner(1), hub.client());
    c.open(&me, entry().as_ref()).unwrap();
    let f = c.put(&me.putter(&Tier::HUB), 60, &units(UNITS_MAX)).unwrap_err();
    assert!(f.is(Code::TooLarge) && f.kind == Kind::Refused, "{f}");
    let e = api_error(&f);
    assert_eq!((e.code.as_str(), e.message.as_str()), ("request/too_large", "The body is too large."));
    c.put(&me.putter(&Tier::HUB), HOUR, &unit(b"small")).unwrap();
    assert_eq!(lies(&hub, &me).len(), 1);
}

/// How much a mailbox takes is the number in the server's settings, whatever
/// it is: the device hears it from the server, does not send more, and a
/// sender that has another number meets the server's.
#[test]
fn the_servers_number_holds_for_both() {
    let one = Hub::set(Times::PAGE, "[tier 0]\npackets = 32\n");
    let other = Hub::set(Times::PAGE, "[tier 0]\npackets = 100\n");
    for (hub, packets) in [(&one, 32), (&other, 100)] {
        let (me, mut c) = (owner(1), hub.client());
        let tier = c.open(&me, entry().as_ref()).unwrap();
        assert_eq!(tier.packets, packets);
        let (to, most) = (me.putter(&tier), units(units_of(packets)));
        assert!(!c.put(&to, 60, &most).unwrap());
        let more = [&most[..], &unit(b"x")].concat();
        let f = c.put(&to, 60, &more).unwrap_err();
        assert_eq!((f.code.as_str(), f.kind), ("unit/too_long", Kind::Refused));
        assert!(f.details.contains(&units_of(packets).to_string()), "{f}");
        // The number of a sender that never heard the server's.
        let f = c.put(&me.putter(&Tier::HUB), 60, &more).unwrap_err();
        assert!(f.is(Code::TooLarge), "{f}");
        assert!(lies(hub, &me).iter().map(|u| &u.1[..]).eq(most.chunks(UNIT)));
        // The server heard of two puts, not of the one that the device kept.
        let said = hub.said("mailbox: put, ", 2);
        assert_eq!(said.matches("mailbox: put, ").count(), 2, "{said}");
    }
}

#[test]
fn another_server_hears_nothing() {
    let hub = Hub::new();
    let to = Address { key: Some([1; 32]), ..hub.address() };
    let f = Client::new(to, Stop::default()).open(&owner(1), entry().as_ref()).unwrap_err();
    assert_eq!((f.code.as_str(), f.kind), ("server/another", Kind::Refused), "{f}");
    // Nor does one that no public CA knows.
    let to = Address { key: None, ..hub.address() };
    let f = Client::new(to, Stop::default()).open(&owner(1), entry().as_ref()).unwrap_err();
    assert_eq!(f.code, "server/another", "{f}");
    // The server answers this after the two above.
    hub.client().about().unwrap();
    let said = hub.said("mailbox: server, ", 1);
    assert!(!said.contains("open"), "{said}");
}

/// The server ended the connection meanwhile: nobody notices.
#[test]
fn a_dead_connection_is_replaced() {
    let mut hub = Hub::new();
    let (me, mut c) = (owner(1), hub.client());
    c.open(&me, entry().as_ref()).unwrap();
    hub.stop();
    assert_eq!(c.erase(&me, 1).unwrap_err().code, "server/unreachable");
    hub.start();
    c.put(&me.putter(&Tier::HUB), HOUR, &unit(b"card")).unwrap();
    assert_eq!(lies(&hub, &me).len(), 1);
    hub.stop();
    hub.start();
    assert_eq!(lies(&hub, &me).len(), 0, "a restart keeps the mailbox alone");
    hub.stop();
    hub.start();
    assert!(c.put(&me.putter(&Tier::HUB), 0, &unit(b"x")).unwrap_err().is(Code::Away));
}

struct Ears {
    keeper: Keeper,
    news: Receiver<News>,
    said: Receiver<String>,
}

impl Ears {
    fn new(to: Address, me: &Owner) -> Ears {
        let ((tell, news), (say, said)) = (channel(), channel());
        let log: Log = Arc::new(move |s: &str| drop(say.send(s.to_string())));
        let keeper = Keeper::start(Start {
            server: to,
            owner: me.clone(),
            entry: Box::new(entry),
            hear: Box::new(move |n| drop(tell.send(n))),
            log,
        });
        Ears { keeper: keeper.unwrap(), news, said }
    }

    fn next(&self) -> News {
        self.news.recv_timeout(LONG).unwrap()
    }

    /// Waits until units arrive, and returns why they did not before.
    #[track_caller]
    fn here(&self) -> Vec<Failure> {
        let mut gone = Vec::new();
        loop {
            match self.next() {
                News::Here => return gone,
                News::Gone(f) => gone.push(f),
                News::Open(_) => {}
                n => panic!("{n:?} before the connection"),
            }
        }
    }
}

/// What lies in a mailbox, the oldest first, as a new connection gets it.
#[track_caller]
fn lies(hub: &Hub, me: &Owner) -> Vec<(u64, Vec<u8>)> {
    let ears = Ears::new(hub.address(), me);
    ears.here();
    let mut all = Vec::new();
    loop {
        match ears.next() {
            News::Unit(Some(n), b) => all.push((n, b)),
            News::All => return all,
            n => panic!("{n:?} among what lay there"),
        }
    }
}

#[test]
fn an_owner_hears_what_comes() {
    let mut hub = Hub::new();
    let me = owner(1);
    let ears = Ears::new(hub.address(), &me);
    assert_eq!(ears.next(), News::Open(Tier::HUB));
    assert_eq!(ears.next(), News::Here);
    assert_eq!(ears.next(), News::All);
    let (mut c, to) = (hub.client(), me.putter(&Tier::HUB));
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
    assert_eq!(lies(&hub, &me).len(), 1);
    // That was another connection of the owner, and the keeper takes the
    // mailbox back.
    let News::Gone(f) = ears.next() else { panic!("no word of the other") };
    assert_eq!(f.details, "another connection took its place");
    ears.keeper.again();
    ears.here();
    assert!(matches!(ears.next(), News::Unit(Some(n), _) if n == last));
    assert_eq!(ears.next(), News::All);

    // The server comes back with the mailbox, and the keeper to it.
    hub.stop();
    let News::Gone(f) = ears.next() else { panic!("no word of the end") };
    assert_eq!((f.code.as_str(), f.details.as_str()), ("server/cut", "the server stops"));
    hub.start();
    ears.keeper.again();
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
    let at = |l: &str| l.starts_with(&format!("mailbox: connected to 127.0.0.1:{}", hub.port));
    assert_eq!(said.iter().filter(|l| at(l)).count(), 4, "{said:?}");
    assert!(said.iter().any(|l| l.contains("server/cut")), "{said:?}");
    let name = hex(&to.name.0);
    assert!(!said.iter().any(|l| l.contains(&name)), "{said:?}");
}

/// A network that swallows everything: no end comes, only silence.
#[test]
fn an_owner_notices_silence() {
    let hub = Hub::with(Times { ping: Duration::from_secs(1), ..Times::PAGE });
    let me = owner(1);
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let to = Address { port: l.local_addr().unwrap().port(), ..hub.address() };
    let hub_port = hub.port;
    let (hush, hushed) = channel::<()>();
    let way = std::thread::spawn(move || {
        let (client, _) = l.accept().unwrap();
        let server = TcpStream::connect(("127.0.0.1", hub_port)).unwrap();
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
    drop(hub);
    way.join().unwrap();
}

/// A server that answers each connection with these bytes, and what came to
/// it before.
fn odd(answer: Vec<u8>) -> (Address, Receiver<Vec<u8>>) {
    let der = new_key().unwrap();
    let cert = self_signed("odd", &signing_key(&der).unwrap()).unwrap();
    let key = Some(Cert::parse(&cert).unwrap().key_hash());
    let mut cfg = rustls::ServerConfig::builder_with_details(Arc::new(provider()), tls_clock())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert.into()], rustls::pki_types::PrivatePkcs8KeyDer::from(der).into())
        .unwrap();
    cfg.alpn_protocols = vec![b"http/1.1".to_vec()];
    let cfg = Arc::new(cfg);
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let (tell, came) = channel();
    std::thread::spawn(move || {
        while let Ok((mut tcp, _)) = l.accept() {
            let mut s = Session::server(cfg.clone()).unwrap();
            let (mut buf, mut got) = ([0; 8192], Vec::new());
            while !got.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = tcp.read(&mut buf).unwrap_or(0);
                if n == 0 || s.feed(&buf[..n]).is_err() {
                    break;
                }
                tcp.write_all(&s.take_outgoing()).unwrap();
                while let n @ 1.. = s.read(&mut buf) {
                    got.extend_from_slice(&buf[..n]);
                }
            }
            if s.write(&answer).is_ok() && s.close().is_ok() {
                let _ = tcp.write_all(&s.take_outgoing());
            }
            // The client ends it once it has read everything.
            let _ = tcp.shutdown(Shutdown::Write);
            let _ = std::io::copy(&mut tcp, &mut std::io::sink());
            if tell.send(got).is_err() {
                return;
            }
        }
    });
    (Address { key, ..Address::typed(&format!("127.0.0.1:{port}")).unwrap() }, came)
}

#[test]
fn an_answer_that_is_none_is_a_failure() {
    let me = owner(1);
    let put = |answer: &str| {
        let (to, _came) = odd(answer.replace('\n', "\r\n").into_bytes());
        Client::new(to, Stop::default()).put(&me.putter(&Tier::HUB), 60, &unit(b"x"))
    };
    for (answer, code) in [
        ("HTTP/1.1 502 Bad Gateway\nContent-Length: 6\n\n<html>", "server/between"),
        ("HTTP/1.1 503 Busy\nRetry-After: 9\n\n<html>", "server/between"),
        ("HTTP/1.1 200 OK\nContent-Length: 2\n\n{}", "server/unread"),
        ("HTTP/1.1 200 OK\nContent-Length: 9999999\n\n", "server/unread"),
        ("HTTP/1.1 200 OK\nContent-Length: 9\n\nshort", "server/cut"),
        ("HTTP/1.1 200 OK\nTransfer-Encoding: chunked\n\nz\n", "server/unread"),
        ("HTTP/1.1 200 OK\nTransfer-Encoding: chunked\n\n1\na\n", "server/cut"),
        ("SSH-2.0-x\n\n", "server/unread"),
        ("", "server/cut"),
    ] {
        let f = put(answer).unwrap_err();
        assert_eq!(f.code, code, "{answer:?}: {f}");
        assert_eq!(f.wait, answer.contains("Retry").then_some(9));
    }
    // Whole in chunks and up to the end, after a word before it.
    for form in ["Transfer-Encoding: chunked\n\n4\nabcd\n0\n\n", "\nabcd"] {
        let f = put(&format!("HTTP/1.1 103 Early Hints\n\nHTTP/1.1 200 OK\n{form}")).unwrap_err();
        assert!(f.code == "server/unread" && f.details.starts_with("what a put did: "), "{f}");
    }
}

/// A server that names no tier for the mailbox.
#[test]
fn an_answer_that_lacks_something_is_refused() {
    let me = owner(1);
    let (to, _came) = odd(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n\xa1\x00".to_vec());
    let ears = Ears::new(to, &me);
    let News::Gone(f) = ears.next() else { panic!("it took no tier for one") };
    assert_eq!(f.code, "server/unread");
}

/// A server that takes the connection and says nothing.
#[test]
fn a_stop_ends_what_waits() {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let to = Address::typed(&l.local_addr().unwrap().to_string()).unwrap();
    let to = Address { key: Some([0; 32]), ..to };
    let (stop, there) = (Stop::default(), to.clone());
    let mut c = Client::new(to, stop.clone());
    let waits = std::thread::spawn(move || {
        let first = c.about().unwrap_err();
        (first, c.about().unwrap_err())
    });
    let (mut tcp, _) = l.accept().unwrap();
    // The hello is there, so the client waits for the answer to it.
    tcp.read_exact(&mut [0; 5]).unwrap();
    stop.stop();
    let (first, second) = waits.join().unwrap();
    assert_eq!((first, second), (Failure::stopped(), Failure::stopped()));
    let nobody = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let to = Address { port: nobody, ..there };
    let f = Client::new(to, Stop::default()).about().unwrap_err();
    assert!(f.code == "server/unreachable" && f.details.contains(&nobody.to_string()), "{f}");
}
