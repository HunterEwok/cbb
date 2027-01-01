// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Devices of the test group (testdata/bus), each with an engine of its own,
//! its records in a folder and real connections over this computer's own
//! network. A test waits for what it expects, never for a fixed time.

#[path = "../../core/tests/group/mod.rs"]
#[allow(dead_code, reason = "the tests of core/ use the rest of it")]
mod group;

use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use cbb_api::v1::{self as api, event::Event as E, request::Op, response::Result as R, why::Level};
use cbb_core::bus::local::{DAY_MS, Local, Time};
use cbb_core::bus::member::About;
use cbb_core::bus::node::Signer as _;
use cbb_core::bus::recognition::{DIAL, EXPORTER, PROOF, Shared};
use cbb_core::bus::records::{RecordName, Records as _};
use cbb_core::bus::transport::announces;
use cbb_core::certs::{new_key, self_signed, signing_key};
use cbb_core::tls::{self, Session};
use cbb_engine::cpb::disk::{Disk, Over, Unopened, Vault, Wrapped};
use cbb_engine::cpb::lan::{Home, tls_clock};
use cbb_engine::cpb::owner::Safe;
use cbb_engine::cpb::{self, Cpb, Place, Setup, Start};
use cbb_engine::{Answer, Engine, error};
use group::{Change, EPOCH, Group, HOST, ONE, Owner, TWO};
use zeroize::Zeroizing;

/// How long a test waits for what it expects at most.
const PATIENCE: Duration = Duration::from_secs(60);

struct File;

impl Vault for File {
    fn wrap(&self, _: &[u8]) -> Result<Option<Wrapped>, Unopened> {
        Ok(None)
    }

    fn unwrap(&self, _: &Wrapped) -> Result<Zeroizing<Vec<u8>>, Unopened> {
        Err("no key store".into())
    }
}

/// The program around the engine: it hears whether the device exchanges.
struct Around {
    exchanges: Arc<Mutex<Vec<bool>>>,
    /// As a phone, it keeps no connections while the device does not.
    phone: bool,
    dir: PathBuf,
}

impl Place for Around {
    fn on_screen(&self, on: bool) -> bool {
        on && (!self.phone || self.exchanges.lock().unwrap().last() == Some(&true))
    }

    fn exchanges(&self, on: bool) -> Option<bool> {
        self.exchanges.lock().unwrap().push(on);
        self.phone.then_some(on)
    }

    fn call(&self, _: Op, _: &dyn Fn() -> Vec<String>) -> Answer {
        Err(error::unavailable("the place"))
    }

    fn capabilities(&self) -> Vec<String> {
        Vec::new()
    }

    fn bug_waits(&self) -> bool {
        false
    }

    fn arrangement(&self) -> Option<Vec<u8>> {
        None
    }

    fn keep_arrangement(&self, _: &[u8]) -> Result<(), api::Error> {
        Ok(())
    }

    fn forget_group(&self, over: Option<Over>) -> Result<(), api::Error> {
        Disk::erase(&self.dir, over)
    }

    fn over(&self) -> Option<Over> {
        Disk::over(&self.dir)
    }

    fn home(&self) -> Result<cpb::Home, api::Error> {
        Ok(cpb::Home { dir: self.dir.clone(), vault: Box::new(File) })
    }

    fn owner(&self) -> Result<Box<dyn Vault>, api::Error> {
        Ok(Box::new(File))
    }
}

/// What the app of a device hears of the connections that it carries.
type Wires = Arc<Mutex<Vec<api::HostWire>>>;

struct Device {
    engine: Option<Cpb>,
    dir: PathBuf,
    id: Vec<u8>,
    copies: Arc<Mutex<Vec<String>>>,
    lines: Arc<Mutex<Vec<String>>>,
    exchanges: Arc<Mutex<Vec<bool>>>,
    wires: Wires,
    phone: bool,
}

impl Drop for Device {
    fn drop(&mut self) {
        self.off();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl Device {
    fn new(tag: &str, device: usize) -> Device {
        Device::of(tag, device, false)
    }

    fn of(tag: &str, device: usize, phone: bool) -> Device {
        Device::with(tag, device, phone, &Group::new())
    }

    /// The device as `g` has it.
    fn with(tag: &str, device: usize, phone: bool, g: &Group) -> Device {
        let dir = std::env::temp_dir().join(format!("cbb-engine-lan-{tag}-{device}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut disk = Disk::create(&dir, &File).unwrap();
        for (name, bytes) in g.records[device].clone().load().unwrap() {
            disk.write(name, true, &bytes).unwrap();
        }
        disk.write(RecordName::Local, true, &g.recognizes(device)).unwrap();
        disk.stand().unwrap();
        drop(disk);
        let id = g.ids[device].0.to_vec();
        let (copies, lines, exchanges, wires) = Default::default();
        let mut d = Device { engine: None, dir, id, copies, lines, exchanges, wires, phone };
        d.on();
        d
    }

    fn off(&mut self) {
        if let Some(e) = self.engine.take() {
            e.close();
        }
    }

    fn on(&mut self) {
        let (copies, lines, wires) = (self.copies.clone(), self.lines.clone(), self.wires.clone());
        let log: cbb_engine::Log = Arc::new(move |l: &str| lines.lock().unwrap().push(l.to_owned()));
        let since = Instant::now();
        let clock = Arc::new(move || since.elapsed().as_millis() as u64 + 1);
        let disk = Disk::open(&self.dir, &File).unwrap().expect("the device is in a group");
        let start = Start::of(disk, Box::new(Home { cgnat: false }), clock, log.clone());
        let around = Around { exchanges: self.exchanges.clone(), phone: self.phone, dir: self.dir.clone() };
        let setup = Setup {
            place: "inapp",
            name: "test".into(),
            about: About { version: "0.7.0".into(), form: "laptop".into(), os: "linux".into(), ..Default::default() },
            events: Arc::new(move |e: api::Event| match e.event {
                Some(E::ClipArrived(c)) => copies.lock().unwrap().push(c.text),
                Some(E::HostWire(w)) => wires.lock().unwrap().push(w),
                _ => {}
            }),
            log,
        };
        self.engine = Some(Cpb::open(setup, Box::new(around), Some(start)));
    }

    fn call(&self, op: Op) -> R {
        self.engine.as_ref().unwrap().call(op).unwrap_or_else(|e| panic!("{e:?}\n{:?}", self.lines))
    }

    fn listen(&self) -> SocketAddr {
        let R::HostListen(l) = self.call(Op::HostListen(api::HostListen { port: 0 })) else { panic!("no port") };
        (Ipv4Addr::LOCALHOST, u16::try_from(l.port).unwrap()).into()
    }

    fn found(&self, key: &str, at: SocketAddr) {
        self.found_at(key, &[at]);
    }

    fn found_at(&self, key: &str, at: &[SocketAddr]) {
        let addrs = at.iter().map(SocketAddr::to_string).collect();
        let found = api::HostFound { key: key.into(), addrs, ..Default::default() };
        self.call(Op::HostFound(found));
    }

    fn sees(&self, other: &Device) -> bool {
        let R::DevicesList(l) = self.call(Op::DevicesList(api::DevicesList { offline: true })) else { panic!() };
        l.devices.iter().any(|d| d.id == other.id && d.online)
    }

    fn copy(&self, text: &str) {
        self.call(Op::ClipSend(api::ClipSend { text: text.into(), secret: false }));
    }

    fn has(&self, text: &str) -> bool {
        self.copies.lock().unwrap().iter().any(|c| c == text)
    }

    fn said(&self, what: &str) -> usize {
        self.lines.lock().unwrap().iter().filter(|l| l.contains(what)).count()
    }
}

fn until(what: &str, all: &[&Device], mut f: impl FnMut() -> bool) {
    let end = Instant::now() + PATIENCE;
    while !f() {
        if Instant::now() > end {
            let lines: Vec<_> = all.iter().map(|d| d.lines.lock().unwrap().join("\n")).collect();
            panic!("never: {what}\n{}", lines.join("\n---\n"));
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn meet(all: &[&Device]) {
    until("all see each other", all, || all.iter().all(|a| all.iter().all(|b| std::ptr::eq(*a, *b) || (a.sees(b)))));
}

/// Three devices, each of which finds the two others, as on a local network:
/// every copy reaches the others once.
#[test]
fn copies_go_over_the_home_network() {
    let [host, one, two] = [HOST, ONE, TWO].map(|d| Device::new("copies", d));
    let all = [&host, &one, &two];
    let ports = all.map(Device::listen);
    for (i, d) in all.iter().enumerate() {
        for (j, at) in ports.iter().enumerate().filter(|(j, _)| *j != i) {
            d.found(&format!("device {j}"), *at);
        }
    }
    meet(&all);
    for (i, from) in all.iter().enumerate() {
        let text = format!("from {i}");
        from.copy(&text);
        let others = || all.iter().filter(|d| !std::ptr::eq(**d, *from));
        until("the copy arrives", &all, || others().all(|d| d.has(&text)));
    }
    for d in all {
        assert_eq!(d.copies.lock().unwrap().len(), 2, "each copy once: {:?}", d.copies);
        assert_eq!(d.said("what it sent is no message"), 0, "{:#?}", d.lines);
    }
}

/// The app carries a connection between two devices, as WatchConnectivity does between
/// an iPhone and its watch: one pass brings what each has to the other.
fn carry(a: &Device, b: &Device, name: &str) {
    for (from, to) in [(a, b), (b, a)] {
        let said = std::mem::take(&mut *from.wires.lock().unwrap());
        for w in said.into_iter().filter(|w| w.wire == name) {
            let wire = name.to_owned();
            let to = |op| to.engine.as_ref().unwrap().call(op);
            match w.says {
                Some(api::host_wire::Says::Bytes(bytes)) => {
                    if to(Op::HostWireCame(api::HostWireCame { wire: wire.clone(), bytes })).is_ok() {
                        // The connection may have ended meanwhile.
                        let took = Op::HostWireTook(api::HostWireTook { wire });
                        let _ = from.engine.as_ref().unwrap().call(took);
                    }
                }
                _ => drop(to(Op::HostWireClose(api::HostWireClose { wire })).unwrap()),
            }
        }
    }
}

/// A device that has no network of its own is in the group over the app's link: it
/// sees the other one, and copies go both ways.
#[test]
fn the_app_carries_a_connection_to_a_device_without_a_network() {
    use api::host_wire_open::Dials;
    let [host, watch] = [HOST, ONE].map(|d| Device::new("wire", d));
    let all = [&host, &watch];
    let open = |d: &Device, dials: Dials| {
        let open = api::HostWireOpen { wire: "watch".into(), dials: dials as i32 };
        d.engine.as_ref().unwrap().call(Op::HostWireOpen(open))
    };
    assert!(open(&host, Dials::No).is_ok() && open(&watch, Dials::Group).is_ok());
    assert_eq!(open(&host, Dials::No).unwrap_err().code, "host/wire", "the name has one");
    assert_eq!(open(&host, Dials::New).unwrap_err().code, "host/wire", "nobody joins");
    until("both see each other", &all, || {
        carry(&host, &watch, "watch");
        host.sees(&watch) && watch.sees(&host)
    });
    for (from, to) in [(&host, &watch), (&watch, &host)] {
        let text = format!("from {}", from.id[0]);
        from.copy(&text);
        until("the copy arrives", &all, || {
            carry(&host, &watch, "watch");
            to.has(&text)
        });
    }
    // The link is gone, and the app says so to one of them.
    host.call(Op::HostWireClose(api::HostWireClose { wire: "watch".into() }));
    until("nobody sees the other", &all, || {
        carry(&host, &watch, "watch");
        !host.sees(&watch) && !watch.sees(&host)
    });
    host.call(Op::HostWireClose(api::HostWireClose { wire: "watch".into() }));
    let gone = host.engine.as_ref().unwrap().call(Op::HostWireTook(api::HostWireTook { wire: "watch".into() }));
    assert_eq!(gone.unwrap_err().code, "host/wire");
}

/// A device starts again, at another port: the others find it there, and it
/// finds them, whoever is first.
#[test]
fn a_restart_with_another_port() {
    let (host, mut one) = (Device::new("restart", HOST), Device::new("restart", ONE));
    let at = host.listen();
    one.found("host", at);
    meet(&[&host, &one]);
    for turn in 0..3 {
        one.off();
        until("the device is gone", &[&host], || !host.sees(&one));
        one.on();
        if turn == 1 {
            // Only the one that started again connects.
            one.found("host", at);
        } else {
            host.found("one", one.listen());
        }
        meet(&[&host, &one]);
        let text = format!("turn {turn}");
        host.copy(&text);
        until("the copy arrives", &[&host, &one], || one.has(&text));
        one.copy(&format!("back {turn}"));
        until("the copy arrives", &[&host, &one], || host.has(&format!("back {turn}")));
    }
}

/// The system says that the network is another one, and what lives goes on.
#[test]
fn another_network() {
    let (host, one) = (Device::new("network", HOST), Device::new("network", ONE));
    one.found("host", host.listen());
    meet(&[&host, &one]);
    for turn in 0..3 {
        one.call(Op::HostNetwork(api::HostNetwork {}));
        let text = format!("copy {turn}");
        host.copy(&text);
        until("the copy arrives", &[&host, &one], || one.has(&text));
        one.copy(&format!("back {turn}"));
        until("the copy arrives", &[&host, &one], || host.has(&format!("back {turn}")));
        assert!(host.sees(&one) && one.sees(&host), "the connection stays");
    }
}

/// The app sleeps and wakes.
#[test]
fn a_pause() {
    let (host, one) = (Device::new("pause", HOST), Device::new("pause", ONE));
    one.found("host", host.listen());
    meet(&[&host, &one]);
    one.call(Op::HostPause(api::HostPause {}));
    until("both know", &[&host, &one], || !host.sees(&one) && !one.sees(&host));
    host.copy("meanwhile");
    one.call(Op::HostResume(api::HostResume {}));
    meet(&[&host, &one]);
    host.copy("the next one");
    until("the next one arrives", &[&host, &one], || one.has("the next one"));
    assert!(!one.has("meanwhile"), "a copy goes once");
    one.call(Op::HostLost(api::HostLost { key: "host".into() }));
    assert!(one.sees(&host), "a place that goes takes no connection with it");
    let e = one.engine.as_ref().unwrap().call(Op::HostListen(api::HostListen { port: 70_000 })).unwrap_err();
    assert_eq!(e.code, "api/args");
    let held = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)).unwrap();
    let taken = held.local_addr().unwrap().port();
    let e = one.engine.as_ref().unwrap().call(Op::HostListen(api::HostListen { port: taken.into() })).unwrap_err();
    assert!(e.code == "host/port" && !e.details.is_empty(), "{e:?}");
    drop(held);
}

/// The person turns the exchange off, and it stays so over a start; the
/// device is there for the others all the while.
#[test]
fn the_exchange_is_off() {
    let (host, mut one) = (Device::new("switch", HOST), Device::new("switch", ONE));
    let at = host.listen();
    one.found("host", at);
    meet(&[&host, &one]);
    let turn = |d: &Device, on, for_ms| {
        let R::Standing(s) = d.call(Op::ClipSync(api::ClipSync { on, for_ms })) else { panic!("no standing") };
        assert_eq!(d.call(Op::ClipStanding(api::ClipStanding {})), R::Standing(s.clone()));
        (s.sync_off, s.sync_off_until_ms)
    };
    let why = |d: &Device| {
        let R::DevicesWhy(w) = d.call(Op::DevicesWhy(api::DevicesWhy {})) else { panic!("no reasons") };
        w.why.into_iter().map(|w| (w.code, w.until_ms, w.devices.len())).collect::<Vec<_>>()
    };
    assert_eq!(turn(&one, false, 0), (true, 0));
    assert_eq!(why(&one), [("sync_off".to_owned(), 0, 0)]);
    let off = ("devices_sync_off".to_owned(), 0, 1);
    until("the host knows", &[&host, &one], || why(&host).contains(&off));
    let R::DevicesList(l) = host.call(Op::DevicesList(api::DevicesList::default())) else { panic!("no list") };
    assert!(l.devices.iter().any(|d| d.id == one.id && d.online && d.standing.as_ref().is_some_and(|s| s.sync_off)));
    host.copy("not for one");
    one.off();
    one.on();
    one.found("host", at);
    meet(&[&host, &one]);
    assert_eq!(why(&one), [("sync_off".to_owned(), 0, 0)]);
    let too_long = api::ClipSync { on: false, for_ms: 30 * 24 * 3_600_000 + 1 };
    assert_eq!(one.engine.as_ref().unwrap().call(Op::ClipSync(too_long)).unwrap_err().code, "api/args");
    let (is_off, end) = turn(&one, false, 300);
    assert!(is_off && end > 1_700_000_000_000, "{end}");
    until("it is on again by itself", &[&host, &one], || why(&one).is_empty());
    until("the host knows", &[&host, &one], || !why(&host).contains(&off));
    host.copy("for one");
    until("the next copy comes", &[&host, &one], || one.has("for one"));
    assert!(!one.has("not for one"));
    assert_eq!(turn(&one, true, 0), (false, 0));
    assert_eq!(*one.exchanges.lock().unwrap(), [true, false, false, false, true, true]);
}

/// A phone with its exchange off is on no connection, whatever is found and
/// whoever comes, also after its app was away and after a start.
#[test]
fn a_phone_with_its_exchange_off_is_away() {
    let (host, mut one) = (Device::new("away", HOST), Device::of("away", ONE, true));
    let at = host.listen();
    let switch = |d: &Device, on| d.call(Op::ClipSync(api::ClipSync { on, for_ms: 0 }));
    let away = |one: &Device| {
        one.found("host", at);
        one.call(Op::HostPause(api::HostPause {}));
        one.call(Op::HostResume(api::HostResume {}));
        host.found("one", one.listen());
        let R::HostWait(w) = one.call(Op::HostWait(api::HostWait { timeout_ms: 1_000 })) else { panic!("no answer") };
        assert!(!w.connected && !host.sees(one), "{:?}", one.lines);
    };
    one.found("host", at);
    meet(&[&host, &one]);
    switch(&one, false);
    until("both know", &[&host, &one], || !host.sees(&one) && !one.sees(&host));
    away(&one);
    one.off();
    one.on();
    away(&one);
    host.copy("meanwhile");
    switch(&one, true);
    meet(&[&host, &one]);
    // The host still has the phone's word that it takes no copies.
    let off = |d: &api::Device| d.id == one.id && d.standing.as_ref().is_some_and(|s| s.sync_off);
    until("the host knows", &[&host, &one], || {
        let R::DevicesList(l) = host.call(Op::DevicesList(api::DevicesList::default())) else { panic!("no list") };
        !l.devices.iter().any(off)
    });
    host.copy("the next one");
    until("the next one arrives", &[&host, &one], || one.has("the next one"));
    assert!(!one.has("meanwhile"), "a copy goes once");
}

/// The background of a phone waits for a device to connect.
#[test]
fn a_wait_for_a_device() {
    let (host, one) = (Device::new("wait", HOST), Device::new("wait", ONE));
    let wait = |d: &Device, timeout_ms| {
        let R::HostWait(w) = d.call(Op::HostWait(api::HostWait { timeout_ms })) else { panic!("no answer") };
        w.connected
    };
    assert!(!wait(&one, 0) && !wait(&one, 50));
    let at = host.listen();
    std::thread::scope(|s| {
        let waits = s.spawn(|| wait(&one, 60_000));
        one.found("host", at);
        assert!(waits.join().unwrap(), "{:?}", one.lines);
    });
    assert!(wait(&one, 0));
    // An engine that closes keeps nobody waiting.
    let alone = Device::new("wait", TWO);
    std::thread::scope(|s| {
        let waits = s.spawn(|| alone.engine.as_ref().unwrap().call(Op::HostWait(api::HostWait { timeout_ms: 60_000 })));
        std::thread::sleep(Duration::from_millis(50));
        alone.engine.as_ref().unwrap().close();
        assert_eq!(waits.join().unwrap().unwrap_err().code, "engine/closed");
    });
}

/// A device leaves: the others hear it at once, and it keeps nothing.
#[test]
fn a_device_leaves_the_group() {
    let [host, one, two] = [HOST, ONE, TWO].map(|d| Device::new("leaves", d));
    let all = [&host, &one, &two];
    let at = host.listen();
    let other = two.listen();
    one.found("host", at);
    one.found("two", other);
    two.found("host", at);
    meet(&all);
    let list = |d: &Device| {
        let R::DevicesList(l) = d.call(Op::DevicesList(api::DevicesList { offline: true })) else { panic!("no list") };
        l.devices.into_iter().find(|d| d.id == one.id)
    };
    let name = list(&host).unwrap().name;
    assert!(!name.is_empty());
    let notices = |d: &Device| {
        let R::GroupNotices(n) = d.call(Op::GroupNotices(api::GroupNotices {})) else { panic!("no notices") };
        n.notices
    };
    let began = Instant::now();
    assert_eq!(
        one.call(Op::GroupLeave(api::GroupLeave::default())),
        R::GroupLeave(api::GroupLeaveResult::default()),
        "a plain device removes nobody"
    );
    assert!(began.elapsed() < Duration::from_secs(3), "the answers end the wait: {:?}", began.elapsed());
    for d in [&host, &two] {
        let [n] = &notices(d)[..] else { panic!("one notice: {:?}", d.lines) };
        assert_eq!((n.kind.as_str(), n.args["name"].as_str(), n.dismissable), ("device_left", name.as_str(), true));
        assert_eq!(n.args["device"], cbb_core::bytes::hex(&one.id));
        d.call(Op::GroupDismiss(api::GroupDismiss { id: n.id.clone() }));
        assert_eq!(notices(d), []);
    }
    let left = list(&host).expect("only the host can take it out of the group");
    assert!(left.leaving && !left.online && left.actions.iter().any(|a| a == "remove"), "{left:?}");
    assert_eq!(list(&two), None);

    let hello = one.engine.as_ref().unwrap().hello(&api::EngineHello::default());
    assert!(!hello.in_group);
    assert_eq!(one.exchanges.lock().unwrap().last(), Some(&false));
    let files: Vec<_> = std::fs::read_dir(one.dir.join("bus")).unwrap().map(|f| f.unwrap().file_name()).collect();
    assert_eq!(files, ["lock"]);
    assert!(Disk::open(&one.dir, &File).unwrap().is_none());
    let again = one.engine.as_ref().unwrap().call(Op::GroupLeave(api::GroupLeave::default())).unwrap_err();
    assert_eq!(again.code, error::no_group().code);
    host.copy("after");
    until("the others go on", &all, || two.has("after"));
    assert!(!one.has("after"));
}

/// The TLS of a stranger, who knows everything that is published.
fn stranger(sock: &mut TcpStream, calls: bool) -> Session {
    let key = new_key().unwrap();
    let cert = self_signed("x", &signing_key(&key).unwrap()).unwrap();
    let mut s = if calls {
        let config = tls::client(&cert, &key, b"cbb/5", &tls_clock()).unwrap();
        Session::exporting_client(config, tls::server_name()).unwrap()
    } else {
        Session::exporting_server(tls::server(&cert, &key, b"cbb/5", &tls_clock()).unwrap()).unwrap()
    };
    let mut buf = [0; 16 << 10];
    loop {
        sock.write_all(&s.take_outgoing()).unwrap();
        if !s.is_handshaking() {
            return s;
        }
        let n = sock.read(&mut buf).unwrap();
        s.feed(&buf[..n]).unwrap();
    }
}

/// The next message with its length before it.
fn next(s: &mut Session, sock: &mut TcpStream, clear: &mut Vec<u8>) -> Option<Vec<u8>> {
    let mut buf = [0; 16 << 10];
    loop {
        while let n @ 1.. = s.read(&mut buf) {
            clear.extend_from_slice(&buf[..n]);
        }
        if let Some((len, rest)) = clear.split_first_chunk() {
            let len = u32::from_be_bytes(*len) as usize;
            if rest.len() >= len {
                let m = rest[..len].to_vec();
                clear.drain(..len + 4);
                return Some(m);
            }
        }
        match sock.read(&mut buf) {
            Ok(n @ 1..) => s.feed(&buf[..n]).ok()?,
            _ => return None,
        }
    }
}

fn say(s: &mut Session, sock: &mut TcpStream, message: &[u8]) {
    s.write(&u32::try_from(message.len()).unwrap().to_be_bytes()).unwrap();
    s.write(message).unwrap();
    sock.write_all(&s.take_outgoing()).unwrap();
}

/// What somebody has who took the local secret out of a device, but not its
/// key.
fn thief() -> Shared {
    let by = Shared::default();
    by.lock().know(Some(&Group::secret()), None, None);
    by
}

/// A connection of a thief to `at`, over which `message` goes.
fn give(at: SocketAddr, message: &[u8]) -> (Session, TcpStream) {
    let mut sock = TcpStream::connect(at).unwrap();
    let mut s = stranger(&mut sock, true);
    let exported = s.exported(EXPORTER).unwrap();
    say(&mut s, &mut sock, &thief().lock().dial(&exported, None));
    let answer = next(&mut s, &mut sock, &mut Vec::new()).expect("who has the secret is answered");
    assert_eq!(answer.len(), PROOF);
    say(&mut s, &mut sock, message);
    (s, sock)
}

/// When the group owner ends the group, a device that hears of it closes its
/// connections and its port and takes no other. The host stays, to tell the
/// devices that come later.
#[test]
fn a_group_that_ended_has_no_connection() {
    let (host, one) = (Device::new("ended", HOST), Device::new("ended", ONE));
    let (at_host, at_one) = (host.listen(), one.listen());
    one.found("host", at_host);
    meet(&[&host, &one]);
    let _said = give(at_host, &Group::new().closure());
    let gone = |d: &Device, at: SocketAddr| {
        until("the port is closed", &[&host, d], || TcpStream::connect(at).is_err());
        let call = |op| d.engine.as_ref().unwrap().call(op).unwrap_err().code;
        until("the group is erased", &[&host, d], || call(Op::HostListen(api::HostListen { port: 0 })) == "group/none");
        assert!(host.engine.as_ref().unwrap().hello(&Default::default()).in_group, "the host stays");
    };
    gone(&one, at_one);
    let two = Device::new("ended", TWO);
    let at_two = two.listen();
    two.found("host", at_host);
    gone(&two, at_two);
}

/// Whoever takes the address of a device, or names a place of their own, hears
/// nothing of the device that connects but its proof.
#[test]
fn a_place_without_the_secret_hears_no_name() {
    let one = Device::new("trap", ONE);
    let trap = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    one.found("trap", trap.local_addr().unwrap());
    let (mut sock, _) = trap.accept().unwrap();
    let (mut s, mut clear) = (stranger(&mut sock, false), Vec::new());
    assert_eq!(next(&mut s, &mut sock, &mut clear).map(|m| m.len()), Some(DIAL));
    say(&mut s, &mut sock, &[7; PROOF]);
    assert_eq!(next(&mut s, &mut sock, &mut clear), None);
    assert!(clear.is_empty(), "{clear:?}");
}

/// Whoever has the local secret hears a device's announcement, and may give
/// it to another device of the group: that one takes the connection for
/// nobody it reaches, and the real device gets through beside it.
#[test]
fn a_recorded_announcement_makes_nobody_online() {
    let (host, one) = (Device::new("recorded", HOST), Device::new("recorded", ONE));
    let trap = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    one.found("trap", trap.local_addr().unwrap());
    let (mut sock, _) = trap.accept().unwrap();
    let (mut s, mut clear) = (stranger(&mut sock, false), Vec::new());
    let exported = s.exported(EXPORTER).unwrap();
    let dial = next(&mut s, &mut sock, &mut clear).unwrap();
    let (answer, _) = thief().lock().answer(&dial.try_into().unwrap(), &exported).unwrap();
    say(&mut s, &mut sock, &answer);
    let hello = next(&mut s, &mut sock, &mut clear).expect("a device it dialed announces itself");
    assert!(announces(&hello));

    let at = host.listen();
    let (mut s, mut sock) = give(at, &hello);
    let answer = next(&mut s, &mut sock, &mut Vec::new()).expect("the host answers a line of its group");
    assert!(announces(&answer));
    assert!(!host.sees(&one), "nobody has proven to be the device");
    one.found("host", at);
    meet(&[&host, &one]);
    one.copy("the real one");
    until("the copy arrives", &[&host, &one], || host.has("the real one"));
    assert!(host.said("connected to ") >= 1);
}

/// A place has many addresses, and somebody else answers at the first of
/// them: one that says nothing, one that closes, one without the secret. Each
/// has its turn, and the device gets to the one behind them.
#[test]
fn every_address_of_a_place_has_its_turn() {
    let (host, one) = (Device::new("turns", HOST), Device::new("turns", ONE));
    // The device goes by the ports, and the real place has the last one.
    let last = host.listen();
    let mut below = (1024..last.port()).rev().filter_map(|p| TcpListener::bind((Ipv4Addr::LOCALHOST, p)).ok());
    let [without, closes, silent] = [(); 3].map(|()| below.next().unwrap());
    let [silent_at, closes_at, without_at] = [&silent, &closes, &without].map(|l| l.local_addr().unwrap());
    let at = [silent_at, closes_at, without_at, last];
    std::thread::spawn(move || closes.incoming().for_each(drop));
    std::thread::spawn(move || {
        for sock in without.incoming() {
            let mut sock = sock.unwrap();
            let mut s = stranger(&mut sock, false);
            say(&mut s, &mut sock, &[7; PROOF]);
        }
    });
    one.found_at("host", &at);
    meet(&[&host, &one]);
    one.copy("behind them");
    until("the copy arrives", &[&host, &one], || host.has("behind them"));
    drop(silent);
}

fn why(d: &Device) -> Vec<api::Why> {
    let R::DevicesWhy(w) = d.call(Op::DevicesWhy(api::DevicesWhy {})) else { panic!("no reasons") };
    w.why
}

/// A place a person named where somebody else is: the reason names it, in
/// the way of everything only while nobody of the group is here.
#[test]
fn a_named_place_of_nobody_in_the_group_is_a_reason() {
    let (host, one) = (Device::new("named", HOST), Device::new("named", ONE));
    let trap = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    one.found("10.0.0.7:8764", trap.local_addr().unwrap());
    let (mut sock, _) = trap.accept().unwrap();
    let mut s = stranger(&mut sock, false);
    say(&mut s, &mut sock, &[7; PROOF]);
    let is = |level: Level| {
        move |w: &api::Why| (w.code.as_str(), w.value.as_str(), w.level()) == ("no_proof", "10.0.0.7:8764", level)
    };
    until("the reason is there", &[&one], || matches!(&why(&one)[..], [w] if is(Level::Stop)(w)));
    one.found("host", host.listen());
    meet(&[&host, &one]);
    assert!(why(&one).iter().any(is(Level::Info)), "{:?}", why(&one));
}

/// A device that met nobody for weeks may have been removed meanwhile, and
/// nobody would tell it: it says for how long, and the log has it.
#[test]
fn a_device_that_met_nobody_for_weeks_says_so() {
    let mut one = Device::new("weeks", ONE);
    let waits = |one: &Device| why(one).iter().map(|w| (w.code.clone(), w.value.clone())).collect::<Vec<_>>();
    assert_eq!(waits(&one), [("host_silent".to_owned(), String::new())]);
    one.off();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    let then = Time { now: 0, wall: Some(now - 20 * DAY_MS - 1) };
    let mut disk = Disk::open(&one.dir, &File).unwrap().unwrap();
    let mut local = Local::restore(Some(&Group::new().recognizes(ONE)), None).unwrap();
    local.meets(then, true, &mut disk).unwrap();
    drop(disk);
    one.on();
    for _ in 0..3 {
        assert_eq!(waits(&one), [("not_met".to_owned(), "20".to_owned())]);
    }
    assert!(why(&one)[0].detail.contains(&then.wall.unwrap().to_string()));
    assert_eq!(one.said("has not met the host of its group for 20 days"), 1);
    let host = Device::new("weeks", HOST);
    one.found("host", host.listen());
    meet(&[&host, &one]);
    assert!(waits(&one).is_empty());
}

/// Two devices that a move left behind meet each other every day. After three
/// days without the host each says so, not that the host is silent.
#[test]
fn two_devices_without_their_host_say_so_after_three_days() {
    for (days, want) in [(2, ("host_silent", "")), (3, ("not_met", "3"))] {
        let (mut one, two) = (Device::new("left-behind", ONE), Device::new("left-behind", TWO));
        one.off();
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
        let mut disk = Disk::open(&one.dir, &File).unwrap().unwrap();
        let mut local = Local::restore(Some(&Group::new().recognizes(ONE)), None).unwrap();
        local.meets(Time { now: 0, wall: Some(now - days * DAY_MS - 1) }, true, &mut disk).unwrap();
        drop(disk);
        one.on();
        one.found("two", two.listen());
        until("they are connected", &[&one, &two], || one.said("connected to") > 0 && two.said("connected to") > 0);
        for _ in 0..3 {
            let why = why(&one);
            assert_eq!(why.iter().map(|w| (&*w.code, &*w.value)).collect::<Vec<_>>(), [want], "{days} days");
        }
    }
}

/// The host removes two devices that are connected to it, one right after the
/// other: it closes their connections, each device connects again by itself,
/// hears of it and erases the group.
#[test]
fn devices_removed_while_they_are_connected_erase_the_group_at_once() {
    let mut g = Group::new();
    g.owner(Change::Keys(EPOCH + 1)).unwrap();
    let key = Owner::of(EPOCH + 1).signer();
    let safe = Safe::new(&File, key.private(), key.public_key(), b"the closure").unwrap();
    g.records[HOST].write(RecordName::Owner, true, &safe.record().unwrap()).unwrap();
    let [host, one, two] = [HOST, ONE, TWO].map(|d| Device::with("removes", d, false, &g));
    let all = [&host, &one, &two];
    let at = host.listen();
    for d in [&one, &two] {
        d.found("host", at);
        until("the device meets the host", &all, || d.sees(&host) && host.sees(d));
    }
    let began = Instant::now();
    for d in [&one, &two] {
        host.call(Op::MembersRemove(api::MembersRemove { device: d.id.clone(), ..Default::default() }));
    }
    for d in [&one, &two] {
        until("the device erases the group", &all, || !d.engine.as_ref().unwrap().hello(&Default::default()).in_group);
        let R::EngineStatus(s) = d.call(Op::EngineStatus(api::EngineStatus {})) else { panic!("no status") };
        assert_eq!(s.why.into_iter().map(|w| w.code).collect::<Vec<_>>(), ["removed"]);
    }
    assert!(began.elapsed() < Duration::from_secs(20), "at once: {:?}", began.elapsed());
    assert_eq!(host.said("the device was removed from the group"), 2);
    let R::DevicesList(l) = host.call(Op::DevicesList(api::DevicesList { offline: true })) else { panic!() };
    assert!(l.devices.iter().all(|d| d.id != one.id && d.id != two.id), "{l:?}");
}

/// The host removed a device, or its group was closed, while the device was
/// off. It hears of it from the host over the network, erases the group by
/// itself, and says why, also after a start.
#[test]
fn a_device_whose_group_is_over_erases_it() {
    for (tag, over, code) in [("removed", Over::Removed, "removed"), ("closed", Over::Closed, "group_closed")] {
        // The group owner did it at the host, with every other device off.
        let mut g = Group::new();
        if over == Over::Removed {
            let id = g.ids[ONE];
            g.owner(Change::Remove(id)).unwrap();
        } else {
            g.start(HOST).unwrap();
            let closure = g.closure();
            g.give(HOST, &closure);
            g.settle();
            g.stop(HOST);
        }
        let host = Device::with(tag, HOST, false, &g);
        let mut one = Device::with(tag, ONE, false, &Group::new());
        let hello = |d: &Device| d.engine.as_ref().unwrap().hello(&api::EngineHello::default());
        assert!(hello(&one).in_group);
        one.found("host", host.listen());
        until("the device erases the group", &[&host, &one], || !hello(&one).in_group);
        let files = |d: &Device| {
            let all = std::fs::read_dir(d.dir.join("bus")).unwrap().map(|f| f.unwrap().file_name());
            let mut all: Vec<_> = all.collect();
            all.sort();
            all
        };
        let whys = |d: &Device| {
            let R::EngineStatus(s) = d.call(Op::EngineStatus(api::EngineStatus {})) else { panic!("no status") };
            s.why.into_iter().map(|w| w.code).collect::<Vec<_>>()
        };
        // The status waits until it is erased.
        assert_eq!(whys(&one), [code]);
        assert_eq!(files(&one), ["key.json", "lock"]);
        let key = std::fs::read_to_string(one.dir.join("bus/key.json")).unwrap();
        assert!(!key.contains("wrapped") && !key.contains("open"), "no key is left: {key}");
        until("the place hears it", &[&host, &one], || one.exchanges.lock().unwrap().last() == Some(&false));
        assert_eq!(
            one.engine.as_ref().unwrap().call(Op::GroupLeave(Default::default())).unwrap_err().code,
            "group/none"
        );
        one.off();
        assert!(Disk::open(&one.dir, &File).unwrap().is_none());
        assert_eq!(Disk::over(&one.dir), Some(over));
        // It stays beside a group that is only begun, and goes with the next.
        drop(Disk::create(&one.dir, &File).unwrap());
        assert_eq!(Disk::over(&one.dir), Some(over));
        assert_eq!(files(&one), ["key.json", "lock"]);
        Disk::create(&one.dir, &File).unwrap().stand().unwrap();
        assert_eq!(Disk::over(&one.dir), None);
        assert!(hello(&host).in_group, "the host stays in a group that is closed");
    }
}
