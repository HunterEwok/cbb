// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Two ways over the local network against each other and against strangers,
//! with real sockets on this computer. The test is the bus: it says whose a
//! connection is. The groups themselves are in tests/lan.rs.

use std::io::{Read, Write};
use std::net::Shutdown;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use cbb_core::bus::recognition::{Secret, step};
use cbb_core::bus::transport::announces;

use super::*;

/// How long a test waits for what it expects at most.
const PATIENCE: Duration = Duration::from_secs(60);

const A: DeviceId = DeviceId([1; 32]);
const B: DeviceId = DeviceId([2; 32]);

struct End {
    lan: Lan,
    lines: Arc<Mutex<Vec<String>>>,
    hello: Vec<u8>,
    /// How often the bus was told to look.
    woken: Arc<AtomicUsize>,
}

impl Drop for End {
    fn drop(&mut self) {
        self.lan.close();
    }
}

/// What the devices of the group `n` recognize each other by.
fn of_group(n: u8) -> Recognized {
    let by = Recognized::default();
    by.lock().know(Some(&Secret::new([n; 32])), None, None);
    by
}

fn end(id: DeviceId, gate: impl Gate + 'static) -> End {
    let lines = Arc::new(Mutex::new(Vec::<String>::new()));
    let (since, to) = (Instant::now(), lines.clone());
    let clock = Arc::new(move || since.elapsed().as_millis() as u64);
    let log = Arc::new(move |l: &str| lock(&to).push(l.to_owned()));
    let woken = Arc::new(AtomicUsize::new(0));
    let told = woken.clone();
    let waker = Arc::new(move || {
        told.fetch_add(1, Ordering::SeqCst);
    });
    let mut lan = Lan::new(clock, waker, Box::new(gate), log).unwrap();
    lan.recognizes(&of_group(1));
    // A message as the bus has it, as far as the way looks into it: the version,
    // the kind, the length and the device.
    let kind = (0..=u8::MAX).find(|k| announces(&[1, 0, *k, 0, 0, 0, 32])).unwrap();
    let hello = [&[1, 0, kind, 0, 0, 0, 32][..], &id.0].concat();
    lan.send(To::All, &hello).unwrap();
    End { lan, lines, hello, woken }
}

fn home() -> Home {
    Home { cgnat: false }
}

impl End {
    fn local(&self) -> SocketAddr {
        (Ipv4Addr::LOCALHOST, self.lan.port().unwrap()).into()
    }

    /// Does what the bus does with an announcement: names whose the
    /// connection is, and proves it by the packets that follow.
    fn takes(&mut self) -> Vec<Vec<u8>> {
        let mut got = Vec::new();
        while let Some((from, m)) = self.lan.receive() {
            let device = m.get(7..39).and_then(|d| d.try_into().ok()).map(DeviceId);
            match device {
                Some(d) if announces(&m) => {
                    self.lan.whose(&from, d, true);
                }
                _ => got.push(m),
            }
        }
        got
    }

    fn says(&self, what: &str) -> bool {
        lock(&self.lines).iter().any(|l| l.contains(what))
    }
}

fn until(what: &str, mut f: impl FnMut() -> bool) {
    let end = Instant::now() + PATIENCE;
    while !f() {
        assert!(Instant::now() < end, "never: {what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn sees(e: &End, other: DeviceId) -> bool {
    e.lan.reached().iter().any(|p| p.device == other && p.proven)
}

fn meet(a: &mut End, b: &mut End) {
    until("the two are connected", || {
        a.takes();
        b.takes();
        sees(a, B) && sees(b, A)
    });
}

fn joined() -> (End, End) {
    let (mut a, mut b) = (end(A, home()), end(B, home()));
    b.lan.listen(0).unwrap();
    a.lan.found("b", &[b.local()]);
    meet(&mut a, &mut b);
    (a, b)
}

/// The two exchange messages of every size, both ways at once.
#[test]
fn messages_go_both_ways() {
    let (mut a, mut b) = joined();
    let big: Vec<Vec<u8>> = [1, 5_000, 16_384, 200_000].map(|n| vec![7u8; n]).to_vec();
    for m in &big {
        a.lan.send(To::Device(B, None), m).unwrap();
        b.lan.send(To::Device(A, None), m).unwrap();
    }
    let (mut at_a, mut at_b) = (Vec::new(), Vec::new());
    until("everything arrives", || {
        at_a.extend(a.takes());
        at_b.extend(b.takes());
        at_a.len() == big.len() && at_b.len() == big.len()
    });
    assert!(at_a == big && at_b == big, "whole and in order");
    assert!(a.says("connected to ") && b.says("connected to "));
}

/// The port closes and opens again under another number; what is connected
/// stays, and a device finds the new one.
#[test]
fn the_port_opens_again() {
    let (mut a, mut b) = joined();
    let first = b.lan.port().unwrap();
    assert_eq!(b.lan.listen(first).unwrap(), first, "the same one");
    b.lan.close_port();
    assert_eq!(b.lan.port(), None);
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, first)).is_err(), "nobody listens");
    assert!(sees(&a, B) && sees(&b, A), "the connection stays");
    b.lan.pause();
    until("the connection is gone", || a.lan.reached().is_empty() && b.lan.reached().is_empty());
    b.lan.resume();
    b.lan.listen(0).unwrap();
    a.lan.found("b", &[b.local()]);
    meet(&mut a, &mut b);
}

/// A paused end neither connects nor takes; when it goes on it finds the
/// others by itself.
#[test]
fn a_pause_and_what_follows() {
    let (mut a, mut b) = joined();
    a.lan.pause();
    until("both know", || a.lan.reached().is_empty() && b.lan.reached().is_empty());
    let mut s = TcpStream::connect(b.local()).unwrap();
    a.lan.listen(0).unwrap();
    let mut to_paused = TcpStream::connect(a.local()).unwrap();
    assert_eq!(to_paused.read(&mut [0; 1]).unwrap_or(0), 0, "a paused end closes what comes");
    s.write_all(b"junk that is no TLS at all").unwrap();
    until("the junk ends its connection", || b.says("the TLS connection failed"));
    a.lan.resume();
    meet(&mut a, &mut b);
}

/// An end that closes for good takes no port any more.
#[test]
fn closed_for_good() {
    let (a, b) = joined();
    let mut t = b.lan.transport();
    t.turn_off();
    until("the port is closed", || b.lan.port().is_none());
    until("the other knows", || a.lan.reached().is_empty());
    assert!(b.lan.listen(0).is_err());
    b.lan.resume();
    assert!(b.lan.port().is_none() && b.lan.reached().is_empty());
}

/// A stranger that speaks the same TLS and says nothing gets no byte of a
/// message, and one that sends junk is cut off.
#[test]
fn a_stranger_hears_nothing() {
    let mut b = end(B, home());
    b.lan.listen(0).unwrap();
    let (cert, key) = throw_away().unwrap();
    let config = Arc::new(tls::client(&cert, &key, PROTOCOL, &tls_clock()).unwrap());
    let call = |bytes: &[u8]| {
        let mut sock = TcpStream::connect(b.local()).unwrap();
        let mut s = Session::client(config.clone(), tls::server_name()).unwrap();
        shake(&mut s, &sock, HANDSHAKE).unwrap();
        s.write(bytes).unwrap();
        sock.write_all(&s.take_outgoing()).unwrap();
        (s, sock)
    };
    let heard = |(mut s, mut sock): (Session, TcpStream)| {
        let (mut buf, mut part, mut clear) = ([0; 4096], [0; 4096], Vec::new());
        while let Ok(n @ 1..) = sock.read(&mut buf) {
            s.feed(&buf[..n]).unwrap();
            while let got @ 1.. = s.read(&mut part) {
                clear.extend_from_slice(&part[..got]);
            }
        }
        clear
    };
    let quiet = call(b"");
    let guess = call(&[&96u32.to_be_bytes()[..], &[7; 96]].concat());
    let junk = call(&u32::MAX.to_be_bytes());
    assert_eq!(heard(junk), b"", "a length no message has ends the connection");
    assert_eq!(heard(quiet), b"", "silence ends it in time");
    assert_eq!(heard(guess), b"", "a wrong proof is answered by silence");
    assert!(b.takes().is_empty() && b.lan.reached().is_empty());
    assert!(b.says(Why::Broken.word()) && b.says(Why::Stranger.word()), "{:?}", b.lines);
    assert!(!b.hello.is_empty());
}

/// The gate decides on both ends, and one line in the log says so.
#[test]
fn the_gate_is_asked() {
    struct Shut(AtomicBool);
    impl Gate for Arc<Shut> {
        fn takes(&self, local: SocketAddr, remote: SocketAddr) -> bool {
            assert!(plain(local.ip()).is_loopback() && plain(remote.ip()).is_loopback());
            self.0.load(Ordering::SeqCst)
        }

        fn dials(&self, _: IpAddr) -> bool {
            self.0.load(Ordering::SeqCst)
        }
    }
    let shut = Arc::new(Shut(AtomicBool::new(false)));
    let (mut a, mut b) = (end(A, shut.clone()), end(B, shut.clone()));
    b.lan.listen(0).unwrap();
    for _ in 0..3 {
        let mut s = TcpStream::connect(b.local()).unwrap();
        assert_eq!(s.read(&mut [0; 1]).unwrap_or(0), 0);
        a.lan.found("b", &[b.local()]);
    }
    let said = |e: &End, what: &str| lock(&e.lines).iter().filter(|l| l.contains(what)).count();
    assert_eq!(said(&b, "comes from no network"), 1);
    assert_eq!(said(&a, "has no address of the local network"), 1);
    shut.0.store(true, Ordering::SeqCst);
    a.lan.found("b", &[b.local()]);
    meet(&mut a, &mut b);
    a.lan.lost("b");
    assert!(sees(&a, B), "a place that goes takes no connection with it");
}

/// Of the addresses of one place the one that answers is taken, and the
/// place is tried again until one does.
#[test]
fn an_address_that_does_not_answer() {
    let (mut a, mut b) = (end(A, home()), end(B, home()));
    let nobody = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap().local_addr().unwrap();
    a.lan.found("b", &[nobody]);
    until("it says so", || a.says(&format!("no connection to {nobody}")));
    b.lan.listen(0).unwrap();
    a.lan.found("b", &[nobody, b.local()]);
    meet(&mut a, &mut b);
}

/// Always the same order, whatever one mDNS gives them in: a place found
/// again with the addresses it had is not dialed anew.
#[test]
fn addresses_in_order() {
    let all = |list: &[&str]| -> Vec<SocketAddr> { list.iter().map(|a| a.parse().unwrap()).collect() };
    let order = all(&["10.0.0.2:1", "192.168.0.5:1", "[fd00::5]:1", "[fe80::5%2]:1"]);
    let given = all(&["[fe80::5%2]:1", "192.168.0.5:1", "[fd00::5]:1", "10.0.0.2:1", "192.168.0.5:1"]);
    assert_eq!(in_order(given), order);
    let many = (0..40).map(|n| SocketAddr::from(([10, 0, 0, n], 1))).collect();
    assert_eq!(in_order(many).len(), MAX_ADDRESSES);
}

#[test]
fn local_networks() {
    let dials = |a: &str, cgnat| Home { cgnat }.dials(a.parse().unwrap());
    for home in ["192.168.1.2", "10.1.2.3", "172.16.0.9", "169.254.3.4", "127.0.0.1", "::1", "fe80::1", "fd12::3"] {
        assert!(dials(home, false), "{home}");
    }
    for far in ["8.8.8.8", "172.32.0.1", "2001:db8::1", "::ffff:8.8.8.8", "100.128.0.1", "0.0.0.0"] {
        assert!(!dials(far, true), "{far}");
    }
    assert!(dials("::ffff:192.168.1.2", false));
    assert!(dials("100.64.0.1", true) && !dials("100.64.0.1", false));
    assert!(home().takes("[::]:1".parse().unwrap(), "[fe80::1]:2".parse().unwrap()));
}

/// The whole handshake has one deadline: a peer that sends a byte now and
/// then, each well within a read's time, gets no longer.
#[test]
fn handshake_has_one_deadline() {
    let ear = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let at = ear.local_addr().unwrap();
    let limit = Duration::from_millis(600);
    let server = std::thread::spawn(move || {
        let (sock, _) = ear.accept().unwrap();
        let (cert, key) = throw_away().unwrap();
        let mut s = Session::server(Arc::new(tls::server(&cert, &key, PROTOCOL, &tls_clock()).unwrap())).unwrap();
        let start = Instant::now();
        (shake(&mut s, &sock, limit).is_err(), start.elapsed())
    });
    let (cert, key) = throw_away().unwrap();
    let config = Arc::new(tls::client(&cert, &key, PROTOCOL, &tls_clock()).unwrap());
    let hello = Session::client(config, tls::server_name()).unwrap().take_outgoing();
    let mut c = TcpStream::connect(at).unwrap();
    for b in hello.iter().take(12) {
        if c.write_all(&[*b]).is_err() {
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    let (failed, took) = server.join().unwrap();
    assert!(failed, "the handshake did not fail");
    assert!(took >= limit && took < limit * 2, "the handshake took {took:?}, past its {limit:?}");
}

/// A place somebody announced is connected to only while its marks are of the
/// group; a device of another group beside it is a stranger.
#[test]
fn only_announced_places_of_the_group() {
    let (mut a, mut b, mut c) = (end(A, home()), end(B, home()), end(B, home()));
    c.lan.recognizes(&of_group(2));
    let announce = |e: &End, name: &str| {
        let port = e.lan.listen(0).unwrap();
        let place = Place::of(name, port).unwrap();
        let (_, marks) = e.lan.marks(&place).unwrap();
        a.lan.announced(name, &[e.local()], place, marks);
    };
    announce(&c, "00000000000000cc");
    until("it is told apart", || a.lan.strange() == 1);
    // One of the group, an hour ahead.
    let place = Place { name: [0xdd; 8], port: 1 };
    let ahead = step(show::wall_ms() / 1000) + 6;
    let marks = of_group(1).lock().marks(&place, ahead);
    a.lan.announced("ahead", &["127.0.0.1:1".parse().unwrap()], place, marks);
    assert_eq!(a.lan.clock_off(), Some(("ahead".to_owned(), 60)));
    until("the log has it", || a.says("its clock is 60 min ahead"));
    announce(&b, "00000000000000bb");
    meet(&mut a, &mut b);
    until("the log has the number alone", || a.says("not of this group: "));
    assert!(!a.says("00cc"));
    assert!(c.takes().is_empty() && lock(&c.lines).is_empty(), "nobody called it");
}

/// Two ends of different groups, one of which a person named, hear nothing of
/// each other, and the one that called says that the other proved nothing.
#[test]
fn a_named_place_of_another_group() {
    let (mut a, mut b) = (end(A, home()), end(B, home()));
    b.lan.recognizes(&of_group(2));
    b.lan.listen(0).unwrap();
    a.lan.found("b", &[b.local()]);
    until("the end that called says it", || a.lan.unproven() == ["b"]);
    // Both wait equally long for a proof, so either of them gives up first.
    until("the end that was called is rid of it", || b.lan.state().lines.is_empty());
    assert!(a.takes().is_empty() && b.takes().is_empty());
}

/// Another device names addresses for this one to connect to: none of them is
/// this one's own.
#[test]
fn a_door_that_another_device_names_leads_to_no_own_address() {
    let (mut a, mut b) = (end(A, home()), end(B, home()));
    b.lan.listen(0).unwrap();
    // A closed door ends the connection before the test sees the guest.
    b.lan.door(Door::Open);
    let to = b.local();
    assert!(this_device(to) && !this_device("192.0.2.1:7400".parse().unwrap()));
    a.lan.door(Door::Named(vec![to]));
    std::thread::sleep(Duration::from_millis(300));
    assert!(a.lan.guests().is_empty() && b.lan.guests().is_empty());
    // A person at this device may name it.
    a.lan.door(Door::To(vec![to]));
    until("it comes to the door", || !a.lan.guests().is_empty());
}

/// The way to `to`, over which nothing passes and nothing ends any more once `dead`
/// holds, but for connections made after that.
fn line(to: SocketAddr, dead: Arc<AtomicBool>) -> SocketAddr {
    let l = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let at = l.local_addr().unwrap();
    std::thread::spawn(move || {
        while let Ok((near, _)) = l.accept() {
            let (far, new) = (TcpStream::connect(to).unwrap(), dead.load(Ordering::SeqCst));
            for (mut from, mut to) in
                [(near.try_clone().unwrap(), far.try_clone().unwrap()), (far.try_clone().unwrap(), near)]
            {
                let dead = dead.clone();
                std::thread::spawn(move || {
                    let mut buf = [0; 4096];
                    while let Ok(n @ 1..) = from.read(&mut buf) {
                        if (new || !dead.load(Ordering::SeqCst)) && to.write_all(&buf[..n]).is_err() {
                            break;
                        }
                    }
                    let _ = to.shutdown(Shutdown::Both);
                });
            }
        }
    });
    at
}

/// A line goes dead and nobody says so. The two soon see each other no more, and meet
/// again over a new connection in the time in which the dead one is not even over.
#[test]
fn a_line_that_went_dead() {
    let (mut a, mut b) = (end(A, home()), end(B, home()));
    b.lan.listen(0).unwrap();
    let dead = Arc::new(AtomicBool::new(false));
    a.lan.found("b", &[line(b.local(), dead.clone())]);
    meet(&mut a, &mut b);
    dead.store(true, Ordering::SeqCst);
    let (from, woken) = (Instant::now(), a.woken.load(Ordering::SeqCst));
    until("the dead line is no way any more", || !sees(&a, B));
    assert!(a.woken.load(Ordering::SeqCst) > woken, "nobody was told to look");
    assert!(!a.says("silent"), "it ended");
    meet(&mut a, &mut b);
    assert!(from.elapsed() < Duration::from_secs(12), "{:?}", from.elapsed());
}

/// The two find each other again in the time in which one that nobody told of
/// the other network does not even notice that the line is dead.
#[test]
fn another_network() {
    let (mut a, mut b) = (end(A, home()), end(B, home()));
    b.lan.listen(0).unwrap();
    let dead = Arc::new(AtomicBool::new(false));
    a.lan.found("b", &[line(b.local(), dead.clone())]);
    meet(&mut a, &mut b);
    // A line that lives stays.
    a.lan.moved();
    std::thread::sleep(Duration::from_millis(1500));
    assert!(sees(&a, B) && !a.says("silent"));
    dead.store(true, Ordering::SeqCst);
    let from = Instant::now();
    a.lan.moved();
    until("the dead line ends", || !sees(&a, B));
    meet(&mut a, &mut b);
    assert!(from.elapsed() < Duration::from_secs(12), "{:?}", from.elapsed());
    // What is paused does nothing.
    a.lan.pause();
    a.lan.moved();
    std::thread::sleep(Duration::from_millis(500));
    assert!(!sees(&a, B));
}

/// The app between two devices: it brings what one says to the other, one piece of a
/// way at a time, each a little later. Gives how many pieces went, and how often
/// one end said that it is over.
fn carried(a: &End, b: &End, dials: Option<Way>) -> Arc<[AtomicUsize; 2]> {
    let heard = Arc::new([AtomicUsize::new(0), AtomicUsize::new(0)]);
    let (to_b, at_b) = std::sync::mpsc::channel();
    let (to_a, at_a) = std::sync::mpsc::channel();
    for (from, to, says) in [(a, b, at_b), (b, a, at_a)] {
        let (from, to, heard) = (from.lan.clone(), to.lan.clone(), heard.clone());
        std::thread::spawn(move || {
            for said in says {
                let other = to.carried("w");
                match said {
                    wire::Says::Bytes(bytes) => {
                        assert!((1..=wire::PIECE).contains(&bytes.len()));
                        heard[0].fetch_add(1, Ordering::SeqCst);
                        std::thread::sleep(Duration::from_millis(1));
                        if other.is_some_and(|o| o.came(&bytes)) {
                            from.carried("w").iter().for_each(|w| w.took());
                        }
                    }
                    wire::Says::Over => {
                        heard[1].fetch_add(1, Ordering::SeqCst);
                        other.iter().for_each(|o| o.ended());
                        return;
                    }
                }
            }
        });
    }
    assert!(b.lan.carry("w", None, Box::new(move |s| drop(to_a.send(s)))).unwrap());
    assert!(a.lan.carry("w", dials, Box::new(move |s| drop(to_b.send(s)))).unwrap());
    heard
}

/// Two devices without a network between them: the app carries what they say, and the
/// rules are the same as over a socket.
#[test]
fn the_app_carries_a_connection() {
    let (mut a, mut b) = (end(A, home()), end(B, home()));
    let heard = carried(&a, &b, Some(Way::Group));
    meet(&mut a, &mut b);
    assert!(a.says("connected to ") && a.says("over the app"));
    let nothing = || Box::new(|_| panic!("it has no connection"));
    assert!(!a.lan.carry("w", None, nothing()).unwrap(), "the name has one");
    let big: Vec<Vec<u8>> = [1, 5_000, 200_000].map(|n| vec![7u8; n]).to_vec();
    for m in &big {
        a.lan.send(To::Device(B, None), m).unwrap();
        b.lan.send(To::Device(A, None), m).unwrap();
    }
    let (mut at_a, mut at_b) = (Vec::new(), Vec::new());
    until("everything arrives", || {
        at_a.extend(a.takes());
        at_b.extend(b.takes());
        at_a.len() == big.len() && at_b.len() == big.len()
    });
    assert!(at_a == big && at_b == big, "whole and in order");
    assert!(heard[0].load(Ordering::SeqCst) > 2 * 200_000 / wire::PIECE);

    // One end closes: both know, and the name is free again.
    a.lan.pause();
    until("the connection is over", || {
        b.takes();
        !sees(&b, A) && a.lan.carried("w").is_none() && b.lan.carried("w").is_none()
    });
    until("the app hears of the end", || heard[1].load(Ordering::SeqCst) > 0);
    assert!(!a.lan.carry("w", Some(Way::Group), nothing()).unwrap(), "it is paused");
    a.lan.resume();
    carried(&a, &b, Some(Way::Group));
    meet(&mut a, &mut b);

    // The app lost the other device.
    a.lan.carried("w").unwrap().ended();
    until("the connection is over", || !sees(&a, B));
}

/// A device that knows nothing of the group gets no word over the app either, and the
/// door opens only for a joining.
#[test]
fn the_app_carries_a_stranger() {
    let (mut a, mut b) = (end(A, home()), end(B, home()));
    b.lan.recognizes(&of_group(2));
    carried(&a, &b, Some(Way::Group));
    until("it proves nothing", || a.lan.carried("w").is_none() && b.lan.carried("w").is_none());
    assert!(a.takes().is_empty() && b.takes().is_empty());
    assert!(!sees(&a, B) && !sees(&b, A));

    assert!(!a.lan.carry("w", Some(Way::Door), Box::new(|_| ())).unwrap(), "nobody joins");
    a.lan.door(Door::To(Vec::new()));
    b.lan.door(Door::Open);
    carried(&a, &b, Some(Way::Door));
    until("both are at the door", || a.lan.guests().len() == 1 && b.lan.guests().len() == 1);
    assert!(a.lan.guests()[0].visited && !b.lan.guests()[0].visited);
}

/// An app that brings nothing any more holds nobody: a write ends after its limit, and
/// what nobody reads ends the connection.
#[test]
fn an_app_that_stopped_carrying() {
    let said = Arc::new(Mutex::new(Vec::new()));
    let to = said.clone();
    let w = Carried::new(Box::new(move |s| lock(&to).push(s)));
    w.write_limit(Some(Duration::from_millis(20))).unwrap();
    w.read_limit(Some(Duration::from_millis(20))).unwrap();
    let why = w.put(&vec![1; wire::PIECE + 1]).unwrap_err();
    assert_eq!(why.kind(), io::ErrorKind::TimedOut);
    assert_eq!(*lock(&said), [wire::Says::Bytes(vec![1; wire::PIECE])], "one piece at a time");
    w.took();
    w.put(&[2]).unwrap();
    assert_eq!(lock(&said).last(), Some(&wire::Says::Bytes(vec![2])));

    assert_eq!(w.next(&mut [0; 8]).unwrap_err().kind(), io::ErrorKind::TimedOut);
    while w.came(&vec![3; wire::PIECE]) {}
    assert_eq!(lock(&said).last(), Some(&wire::Says::Over));
    let mut left = 0;
    while let n @ 1.. = w.next(&mut vec![0; 64 << 10]).unwrap() {
        left += n;
    }
    assert_eq!(left, 256 << 10, "what came before the end counts");
    assert_eq!(w.put(&[4]).unwrap_err().kind(), io::ErrorKind::BrokenPipe);
    assert!(!w.came(&[5]));
    w.shut();
    assert_eq!(lock(&said).iter().filter(|s| **s == wire::Says::Over).count(), 1);
}
