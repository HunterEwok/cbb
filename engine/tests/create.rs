// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Making a group, as an app or the service sees it: the engine of a device
//! that is in none, its records in a folder. Nothing of the group stays
//! until the person kept its recovery key or went without.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cbb_api::v1::engine_hello_result::Role;
use cbb_api::v1::process_answer::{Answer as A, Card};
use cbb_api::v1::process_open::{CreateGroup, Kind};
use cbb_api::v1::process_state::{ShowRecovery, State};
use cbb_api::v1::{self as api, event::Event as E, request::Op, response::Result as R};
use cbb_core::bus::group::Recovery;
use cbb_core::bus::member::About;
use cbb_core::sheet::{self, yubikey};
use cbb_engine::cpb::disk::{Disk, FOLDER, Over, Unopened, Vault, Wrapped};
use cbb_engine::cpb::lan::Home as Gate;
use cbb_engine::cpb::{Cpb, Home, Place, Setup, Start};
use cbb_engine::whole::faults::{self, How};
use cbb_engine::{Answer, Engine, Log, error};
use zeroize::Zeroizing;

/// Keeps each key as it is, and counts how often one is asked back. It may be
/// off, have a person who says no, or not be there at all.
#[derive(Clone, Default)]
struct Chip(Arc<AtomicUsize>, Arc<AtomicBool>, Arc<AtomicBool>, Arc<AtomicBool>);

impl Vault for Chip {
    fn wrap(&self, key: &[u8]) -> Result<Option<Wrapped>, Unopened> {
        if self.1.load(Ordering::Relaxed) {
            return Err("the chip is off".into());
        }
        if self.2.load(Ordering::Relaxed) {
            return Err(Unopened::Declined);
        }
        if self.3.load(Ordering::Relaxed) {
            return Ok(None);
        }
        Ok(Some(Wrapped { by: "chip".into(), key: key.to_vec() }))
    }

    fn unwrap(&self, wrapped: &Wrapped) -> Result<Zeroizing<Vec<u8>>, Unopened> {
        self.0.fetch_add(1, Ordering::Relaxed);
        Ok(Zeroizing::new(wrapped.key.clone()))
    }
}

/// What a YubiKey does with the recovery key.
type Seals = Box<dyn FnMut(&Card, &Recovery) -> Result<(), api::Error> + Send>;

/// The program around the engine.
struct Around {
    dir: PathBuf,
    chip: Chip,
    /// What keeps the keys of the group owner.
    owner: Chip,
    log: Log,
    card: Arc<Mutex<Option<Seals>>>,
    /// How often a group came to run.
    runs: Arc<AtomicUsize>,
    /// Whether the owner of the device allowed keys in a file beforehand.
    in_file: Arc<AtomicBool>,
}

fn start(disk: Disk, log: &Log) -> Result<Start, api::Error> {
    Start::of(disk, Box::new(Gate { cgnat: false }), Arc::new(|| 1), log.clone())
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

    fn forget_group(&self, over: Option<Over>) -> Result<(), api::Error> {
        Disk::erase(&self.dir, over)
    }

    fn over(&self) -> Option<Over> {
        Disk::over(&self.dir)
    }

    fn home(&self) -> Result<Home, api::Error> {
        Ok(Home { dir: self.dir.clone(), vault: Box::new(self.chip.clone()) })
    }

    fn owner(&self) -> Result<Box<dyn Vault>, api::Error> {
        Ok(Box::new(self.owner.clone()))
    }

    fn keys_in_file(&self) -> bool {
        self.in_file.load(Ordering::Relaxed)
    }

    fn start(&self, disk: Disk) -> Result<Start, api::Error> {
        start(disk, &self.log)
    }

    fn runs(&self, _: bool) {
        self.runs.fetch_add(1, Ordering::Relaxed);
    }

    fn seal(&self, card: &Card, recovery: &Recovery) -> Result<yubikey::Place, api::Error> {
        let mut seals = self.card.lock().unwrap();
        seals.as_mut().ok_or_else(|| error::unavailable("a YubiKey"))?(card, recovery)?;
        Ok(PLACE)
    }
}

/// Where the YubiKey says that it keeps the recovery key.
const PLACE: yubikey::Place = yubikey::Place { serial: 11_223_344, slot: 0x95, key: [7; 32] };

struct Device {
    engine: Arc<Cpb>,
    dir: PathBuf,
    chip: Chip,
    owner: Chip,
    events: Arc<Mutex<Vec<E>>>,
    lines: Arc<Mutex<Vec<String>>>,
    card: Arc<Mutex<Option<Seals>>>,
    runs: Arc<AtomicUsize>,
    in_file: Arc<AtomicBool>,
}

impl Drop for Device {
    fn drop(&mut self) {
        faults::off();
        self.engine.close();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl Device {
    /// A device that is in no group.
    fn new(tag: &str) -> Device {
        let dir = std::env::temp_dir().join(format!("cbb-engine-create-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (chip, owner, events, lines, card, runs, in_file) = Default::default();
        let engine = Device::open(&dir, (&chip, &owner), &events, &lines, &card, (&runs, &in_file));
        Device { engine, dir, chip, owner, events, lines, card, runs, in_file }
    }

    fn open(
        dir: &Path,
        (chip, owner): (&Chip, &Chip),
        events: &Arc<Mutex<Vec<E>>>,
        lines: &Arc<Mutex<Vec<String>>>,
        card: &Arc<Mutex<Option<Seals>>>,
        (runs, in_file): (&Arc<AtomicUsize>, &Arc<AtomicBool>),
    ) -> Arc<Cpb> {
        let (events, lines) = (events.clone(), lines.clone());
        let log: Log = Arc::new(move |l: &str| lines.lock().unwrap().push(l.to_owned()));
        let kept = Disk::open(dir, chip).unwrap().map(|d| start(d, &log));
        let around = Around {
            dir: dir.to_owned(),
            chip: chip.clone(),
            owner: owner.clone(),
            log: log.clone(),
            card: card.clone(),
            runs: runs.clone(),
            in_file: in_file.clone(),
        };
        let setup = Setup {
            place: "inapp",
            name: "Mac".into(),
            about: About { version: "0.7.0".into(), os: "macos".into(), ..Default::default() },
            events: Arc::new(move |e: api::Event| events.lock().unwrap().extend(e.event)),
            log,
        };
        Arc::new(Cpb::open(setup, Box::new(around), kept))
    }

    /// Ends the engine and starts it from what is on the disk.
    fn restart(&mut self) {
        self.engine.close();
        faults::off();
        let (vaults, place) = ((&self.chip, &self.owner), (&self.runs, &self.in_file));
        self.engine = Device::open(&self.dir, vaults, &self.events, &self.lines, &self.card, place);
    }

    fn create(&self) -> Result<(String, ShowRecovery), api::Error> {
        self.create_with(false)
    }

    /// `keys_in_file`: the person agreed to that.
    fn create_with(&self, keys_in_file: bool) -> Result<(String, ShowRecovery), api::Error> {
        let kind = Some(Kind::CreateGroup(CreateGroup { name: "Mac".into(), keys_in_file, ..Default::default() }));
        let R::ProcessOpen(p) = self.engine.call(Op::ProcessOpen(api::ProcessOpen { kind, ..Default::default() }))?
        else {
            panic!()
        };
        let state = p.state.unwrap();
        assert_eq!((&state.process, state.version), (&p.process, 1));
        let Some(State::ShowRecovery(r)) = state.state else { panic!("{state:?}") };
        Ok((p.process, r))
    }

    fn answer(&self, process: &str, answer: A) -> Result<(), api::Error> {
        let a = api::ProcessAnswer { process: process.into(), answer: Some(answer), ..Default::default() };
        self.engine.call(Op::ProcessAnswer(a)).map(drop)
    }

    fn next(&self, process: &str, version: u64, wait: Duration) -> Result<(u64, State), api::Error> {
        let timeout_ms = wait.as_millis().try_into().unwrap();
        let n = api::ProcessNext { process: process.into(), version, timeout_ms };
        let R::ProcessState(s) = self.engine.call(Op::ProcessNext(n))? else { panic!() };
        Ok((s.version, s.state.unwrap()))
    }

    fn close(&self, process: &str) -> Result<(), api::Error> {
        self.engine.call(Op::ProcessClose(api::ProcessClose { process: process.into() })).map(drop)
    }

    fn in_group(&self) -> bool {
        self.engine.hello(&api::EngineHello::default()).in_group
    }

    fn files(&self) -> Vec<String> {
        let all = std::fs::read_dir(self.dir.join(FOLDER)).into_iter().flatten();
        all.map(|f| f.unwrap().file_name().into_string().unwrap()).collect()
    }

    fn notices(&self) -> Vec<String> {
        let R::GroupNotices(n) = self.engine.call(Op::GroupNotices(api::GroupNotices {})).unwrap() else { panic!() };
        n.notices.into_iter().map(|n| n.kind).collect()
    }

    /// The device hosts a group of its own; where its key is comes back.
    fn hosts(&self) -> api::KeyLevel {
        let hello = self.engine.hello(&api::EngineHello::default());
        assert!(hello.in_group);
        assert_eq!(hello.role(), Role::Root, "{:?}", self.lines);
        let R::DevicesList(l) = self.engine.call(Op::DevicesList(api::DevicesList { offline: true })).unwrap() else {
            panic!()
        };
        let [me] = l.devices.as_slice() else { panic!("{l:?}") };
        assert!(me.self_ && me.root && me.name == "Mac", "{me:?}");
        me.key()
    }
}

fn seed(shown: &ShowRecovery) -> sheet::Secret {
    let text = sheet::read(&shown.text.join("\n")).unwrap();
    let qr = sheet::read(&shown.qr).unwrap();
    assert_eq!(text.secret.as_slice(), qr.secret.as_slice());
    text.secret
}

#[test]
fn a_group_stays_once_its_recovery_key_is_kept() {
    let mut d = Device::new("kept");
    let (process, shown) = d.create().unwrap();
    assert_eq!(shown.text.len(), sheet::LINES);
    let seed = seed(&shown);
    assert!(!d.in_group(), "not before the person has the key");
    assert_eq!(d.next(&process, 0, Duration::ZERO).unwrap(), (1, State::ShowRecovery(shown)));

    d.answer(&process, A::Saved(true)).unwrap();
    d.hosts();
    let (version, State::Done(end)) = d.next(&process, 1, Duration::ZERO).unwrap() else { panic!("it did not end") };
    assert_eq!((version, end.device.unwrap().name), (2, "Mac".into()));
    assert!(!end.group.is_empty());
    assert_eq!(d.runs.load(Ordering::Relaxed), 1);
    assert_eq!(d.answer(&process, A::Saved(true)).unwrap_err().code, "process/unknown");
    d.close(&process).unwrap();
    assert_eq!(d.close(&process).unwrap_err().code, "process/unknown");
    assert_eq!(d.create().unwrap_err().code, "group/already");
    assert_eq!(d.notices(), Vec::<String>::new());

    let asked = d.chip.0.load(Ordering::Relaxed);
    d.restart();
    d.hosts();
    assert_eq!(d.chip.0.load(Ordering::Relaxed), asked + 1);
    assert_eq!(d.owner.0.load(Ordering::Relaxed), 0, "the keys of the owner stay closed");
    assert_eq!(d.notices(), Vec::<String>::new());

    for file in d.files() {
        let bytes = std::fs::read(d.dir.join(FOLDER).join(&file)).unwrap();
        assert!(!bytes.windows(32).any(|w| w == seed.as_slice()), "{file} has the recovery key");
    }
    let text = format!("{:?}{:?}", d.events.lock().unwrap(), d.lines.lock().unwrap());
    let line = sheet::text(&seed);
    assert!(!text.contains(line.lines().next().unwrap()) && !text.contains("ShowRecovery"), "{text}");
    let ends = d.events.lock().unwrap().iter().filter(|e| matches!(e, E::Process(_))).count();
    assert_eq!(ends, 1, "everybody hears that it ended");
}

#[test]
fn keys_lie_in_a_file_only_if_the_person_agrees() {
    let mut d = Device::new("in-a-file");
    let hardware = |d: &Device, there: bool| [&d.chip, &d.owner].map(|c| c.3.store(!there, Ordering::Relaxed));
    hardware(&d, false);
    let e = d.create().unwrap_err();
    assert_eq!((e.code.as_str(), e.kind()), ("group/keys_in_file", api::error::Kind::Refused), "{e:?}");
    assert!(d.files().is_empty() && !d.in_group(), "nothing is on the disk before the person agreed");

    let (process, _) = d.create_with(true).unwrap();
    d.answer(&process, A::Saved(true)).unwrap();
    assert_eq!(d.hosts(), api::KeyLevel::KeyFiles);
    d.restart();
    assert_eq!(d.hosts(), api::KeyLevel::KeyFiles);

    // The owner of a container said so before anybody asked.
    let d = Device::new("allowed");
    hardware(&d, false);
    d.in_file.store(true, Ordering::Relaxed);
    let (process, _) = d.create().unwrap();
    d.answer(&process, A::Saved(true)).unwrap();
    assert_eq!(d.hosts(), api::KeyLevel::KeyFiles);

    // Who agreed has the hardware all the same, where there is any.
    let d = Device::new("agreed");
    let (process, _) = d.create_with(true).unwrap();
    d.answer(&process, A::Saved(true)).unwrap();
    assert_eq!(d.hosts(), api::KeyLevel::KeyHardware);
}

#[test]
fn a_group_nobody_kept_the_key_of_is_gone() {
    let mut d = Device::new("closed");
    let (first, _) = d.create().unwrap();
    for no in [A::Saved(false), A::Skip(false), A::Confirm(true)] {
        assert_eq!(d.answer(&first, no).unwrap_err().code, "process/answer");
    }
    assert_eq!(d.answer("another", A::Saved(true)).unwrap_err().code, "process/unknown");
    d.close(&first).unwrap();
    assert_eq!(d.files(), ["lock"]);
    assert_eq!(d.answer(&first, A::Saved(true)).unwrap_err().code, "process/unknown");

    // A person who comes back to the screen begins anew.
    let (second, one) = d.create().unwrap();
    let (third, other) = d.create().unwrap();
    assert_ne!(seed(&one).as_slice(), seed(&other).as_slice());
    let ended = d.next(&second, 0, Duration::ZERO).unwrap().1;
    assert!(matches!(&ended, State::Closed(c) if c.reason == "replaced"), "{ended:?}");
    assert_eq!(d.answer(&second, A::Saved(true)).unwrap_err().code, "process/unknown");
    assert!(d.next(&third, 0, Duration::ZERO).is_ok());

    d.restart();
    assert!(!d.in_group());
    assert_eq!(d.files(), ["lock"]);
    assert_eq!(d.runs.load(Ordering::Relaxed), 0);
}

#[test]
fn who_goes_without_the_key_is_told_so() {
    let mut d = Device::new("skipped");
    let (process, _) = d.create().unwrap();
    d.answer(&process, A::Skip(true)).unwrap();
    d.hosts();
    assert_eq!(d.notices(), ["recovery_not_saved"]);
    d.restart();
    assert_eq!(d.notices(), ["recovery_not_saved"]);
    let dismiss = |id: &str| d.engine.call(Op::GroupDismiss(api::GroupDismiss { id: id.into() }));
    let R::GroupNotices(n) = d.engine.call(Op::GroupNotices(api::GroupNotices {})).unwrap() else { panic!() };
    dismiss(&n.notices[0].id).unwrap();
    assert_eq!(d.notices(), Vec::<String>::new());
}

#[test]
fn a_yubikey_keeps_the_key_or_the_person_tries_again() {
    let d = Device::new("card");
    let (process, shown) = d.create().unwrap();
    let card = |pin: &str| A::Card(Card { pin: pin.into(), ..Default::default() });
    assert_eq!(d.answer(&process, card("1")).unwrap_err().code, "engine/unavailable");

    let secret = seed(&shown);
    let (engine, id) = (d.engine.clone(), process.clone());
    *d.card.lock().unwrap() = Some(Box::new(move |c, r| {
        assert_eq!(r.seed.as_slice(), secret.as_slice());
        // Meanwhile whoever follows the process sees that it waits for a touch,
        // and no second answer comes in between.
        let n = api::ProcessNext { process: id.clone(), ..Default::default() };
        let R::ProcessState(s) = engine.call(Op::ProcessNext(n)).unwrap() else { panic!() };
        assert!(matches!(s.state, Some(State::TouchCard(_))), "{s:?}");
        let again = api::ProcessAnswer { process: id.clone(), answer: Some(A::Saved(true)), ..Default::default() };
        assert_eq!(engine.call(Op::ProcessAnswer(again)).unwrap_err().code, "process/busy");
        // Another group waits until this one is made or not.
        let other = api::ProcessOpen { kind: Some(Kind::CreateGroup(CreateGroup::default())), ..Default::default() };
        assert_eq!(engine.call(Op::ProcessOpen(other)).unwrap_err().code, "process/busy");
        if c.pin == "right" { Ok(()) } else { Err(error::failed("card/pin", "The PIN is wrong.")) }
    }));
    let e = d.answer(&process, card("wrong")).unwrap_err();
    assert_eq!(e.code, "card/pin");
    assert!(!d.in_group());
    let (version, state) = d.next(&process, 1, Duration::ZERO).unwrap();
    assert_eq!((version, state), (5, State::ShowRecovery(shown)), "the sheet is there still");
    d.answer(&process, card("right")).unwrap();
    d.hosts();
    assert_eq!(d.notices(), Vec::<String>::new());
}

#[test]
fn a_process_closed_while_the_yubikey_works_leaves_no_group() {
    let d = Device::new("card-closed");
    let (process, _) = d.create().unwrap();
    let (engine, id) = (d.engine.clone(), process.clone());
    *d.card.lock().unwrap() =
        Some(Box::new(move |_, _| engine.call(Op::ProcessClose(api::ProcessClose { process: id.clone() })).map(drop)));
    let e = d.answer(&process, A::Card(Card::default())).unwrap_err();
    assert_eq!(e.code, "process/unknown", "{}", e.details);
    assert!(!d.in_group());
    assert_eq!(d.files(), ["lock"]);
}

#[test]
fn a_follower_hears_the_end_at_once() {
    let d = Device::new("follow");
    let (process, _) = d.create().unwrap();
    std::thread::scope(|s| {
        let follows = s.spawn(|| d.next(&process, 1, Duration::from_secs(60)).unwrap().1);
        d.answer(&process, A::Saved(true)).unwrap();
        assert!(matches!(follows.join().unwrap(), State::Done(_)));
    });
}

/// The power goes, or the disk refuses, at a step of what the making of a
/// group and the person's answer write: either the answer came through and
/// the group is there, or there is none and the device makes another.
#[test]
fn a_cut_at_any_step_leaves_a_group_or_none() {
    let mut d = Device::new("cut");
    for how in [How::Dies, How::Fails] {
        let (mut made, mut none) = (0, 0);
        // Not at every byte: a file cut anywhere is cut.
        for step in (0..).step_by(1499) {
            faults::at(step, how);
            let answered = d.create().and_then(|(process, _)| d.answer(&process, A::Saved(true)));
            // One that died removes nothing at its end.
            d.engine.close();
            let never = faults::off();
            d.restart();
            assert_eq!(d.in_group(), answered.is_ok(), "step {step} ({how:?}): {answered:?}");
            if answered.is_ok() {
                d.hosts();
                made += 1;
                d.engine.close();
                Disk::erase(&d.dir, None).unwrap();
                d.restart();
            } else {
                assert_eq!(d.files(), ["lock"], "step {step} ({how:?})");
                none += 1;
            }
            if never {
                break;
            }
        }
        assert!(none > 10 && made > 0, "{how:?}: {none} cut, {made} made");
    }
}

/// The disk is full at the person's answer: they answer once more.
#[test]
fn an_answer_the_disk_refused_may_come_again() {
    let d = Device::new("full");
    let (process, shown) = d.create().unwrap();
    for step in [0, 14_000] {
        faults::at(step, How::Fails);
        let e = d.answer(&process, A::Saved(true)).unwrap_err();
        assert!(!faults::off());
        assert_eq!(e.code, "records/files");
        assert_ne!(e.details, "");
        assert!(!d.in_group());
        assert_eq!(d.next(&process, 0, Duration::ZERO).unwrap().1, State::ShowRecovery(shown.clone()));
    }
    d.answer(&process, A::Saved(true)).unwrap();
    d.hosts();
}

#[test]
fn a_group_whose_keys_nothing_keeps_is_not_made() {
    let d = Device::new("broken");
    for chip in [&d.chip, &d.owner] {
        chip.1.store(true, Ordering::Relaxed);
        let e = d.create().unwrap_err();
        assert_eq!((e.code.as_str(), e.details.as_str()), ("records/key", "the chip is off"));
        assert!(d.files().iter().all(|f| f == "lock"), "no record stays: {:?}", d.files());
        chip.1.store(false, Ordering::Relaxed);
    }
    d.owner.2.store(true, Ordering::Relaxed);
    assert_eq!(d.create().unwrap_err().code, "owner/declined");
    assert_eq!(d.files(), ["lock"]);
    d.owner.2.store(false, Ordering::Relaxed);
    d.create().unwrap();
}
