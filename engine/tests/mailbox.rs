// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The device's side of the mailboxes against the real server
//! (docs/mailbox.md), over TLS on this machine, and against servers that
//! answer what they should not.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use cbb_core::bytes::{hex, random_bytes, sha256};
use cbb_core::certs::{Cert, new_key, self_signed, signing_key};
use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::answer::Failure;
use cbb_core::mailbox::ask::Owner;
use cbb_core::mailbox::code::{Code, Kind};
use cbb_core::mailbox::names::{Id, Place, Tag, Token};
use cbb_core::mailbox::place::{Entry, Mover, Note};
use cbb_core::mailbox::tiers::{Slot, Tier};
use cbb_core::tls::{Session, provider, rustls};
use cbb_engine::Log;
use cbb_engine::cpb::lan::tls_clock;
use cbb_engine::mailbox::{Client, Keeper, News, Start, Stop, api_error};
use cbb_mailbox::boxes::Openers;
use cbb_mailbox::limits::{Times, Totals};
use cbb_mailbox::server::{Config, Front, Server};
use cbb_mailbox::tls::Keys;

const ENTRY: [u8; 32] = [0xe1; 32];
/// A test that waits so long has failed.
const LONG: Duration = Duration::from_secs(60);

fn entry() -> Option<Entry> {
    Some(Entry::Group(Token::new(ENTRY)))
}

/// A hub's server and its folder.
struct Hub {
    dir: PathBuf,
    said: Arc<Mutex<Vec<String>>>,
    times: Times,
    server: Option<Server>,
    port: u16,
}

impl Hub {
    fn new() -> Hub {
        Hub::with(Times::PAGE)
    }

    fn with(times: Times) -> Hub {
        let dir = std::env::temp_dir().join(format!("cbb-hub-{}", hex(&random_bytes::<8>())));
        let mut h = Hub { dir, said: Arc::default(), times, server: None, port: 0 };
        h.start();
        h
    }

    fn start(&mut self) {
        let said = self.said.clone();
        let server = Server::start(Config {
            listen: ([127, 0, 0, 1], self.port).into(),
            dir: self.dir.clone(),
            front: Front::Tls(Keys::Own),
            openers: Openers::Group(sha256(&ENTRY)),
            tiers: vec![Tier::HUB],
            totals: Totals::HUB,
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

const TAG: Tag = Tag([7; 16]);

fn bytes(n: usize) -> Vec<u8> {
    (0..n).map(|i| (i.wrapping_mul(7) >> 3) as u8).collect()
}

#[test]
fn a_mailbox_from_its_opening_to_its_end() {
    let hub = Hub::new();
    let (me, mut c) = (owner(1), hub.client());
    let (about, _) = c.about().unwrap();
    assert_eq!((about.entry, about.tiers), (true, vec![Tier::HUB]));
    assert!(c.open(&me, None).unwrap_err().is(Code::Entry));
    assert_eq!(c.open(&me, entry().as_ref()), Ok(Tier::HUB));

    let (mut sender, to) = (hub.client(), me.putter());
    // Longer than what waits for the server's word, and than one read.
    let item = bytes(3_000_000);
    let kept = sender.put(&to, Slot::Copy, &TAG, 60, &item).unwrap();
    assert!(!kept.connected);
    let list = c.list(&me).unwrap();
    let i = list.items[0];
    assert_eq!((list.items.len(), list.more, i.slot, i.tag, i.id), (1, false, Slot::Copy, TAG, kept.id));
    assert_eq!(i.size, 3_000_000);
    let got = c.get(&me, Slot::Copy, &TAG, item.len()).unwrap();
    assert!(got.bytes == item && got.id == kept.id && got.lay < LONG);
    assert_eq!(c.get(&me, Slot::Copy, &TAG, 9).unwrap_err().code, "server/unread");

    assert!(c.drop_item(&me, Slot::Copy, &TAG, &Id([0; 16])).unwrap_err().is(Code::Changed));
    c.drop_item(&me, Slot::Copy, &TAG, &kept.id).unwrap();
    assert!(c.get(&me, Slot::Copy, &TAG, 9).unwrap_err().is(Code::NoItem));
    assert!(sender.send(&to, b"hello").unwrap_err().is(Code::Away));
    c.close(&me).unwrap();
    assert!(c.list(&me).unwrap_err().is(Code::Closed));
    assert_eq!(c.address(), &hub.address());
}

/// The server refuses a body before it comes, says why, and closes: the next
/// request gets a new connection.
#[test]
fn a_refusal_before_the_body_says_why() {
    let hub = Hub::new();
    let (me, mut c) = (owner(1), hub.client());
    c.open(&me, entry().as_ref()).unwrap();
    let big = vec![0; 26 << 20];
    let f = c.put(&me.putter(), Slot::Copy, &TAG, 60, &big).unwrap_err();
    assert!(f.is(Code::TooLarge) && f.kind == Kind::Refused, "{f}");
    let e = api_error(&f);
    assert_eq!((e.code.as_str(), e.message.as_str()), ("request/too_large", "The body is too large."));
    c.put(&me.putter(), Slot::Card, &TAG, 60, b"small").unwrap();
    assert_eq!(c.list(&me).unwrap().items.len(), 1);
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

/// Passes bytes between a client and the hub, and breaks each connection off
/// after so many bytes from the hub.
struct Between {
    port: u16,
    _thread: JoinHandle<()>,
}

impl Between {
    fn new(hub: u16, cuts: Vec<usize>) -> Between {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let thread = std::thread::spawn(move || {
            for cut in cuts {
                let Ok((client, _)) = l.accept() else { return };
                let server = TcpStream::connect(("127.0.0.1", hub)).unwrap();
                let (mut from, mut to) = (client.try_clone().unwrap(), server.try_clone().unwrap());
                let up = std::thread::spawn(move || {
                    let _ = std::io::copy(&mut from, &mut to);
                    let _ = to.shutdown(Shutdown::Write);
                });
                let _ = std::io::copy(&mut (&server).take(cut as u64), &mut &client);
                let _ = client.shutdown(Shutdown::Both);
                let _ = server.shutdown(Shutdown::Both);
                up.join().unwrap();
            }
        });
        Between { port, _thread: thread }
    }

    fn client(&self, hub: &Hub) -> Client {
        Client::new(Address { port: self.port, ..hub.address() }, Stop::default())
    }
}

#[test]
fn a_get_goes_on_where_it_broke_off() {
    let hub = Hub::new();
    let me = owner(1);
    let mut c = hub.client();
    c.open(&me, entry().as_ref()).unwrap();
    let item = bytes(1_000_000);
    c.put(&me.putter(), Slot::Copy, &TAG, 60, &item).unwrap();
    // The first ends in the middle of the item, the next in the handshake.
    let way = Between::new(hub.port, vec![300_000, 100, 200_000, usize::MAX]);
    let got = way.client(&hub).get(&me, Slot::Copy, &TAG, item.len()).unwrap();
    assert!(got.bytes == item);
    let said = hub.said("mailbox: get copy, ", 3);
    assert_eq!(said.matches("mailbox: get copy, ").count(), 3, "{said}");
    assert!(said.contains(": 206 in "), "{said}");
    // Without a byte of it, it gives up.
    let way = Between::new(hub.port, vec![100; 3]);
    let f = way.client(&hub).get(&me, Slot::Copy, &TAG, item.len()).unwrap_err();
    assert_eq!(f.code, "server/cut");
}

/// If a newer item came meanwhile, the whole of it comes.
#[test]
fn a_get_that_broke_off_takes_the_newer_item() {
    let hub = Hub::new();
    let me = owner(1);
    let mut c = hub.client();
    c.open(&me, entry().as_ref()).unwrap();
    c.put(&me.putter(), Slot::Copy, &TAG, 60, &bytes(1_000_000)).unwrap();
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let (port, to_hub, put, new) = (l.local_addr().unwrap().port(), hub.port, me.putter(), vec![9u8; 2000]);
    let newer = new.clone();
    let way = std::thread::spawn(move || {
        for cut in [300_000u64, u64::MAX] {
            let (client, _) = l.accept().unwrap();
            let server = TcpStream::connect(("127.0.0.1", to_hub)).unwrap();
            let (mut from, mut to) = (client.try_clone().unwrap(), server.try_clone().unwrap());
            std::thread::spawn(move || {
                let _ = std::io::copy(&mut from, &mut to);
                let _ = to.shutdown(Shutdown::Both);
            });
            let _ = std::io::copy(&mut (&server).take(cut), &mut &client);
            if cut != u64::MAX {
                c.put(&put, Slot::Copy, &TAG, 60, &newer).unwrap();
            }
            let _ = client.shutdown(Shutdown::Both);
            let _ = server.shutdown(Shutdown::Both);
        }
    });
    let mut c = Client::new(Address { port, ..hub.address() }, Stop::default());
    assert_eq!(c.get(&me, Slot::Copy, &TAG, 1_000_000).unwrap().bytes, new);
    drop(c);
    way.join().unwrap();
}

/// The server ended the connection meanwhile: nobody notices.
#[test]
fn a_dead_connection_is_replaced() {
    let mut hub = Hub::new();
    let (me, mut c) = (owner(1), hub.client());
    c.open(&me, entry().as_ref()).unwrap();
    c.put(&me.putter(), Slot::Card, &TAG, 60, b"card").unwrap();
    hub.stop();
    assert_eq!(c.list(&me).unwrap_err().code, "server/unreachable");
    hub.start();
    assert_eq!(c.list(&me).unwrap().items.len(), 1);
    hub.stop();
    hub.start();
    assert!(c.send(&me.putter(), b"x").unwrap_err().is(Code::Away));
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
            message: 1 << 20,
            hear: Box::new(move |n| drop(tell.send(n))),
            log,
        });
        Ears { keeper: keeper.unwrap(), news, said }
    }

    fn next(&self) -> News {
        self.news.recv_timeout(LONG).unwrap()
    }

    /// Waits until messages arrive, and returns why they did not before.
    #[track_caller]
    fn here(&self) -> Vec<Failure> {
        let mut gone = Vec::new();
        loop {
            match self.next() {
                News::Here => return gone,
                News::Gone(f) => gone.push(f),
                News::Open(t) => assert_eq!(t, Tier::HUB),
                n => panic!("{n:?} before the connection"),
            }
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
    let (mut c, to) = (hub.client(), me.putter());
    let long = bytes(200_000);
    for m in [&b"one"[..], &long, b"three"] {
        c.send(&to, m).unwrap();
        assert_eq!(ears.next(), News::Message(m.to_vec()));
    }
    assert!(c.put(&to, Slot::Copy, &TAG, 60, b"item").unwrap().connected);
    assert_eq!(ears.next(), News::Kept);

    // The server comes back with the mailbox, and the keeper to it.
    hub.stop();
    let News::Gone(f) = ears.next() else { panic!("no word of the end") };
    assert_eq!((f.code.as_str(), f.details.as_str()), ("server/cut", "the server stops"));
    hub.start();
    ears.keeper.again();
    ears.here();
    c.send(&to, b"back").unwrap();
    assert_eq!(ears.next(), News::Message(b"back".to_vec()));

    // A closing from elsewhere: the owner's device wants it open.
    c.close(&me).unwrap();
    let News::Gone(f) = ears.next() else { panic!("no word of the end") };
    assert_eq!(f.details, "the mailbox closed");
    ears.here();
    drop(ears.keeper);
    let said: Vec<String> = ears.said.iter().collect();
    let at = |l: &str| l.starts_with(&format!("mailbox: connected to 127.0.0.1:{}", hub.port));
    assert_eq!(said.iter().filter(|l| at(l)).count(), 3, "{said:?}");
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
    let list = |answer: &str| {
        let (to, _came) = odd(answer.replace('\n', "\r\n").into_bytes());
        Client::new(to, Stop::default()).list(&me)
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
        let f = list(answer).unwrap_err();
        assert_eq!(f.code, code, "{answer:?}: {f}");
        assert_eq!(f.wait, answer.contains("Retry").then_some(9));
    }
    // Whole in chunks and up to the end, after a word before it.
    for form in ["Transfer-Encoding: chunked\n\n4\nabcd\n0\n\n", "\nabcd"] {
        let f = list(&format!("HTTP/1.1 103 Early Hints\n\nHTTP/1.1 200 OK\n{form}")).unwrap_err();
        assert!(f.code == "server/unread" && f.details.starts_with("the list of the items: "), "{f}");
    }
}

/// The copy of a group from its first put to the note that its recovery key
/// was used, by a host and by a new one that never met the hub.
#[test]
fn a_group_moves_to_a_new_host() {
    let hub = Hub::new();
    let token = |b| Token::new([b; 32]);
    let old = Mover { place: Place([1; 32]), token: token(2), put: token(3) };
    let new = Mover { place: Place([4; 32]), token: token(5), put: token(6) };
    let (host, mut c) = (old.keeper(), hub.client());
    let most = c.about().unwrap().0.group as usize;
    assert_eq!(most, 16 << 20);
    assert!(c.group(&old.place, most).unwrap_err().is(Code::NoGroup));
    assert!(c.put_copy(&host, None, None, b"copy").unwrap_err().is(Code::Entry));
    let first = c.put_copy(&host, entry().as_ref(), None, b"copy").unwrap();
    // Longer than an answer of any other kind.
    let copy = bytes(3_000_000);
    let second = c.put_copy(&host, None, Some(&first), &copy).unwrap();
    assert!(c.put_copy(&host, None, Some(&first), b"late").unwrap_err().is(Code::GroupChanged));

    // The new host knows the recovery key alone.
    let mut c = hub.client();
    let g = c.group(&old.place, copy.len()).unwrap();
    assert!(g.copy.is_some_and(|l| l.bytes == copy && l.id == second) && g.began.is_none() && g.used.is_none());
    assert_eq!(c.group(&old.place, 1000).unwrap_err().code, "server/unread");
    let false_start = c.put_note(&old, Note::Began, None, None, b"another").unwrap();
    assert!(c.put_note(&old, Note::Began, None, None, b"began").unwrap_err().is(Code::GroupChanged));
    c.drop_began(&old, &false_start).unwrap();
    let began = c.put_note(&old, Note::Began, None, None, b"began").unwrap();
    assert_eq!(c.group(&old.place, most).unwrap().began.unwrap().id, began);
    c.put_copy(&new.keeper(), Some(&old.entry()), None, b"next").unwrap();
    c.put_note(&old, Note::Used, None, None, b"used").unwrap();
    let g = c.group(&old.place, most).unwrap();
    assert!(g.copy.is_none() && g.began.is_none() && g.used.unwrap().bytes == b"used");
    assert!(c.put_copy(&host, None, None, b"late").unwrap_err().is(Code::GroupUsed));

    // Its own place opens its mailbox, and no second one.
    c.open(&owner(1), Some(&new.keeper().entry())).unwrap();
    assert!(c.open(&owner(2), Some(&new.keeper().entry())).unwrap_err().is(Code::Entry));
}

/// An item and a live connection without what they must have.
#[test]
fn an_answer_that_lacks_something_is_refused() {
    let me = owner(1);
    let get = |answer: &str| {
        let (to, _came) = odd(answer.replace('\n', "\r\n").into_bytes());
        Client::new(to, Stop::default()).get(&me, Slot::Copy, &TAG, 100).unwrap_err()
    };
    let id = format!("ETag: \"{}\"\n", "0a".repeat(16));
    for answer in [
        "HTTP/1.1 200 OK\nCBB-Lay: 1\nContent-Length: 1\n\nx".to_string(),
        format!("HTTP/1.1 200 OK\n{id}Content-Length: 1\n\nx"),
        format!("HTTP/1.1 206 Part\n{id}CBB-Lay: 1\nContent-Range: bytes 5-5/6\nContent-Length: 1\n\nx"),
    ] {
        assert_eq!(get(&answer).code, "server/unread", "{answer}");
    }
    let (to, _came) = odd(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n\xa1\x00".to_vec());
    let ears = Ears::new(to, &me);
    let News::Gone(f) = ears.next() else { panic!("it took no tier for one") };
    assert_eq!(f.code, "server/unread");
}

/// A message is not said again when nobody knows whether it arrived.
#[test]
fn a_message_goes_once() {
    let (to, came) = odd(Vec::new());
    let f = Client::new(to, Stop::default()).send(&owner(1).putter(), b"once").unwrap_err();
    assert_eq!(f.code, "server/cut");
    let got = came.recv_timeout(LONG).unwrap();
    assert!(got.starts_with(b"POST /cbb/1/box/"));
    assert!(came.try_recv().is_err());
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
