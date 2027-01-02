// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Devices with a disk and real connections, as their apps see them.

pub mod app;
pub mod chip;

use std::net::{Ipv4Addr, SocketAddr};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cbb_api::v1::engine_hello_result::Role;
use cbb_api::v1::process_answer::{Answer as A, Card};
use cbb_api::v1::process_open::{AddDevice, CreateGroup, Join, Kind, join};
use cbb_api::v1::process_state::{ShowCode, State};
use cbb_api::v1::{self as api, DeviceKind, KeyLevel, event::Event as E, request::Op, response::Result as R};
use cbb_core::bus::group::Recovery;
use cbb_core::bus::member::About;
use cbb_core::bus::moving::Key;
use cbb_core::mailbox::address::Address;
use cbb_core::sheet::Secret;
use cbb_core::sheet::yubikey::{self, Which};
use cbb_engine::cpb::chip::OwnerChip;
use cbb_engine::cpb::disk::{Disk, FOLDER, Over, Unopened, Vault, Wrapped};
use cbb_engine::cpb::lan::{Home as Gate, Lan};
use cbb_engine::cpb::moving::{Copies, Found, Own};
use cbb_engine::cpb::{Cpb, Home, Place, Setup, Start};
use cbb_engine::{Answer, Engine, Log, error};
use zeroize::Zeroizing;

/// A device keeps its keys in files.
pub struct File;

impl Vault for File {
    fn wrap(&self, _: &[u8]) -> Result<Option<Wrapped>, Unopened> {
        Ok(None)
    }

    fn unwrap(&self, _: &Wrapped) -> Result<Zeroizing<Vec<u8>>, Unopened> {
        Err("no key store".into())
    }
}

/// A device keeps its keys in its chip.
pub struct Chip;

impl Chip {
    fn turns(key: &[u8]) -> Vec<u8> {
        key.iter().map(|b| b ^ 0x5a).collect()
    }
}

impl Vault for Chip {
    fn wrap(&self, key: &[u8]) -> Result<Option<Wrapped>, Unopened> {
        Ok(Some(Wrapped { by: "chip".into(), key: Chip::turns(key) }))
    }

    fn unwrap(&self, wrapped: &Wrapped) -> Result<Zeroizing<Vec<u8>>, Unopened> {
        Ok(Zeroizing::new(Chip::turns(&wrapped.key)))
    }
}

/// Keeps the keys of the group owner, if the person confirms it.
#[derive(Clone, Default)]
pub struct Person(Arc<Mutex<(usize, Option<Unopened>)>>, Arc<AtomicBool>, pub Arc<Mutex<Vec<Vec<u8>>>>);

impl Person {
    /// Says this from now on instead of a yes.
    pub fn says(&self, no: Option<Unopened>) {
        self.0.lock().unwrap().1 = no;
    }

    /// Says this the next time, and yes after that.
    pub fn says_once(&self, no: Unopened) {
        self.says(Some(no));
        self.1.store(true, Ordering::SeqCst);
    }

    /// How often it was asked.
    pub fn asked(&self) -> usize {
        self.0.lock().unwrap().0
    }

    fn ask(&self) -> Result<(), Unopened> {
        let mut p = self.0.lock().unwrap();
        p.0 += 1;
        let no = if self.1.swap(false, Ordering::SeqCst) { p.1.take() } else { p.1.clone() };
        no.map_or(Ok(()), Err)
    }
}

impl Vault for Person {
    fn wrap(&self, key: &[u8]) -> Result<Option<Wrapped>, Unopened> {
        self.ask()?;
        self.2.lock().unwrap().push(key.to_vec());
        Ok(Some(Wrapped { by: "person".into(), key: key.to_vec() }))
    }

    fn unwrap(&self, wrapped: &Wrapped) -> Result<Zeroizing<Vec<u8>>, Unopened> {
        self.ask()?;
        Ok(Zeroizing::new(wrapped.key.clone()))
    }
}

/// Finds the copies of a group for the seed of a recovery key.
pub type Finds = Arc<dyn Fn(&[u8; 32]) -> Result<Vec<Found>, api::Error> + Send + Sync>;

/// What the device finds at the time it looks; its own copy alone when the test
/// says nothing.
struct Places(Arc<Mutex<Option<Finds>>>);

impl Copies for Places {
    fn find(&self, key: &[u8; 32], own: Option<Found>, lan: Option<&Lan>) -> Result<Vec<Found>, api::Error> {
        let finds = self.0.lock().unwrap().clone();
        finds.map_or_else(|| Own.find(key, own, lan), |f| f(key))
    }
}

/// The secret under a tag of a group.
type Slot = (String, Secret);

/// What is written on the YubiKey.
pub const SERIAL: u32 = 11_223_344;

/// The tag of a slot whose key was erased.
pub const ERASED: &str = "erased";

/// A YubiKey: the recovery keys on it by their tag, and its PIN.
#[derive(Clone, Default)]
pub struct Yubikey(pub Arc<Mutex<Vec<Slot>>>);

impl Yubikey {
    fn pin(c: &Card) -> Result<(), api::Error> {
        if c.pin == "right" { Ok(()) } else { Err(error::failed("card/pin", "The PIN is wrong.")) }
    }

    /// Where the key with this number lies.
    fn place(n: usize) -> yubikey::Place {
        yubikey::Place { serial: SERIAL, slot: yubikey::SLOTS.rev().nth(n).unwrap(), key: [0; 32] }
    }
}

/// What a test has of a device beside its engine.
#[derive(Clone, Default)]
pub struct Ways {
    pub events: Arc<Mutex<Vec<E>>>,
    pub lines: Arc<Mutex<Vec<String>>>,
    pub lan: Arc<Mutex<Option<Lan>>>,
    pub exchanges: Arc<Mutex<Vec<bool>>>,
    pub person: Person,
    pub card: Yubikey,
    /// Where it looks for the copies of a group.
    pub finds: Arc<Mutex<Option<Finds>>>,
    /// How often a group came to run, and whether it was new.
    pub runs: Arc<Mutex<Vec<bool>>>,
    /// True each time what others may do here was turned on, false when it was off
    /// again.
    pub allows: Arc<Mutex<Vec<bool>>>,
    /// By how much its clock is ahead, in milliseconds.
    pub ahead: Arc<AtomicU64>,
    /// The interfaces on networks that are none of the group's, and whether it
    /// is on no other.
    pub strange: Arc<Mutex<(Vec<String>, bool)>>,
    /// Its form, where it is no laptop.
    pub form: Arc<Mutex<Option<&'static str>>>,
    /// The service that wakes closed phones, where the test has one.
    pub push: Arc<Mutex<Option<Address>>>,
    /// Whether its app sends the requests to the servers, and it opens no socket.
    pub sends_requests: bool,
    /// Whether it has a chip for its keys.
    pub chip: bool,
    /// Whether the keys of a group owner lie in a file as well, and nobody is
    /// asked for them.
    pub all_in_files: bool,
    /// What makes and keeps its owner keys, if it can.
    pub owner_chip: Option<chip::FakeChip>,
}

impl Ways {
    fn vault(&self) -> Box<dyn Vault> {
        if self.chip { Box::new(Chip) } else { Box::new(File) }
    }
}

/// The program around the engine.
struct Around {
    dir: PathBuf,
    log: Log,
    ways: Ways,
}

fn start(disk: Disk, log: &Log, ways: &Ways) -> Result<Start, api::Error> {
    let since = Instant::now();
    let ahead = ways.ahead.clone();
    let clock = Arc::new(move || since.elapsed().as_millis() as u64 + 1 + ahead.load(Ordering::SeqCst));
    let start = Start::of(disk, Box::new(Gate { cgnat: false }), clock, log.clone())?;
    *ways.lan.lock().unwrap() = start.lan.clone();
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
        self.ways.exchanges.lock().unwrap().push(on);
        Some(on)
    }

    fn forget_group(&self, over: Option<Over>) -> Result<(), api::Error> {
        *self.ways.lan.lock().unwrap() = None;
        self.ways.allows.lock().unwrap().push(false);
        Disk::erase(&self.dir, over)
    }

    fn over(&self) -> Option<Over> {
        Disk::over(&self.dir)
    }

    fn home(&self) -> Result<Home, api::Error> {
        Ok(Home { dir: self.dir.clone(), vault: self.ways.vault() })
    }

    fn owner(&self) -> Result<Box<dyn Vault>, api::Error> {
        Ok(if self.ways.all_in_files { Box::new(File) } else { Box::new(self.ways.person.clone()) })
    }

    fn chip(&self) -> Result<Arc<dyn OwnerChip>, String> {
        let chip = self.ways.owner_chip.clone().ok_or("it has no chip for that")?;
        Ok(Arc::new(chip))
    }

    fn start(&self, disk: Disk) -> Result<Start, api::Error> {
        start(disk, &self.log, &self.ways)
    }

    fn runs(&self, new: bool) {
        self.ways.runs.lock().unwrap().push(new);
    }

    fn joined(&self) {
        self.ways.allows.lock().unwrap().push(true);
    }

    fn seal(&self, card: &Card, recovery: &Recovery) -> Result<yubikey::Place, api::Error> {
        Yubikey::pin(card)?;
        let mut keys = self.ways.card.0.lock().unwrap();
        keys.push((recovery.tag(), recovery.seed.clone()));
        Ok(Yubikey::place(keys.len() - 1))
    }

    fn unseal(&self, card: &Card, which: Which<'_>) -> Result<Key, api::Error> {
        Yubikey::pin(card)?;
        let keys = self.ways.card.0.lock().unwrap();
        let fits = |n: usize, tag: &str| {
            let slot = Yubikey::place(n).slot;
            tag != ERASED
                && which.tag.is_none_or(|t| t == tag)
                && which.not.iter().all(|t| t != tag)
                && which.slot.is_none_or(|s| s == slot)
        };
        let mut fit = keys.iter().enumerate().filter(|(n, (tag, _))| fits(*n, tag));
        match (fit.next(), fit.next()) {
            (Some((n, (_, seed))), None) => Ok(Key { seed: seed.clone(), place: Some(Yubikey::place(n)) }),
            _ => Err(error::failed("recovery/card", "This YubiKey holds no recovery key, or several.")),
        }
    }

    fn erase(&self, card: &Card, place: &yubikey::Place, is: &dyn Fn(&[u8; 32]) -> bool) -> Result<(), api::Error> {
        Yubikey::pin(card)?;
        let mut keys = self.ways.card.0.lock().unwrap();
        let n = (0..keys.len()).find(|n| Yubikey::place(*n) == *place).expect("the slot has a key");
        assert!(is(&keys[n].1), "another key lies there");
        keys[n].0 = ERASED.into();
        Ok(())
    }

    fn copies(&self) -> Box<dyn Copies> {
        Box::new(Places(self.ways.finds.clone()))
    }

    fn push_service(&self) -> Address {
        // Without one nobody is there: no test asks the project's.
        self.ways.push.lock().unwrap().clone().unwrap_or_else(|| Address::typed("127.0.0.1:1").unwrap())
    }

    fn sends_requests(&self) -> bool {
        self.ways.sends_requests
    }

    fn strange(&self) -> Vec<String> {
        self.ways.strange.lock().unwrap().0.clone()
    }

    fn reached(&self, lan: &Lan) -> Vec<SocketAddr> {
        if self.ways.strange.lock().unwrap().1 {
            return Vec::new();
        }
        vec![(Ipv4Addr::LOCALHOST, lan.open(0).unwrap()).into()]
    }
}

pub struct Device {
    pub engine: Arc<Cpb>,
    pub name: &'static str,
    pub dir: PathBuf,
    ways: Ways,
}

impl Deref for Device {
    type Target = Ways;

    fn deref(&self) -> &Ways {
        &self.ways
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        self.engine.close();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// How long a test waits for what has to come.
pub const LONG: Duration = Duration::from_secs(30);

impl Device {
    /// A device that is in no group.
    pub fn new(tag: &str, name: &'static str) -> Device {
        Device::with(tag, name, Ways::default())
    }

    /// The same, with a chip that keeps its keys.
    pub fn with_chip(tag: &str, name: &'static str) -> Device {
        Device::with(tag, name, Ways { chip: true, ..Ways::default() })
    }

    /// The same, on a watch: its app sends the requests to the servers.
    pub fn without_sockets(tag: &str, name: &'static str) -> Device {
        let d = Device::with(tag, name, Ways { sends_requests: true, ..Ways::default() });
        *d.strange.lock().unwrap() = (Vec::new(), true);
        d
    }

    /// The same, on a device that can keep every key in a file only.
    pub fn in_files(tag: &str, name: &'static str) -> Device {
        Device::with(tag, name, Ways { all_in_files: true, ..Ways::default() })
    }

    /// The same, with a chip that makes owner keys.
    pub fn with_owner_chip(tag: &str, name: &'static str) -> (Device, chip::FakeChip) {
        let chip = chip::FakeChip::default();
        (Device::with(tag, name, Ways { owner_chip: Some(chip.clone()), ..Ways::default() }), chip)
    }

    fn with(tag: &str, name: &'static str, ways: Ways) -> Device {
        let dir = std::env::temp_dir().join(format!("cbb-engine-{tag}-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let engine = Device::open(name, &dir, &ways);
        Device { engine, name, dir, ways }
    }

    /// The host of a group of its own.
    pub fn host(tag: &str) -> Device {
        Device::host_and_key(tag).0
    }

    /// The same, and the recovery key as its sheet has it.
    pub fn host_and_key(tag: &str) -> (Device, String) {
        let d = Device::new(tag, "Mac");
        let (process, state) =
            d.open_process(Kind::CreateGroup(CreateGroup { keys_in_file: true, ..Default::default() })).unwrap();
        let State::ShowRecovery(r) = state else { panic!("{state:?}") };
        d.answer(&process, 1, A::Saved(true)).unwrap();
        (d, r.text.join("\n"))
    }

    fn open(name: &str, dir: &Path, ways: &Ways) -> Arc<Cpb> {
        let (events, lines) = (ways.events.clone(), ways.lines.clone());
        let log: Log = Arc::new(move |l: &str| lines.lock().unwrap().push(l.to_owned()));
        let kept = Disk::open(dir, &*ways.vault()).unwrap().map(|d| start(d, &log, ways));
        let around = Around { dir: dir.to_owned(), log: log.clone(), ways: ways.clone() };
        let form = ways.form.lock().unwrap().unwrap_or("laptop");
        let setup = Setup {
            place: "inapp",
            name: name.into(),
            about: About { version: "0.7.0".into(), os: "macos".into(), form: form.into(), ..Default::default() },
            events: Arc::new(move |e: api::Event| events.lock().unwrap().extend(e.event)),
            log,
        };
        Arc::new(Cpb::open(setup, Box::new(around), kept))
    }

    /// Whether it uses the internet.
    pub fn away(&self) -> bool {
        match self.engine.call(Op::AwayStatus(api::AwayStatus {})).unwrap() {
            R::Away(a) => a.on,
            r => panic!("{r:?}"),
        }
    }

    /// Ends the engine and starts it from what is on the disk.
    pub fn restart(&mut self) {
        self.engine.close();
        self.engine = Device::open(self.name, &self.dir, &self.ways);
    }

    pub fn open_process(&self, kind: Kind) -> Result<(String, State), api::Error> {
        self.goes_on("", kind)
    }

    /// Opens a process in place of the process `replaces`.
    pub fn goes_on(&self, replaces: &str, kind: Kind) -> Result<(String, State), api::Error> {
        let open = api::ProcessOpen { kind: Some(kind), replaces: replaces.into() };
        let R::ProcessOpen(p) = self.engine.call(Op::ProcessOpen(open))? else { panic!() };
        Ok((p.process, p.state.unwrap().state.unwrap()))
    }

    /// Shows a code and digits of its own.
    pub fn shows(&self) -> (String, ShowCode) {
        let code = Some(join::Code::OwnCode(join::OwnCode::default()));
        let (process, state) = self.open_process(Kind::Join(Join { code, ..Default::default() })).unwrap();
        let State::ShowCode(c) = state else { panic!("{state:?}") };
        (process, c)
    }

    pub fn answer(&self, process: &str, version: u64, answer: A) -> Result<(), api::Error> {
        let a = api::ProcessAnswer { process: process.into(), version, answer: Some(answer) };
        self.engine.call(Op::ProcessAnswer(a)).map(drop)
    }

    /// Follows the process until `f` finds what it looks for.
    pub fn follow<T>(&self, process: &str, what: &str, mut f: impl FnMut(&State) -> Option<T>) -> (u64, T) {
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

    /// The question about a new device: its version and the name. It says
    /// where the device has its key, and what it is.
    pub fn asked(&self, process: &str) -> (u64, String) {
        let asks = |s: &State| if let State::Confirm(c) = s { Some(c.clone()) } else { None };
        let (version, c) = self.follow(process, "question", asks);
        assert_eq!((c.key(), c.kind()), (KeyLevel::KeyFiles, DeviceKind::Computer), "{c:?}");
        assert!(!c.agreed, "the person decides: {c:?}");
        (version, c.name)
    }

    pub fn done(&self, process: &str) -> api::process_state::Done {
        self.follow(process, "end", |s| if let State::Done(d) = s { Some(d.clone()) } else { None }).1
    }

    pub fn fails(&self, process: &str) -> String {
        let code = |s: &State| if let State::Failed(f) = s { f.error.as_ref().map(|e| e.code.clone()) } else { None };
        self.follow(process, "failure", code).1
    }

    pub fn close(&self, process: &str) {
        self.engine.call(Op::ProcessClose(api::ProcessClose { process: process.into() })).unwrap();
    }

    pub fn hello(&self) -> api::EngineHelloResult {
        self.engine.hello(&api::EngineHello::default())
    }

    pub fn files(&self) -> Vec<String> {
        let all = std::fs::read_dir(self.dir.join(FOLDER)).into_iter().flatten();
        all.map(|f| f.unwrap().file_name().into_string().unwrap()).collect()
    }

    /// The names of the devices it knows, itself among them, that are online.
    pub fn online(&self) -> Vec<String> {
        let Ok(R::DevicesList(l)) = self.engine.call(Op::DevicesList(api::DevicesList { offline: false })) else {
            return Vec::new();
        };
        let mut names: Vec<String> = l.devices.into_iter().map(|d| d.name).collect();
        names.sort();
        names
    }

    /// Where the devices it knows have their keys, and what they are.
    pub fn keys(&self) -> Vec<(KeyLevel, DeviceKind)> {
        let list = self.engine.call(Op::DevicesList(api::DevicesList { offline: true }));
        let Ok(R::DevicesList(l)) = list else { panic!("{list:?}") };
        l.devices.iter().map(|d| (d.key(), d.kind())).collect()
    }

    pub fn copy(&self, text: &str) {
        self.engine.call(Op::ClipSend(api::ClipSend { text: text.into(), secret: false })).unwrap();
    }

    /// How often this device found a copy of another one to be older than its
    /// own: their clocks agree to some milliseconds only.
    pub fn older(&self) -> usize {
        self.lines.lock().unwrap().iter().filter(|l| l.ends_with("is older than the one here")).count()
    }

    /// How many copies of others came.
    pub fn arrived(&self) -> usize {
        self.events.lock().unwrap().iter().filter(|e| matches!(e, E::ClipArrived(_))).count()
    }

    /// How often the copy `text` came.
    pub fn came(&self, text: &str) -> usize {
        self.events.lock().unwrap().iter().filter(|e| matches!(e, E::ClipArrived(c) if c.text == text)).count()
    }

    /// The new device `other` announced itself on the network.
    pub fn hears_of(&self, other: &Device) {
        let port = other.lan.lock().unwrap().as_ref().unwrap().port().unwrap();
        let lan = self.lan.lock().unwrap().clone().unwrap();
        lan.announced_new("new", &[(Ipv4Addr::LOCALHOST, port).into()]);
    }
}

pub fn until(what: &str, all: &[&Device], mut f: impl FnMut() -> bool) {
    let end = Instant::now() + LONG;
    while !f() {
        let lines: Vec<_> = all.iter().map(|d| (d.name, d.lines.lock().unwrap().clone())).collect();
        assert!(Instant::now() < end, "never: {what}\n{lines:#?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Whether the engine told how a process ended.
pub fn is_end(e: &E) -> bool {
    matches!(e, E::Process(s) if matches!(s.state, Some(State::Done(_) | State::Closed(_) | State::Failed(_))))
}

pub fn scanned(joiner: &str) -> Kind {
    Kind::AddDevice(AddDevice { joiner: joiner.into(), ..Default::default() })
}

/// The person says yes on the host, and both ends hear that it is done.
pub fn let_in((host, adds): (&Device, &str), (new, joins): (&Device, &str)) {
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
pub fn exchange(host: &Device, new: &Device, tag: &str) {
    let all = [host, new];
    until("they see each other", &all, || host.online() == ["Mac", new.name] && new.online() == ["Mac", new.name]);
    // What each is comes with the settings of the group, a moment after the list.
    let is = [(KeyLevel::KeyFiles, DeviceKind::Computer); 2];
    until("they know what each other is", &all, || all.iter().all(|d| d.keys() == is));
    let (from, to) = (format!("{tag} from the host"), format!("{tag} from the new device"));
    host.copy(&from);
    until("the copy of the host", &all, || new.came(&from) == 1);
    new.copy(&to);
    until("the copy of the new device", &all, || host.came(&to) == 1);
}
