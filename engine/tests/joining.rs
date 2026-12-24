// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A new device joins the group of a host, as the two apps see it, over real
//! connections (docs/bus-joining.md).

use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cbb_api::v1::engine_hello_result::Role;
use cbb_api::v1::process_answer::Answer as A;
use cbb_api::v1::process_open::{AddDevice, CreateGroup, Join, Kind, join};
use cbb_api::v1::process_state::{ShowCode, State};
use cbb_api::v1::{self as api, event::Event as E, request::Op, response::Result as R};
use cbb_core::bus::member::About;
use cbb_engine::cpb::disk::{Disk, FOLDER, Over, Unopened, Vault, Wrapped};
use cbb_engine::cpb::lan::{Home as Gate, Lan};
use cbb_engine::cpb::{Cpb, Home, Place, Setup, Start};
use cbb_engine::{Answer, Engine, Log, error};
use zeroize::Zeroizing;

/// A device keeps its keys in files.
struct File;

impl Vault for File {
    fn wrap(&self, _: &[u8]) -> Result<Option<Wrapped>, Unopened> {
        Ok(None)
    }

    fn unwrap(&self, _: &Wrapped) -> Result<Zeroizing<Vec<u8>>, Unopened> {
        Err("no key store".into())
    }
}

/// The program around the engine.
struct Around {
    dir: PathBuf,
    log: Log,
    lan: Arc<Mutex<Option<Lan>>>,
    exchanges: Arc<Mutex<Vec<bool>>>,
}

fn start(disk: Disk, log: &Log, lan: &Mutex<Option<Lan>>) -> Result<Start, api::Error> {
    let since = Instant::now();
    let clock = Arc::new(move || since.elapsed().as_millis() as u64 + 1);
    let start = Start::of(disk, Box::new(Gate { cgnat: false }), clock, log.clone())?;
    *lan.lock().unwrap() = start.lan.clone();
    Ok(start)
}

impl Place for Around {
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

    fn exchanges(&self, on: bool) -> Option<bool> {
        self.exchanges.lock().unwrap().push(on);
        Some(on)
    }

    fn forget_group(&self, over: Option<Over>) -> Result<(), api::Error> {
        *self.lan.lock().unwrap() = None;
        Disk::erase(&self.dir, over)
    }

    fn over(&self) -> Option<Over> {
        Disk::over(&self.dir)
    }

    fn home(&self) -> Result<Home, api::Error> {
        Ok(Home { dir: self.dir.clone(), vault: Box::new(File) })
    }

    fn owner(&self) -> Result<Box<dyn Vault>, api::Error> {
        Ok(Box::new(File))
    }

    fn start(&self, disk: Disk) -> Result<Start, api::Error> {
        start(disk, &self.log, &self.lan)
    }

    fn reached(&self, lan: &Lan) -> Vec<SocketAddr> {
        vec![(Ipv4Addr::LOCALHOST, lan.open(0).unwrap()).into()]
    }
}

struct Device {
    engine: Arc<Cpb>,
    name: &'static str,
    dir: PathBuf,
    events: Arc<Mutex<Vec<E>>>,
    lines: Arc<Mutex<Vec<String>>>,
    lan: Arc<Mutex<Option<Lan>>>,
    exchanges: Arc<Mutex<Vec<bool>>>,
}

impl Drop for Device {
    fn drop(&mut self) {
        self.engine.close();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// How long a test waits for what has to come.
const LONG: Duration = Duration::from_secs(30);

impl Device {
    /// A device that is in no group.
    fn new(tag: &str, name: &'static str) -> Device {
        let dir = std::env::temp_dir().join(format!("cbb-engine-joining-{tag}-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (events, lines, lan, exchanges) = Default::default();
        let engine = Device::open(name, &dir, &events, &lines, &lan, &exchanges);
        Device { engine, name, dir, events, lines, lan, exchanges }
    }

    /// The host of a group of its own.
    fn host(tag: &str) -> Device {
        let d = Device::new(tag, "Mac");
        let (process, _) = d.open_process(Kind::CreateGroup(CreateGroup { name: String::new() })).unwrap();
        d.answer(&process, 1, A::Saved(true)).unwrap();
        d
    }

    fn open(
        name: &str,
        dir: &std::path::Path,
        events: &Arc<Mutex<Vec<E>>>,
        lines: &Arc<Mutex<Vec<String>>>,
        lan: &Arc<Mutex<Option<Lan>>>,
        exchanges: &Arc<Mutex<Vec<bool>>>,
    ) -> Arc<Cpb> {
        let (events, lines) = (events.clone(), lines.clone());
        let log: Log = Arc::new(move |l: &str| lines.lock().unwrap().push(l.to_owned()));
        let kept = Disk::open(dir, &File).unwrap().map(|d| start(d, &log, lan));
        let around = Around { dir: dir.to_owned(), log: log.clone(), lan: lan.clone(), exchanges: exchanges.clone() };
        let setup = Setup {
            place: "inapp",
            name: name.into(),
            about: About { version: "0.7.0".into(), os: "macos".into(), ..Default::default() },
            events: Arc::new(move |e: api::Event| events.lock().unwrap().extend(e.event)),
            log,
        };
        Arc::new(Cpb::open(setup, Box::new(around), kept))
    }

    /// Ends the engine and starts it from what is on the disk.
    fn restart(&mut self) {
        self.engine.close();
        self.engine = Device::open(self.name, &self.dir, &self.events, &self.lines, &self.lan, &self.exchanges);
    }

    fn open_process(&self, kind: Kind) -> Result<(String, State), api::Error> {
        self.goes_on("", kind)
    }

    /// Opens a process in place of the process `replaces`.
    fn goes_on(&self, replaces: &str, kind: Kind) -> Result<(String, State), api::Error> {
        let open = api::ProcessOpen { kind: Some(kind), replaces: replaces.into() };
        let R::ProcessOpen(p) = self.engine.call(Op::ProcessOpen(open))? else { panic!() };
        Ok((p.process, p.state.unwrap().state.unwrap()))
    }

    /// Shows a code and digits of its own.
    fn shows(&self) -> (String, ShowCode) {
        let code = Some(join::Code::OwnCode(join::OwnCode {}));
        let (process, state) = self.open_process(Kind::Join(Join { code, ..Default::default() })).unwrap();
        let State::ShowCode(c) = state else { panic!("{state:?}") };
        (process, c)
    }

    fn answer(&self, process: &str, version: u64, answer: A) -> Result<(), api::Error> {
        let a = api::ProcessAnswer { process: process.into(), version, answer: Some(answer) };
        self.engine.call(Op::ProcessAnswer(a)).map(drop)
    }

    /// Follows the process until `f` finds what it looks for.
    fn follow<T>(&self, process: &str, what: &str, mut f: impl FnMut(&State) -> Option<T>) -> (u64, T) {
        let (mut version, until) = (0, Instant::now() + LONG);
        loop {
            let n = api::ProcessNext { process: process.into(), version, timeout_ms: 1000 };
            let s = match self.engine.call(Op::ProcessNext(n)) {
                Ok(R::ProcessState(s)) => s,
                other => panic!("{}: {other:?}", self.name),
            };
            if let Some(t) = s.state.as_ref().and_then(&mut f) {
                return (s.version, t);
            }
            let ended = match &s.state {
                Some(State::Failed(e)) => !e.retry,
                Some(State::Done(_) | State::Closed(_)) => true,
                _ => false,
            };
            assert!(!ended && Instant::now() < until, "{}: no {what}: {s:?}\n{:#?}", self.name, self.lines);
            version = s.version;
        }
    }

    /// The question about a new device: its version and the name.
    fn asked(&self, process: &str) -> (u64, String) {
        self.follow(process, "question", |s| if let State::Confirm(c) = s { Some(c.name.clone()) } else { None })
    }

    fn done(&self, process: &str) -> api::process_state::Done {
        self.follow(process, "end", |s| if let State::Done(d) = s { Some(d.clone()) } else { None }).1
    }

    fn fails(&self, process: &str) -> String {
        let code = |s: &State| if let State::Failed(f) = s { f.error.as_ref().map(|e| e.code.clone()) } else { None };
        self.follow(process, "failure", code).1
    }

    fn close(&self, process: &str) {
        self.engine.call(Op::ProcessClose(api::ProcessClose { process: process.into() })).unwrap();
    }

    fn hello(&self) -> api::EngineHelloResult {
        self.engine.hello(&api::EngineHello::default())
    }

    fn files(&self) -> Vec<String> {
        let all = std::fs::read_dir(self.dir.join(FOLDER)).into_iter().flatten();
        all.map(|f| f.unwrap().file_name().into_string().unwrap()).collect()
    }

    /// The names of the devices it knows, itself among them, that are online.
    fn online(&self) -> Vec<String> {
        let Ok(R::DevicesList(l)) = self.engine.call(Op::DevicesList(api::DevicesList { offline: false })) else {
            return Vec::new();
        };
        let mut names: Vec<String> = l.devices.into_iter().map(|d| d.name).collect();
        names.sort();
        names
    }

    fn copy(&self, text: &str) {
        self.engine.call(Op::ClipSend(api::ClipSend { text: text.into(), secret: false })).unwrap();
    }

    /// How often the copy `text` came.
    fn came(&self, text: &str) -> usize {
        self.events.lock().unwrap().iter().filter(|e| matches!(e, E::ClipArrived(c) if c.text == text)).count()
    }

    /// The new device `other` announced itself on the network.
    fn hears_of(&self, other: &Device) {
        let port = other.lan.lock().unwrap().as_ref().unwrap().port().unwrap();
        let lan = self.lan.lock().unwrap().clone().unwrap();
        lan.announced_new("new", &[(Ipv4Addr::LOCALHOST, port).into()]);
    }
}

fn until(what: &str, all: &[&Device], mut f: impl FnMut() -> bool) {
    let end = Instant::now() + LONG;
    while !f() {
        let lines: Vec<_> = all.iter().map(|d| (d.name, d.lines.lock().unwrap().clone())).collect();
        assert!(Instant::now() < end, "never: {what}\n{lines:#?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn scanned(joiner: &str) -> Kind {
    Kind::AddDevice(AddDevice { joiner: joiner.into(), ..Default::default() })
}

fn typed(digits: &str) -> Kind {
    Kind::AddDevice(AddDevice { digits: digits.into(), ..Default::default() })
}

fn by(line: &str) -> Kind {
    Kind::Join(Join { code: Some(join::Code::Qr(line.into())), ..Default::default() })
}

/// The person says yes on the host, and both ends hear that it is done.
fn let_in((host, adds): (&Device, &str), (new, joins): (&Device, &str)) {
    let (version, name) = host.asked(adds);
    assert_eq!(name, new.name);
    assert!(!new.hello().in_group, "not before the person decides");
    host.answer(adds, version, A::Confirm(true)).unwrap();
    let (there, here) = (host.done(adds), new.done(joins));
    assert_eq!(there.device.as_ref().unwrap().name, new.name);
    assert_eq!(there.device, here.device);
    assert!(!here.group.is_empty());
    let hello = new.hello();
    assert!(hello.in_group);
    assert_eq!(hello.role(), Role::Member);
}

/// Copies go both ways between the host and the new device.
fn exchange(host: &Device, new: &Device, tag: &str) {
    let all = [host, new];
    until("they see each other", &all, || host.online() == ["Mac", new.name] && new.online() == ["Mac", new.name]);
    let (from, to) = (format!("{tag} from the host"), format!("{tag} from the new device"));
    host.copy(&from);
    until("the copy of the host", &all, || new.came(&from) == 1);
    new.copy(&to);
    until("the copy of the new device", &all, || host.came(&to) == 1);
}

#[test]
fn the_host_scans_the_code_of_a_new_device() {
    let (host, mut new) = (Device::host("scan"), Device::new("scan", "Pixel"));
    host.copy("copied before");
    let (joins, code) = new.shows();
    assert!(code.qr.starts_with("cbb://joiner?") && code.digits.len() == 8 && code.expires_ms > 0, "{code:?}");
    assert!(!new.hello().in_group);

    let (adds, state) = host.open_process(scanned(&code.qr)).unwrap();
    assert!(matches!(state, State::Connecting(_)), "{state:?}");
    let (version, _) = host.asked(&adds);
    assert_eq!(host.answer(&adds, version - 1, A::Confirm(true)).unwrap_err().code, "process/stale");
    let_in((&host, &adds), (&new, &joins));
    until("the copy from before", &[&host, &new], || new.came("copied before") == 1);
    exchange(&host, &new, "first");

    // The group is on the disk of the new device. It has no address of the host
    // but the one that found it.
    new.restart();
    assert!(new.hello().in_group);
    let R::HostListen(l) = new.engine.call(Op::HostListen(api::HostListen { port: 0 })).unwrap() else { panic!() };
    let found =
        api::HostFound { key: "new".into(), addrs: vec![format!("127.0.0.1:{}", l.port)], ..Default::default() };
    host.engine.call(Op::HostFound(found)).unwrap();
    exchange(&host, &new, "second");

    let ends = |d: &Device| d.events.lock().unwrap().iter().filter(|e| matches!(e, E::Process(_))).count();
    assert_eq!((ends(&host), ends(&new)), (2, 1), "everybody hears how a process ended, and no more");
    let said = format!("{:?}{:?}", new.lines.lock().unwrap(), new.events.lock().unwrap());
    let secret = code.qr.trim_start_matches("cbb://joiner?");
    assert!(!said.contains(&secret[4..40]) && !said.contains(&code.digits), "{said}");
}

#[test]
fn the_new_device_scans_the_code_of_the_host() {
    let (host, new) = (Device::host("pair"), Device::new("pair", "Pixel"));
    let (adds, state) = host.open_process(Kind::AddDevice(AddDevice::default())).unwrap();
    let State::ShowCode(code) = state else { panic!("{state:?}") };
    assert!(code.qr.starts_with("cbb://pair?") && code.digits.is_empty(), "{code:?}");
    let (joins, _) = new.open_process(by(&code.qr)).unwrap();
    let_in((&host, &adds), (&new, &joins));
    exchange(&host, &new, "pair");
}

#[test]
fn a_person_types_the_digits_of_the_new_device() {
    let (host, new) = (Device::host("digits"), Device::new("digits", "Pixel"));
    let (joins, code) = new.shows();
    let first = if code.digits.starts_with('9') { '0' } else { '9' };
    let (adds, _) = host.open_process(typed(&format!("{first}{}", &code.digits[1..]))).unwrap();
    host.hears_of(&new);
    assert_eq!(host.fails(&adds), "join/wrong_digits");
    let error = |s: &State| match s {
        State::ShowCode(c) => c.digits_error.as_ref().map(|e| (e.code.clone(), c.digits.clone())),
        _ => None,
    };
    let (_, (why, still)) = new.follow(&joins, "word of the wrong digits", error);
    assert_eq!((why.as_str(), still), ("join/digits_wrong", code.digits.clone()));

    // Only the person has it show other digits.
    new.answer(&joins, 0, A::Digits(true)).unwrap();
    let fresh = |s: &State| match s {
        State::ShowCode(c) if c.digits_error.is_none() && c.digits != code.digits => Some(c.clone()),
        _ => None,
    };
    let (_, other) = new.follow(&joins, "other digits", fresh);
    assert_eq!(other.qr, code.qr);
    let spaced = format!("{} {}", &other.digits[..4], &other.digits[4..]);
    let (adds, _) = host.open_process(typed(&spaced)).unwrap();
    let_in((&host, &adds), (&new, &joins));
    exchange(&host, &new, "digits");
}

#[test]
fn who_is_not_let_in_keeps_nothing() {
    let (host, new) = (Device::host("refused"), Device::new("refused", "Pixel"));
    let (joins, code) = new.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    let (version, _) = host.asked(&adds);
    host.answer(&adds, version, A::Confirm(false)).unwrap();
    assert_eq!(new.fails(&joins), "join/refused");
    let own = || Kind::Join(Join { code: Some(join::Code::OwnCode(join::OwnCode {})), ..Default::default() });
    assert_eq!(new.goes_on(&joins, own()).unwrap_err().code, "process/unknown", "it ended");
    assert_eq!(new.files(), ["lock"]);
    assert!(!new.hello().in_group && new.lan.lock().unwrap().is_none());
    assert_eq!(new.exchanges.lock().unwrap().last(), Some(&false));
    host.follow(&adds, "end", |s| matches!(s, State::Closed(_)).then_some(()));
    let again = Kind::AddDevice(AddDevice::default());
    assert_eq!(host.goes_on(&adds, again).unwrap_err().code, "process/unknown", "it ended");

    // It may begin again, and the person at it may go away.
    let (joins, code) = new.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    host.asked(&adds);
    new.close(&joins);
    assert_eq!(new.files(), ["lock"]);
    // Or the person at the host.
    let (joins, code) = new.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    host.asked(&adds);
    host.close(&adds);
    assert_eq!(new.fails(&joins), "join/refused");

    // The end of the program ends it too.
    let (joins, _) = new.shows();
    new.engine.close();
    let gone = new.engine.call(Op::ProcessNext(api::ProcessNext { process: joins, ..Default::default() }));
    assert_eq!(gone.unwrap_err().code, "engine/closed");
    assert_eq!(new.files(), ["lock"]);
    assert_eq!(host.online(), ["Mac"]);
}

/// The person closes the group while another device waits for the answer: the
/// one that is in erases the group, and the one that waits is refused.
#[test]
fn a_group_that_is_closed_lets_nobody_in() {
    let (mut host, new) = (Device::host("closed"), Device::new("closed", "Pixel"));
    let (joins, code) = new.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    let_in((&host, &adds), (&new, &joins));
    exchange(&host, &new, "closed");

    let late = Device::new("closed", "Tablet");
    let (waits, code) = late.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    host.asked(&adds);
    let leave = |d: &Device, close| d.engine.call(Op::GroupLeave(api::GroupLeave { close, ..Default::default() }));
    let done = |closed| Ok(R::GroupLeave(api::GroupLeaveResult { closed }));
    assert_eq!(leave(&host, true), done(true));
    assert_eq!(host.fails(&adds), "group/closed");
    assert_eq!(late.fails(&waits), "join/refused");
    until("it erases the group", &[&host, &new], || !new.hello().in_group);
    assert!(late.engine.call(Op::GroupLeave(api::GroupLeave { close: false, ..Default::default() })).is_err());

    host.restart();
    let refused = |kind| host.open_process(kind).unwrap_err().code;
    assert_eq!(refused(scanned(&late.shows().1.qr)), "group/closed");
    assert_eq!(refused(Kind::AddDevice(AddDevice::default())), "group/closed");
    assert_eq!(leave(&host, false), done(false));
    assert!(!host.hello().in_group);
}

/// The person types while this device shows its own code: another process
/// takes the place of that one, and what is no code is a state of it.
#[test]
fn a_person_types_beside_the_code() {
    let (host, new) = (Device::host("beside"), Device::new("beside", "Pixel"));
    let (joins, code) = new.shows();
    let (adds, _) = host.open_process(Kind::AddDevice(AddDevice::default())).unwrap();
    let refused = |d: &Device, id: &str, kind| d.goes_on(id, kind).unwrap_err().code;
    assert_eq!(refused(&host, "another", typed(&code.digits)), "process/unknown");
    assert_eq!(refused(&host, &adds, Kind::Invite(Default::default())), "process/unknown");

    let (wrong, State::Failed(f)) = host.goes_on(&adds, typed("12345678")).unwrap() else { panic!() };
    assert!(f.retry && f.error.unwrap().code == "join/digits" && wrong != adds);
    assert_eq!(refused(&host, &adds, typed(&code.digits)), "process/unknown");
    // What the person cannot put right with another code is an error of the call.
    let unnamed = Kind::Join(Join { name: "\n".into(), ..Default::default() });
    assert_eq!(refused(&new, &joins, unnamed), "devices/name");
    let (adds, _) = host.goes_on(&wrong, typed(&code.digits)).unwrap();
    host.hears_of(&new);
    let_in((&host, &adds), (&new, &joins));

    // One that ended keeps no place.
    assert_eq!(refused(&host, &adds, Kind::AddDevice(AddDevice::default())), "process/unknown");
    let other = Device::new("beside", "Tablet");
    let (joins, own) = other.shows();
    let (joins, State::Failed(f)) = other.goes_on(&joins, by(&own.qr)).unwrap() else { panic!() };
    assert!(f.retry && f.error.unwrap().code == "join/own_code");
    let (adds, State::ShowCode(pair)) = host.open_process(Kind::AddDevice(AddDevice::default())).unwrap() else {
        panic!()
    };
    let (joins, _) = other.goes_on(&joins, by(&pair.qr)).unwrap();
    let_in((&host, &adds), (&other, &joins));
    assert!(other.hello().in_group);
}

#[test]
fn what_is_no_code_begins_nothing() {
    let (host, new) = (Device::host("codes"), Device::new("codes", "Pixel"));
    let code = |d: &Device, kind| d.open_process(kind).unwrap_err().code;
    let (joins, own) = new.shows();
    assert_eq!(code(&host, scanned("https://cbb.tools")), "join/not_code");
    for no in ["12a", "1234567", "12345678"] {
        assert_eq!(code(&host, typed(no)), "join/digits", "{no}");
    }
    let (_, State::ShowCode(pair)) = host.open_process(Kind::AddDevice(AddDevice::default())).unwrap() else {
        panic!()
    };
    assert_eq!(code(&host, scanned(&pair.qr)), "join/group_code");
    assert_eq!(code(&host, by(&own.qr)), "group/already");
    assert_eq!(new.answer(&joins, 1, A::Confirm(true)).unwrap_err().code, "process/answer");

    assert_eq!(code(&new, by(&own.qr)), "join/own_code");
    assert_eq!(code(&new, by("cbb://pair?")), "join/not_code");
    let digits = join::Code::Digits("12345678".into());
    assert_eq!(code(&new, Kind::Join(Join { code: Some(digits), ..Default::default() })), "join/host_digits");
    assert_eq!(code(&new, Kind::AddDevice(AddDevice::default())), "group/none");
    assert_eq!(new.files(), ["lock"]);
}
