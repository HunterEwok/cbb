// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The service with a fake platform behind it.

use std::io::Read as _;

use cbb_core::cbor::{Value, decode};
use cbb_core::wake::read_address;

use super::*;
use crate::bugd::Source;
use crate::pushd::Done;
use crate::pushd::tests::Folder;

/// The pushes that the platform got: the token, whether it was loud, until when.
type Sent = Arc<Mutex<Vec<(Vec<u8>, bool, u64)>>>;

struct Fake {
    sent: Sent,
    does: Arc<Mutex<Done>>,
}

impl Way for Fake {
    fn send(&self, p: &Push<'_>) -> Done {
        self.sent.lock().unwrap().push((p.token.to_vec(), p.loud, p.expires_s));
        self.does.lock().unwrap().clone()
    }
}

struct Bench {
    service: Arc<Service>,
    sent: Sent,
    does: Arc<Mutex<Done>>,
    log: Arc<Mutex<Vec<String>>>,
    start: Instant,
}

/// The clock at the start of a test.
const T0: u64 = 1_800_000_000_000;
const TOKEN: &[u8] = b"the-token-of-the-phone";

impl Bench {
    fn new(dir: &Folder, settings: Settings, debug: bool) -> Bench {
        let (sent, log) = (Sent::default(), Arc::new(Mutex::new(Vec::new())));
        let does = Arc::new(Mutex::new(Done::new(Outcome::Sent, "")));
        let way = Fake { sent: sent.clone(), does: does.clone() };
        let said = log.clone();
        let service = Service::new(settings, &dir.0, vec![(Platform::Google, Box::new(way))], debug, move |l| {
            said.lock().unwrap().push(l.to_string());
        });
        Bench { service: Arc::new(service.unwrap()), sent, does, log, start: Instant::now() }
    }

    /// Asks from an address, so many milliseconds after the start.
    fn ask(&self, from: &str, path: &str, body: Vec<u8>, ms: u64) -> Answer {
        let from = Source { narrow: from.into(), wide: String::new() };
        let q = Request { method: "POST".into(), path: path.into(), body, from, bearer: String::new() };
        self.service.answer(&q, Now { wall_ms: T0 + ms, at: self.start + Duration::from_millis(ms) })
    }

    fn register(&self, voids: bool, ms: u64) -> Vec<u8> {
        let r = Register { platform: Platform::Google, token: TOKEN.to_vec(), voids };
        let a = self.ask("192.0.2.1", REGISTER, r.write(), ms);
        assert_eq!(a.status, 200);
        read_address(&a.body).unwrap()
    }

    fn wake(&self, from: &str, address: &[u8], loud: bool, ms: u64) -> Answer {
        self.ask(from, WAKE, Wake { address: address.to_vec(), loud }.write(), ms)
    }

    /// Serves on a port of its own.
    fn listen(&self) -> std::net::SocketAddr {
        let on = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = on.local_addr().unwrap();
        let service = self.service.clone();
        std::thread::spawn(move || service.serve(&on));
        at
    }

    fn sent(&self) -> usize {
        self.sent.lock().unwrap().len()
    }
}

/// Sends this and gives the head and the body of the answer.
fn say(at: std::net::SocketAddr, text: &[u8]) -> (String, Vec<u8>) {
    let mut s = TcpStream::connect(at).unwrap();
    s.write_all(text).unwrap();
    let mut got = Vec::new();
    s.read_to_end(&mut got).unwrap();
    let end = got.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
    (String::from_utf8(got[..end].to_vec()).unwrap(), got[end..].to_vec())
}

/// The code of an error's map, its cause and its wait.
fn error(a: &Answer) -> (Code, Option<String>, Option<u64>) {
    let v = decode(&a.body).unwrap();
    let code = Code::of(v.get(0).and_then(Value::as_text).unwrap()).unwrap();
    assert_eq!((a.status, v.get(1).and_then(Value::as_uint)), (code.status(), Some(code.kind() as u64)));
    assert_eq!(v.get(2).and_then(Value::as_text), Some(code.message()));
    (code, v.get(3).and_then(Value::as_text).map(Into::into), v.get(4).and_then(Value::as_uint))
}

fn code(a: &Answer) -> Code {
    error(a).0
}

#[test]
fn whoever_has_the_address_wakes_the_phone_once_for_each_request() {
    let dir = Folder::new();
    let b = Bench::new(&dir, Settings::default(), false);
    let address = b.register(false, 0);
    assert_eq!(b.wake("198.51.100.7", &address, true, 1000), Answer { status: 204, body: Vec::new() });
    assert_eq!(b.wake("198.51.100.7", &address, false, 2000).status, 204);
    let until = |s: u64| T0 / 1000 + s + 300;
    assert_eq!(*b.sent.lock().unwrap(), [(TOKEN.to_vec(), true, until(1)), (TOKEN.to_vec(), false, until(2))]);
    // What a platform does not take is not sent again, and who asked gets to know.
    *b.does.lock().unwrap() = Done::later(30, "no");
    assert_eq!(code(&b.wake("198.51.100.7", &address, true, 3000)), Code::NotTaken);
    assert_eq!(b.sent(), 3);
    // Another start of the service takes the same address.
    let b = Bench::new(&dir, Settings::default(), false);
    assert_eq!(b.wake("198.51.100.7", &address, true, 4000).status, 204);
}

#[test]
fn a_removed_device_wakes_the_phone_no_more() {
    let dir = Folder::new();
    let b = Bench::new(&dir, Settings::default(), false);
    let old = b.register(false, 0);
    // The weekly address: both work, for who did not get the new one yet.
    let weekly = b.register(false, 1000);
    for a in [&old, &weekly] {
        assert_eq!(b.wake("198.51.100.7", a, false, 1000).status, 204);
    }
    // In the same millisecond, and with a clock that went back.
    let new = b.register(true, 1000);
    let after = b.register(false, 500);
    let sent = b.sent();
    let check = |b: &Bench, good: &[&Vec<u8>], bad: &[&Vec<u8>]| {
        for a in bad {
            for loud in [true, false] {
                assert_eq!(code(&b.wake("198.51.100.7", a, loud, 2000)), Code::Gone);
            }
        }
        let sent = b.sent();
        for a in good {
            assert_eq!(b.wake("198.51.100.7", a, true, 2000).status, 204);
        }
        assert_eq!(b.sent(), sent + good.len());
    };
    check(&b, &[&new, &after], &[&old, &weekly]);
    assert_eq!(b.sent(), sent + 2);
    // Once more, and after another start.
    let newest = b.register(true, 1000);
    let b = Bench::new(&dir, Settings::default(), false);
    check(&b, &[&newest], &[&old, &weekly, &new, &after]);
}

/// Whoever has an address, a removed device too, wakes the phone no oftener than the
/// settings say, from however many places.
#[test]
fn a_phone_is_woken_so_often_in_an_hour() {
    let dir = Folder::new();
    let b = Bench::new(&dir, Settings { loud_per_hour: 3, silent_per_hour: 2, ..Settings::default() }, false);
    let address = b.register(false, 0);
    let again = b.register(false, 1);
    let mut passed = [0, 0];
    for i in 0..20 {
        for loud in [true, false] {
            let a = b.wake(&format!("198.51.100.{i}"), [&address, &again][i % 2], loud, 10);
            match a.status {
                204 => passed[usize::from(loud)] += 1,
                _ => {
                    let (code, _, wait) = error(&a);
                    assert_eq!((code, wait), (Code::Often, Some(if loud { 1200 } else { 1800 })));
                }
            }
        }
    }
    assert_eq!((passed, b.sent()), ([2, 3], 5));
    assert_eq!(b.wake("198.51.100.1", &address, true, 1_200_011).status, 204, "after the wait that it was told");
}

#[test]
fn one_source_asks_so_often_in_an_hour() {
    let dir = Folder::new();
    let few = Settings { requests_per_hour: 2, requests_per_hour_wide: 5, ..Settings::default() };
    let b = Bench::new(&dir, few, false);
    let ask = |from: &str| b.ask(from, WAKE, Wake { address: vec![1], loud: true }.write(), 0);
    let passes = |from: &str| code(&ask(from)) == Code::Gone;
    // One /64 is one source, whatever its last half.
    assert!(passes("2001:db8:1:1::1") && passes("2001:db8:1:1:5::2") && !passes("2001:db8:1:1::3"));
    assert_eq!(error(&ask("2001:db8:1:1::3")), (Code::Often, None, Some(1800)));
    // And a /48 is one network.
    assert!(passes("2001:db8:1:2::1") && passes("2001:db8:1:2::1") && passes("2001:db8:1:3::1"));
    assert!(!passes("2001:db8:1:3::1") && !passes("2001:db8:1:4::1") && passes("2001:db8:2:1::1"));
    assert!(passes("192.0.2.1") && passes("::ffff:192.0.2.1") && !passes("192.0.2.1") && passes("192.0.2.2"));
    // Who is not named shares one.
    assert!(passes("") && passes("x") && !passes(""));
    // Each of these alone is not in the log: whoever asks without end would fill it.
    assert!(b.log.lock().unwrap().iter().all(|l| l.contains("wake/gone")));
    // One line has them all, by the limit, and names nobody.
    for want in [Some("cbb-wake: refused within 10 min: 4 past requests-per-hour, 2 past requests-per-hour-wide"), None]
    {
        b.log.lock().unwrap().clear();
        b.service.sums_up();
        assert_eq!(b.log.lock().unwrap().first().map(String::as_str), want);
    }
}

/// Whoever asks again after the wait that an answer names is not too early.
#[test]
fn the_wait_is_as_long_as_it_has_to_be() {
    for most in [7, 11, 13] {
        let dir = Folder::new();
        let b = Bench::new(&dir, Settings { requests_per_hour: most, loud_per_hour: 3, ..Settings::default() }, false);
        let address = b.register(false, 0);
        let asks = |ms: u64| error(&b.ask("192.0.2.9", WAKE, vec![1], ms));
        (0..most).for_each(|_| assert_eq!(asks(1).0, Code::Malformed));
        let (said, _, wait) = asks(1);
        let wait = wait.unwrap();
        assert_eq!((said, asks(1 + (wait - 1) * 1000).0), (Code::Often, Code::Often), "{most}: not for nothing");
        assert_eq!(asks(1 + wait * 1000).0, Code::Malformed, "{most}: after {wait} s");
        // The same for a phone, which comes back by thirds of an hour and a bit.
        for at in [0, 700, 1400] {
            assert_eq!(b.wake("198.51.100.1", &address, true, at).status, 204);
        }
        let wait = error(&b.wake("198.51.100.1", &address, true, 1500)).2.unwrap();
        assert_eq!(b.wake("198.51.100.1", &address, true, 1500 + wait * 1000).status, 204, "after {wait} s");
    }
}

#[test]
fn what_went_wrong_is_in_the_log_and_in_debug_in_the_answer() {
    for debug in [false, true] {
        let dir = Folder::new();
        let b = Bench::new(&dir, Settings::default(), debug);
        let address = b.register(false, 0);
        let cases = [
            (Done::later(30, "Apple answered 503"), Code::NotTaken, Some(30)),
            (Done::new(Outcome::Gone, "Apple answered 410 Unregistered"), Code::Gone, None),
            (Done::no_path("Apple answered 301"), Code::NoWay, None),
        ];
        for (does, want, wait) in cases {
            *b.does.lock().unwrap() = does.clone();
            let why = format!("Google: {}", does.why);
            let said = error(&b.wake("198.51.100.7", &address, true, 1));
            assert_eq!(said, (want, debug.then(|| why.clone()), wait));
            assert_eq!(b.log.lock().unwrap().last(), Some(&format!("cbb-wake: {}: {why}", want.text())));
        }
        // Nothing of the log names the phone or who asked.
        let all = b.log.lock().unwrap().join("\n");
        assert!(!all.contains("the-token") && !all.contains("198.51.100"), "{all}");
    }
}

#[test]
fn what_is_not_asked_right_is_not_done() {
    let dir = Folder::new();
    let b = Bench::new(&dir, Settings::default(), false);
    let address = b.register(false, 0);
    let r = Register { platform: Platform::Apple, token: TOKEN.to_vec(), voids: true };
    assert_eq!(code(&b.ask("", REGISTER, r.write(), 0)), Code::NoWay, "no address that could wake nobody");
    assert_eq!(code(&b.ask("", REGISTER, vec![1], 0)), Code::Malformed);
    assert_eq!(code(&b.ask("", WAKE, r.write(), 0)), Code::Malformed);
    assert_eq!(code(&b.ask("", "/cbb/wake/2/wake", vec![], 0)), Code::Unknown);
    let mut other = address.clone();
    other[20] ^= 1;
    assert_eq!(code(&b.wake("", &other, true, 0)), Code::Gone);
    let days = |n: u64| n * 86_400_000;
    assert_eq!(b.wake("", &address, true, days(270)).status, 204);
    assert_eq!(code(&b.wake("", &address, true, days(270) + 1)), Code::Gone, "over by its age");
    assert_eq!(b.sent(), 1);
}

#[test]
fn it_speaks_http() {
    let dir = Folder::new();
    let b = Bench::new(&dir, Settings::default(), true);
    let at = b.listen();
    let say = |text: &[u8]| say(at, text);
    let post = |path: &str, body: &[u8]| {
        let head = format!("POST {path} HTTP/1.1\r\nX-CBB-Source: 192.0.2.1\r\nContent-Length: {}\r\n\r\n", body.len());
        say(&[head.as_bytes(), body].concat())
    };
    let r = Register { platform: Platform::Google, token: TOKEN.to_vec(), voids: false };
    let (head, body) = post(REGISTER, &r.write());
    assert!(head.starts_with("HTTP/1.1 200 OK\r\nContent-Type: application/cbor\r\n"), "{head}");
    let address = read_address(&body).unwrap();
    let (head, body) = post(WAKE, &Wake { address, loud: true }.write());
    assert!(head.starts_with("HTTP/1.1 204 No Content\r\n") && !head.contains("Length") && body.is_empty(), "{head}");
    assert_eq!(b.sent(), 1);
    let (head, body) = post(WAKE, &[0; MAX_REQUEST + 1]);
    assert!(head.starts_with("HTTP/1.1 400 ") && decode(&body).is_ok(), "{head}");
    assert!(say(b"GET / HTTP/1.1\r\n\r\n").0.starts_with("HTTP/1.1 404 "));
}

#[test]
fn it_serves_so_many_at_once() {
    let dir = Folder::new();
    let b = Bench::new(&dir, Settings { connections: 2, ..Settings::default() }, true);
    let at = b.listen();
    // Two who say nothing take the connections; the next one hears it, and its turn
    // comes when they are gone.
    let silent = [(); 2].map(|()| TcpStream::connect(at).unwrap());
    let (head, _) = say(at, b"");
    assert!(head.starts_with("HTTP/1.1 503 "), "{head}");
    b.service.sums_up();
    let last = b.log.lock().unwrap().last().cloned();
    assert_eq!(last.as_deref(), Some("cbb-wake: refused within 10 min: 1 past connections"));
    drop(silent);
    while say(at, b"GET / HTTP/1.1\r\n\r\n").0.starts_with("HTTP/1.1 503 ") {}
}
