// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The phone's engine through the engine's functions, as an app opens and
//! asks it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicI32, AtomicU8, AtomicUsize, Ordering};
use std::time::Duration;

use cbb_api::v1::{self as api, request::Op, response::Result as R};
use cbb_core::bus::group::Recovery;
use cbb_core::bus::memory::Room;
use cbb_core::sheet::yubikey::Which;
use cbb_engine::cpb::disk::{Disk, KeyStore};
use cbb_member::piv::recovery::{self, fake::Yubi};
use prost::Message;

use crate::engine::{Engine, Host};

mod chip;

fn response(b: &[u8]) -> R {
    api::Response::decode(b).unwrap().result.unwrap()
}

fn dir(tag: &str) -> String {
    let d = std::env::temp_dir().join(format!("cbb-ffi-engine-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d.to_string_lossy().into_owned()
}

fn config(dir: &str) -> api::EngineConfig {
    api::EngineConfig {
        dir: dir.into(),
        name: "iPhone".into(),
        os: "ios".into(),
        version: "0.7.0".into(),
        folder_key: vec![0x5f; 32],
        host: vec!["recovery.card".into(), "presence".into(), "push".into(), "attest".into()],
        ..Default::default()
    }
}

/// How long a test waits for the engine, which Miri runs far more slowly.
const PATIENCE: Duration = Duration::from_secs(if cfg!(miri) { 3600 } else { 60 });

struct Calls {
    e: Engine,
    id: u64,
}

impl Calls {
    fn open(cfg: api::EngineConfig) -> Calls {
        let (e, a) = Engine::open(&cfg.encode_to_vec(), Host::default());
        assert!(matches!(response(&a), R::Done(_)));
        Calls { e: e.unwrap(), id: 0 }
    }

    fn call(&mut self, op: Op) -> Result<R, api::Error> {
        self.id += 1;
        let req = api::Request { api: cbb_engine::API, id: self.id, op: Some(op), ..Default::default() };
        let r = api::Response::decode(self.e.call(&req.encode_to_vec()).as_slice()).unwrap();
        assert_eq!(r.id, self.id);
        match r.result.unwrap() {
            R::Error(e) => Err(e),
            r => Ok(r),
        }
    }

    fn ok(&mut self, op: Op) -> R {
        self.call(op).unwrap_or_else(|e| panic!("{e:?}"))
    }

    fn code(&mut self, op: Op) -> String {
        self.call(op).unwrap_err().code
    }

    fn hello(&mut self) -> api::EngineHelloResult {
        match self.ok(Op::EngineHello(Default::default())) {
            R::EngineHello(h) => h,
            r => panic!("{r:?}"),
        }
    }

    fn done(self) {}
}

/// The engine's threads call the [`Phone`] of a test, so they end before it
/// goes, also when the test fails.
impl Drop for Calls {
    fn drop(&mut self) {
        self.e.close();
    }
}

fn process(kind: api::process_open::Kind) -> Op {
    Op::ProcessOpen(api::ProcessOpen { kind: Some(kind), ..Default::default() })
}

#[test]
fn an_app_in_no_group_hears_what_cbb_cannot_do_yet() {
    use api::process_open::Kind as K;
    let d = dir("none");
    let mut c = Calls::open(config(&d));
    let h = c.hello();
    assert_eq!((h.core.as_str(), h.place.as_str(), h.version.as_str(), h.in_group), ("cpb", "inapp", "0.7.0", false));
    // What the app provides and nothing here takes is not listed.
    assert_eq!(h.capabilities, ["qr.read", "media.send", "recovery.card", "presence"]);
    assert_eq!(c.code(Op::ClipSend(api::ClipSend { text: "x".into(), secret: false })), "group/none");
    assert_eq!(c.code(Op::HostAttestStatus(Default::default())), "group/none");
    // Nobody could wake it: the token stays in the phone.
    let token = api::host_push::Token::Google("its token".into());
    assert!(matches!(c.ok(Op::HostPush(api::HostPush { token: Some(token) })), R::Done(_)));
    // This app keeps no key of a group owner.
    assert_eq!(c.code(process(K::CreateGroup(Default::default()))), "records/key");
    let invite = api::process_open::join::Code::Invite("x".into());
    let join = K::Join(api::process_open::Join { code: Some(invite), ..Default::default() });
    let e = c.call(process(join)).unwrap_err();
    assert_eq!((e.code.as_str(), e.message.as_str()), ("join/not_invite", "This is not an invitation of CBB."));
    // To take a group over it asks for the recovery key first.
    let R::ProcessOpen(o) = c.ok(process(K::ChangeRoot(Default::default()))) else { panic!("no process") };
    let asks = o.state.and_then(|s| s.state);
    assert!(matches!(asks, Some(api::process_state::State::NeedKey(_))), "{asks:?}");
    c.e.close();
    assert_eq!(c.code(Op::EngineStatus(Default::default())), "engine/closed");
    let _ = std::fs::remove_dir_all(&d);
}

/// The app's part of the keys of a group owner: it turns the bytes round
/// under its key. What it answers instead, how often it opened, and the last
/// key it got.
#[derive(Default)]
struct Phone {
    says: AtomicI32,
    opened: AtomicUsize,
    key: Mutex<Vec<u8>>,
    /// How many keys its hardware made. It has the last one alone, whose
    /// number goes before what it sealed.
    made: AtomicU8,
    sealed: Mutex<Vec<u8>>,
    /// The YubiKey at the phone; None when it left.
    card: Mutex<Option<Yubi>>,
    chip: chip::Fake,
}

/// The app opens other bytes than it sealed.
const WRONG: i32 = 100;
/// The app gives the key back as it came.
const UNSEALED: i32 = 101;

impl Phone {
    fn host(&self) -> Host {
        Host {
            ctx: core::ptr::from_ref(self).cast_mut().cast(),
            owner: Some(owner),
            transmit: Some(transmit),
            ..Default::default()
        }
    }

    fn open(&self, cfg: &api::EngineConfig) -> Calls {
        let (e, a) = Engine::open(&cfg.encode_to_vec(), self.host());
        assert!(matches!(response(&a), R::Done(_)));
        Calls { e: e.unwrap(), id: 0 }
    }
}

unsafe extern "C" fn owner(
    ctx: *mut core::ffi::c_void,
    open: i32,
    bytes: *const u8,
    len: usize,
    out: *mut u8,
    out_len: *mut usize,
) -> i32 {
    // SAFETY: ctx is the Phone of the test, which outlives its engine.
    let phone = unsafe { &*ctx.cast::<Phone>() };
    // SAFETY: the engine gives len readable bytes, and room for 512.
    let (bytes, out) = unsafe { (core::slice::from_raw_parts(bytes, len), core::slice::from_raw_parts_mut(out, 512)) };
    let says = phone.says.load(Ordering::Relaxed);
    if ![0, WRONG, UNSEALED].contains(&says) {
        return says;
    }
    let mut answer: Vec<u8> = bytes.iter().map(|b| b ^ 0x55).collect();
    if open == 1 {
        phone.opened.fetch_add(1, Ordering::Relaxed);
        if bytes[0] != phone.made.load(Ordering::Relaxed) {
            return 2;
        }
        answer.remove(0);
    } else {
        *phone.key.lock().unwrap() = bytes.to_vec();
        answer.insert(0, phone.made.fetch_add(1, Ordering::Relaxed) + 1);
        *phone.sealed.lock().unwrap() = answer.clone();
    }
    match says {
        WRONG if open == 1 => answer[0] ^= 1,
        UNSEALED => answer = bytes.to_vec(),
        _ => {}
    }
    out[..answer.len()].copy_from_slice(&answer);
    // SAFETY: out_len is the engine's.
    unsafe { *out_len = answer.len() };
    0
}

fn create(c: &mut Calls) -> Result<(String, api::process_state::ShowRecovery), api::Error> {
    let R::ProcessOpen(p) = c.call(process(api::process_open::Kind::CreateGroup(Default::default())))? else {
        panic!()
    };
    match p.state.unwrap().state.unwrap() {
        api::process_state::State::ShowRecovery(r) => Ok((p.process, r)),
        s => panic!("{s:?}"),
    }
}

fn answer(process: &str, answer: api::process_answer::Answer) -> Op {
    Op::ProcessAnswer(api::ProcessAnswer { process: process.into(), answer: Some(answer), ..Default::default() })
}

/// The app answers `says` for its part of the owner's key, and there is no group.
fn refused(tag: &str, answers: &[(i32, &str, &str)]) {
    let d = dir(tag);
    let phone = Phone::default();
    // It opens no port on the machine of the test.
    let cfg = api::EngineConfig { no_mdns: true, ..config(&d) };
    let mut c = phone.open(&cfg);
    assert!(c.hello().capabilities.iter().any(|c| c == "group.create"));
    for &(says, code, why) in answers {
        phone.says.store(says, Ordering::Relaxed);
        let e = create(&mut c).unwrap_err();
        assert_eq!(e.code, code);
        assert!(e.details.contains(why), "{e:?}");
        assert!(!c.hello().in_group);
    }
    c.done();
    let _ = std::fs::remove_dir_all(&d);
}

/// The apps call from threads of their system, and those of Swift's tasks have
/// half a megabyte of stack, which the keys of a group alone take.
#[test]
fn a_thread_with_little_stack_makes_a_group() {
    let d = dir("stack");
    let cfg = api::EngineConfig { no_mdns: true, ..config(&d) };
    let makes = || {
        let phone = Phone::default();
        let mut c = phone.open(&cfg);
        let (process, _) = create(&mut c).unwrap();
        c.ok(answer(&process, api::process_answer::Answer::Saved(true)));
        assert!(c.hello().in_group);
        c.done();
    };
    let little = std::thread::Builder::new().stack_size(256 * 1024);
    std::thread::scope(|s| little.spawn_scoped(s, makes).unwrap().join().unwrap());
    let _ = std::fs::remove_dir_all(&d);
}

/// The person says no, the key is gone, or the app fails.
#[test]
fn an_app_that_does_not_seal_the_key_makes_no_group() {
    let app = (3, "records/key", "the app answered 3");
    refused("refused", &[(1, "owner/declined", ""), (2, "records/key_lost", ""), app]);
}

/// What the app sealed does not open as it was, or it seals nothing.
#[test]
fn an_app_that_seals_the_key_wrongly_makes_no_group() {
    let wrong = (WRONG, "records/key", "does not open again as it was");
    refused("wrong", &[wrong, (UNSEALED, "records/key", "the app did not seal the key")]);
}

#[test]
fn an_app_makes_a_group_that_stays_once_its_key_is_kept() {
    use api::process_answer::Answer as A;
    let d = dir("create");
    let phone = Phone::default();
    let cfg = api::EngineConfig { no_mdns: true, ..config(&d) };
    let mut c = phone.open(&cfg);
    // The app goes away while the key shows: there is no group.
    create(&mut c).unwrap();
    assert!(!c.hello().in_group);
    c.done();
    let mut c = phone.open(&cfg);
    assert!(!c.hello().in_group);

    let (process, sheet) = create(&mut c).unwrap();
    assert_eq!((sheet.text.len(), sheet.qr.starts_with("CBBR")), (4, true), "{sheet:?}");
    // The QR code's rows, for an app that draws none itself: a square.
    let rows = &sheet.modules;
    assert!(rows.len() > 20 && rows.iter().all(|r| r.len() == rows.len()), "{rows:?}");
    c.ok(answer(&process, A::Saved(true)));
    // The answer given twice: the making is over.
    assert_eq!(c.call(answer(&process, A::Saved(true))).unwrap_err().code, "process/unknown");
    c.ok(Op::ProcessClose(api::ProcessClose { process }));
    let hello = c.hello();
    assert!(hello.in_group);
    let R::DevicesList(l) = c.ok(Op::DevicesList(Default::default())) else { panic!() };
    assert_eq!(l.devices.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["iPhone"]);
    c.done();
    let opened = phone.opened.load(Ordering::Relaxed);
    let mut c = phone.open(&cfg);
    assert!(c.hello().in_group);
    assert_eq!(phone.opened.load(Ordering::Relaxed), opened, "nobody is asked at a start");
    // Another group is refused before the app is asked for a key: the one of
    // this group still opens.
    assert_eq!(create(&mut c).unwrap_err().code, "group/already");
    let (sealed, mut out, mut len) = (phone.sealed.lock().unwrap().clone(), [0; 512], 0);
    let ctx = core::ptr::from_ref(&phone).cast_mut().cast();
    // SAFETY: as the engine calls it.
    let did = unsafe { owner(ctx, 1, sealed.as_ptr(), sealed.len(), out.as_mut_ptr(), &mut len) };
    assert_eq!((did, &out[..len]), (0, phone.key.lock().unwrap().as_slice()));
    // The key that the app sealed lies nowhere.
    let key = phone.key.lock().unwrap().clone();
    assert_eq!(key.len(), 32);
    for f in std::fs::read_dir(Path::new(&d).join("bus")).unwrap() {
        let bytes = std::fs::read(f.unwrap().path()).unwrap();
        assert!(!bytes.windows(32).any(|w| w == key.as_slice()));
    }
    c.done();
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_yubikey_that_left_leaves_the_recovery_key_on_the_screen() {
    use api::process_answer::{Answer as A, Card};
    let d = dir("sealed");
    let phone = Phone::default();
    let cfg = api::EngineConfig { no_mdns: true, ..config(&d) };
    let mut c = phone.open(&cfg);
    let (process, shown) = create(&mut c).unwrap();
    let e = c.call(answer(&process, A::Card(Card { pin: "123456".into(), ..Default::default() }))).unwrap_err();
    assert_eq!(e.code, "recovery/card");
    assert!(format!("{e:?}").contains("left the phone"), "{e:?}");
    assert!(!c.hello().in_group);
    let R::ProcessState(s) = c.ok(Op::ProcessNext(api::ProcessNext { process: process.clone(), ..Default::default() }))
    else {
        panic!()
    };
    assert_eq!(s.state, Some(api::process_state::State::ShowRecovery(shown)));
    c.ok(answer(&process, A::Saved(true)));
    assert!(c.hello().in_group);
    c.done();
    let _ = std::fs::remove_dir_all(&d);
}

/// A phone and a computer give the YubiKey the same name of the group, so that
/// each opens the recovery key which the other put there.
#[test]
fn a_computer_opens_the_yubikey_a_phone_sealed_and_a_phone_a_computers() {
    use super::Place as _;
    use api::process_answer::{Answer as A, Card};
    const PIN: &str = "123456";
    let d = dir("yubikey");
    let phone = Phone::default();
    *phone.card.lock().unwrap() = Some(Yubi::new([5, 7, 2]));
    let mut c = phone.open(&api::EngineConfig { no_mdns: true, ..config(&d) });
    let (process, shown) = create(&mut c).unwrap();
    let sheet = cbb_core::sheet::read(&shown.qr).unwrap();
    c.ok(answer(&process, A::Card(Card { pin: PIN.into(), ..Default::default() })));
    assert!(c.hello().in_group);
    let recovery = Recovery { seed: sheet.secret, mark: sheet.group.unwrap(), place: None };
    let tag = recovery.tag();
    let of = |tag| Which { tag, ..Default::default() };
    let opened = recovery::open(&mut Reader(&phone.card), PIN, of(Some(&tag))).unwrap();
    assert_eq!(*opened.secret, **recovery.seed);

    *phone.card.lock().unwrap() = Some(Yubi::new([5, 7, 2]));
    let mut never = |_: u8| panic!("the factory management key needs nobody to type it");
    recovery::seal(&mut Reader(&phone.card), PIN, &recovery.seed, &recovery.tag(), &mut never).unwrap();
    let group = cbb_core::bytes::hex(&recovery.mark);
    let open = api::host_card::Op::Open(api::host_card::Open { pin: PIN.into() });
    let R::HostCard(o) = c.ok(Op::HostCard(api::HostCard { group, op: Some(open), ..Default::default() })) else {
        panic!()
    };
    assert_eq!(o.secret, **recovery.seed);
    c.done();

    // For a move: a device of the group names it, one in no group cannot.
    let app = super::App::new(&config(&d), phone.host(), None, d.clone().into(), Default::default(), None).unwrap();
    let card = Card { pin: PIN.into(), ..Default::default() };
    for tag in [Some(tag.as_str()), None] {
        let key = app.unseal(&card, of(tag)).unwrap();
        assert_eq!(key.seed, recovery.seed);
        assert_eq!(key.place.map(|p| p.slot), Some(0x95), "the phone says where it lies");
    }
    let place = app.unseal(&card, of(Some(&tag))).unwrap().place.unwrap();
    let is = |secret: &[u8; 32]| *secret == **recovery.seed;
    let elsewhere = cbb_core::sheet::yubikey::Place { serial: place.serial + 1, ..place };
    for refused in [app.erase(&card, &elsewhere, &is), app.erase(&card, &place, &|_| false)] {
        assert_eq!(refused.err().unwrap().code, "recovery/card");
        app.unseal(&card, of(Some(&tag))).unwrap();
    }
    phone.card.lock().unwrap().as_mut().unwrap().lets_erase(place.slot);
    app.erase(&card, &place, &is).unwrap();
    let Err(gone) = app.unseal(&card, of(Some(&tag))) else { panic!("the recovery key is erased") };
    assert_eq!(gone.code, "recovery/card");
    let Err(other) = app.unseal(&card, of(Some("0123456789abcdef"))) else { panic!() };
    assert_eq!(other.code, "recovery/card");
    drop(app);
    let _ = std::fs::remove_dir_all(&d);
}

/// The YubiKey in a computer's reader.
struct Reader<'a>(&'a Mutex<Option<Yubi>>);

impl cbb_member::piv::Card for Reader<'_> {
    fn transmit(&mut self, apdu: &[u8]) -> cbb_member::error::Result<Vec<u8>> {
        Ok(self.0.lock().unwrap().as_mut().unwrap().handle(apdu))
    }
}

/// The group a person just made is on the network of the phone at once, not
/// only after the app starts again.
#[test]
fn a_new_group_is_on_the_local_network_at_once() {
    use super::Place as _;
    let d = dir("near");
    let app = super::App::new(&config(&d), Host::default(), None, d.clone().into(), Default::default(), None).unwrap();
    assert_eq!(app.exchanges(true), None, "on the network in no group");
    let started = app.start(saved(&d));
    assert_eq!(app.exchanges(true), Some(true), "not on the network, or not on the screen");
    let (near, own) = (app.near().as_ref().unwrap().ends(), app.own.clone());
    started.as_ref().unwrap().lan.as_ref().unwrap().close();
    drop((app, started));
    let end = std::time::Instant::now() + PATIENCE;
    while !(near() && own.is_last()) {
        assert!(std::time::Instant::now() < end, "a thread of the network goes on");
        std::thread::sleep(Duration::from_millis(1));
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Aurora OS on a device without a key store: the app keeps its keys in files.
#[test]
fn an_app_that_keeps_its_keys_in_files_makes_no_group() {
    let d = dir("files");
    let phone = Phone::default();
    let cfg = api::EngineConfig { keys_in_file: true, folder_key: Vec::new(), ..config(&d) };
    let mut c = phone.open(&cfg);
    assert!(!c.hello().capabilities.iter().any(|c| c == "group.create"));
    assert_eq!(create(&mut c).unwrap_err().code, "group/keys");
    c.done();
    let _ = std::fs::remove_dir_all(&d);
}

/// An emulator has no hardware, so its debug build may make a group; that
/// group does not say that its key is in hardware, though the system keeps the
/// key of the folder.
#[test]
fn a_debug_build_on_an_emulator_makes_a_group_with_its_key_in_a_file() {
    let d = dir("emulator");
    let phone = Phone::default();
    for (keys_in_file, says) in [(true, api::KeyLevel::KeyFiles), (false, api::KeyLevel::KeyHardware)] {
        let cfg = api::EngineConfig { keys_in_file, emulator: keys_in_file, no_mdns: true, ..config(&d) };
        assert!(!cfg.folder_key.is_empty());
        let mut c = phone.open(&cfg);
        assert!(c.hello().capabilities.iter().any(|c| c == "group.create"));
        let (process, _) = create(&mut c).unwrap();
        c.ok(answer(&process, api::process_answer::Answer::Saved(true)));
        let R::DevicesList(l) = c.ok(Op::DevicesList(Default::default())) else { panic!() };
        assert_eq!(l.devices[0].key(), says);
        c.done();
        std::fs::remove_dir_all(&d).unwrap();
    }
}

#[test]
fn an_app_with_a_key_for_a_group_may_make_one() {
    let d = dir("may");
    let creates = |mut c: Calls| {
        let may = c.hello().capabilities.iter().any(|c| c == "group.create");
        c.done();
        may
    };
    assert!(!creates(Calls::open(config(&d))));
    let phone = Phone::default();
    assert!(creates(phone.open(&config(&d))));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn an_engine_needs_the_apps_folder() {
    let (e, a) = Engine::open(&config("").encode_to_vec(), Host::default());
    assert!(e.is_none());
    assert!(matches!(response(&a), R::Error(err) if err.code == "api/args"));
}

#[test]
fn the_first_start_erases_the_group_of_0_6() {
    let d = dir("old");
    let at = |name: &str| Path::new(&d).join(name);
    for name in ["group.cbor", "local.json", "keys.json", "sync.json"] {
        std::fs::write(at(name), b"\xff").unwrap();
    }
    let mut c = Calls::open(config(&d));
    assert!(!c.hello().in_group);
    c.done();
    assert!(!at("group.cbor").exists() && !at("local.json").exists() && !at("keys.json").exists());
    assert!(at("sync.json").exists());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn an_extension_opens_an_engine_without_keys() {
    let d = dir("tools");
    let mut c = Calls::open(api::EngineConfig { dir: d.clone(), ..Default::default() });
    assert_eq!(c.code(Op::HostAttestStatus(Default::default())), "group/none");
    c.done();
    let _ = std::fs::remove_dir_all(&d);
}

/// A key and a signature, a QR code: what the core answers without a group.
#[test]
fn the_library_signs_and_reads_codes() {
    let d = dir("lib");
    let mut c = Calls::open(config(&d));
    c.ok(Op::HostNetwork(Default::default()));
    let R::HostNewDeviceKey(k) = c.ok(Op::HostNewDeviceKey(Default::default())) else { panic!() };
    assert_eq!(k.public.len(), 65);
    let R::HostSignDigest(s) =
        c.ok(Op::HostSignDigest(api::HostSignDigest { pkcs8: k.pkcs8.clone(), digest: vec![7; 32] }))
    else {
        panic!()
    };
    assert!(!s.sig.is_empty());
    assert_eq!(c.code(Op::HostSignDigest(api::HostSignDigest { pkcs8: vec![1], digest: vec![7; 32] })), "core/refused");
    let white = api::HostQrRead { gray: vec![255; 64 * 64], width: 64, height: 64, stride: 64 };
    let R::HostQrRead(q) = c.ok(Op::HostQrRead(white)) else { panic!() };
    assert!(q.texts.is_empty());
    let short = api::HostQrRead { gray: vec![255; 8], width: 64, height: 64, stride: 64 };
    assert_eq!(c.code(Op::HostQrRead(short)), "core/refused");
    c.done();
    let _ = std::fs::remove_dir_all(&d);
}

/// The app's way to the YubiKey at the phone.
unsafe extern "C" fn transmit(
    ctx: *mut core::ffi::c_void,
    apdu: *const u8,
    len: usize,
    out: *mut u8,
    room: usize,
    out_len: *mut usize,
) -> i32 {
    // SAFETY: ctx is the Phone of the test, which outlives its engine.
    let phone = unsafe { &*ctx.cast::<Phone>() };
    let Some(answer) = phone.card.lock().unwrap().as_mut().map(|card| {
        // SAFETY: the engine gives len readable bytes.
        card.handle(unsafe { core::slice::from_raw_parts(apdu, len) })
    }) else {
        return 1;
    };
    // SAFETY: the engine gives room for as many bytes, and out_len.
    unsafe {
        core::slice::from_raw_parts_mut(out, room)[..answer.len()].copy_from_slice(&answer);
        *out_len = answer.len();
    }
    0
}

/// A card that left the phone at the first byte.
unsafe extern "C" fn gone(
    _: *mut core::ffi::c_void,
    _: *const u8,
    _: usize,
    _: *mut u8,
    _: usize,
    _: *mut usize,
) -> i32 {
    1
}

#[test]
fn a_yubikey_is_reached_through_the_app() {
    use api::host_card::{Op as Card, Open, Seal};
    let d = dir("card");
    let card =
        |op: Option<Card>| Op::HostCard(api::HostCard { group: "00112233445566ff".into(), op, ..Default::default() });
    let open = || card(Some(Card::Open(Open { pin: "123456".into() })));
    let mut c = Calls::open(config(&d));
    assert_eq!(c.code(card(None)), "api/args");
    // This app gave no way to a card.
    assert_eq!(c.code(open()), "engine/unavailable");
    c.done();
    let (e, _) = Engine::open(&config(&d).encode_to_vec(), Host { transmit: Some(gone), ..Default::default() });
    let mut c = Calls { e: e.unwrap(), id: 0 };
    let left = c.call(open()).unwrap_err();
    assert_eq!(left.code, "core/failed");
    assert!(format!("{left:?}").contains("left the phone"), "{left:?}");
    let seal = Seal { pin: "123456".into(), recovery: "not a sheet".into(), ..Default::default() };
    assert_eq!(c.code(card(Some(Card::Seal(seal)))), "core/failed");
    c.done();
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn the_host_operations_without_a_group_answer() {
    let d = dir("host");
    let mut c = Calls::open(config(&d));

    // Bug reports: the app files its break, the person allows it, and the
    // report waits for the app to post it to the robot.
    let R::EngineStatus(st) = c.ok(Op::EngineStatus(Default::default())) else { panic!() };
    assert!(!st.bug);
    let report = api::EngineBugReport {
        kind: "panic".into(),
        error: Some(api::Error {
            code: "app/panic".into(),
            details: "panic: boom at CBB/App/X.swift:3".into(),
            ..Default::default()
        }),
        ..Default::default()
    };
    // The report takes the engine's recent lines, each without its values.
    let _ = cbb_core::said!("engine: dialed {} for {}", "192.168.0.2:8764", "Kitchen");
    // The builds carry the robot's key, so the person is asked.
    let R::EngineBug(b) = c.ok(Op::EngineBugReport(report)) else { panic!() };
    assert_eq!(b.action, "ask", "{b:?}");
    assert!(b.report.contains("\"app\": \"ios\""), "{}", b.report);
    assert!(b.report.contains("engine: dialed <...> for <...>"), "{}", b.report);
    assert!(!b.report.contains("Kitchen") && !b.report.contains("192.168"), "{}", b.report);
    let R::EngineStatus(st) = c.ok(Op::EngineStatus(Default::default())) else { panic!() };
    assert!(st.bug);
    assert!(matches!(c.ok(Op::EngineBugAnswer(api::EngineBugAnswer { allow: true, always: true })), R::Done(_)));
    let R::EngineBug(none) = c.ok(Op::EngineBug(Default::default())) else { panic!() };
    assert!(none.report.is_empty(), "{none:?}");
    // The allowed report waits in the outbox until the app says it went.
    let R::HostBugOutbox(out) = c.ok(Op::HostBugOutbox(Default::default())) else { panic!() };
    assert_eq!(out.posts.len(), 1, "{out:?}");
    assert_eq!(out.posts[0].url, cbb_core::bug::URL);
    assert!(!out.posts[0].body.is_empty());
    let went = api::HostBugSent { fingerprint: out.posts[0].fingerprint.clone(), ok: true, ..Default::default() };
    assert!(matches!(c.ok(Op::HostBugSent(went)), R::Done(_)));
    let R::HostBugOutbox(out) = c.ok(Op::HostBugOutbox(Default::default())) else { panic!() };
    assert!(out.posts.is_empty(), "{out:?}");
    let unknown = api::HostBugSent { fingerprint: "none".into(), ok: true, ..Default::default() };
    assert_eq!(c.call(Op::HostBugSent(unknown)).unwrap_err().code, "bug/unknown");

    let bad = api::HostReleaseCheck {
        what: Some(api::host_release_check::What::Status(b"no".to_vec())),
        keys: b"no".to_vec(),
        now_ms: 1,
        ..Default::default()
    };
    assert_eq!(c.call(Op::HostReleaseCheck(bad)).unwrap_err().code, "core/refused");

    c.done();
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_release_check_passes_its_roots() {
    let seen = Mutex::new(serde_json::Value::Null);
    let core = |v: serde_json::Value| -> Result<serde_json::Value, api::Error> {
        *seen.lock().unwrap() = v;
        Ok(serde_json::json!({ "value": {}, "seen": {} }))
    };
    let root = api::host_release_check::Root { alg: 1, key: vec![1, 2], name: "r".into(), r#use: String::new() };
    let c = api::HostReleaseCheck {
        what: Some(api::host_release_check::What::Status(b"s".to_vec())),
        roots: vec![root],
        ..Default::default()
    };
    crate::engine::host::release_check(&core, c).unwrap();
    let v = seen.lock().unwrap().clone();
    assert_eq!(v["op"], "release_check_status");
    assert_eq!(v["args"]["roots"], serde_json::json!([{ "alg": 1, "key": "AQI=", "name": "r", "use": "" }]));

    let c = api::HostReleaseCheck {
        what: Some(api::host_release_check::What::Vapid("cbb.tools".into())),
        keys: b"k".to_vec(),
        ..Default::default()
    };
    crate::engine::host::release_check(&core, c).unwrap();
    let v = seen.lock().unwrap().clone();
    assert_eq!((&v["op"], &v["args"]["name"]), (&"release_vapid".into(), &"cbb.tools".into()));
}

/// The ready-made group (testdata/bus).
#[path = "../../../../core/tests/group/mod.rs"]
#[allow(dead_code, reason = "the tests of core/ use the rest of it")]
mod group;

/// A group in the folder of an app.
fn saved(dir: &str) -> Disk {
    use cbb_core::bus::records::Records as _;
    let mut disk = Disk::create(Path::new(dir), &KeyStore::new(&[0x5f; 32], false).unwrap()).unwrap();
    for (name, bytes) in group::Group::new().records[group::ONE].load().unwrap() {
        disk.write(name, true, &bytes).unwrap();
    }
    disk.stand().unwrap();
    disk
}

#[test]
fn an_app_goes_on_in_the_group_its_folder_keeps() {
    let d = dir("saved");
    drop(saved(&d));
    let why = |c: &mut Calls| match c.ok(Op::DevicesWhy(Default::default())) {
        R::DevicesWhy(w) => w.why[0].clone(),
        r => panic!("{r:?}"),
    };
    for _ in 0..2 {
        let mut c = Calls::open(config(&d));
        assert!(c.hello().in_group);
        assert_eq!(why(&mut c).code, "host_silent");
        c.done();
    }
    // The folder on another phone: the app runs, and says why it does not sync.
    let mut c = Calls::open(api::EngineConfig { folder_key: vec![1; 32], ..config(&d) });
    assert!(c.hello().in_group);
    let w = why(&mut c);
    assert_eq!((w.code.as_str(), w.value.as_str()), ("key_lost", "records/key_lost"), "{w:?}");
    c.done();
    // The key store does not answer: the app opens the engine again later.
    let locked = api::EngineConfig { folder_key: Vec::new(), ..config(&d) };
    let (e, a) = Engine::open(&locked.encode_to_vec(), Host::default());
    let R::Error(e) = (match e {
        None => response(&a),
        Some(_) => panic!("the engine opened without its key"),
    }) else {
        panic!()
    };
    assert_eq!(e.code, "records/key", "{e:?}");
    // The person leaves: nothing of the group stays, for the next start too.
    let files = |of: &str| {
        let files = std::fs::read_dir(Path::new(&d).join(of)).unwrap();
        files.map(|f| f.unwrap().file_name().into_string().unwrap()).collect::<Vec<_>>()
    };
    std::fs::write(Path::new(&d).join("arrangement.json"), "{}").unwrap();
    let mut c = Calls::open(config(&d));
    assert!(matches!(c.ok(Op::GroupLeave(Default::default())), R::GroupLeave(l) if !l.closed));
    assert!(!c.hello().in_group);
    assert_eq!((files("bus"), files("").contains(&"arrangement.json".into())), (vec!["lock".to_owned()], false));
    c.done();
    let mut c = Calls::open(config(&d));
    assert!(!c.hello().in_group);
    c.done();
    let _ = std::fs::remove_dir_all(&d);
}

/// The largest copy is the person's to say, also in no group, and stays.
#[test]
fn a_phone_keeps_its_largest_copy() {
    let d = dir("limits");
    let mut c = Calls::open(config(&d));
    let get = Op::SettingsGet(Default::default());
    let is = |home, away| R::Settings(api::Settings { max_copy: home, max_copy_away: away });
    let set = |home, away| Op::SettingsSet(api::SettingsSet { max_copy: home, max_copy_away: away });
    assert_eq!(c.ok(get.clone()), is(100 << 20, 25 << 20));
    assert_eq!(c.ok(set(Some(50 << 20), None)), is(50 << 20, 25 << 20));
    assert_eq!(c.ok(set(None, Some(2 << 20))), is(50 << 20, 2 << 20));
    let e = c.call(set(Some(1), None)).unwrap_err();
    assert_eq!((e.code.as_str(), e.kind()), ("core/refused", api::error::Kind::Refused), "{e:?}");
    c.done();
    let mut c = Calls::open(config(&d));
    assert_eq!(c.ok(get), is(50 << 20, 2 << 20));
    c.done();
    let _ = std::fs::remove_dir_all(&d);
}

/// Three phones of the group, which reach each other over this computer's network:
/// one that shows received files takes them and keeps them over a new start until the
/// person has them; one that does not is asked for nothing.
#[test]
#[cfg_attr(miri, ignore = "takes over half a day there, and the group counts real seconds")]
fn a_phone_takes_files_and_keeps_them_for_the_person() {
    use cbb_core::bus::records::{RecordName, Records as _};
    let g = group::Group::new();
    let dirs = [group::HOST, group::ONE, group::TWO].map(|me| {
        let d = dir(&format!("files-{me}"));
        let mut disk = Disk::create(Path::new(&d), &KeyStore::new(&[0x5f; 32], false).unwrap()).unwrap();
        for (name, bytes) in g.records[me].clone().load().unwrap() {
            disk.write(name, true, &bytes).unwrap();
        }
        disk.write(RecordName::Local, true, &g.recognizes(me)).unwrap();
        disk.stand().unwrap();
        d
    });
    let shows = |d: &str| {
        let base = config(d);
        let host = [base.host.clone(), vec!["media.receive".into()]].concat();
        api::EngineConfig { host, no_mdns: true, ..base }
    };
    let configs = [api::EngineConfig { no_mdns: true, ..config(&dirs[0]) }, shows(&dirs[1]), shows(&dirs[2])];
    // One that the system ended while files came: what is not whole goes at the start.
    let received = Path::new(&dirs[1]).join("received");
    let part = received.join(format!("{}.part", "ab".repeat(16)));
    std::fs::create_dir_all(&part).unwrap();
    std::fs::write(part.join("content"), b"half").unwrap();
    let mut all = configs.clone().map(Calls::open);
    assert!(!part.exists());
    assert!(!all[0].hello().capabilities.contains(&"media.receive".into()));
    assert!(all[1].hello().capabilities.contains(&"media.receive".into()));

    let ports = all.each_mut().map(|c| {
        c.ok(Op::HostResume(Default::default()));
        let R::HostListen(l) = c.ok(Op::HostListen(api::HostListen { port: 0 })) else { panic!() };
        l.port
    });
    for (i, c) in all.iter_mut().enumerate() {
        for (j, port) in ports.iter().enumerate().filter(|(j, _)| *j != i) {
            let addrs = vec![format!("127.0.0.1:{port}")];
            c.ok(Op::HostFound(api::HostFound { key: format!("phone {j}"), addrs, ..Default::default() }));
        }
    }
    let until = std::time::Instant::now() + PATIENCE;
    let picture: Vec<u8> = (0..700_000_u32).map(|n| (n % 251) as u8).collect();
    let photo = Path::new(&dirs[2]).join("photo");
    std::fs::write(&photo, &picture).unwrap();
    let part = api::MediaPart { file: photo.display().to_string(), path: "Trip/cat.jpg".into(), ..Default::default() };
    let [host, one, two] = &mut all;
    let mut send = |to: usize, not_yet: &[&str]| loop {
        let device = g.ids[to].0.to_vec();
        let send = api::ClipSendMedia { parts: vec![part.clone()], device, ..Default::default() };
        match two.call(Op::ClipSendMedia(send)) {
            // They do not know each other yet.
            Err(e) if not_yet.contains(&e.code.as_str()) && std::time::Instant::now() < until => {
                std::thread::sleep(Duration::from_millis(20));
            }
            answer => break answer.map(drop).map_err(|e| e.code),
        }
    };
    let away = ["devices/offline", "command/offline", "commands/not_done", "group/waits"];
    assert_eq!(send(group::ONE, &away), Ok(()));
    // What the system says of the network ends no connection that lives.
    one.ok(Op::HostNetwork(Default::default()));
    host.ok(Op::HostNetwork(Default::default()));
    assert_eq!(send(group::HOST, &away), Err("command/no_files".into()));

    let list = |c: &mut Calls| match c.ok(Op::ClipFiles(Default::default())) {
        R::ClipFiles(f) => f.files,
        r => panic!("{r:?}"),
    };
    let there = list(one);
    assert_eq!((there.len(), there[0].parts[0].path.as_str()), (1, "Trip/cat.jpg"));
    assert_eq!(list(host), []);
    let sealed = received.join(cbb_core::bytes::hex(&there[0].id)).join("content");
    let sealed = std::fs::read(sealed).unwrap();
    assert!(!sealed.windows(64).any(|w| w == &picture[..64]), "it lies open");

    one.e.close();
    let mut one = Calls::open(configs[1].clone());
    assert_eq!(list(&mut one), there);
    let into = Path::new(&dirs[1]).join("taken").display().to_string();
    let save = Op::ClipMedia(api::ClipMedia { copy: there[0].id.clone(), into, max: 0 });
    let R::ClipMedia(m) = one.ok(save) else { panic!() };
    assert!(std::fs::read(&m.parts[0].file).unwrap() == picture);
    one.ok(Op::ClipFilesTook(api::ClipFilesTook { id: there[0].id.clone() }));
    assert_eq!(list(&mut one), []);
    one.done();
    all.into_iter().for_each(Calls::done);
    dirs.iter().for_each(|d| drop(std::fs::remove_dir_all(d)));
}

/// A phone that was off when its bus wrote that the group is closed, or that
/// the phone was removed, erases the group at the next start, and says why
/// from then on.
#[test]
fn an_app_whose_group_is_over_erases_it() {
    use cbb_core::bus::records::Records as _;
    let d = dir("over");
    let mut memory = group::Group::new().parts(group::ONE).memory(Room::group(4)).unwrap();
    let mut g = group::Group::new();
    g.spare[group::ONE].push(&mut memory);
    g.start(group::ONE).unwrap();
    g.settle();
    let closure = g.closure();
    g.give(group::ONE, &closure);
    g.settle();
    g.stop(group::ONE);
    let mut disk = Disk::create(Path::new(&d), &KeyStore::new(&[0x5f; 32], false).unwrap()).unwrap();
    for (name, bytes) in g.records[group::ONE].load().unwrap() {
        disk.write(name, true, &bytes).unwrap();
    }
    disk.stand().unwrap();
    drop(disk);
    std::fs::write(Path::new(&d).join("arrangement.json"), "{}").unwrap();
    for start in ["the first", "the next"] {
        let mut c = Calls::open(config(&d));
        let end = std::time::Instant::now() + PATIENCE;
        while c.hello().in_group {
            assert!(std::time::Instant::now() < end, "never erased");
            std::thread::sleep(Duration::from_millis(1));
        }
        let R::EngineStatus(s) = c.ok(Op::EngineStatus(Default::default())) else { panic!("no status") };
        assert_eq!(s.why.iter().map(|w| w.code.as_str()).collect::<Vec<_>>(), ["group_closed"], "{start} start");
        assert!(!Path::new(&d).join("arrangement.json").exists());
        c.done();
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// An app names its system and the form of its device to the group, and no
/// address of a network card.
#[test]
fn a_phone_names_no_network_card() {
    for (os, form) in [
        ("ios", "phone"),
        ("android", "phone"),
        ("watchos", "watch"),
        ("macos", "laptop"),
        ("windows", "desktop"),
        ("linux", "desktop"),
    ] {
        let a = super::about(&api::EngineConfig { os: os.into(), os_version: "26.1".into(), ..config("") });
        assert_eq!((a.form.as_str(), a.os.as_str(), a.os_version.as_str()), (form, os, "26.1"));
        assert_eq!(a.mac, None);
    }
}
