// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The engine on the core 0.6 through the engine's functions, with keys in
//! files as an app's key store would hold them: a phone makes a group and
//! works in it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use cbb_api::v1::{self as api, process_state::State as Ps, request::Op, response::Result as R};
use cbb_core::identity::{ExternalKey, FileKey};
use prost::Message;

use crate::engine::{Engine, Host};

mod two;

/// The host's keys and what it received.
struct App {
    device: FileKey,
    root: FileKey,
    events: Mutex<Vec<api::Event>>,
    arrived: Condvar,
}

impl App {
    /// The first of the events received so far that pick picks, waiting
    /// for the next ones up to 30 s.
    fn wait_for<T>(&self, what: &str, pick: impl Fn(&api::Event) -> Option<T>) -> T {
        let deadline = Instant::now() + Duration::from_secs(30);
        let mut events = self.events.lock().unwrap();
        loop {
            if let Some(t) = events.iter().find_map(&pick) {
                return t;
            }
            let left = deadline.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "no {what} within 30 s");
            events = self.arrived.wait_timeout(events, left).unwrap().0;
        }
    }
}

unsafe extern "C" fn sign(
    ctx: *mut core::ffi::c_void,
    key: *const u8,
    key_len: usize,
    digest: *const u8,
    sig: *mut u8,
    sig_len: *mut usize,
) -> i32 {
    // SAFETY: ctx is the test's App, kept for the process; the engine gives
    // key_len bytes at key, 32 at digest and room for 72 at sig.
    unsafe {
        let app = &*(ctx as *const App);
        let key = core::slice::from_raw_parts(key, key_len);
        let k = if key == app.device.public().as_slice() {
            &app.device
        } else if key == app.root.public().as_slice() {
            &app.root
        } else {
            return 2;
        };
        let Ok(s) = k.sign_digest(&*(digest as *const [u8; 32])) else { return 1 };
        core::ptr::copy_nonoverlapping(s.as_ptr(), sig, s.len());
        *sig_len = s.len();
    }
    0
}

unsafe extern "C" fn event(ctx: *mut core::ffi::c_void, b: *const u8, len: usize) {
    // SAFETY: as sign; the engine gives len bytes.
    unsafe {
        let app = &*(ctx as *const App);
        let e = api::Event::decode(core::slice::from_raw_parts(b, len)).unwrap();
        app.events.lock().unwrap().push(e);
        app.arrived.notify_all();
    }
}

fn app() -> &'static App {
    let key = || FileKey::new(&cbb_core::identity::new_key().unwrap()).unwrap();
    Box::leak(Box::new(App { device: key(), root: key(), events: Mutex::new(Vec::new()), arrived: Condvar::new() }))
}

fn host(app: &'static App) -> Host {
    Host {
        ctx: app as *const App as *mut core::ffi::c_void,
        sign: Some(sign),
        event: Some(event),
        log: None,
        transmit: None,
    }
}

fn dir(tag: &str) -> String {
    let d = std::env::temp_dir().join(format!("cbb-ffi-engine-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d.to_string_lossy().into_owned()
}

/// The key the tests' app keeps for its folder (EngineConfig.folder_key).
const FOLDER_KEY: [u8; 32] = [0x5f; 32];

fn open(app: &'static App, dir: &str, group_key: bool) -> Engine {
    open_named(app, dir, "iPhone", group_key)
}

fn open_named(app: &'static App, dir: &str, name: &str, group_key: bool) -> Engine {
    let cfg = api::EngineConfig {
        dir: dir.into(),
        name: name.into(),
        os: "ios".into(),
        version: "0.7.0".into(),
        device_key: app.device.public(),
        group_key: if group_key { app.root.public() } else { Vec::new() },
        no_mdns: true,
        // As the apps keep one in their key stores.
        folder_key: FOLDER_KEY.to_vec(),
        ..Default::default()
    };
    let (e, a) = Engine::open(&cfg.encode_to_vec(), host(app));
    assert!(matches!(api::Response::decode(a.as_slice()).unwrap().result, Some(R::Done(_))));
    e.unwrap()
}

struct Calls<'a> {
    e: &'a Engine,
    id: u64,
}

impl Calls<'_> {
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

    fn hello(&mut self) -> api::EngineHelloResult {
        match self.ok(Op::EngineHello(Default::default())) {
            R::EngineHello(h) => h,
            r => panic!("{r:?}"),
        }
    }
}

#[test]
fn a_phone_makes_a_group_and_works_in_it() {
    let _calm = crate::guard::no_panics_on_purpose();
    use api::engine_hello_result::Role;
    let app = app();
    let d = dir("made");
    let e = open(app, &d, true);
    let mut c = Calls { e: &e, id: 0 };

    let h = c.hello();
    assert_eq!((h.core.as_str(), h.place.as_str(), h.version.as_str(), h.in_group), ("0.6", "inapp", "0.7.0", false));
    assert!(h.capabilities.iter().any(|c| c == "group.create"));
    let none = c.call(Op::ClipSend(api::ClipSend { text: "x".into(), secret: false })).unwrap_err();
    assert_eq!(none.code, "group/none");

    let R::ProcessOpen(p) = c
        .ok(Op::ProcessOpen(api::ProcessOpen { kind: Some(api::process_open::Kind::CreateGroup(Default::default())) }))
    else {
        panic!()
    };
    let Some(Ps::ShowRecovery(sheet)) = p.state.unwrap().state else { panic!("no sheet") };
    assert_eq!(sheet.text.len(), 4);
    // The folder's local key is wrapped by the app's key: the folder alone
    // opens nothing.
    let local: serde_json::Value =
        serde_json::from_slice(&std::fs::read(std::path::Path::new(&d).join(cbb_member::set::LOCAL_FILE)).unwrap())
            .unwrap();
    assert_eq!(local["app"], true, "{local}");
    assert!(sheet.qr.starts_with("CBBR"));
    let answer =
        |a| Op::ProcessAnswer(api::ProcessAnswer { process: p.process.clone(), answer: Some(a), ..Default::default() });
    // The group runs while the sheet waits.
    assert!(c.hello().in_group);
    let wrong = c.call(answer(api::process_answer::Answer::Confirm(true))).unwrap_err();
    assert_eq!(wrong.code, "process/answer");
    c.ok(answer(api::process_answer::Answer::Saved(true)));
    let R::ProcessState(st) =
        c.ok(Op::ProcessNext(api::ProcessNext { process: p.process.clone(), version: 1, timeout_ms: 0 }))
    else {
        panic!()
    };
    assert!(matches!(st.state, Some(Ps::Done(_))), "{st:?}");

    let h = c.hello();
    assert!(h.in_group);
    assert_eq!(h.role, Role::Root as i32);
    let R::GroupSnapshot(g) = c.ok(Op::GroupSnapshot(Default::default())) else { panic!() };
    assert_eq!(g.role, Role::Root as i32);
    assert_eq!(g.root.as_ref().unwrap().name, "iPhone");
    let R::DevicesList(l) = c.ok(Op::DevicesList(api::DevicesList { offline: true })) else { panic!() };
    assert!(l.devices.iter().any(|d| d.self_ && d.root), "{l:?}");

    let R::ClipSend(s) = c.ok(Op::ClipSend(api::ClipSend { text: "hello".into(), secret: false })) else { panic!() };
    let sent = s.copy.unwrap();
    assert_eq!((sent.text.as_str(), sent.kind, sent.ttl_ms), ("hello", api::CopyKind::Text as i32, 300_000));
    assert_eq!(sent.origin.unwrap().name, "iPhone");
    // The group's current copy is one from another device: none yet.
    let R::ClipCurrent(cur) = c.ok(Op::ClipCurrent(Default::default())) else { panic!() };
    assert!(cur.copy.is_none());

    let R::Standing(st) = c.ok(Op::ClipSync(api::ClipSync { on: false, for_ms: 0 })) else { panic!() };
    assert!(st.sync_off);
    assert!(app.events.lock().unwrap().iter().any(|e| matches!(e.event, Some(api::event::Event::ClipStanding(_)))));
    let R::Standing(st) = c.ok(Op::ClipSync(api::ClipSync { on: true, for_ms: 0 })) else { panic!() };
    assert!(!st.sync_off);

    // The main device mutes itself in its own member, and unmutes.
    let me = g.root.unwrap().id;
    let mute =
        |c: api::command_send::Command| Op::CommandSend(api::CommandSend { device: me.clone(), command: Some(c) });
    let R::CommandSend(r) = c.ok(mute(api::command_send::Command::Mute(api::command_send::Mute { for_ms: 0 }))) else {
        panic!()
    };
    assert_eq!(r.status, api::CommandStatus::Done as i32);
    let R::Standing(st) = c.ok(Op::ClipStanding(Default::default())) else { panic!() };
    assert!(st.muted, "{st:?}");
    c.ok(mute(api::command_send::Command::Unmute(Default::default())));
    let R::Standing(st) = c.ok(Op::ClipStanding(Default::default())) else { panic!() };
    assert!(!st.muted, "{st:?}");

    let R::GroupLifetimes(l) =
        c.ok(Op::GroupLifetimes(api::GroupLifetimes { copy_ms: Some(600_000), secret_ms: None }))
    else {
        panic!()
    };
    assert_eq!(l.copy_ms, 600_000);
    let R::GroupSnapshot(g) = c.ok(Op::GroupSnapshot(Default::default())) else { panic!() };
    assert_eq!(g.copy_ttl_ms, 600_000);

    // The main phone resolves two histories as a computer does; with none,
    // the core says so.
    let none = c.call(Op::AdminsResolve(Default::default())).unwrap_err();
    assert_eq!(
        (none.code.as_str(), none.message.as_str()),
        ("group/refused", "no key of the group signed two histories")
    );

    let gone = c.call(Op::MembersRemove(api::MembersRemove { device: vec![9; 16] })).unwrap_err();
    assert_eq!((gone.code.as_str(), gone.kind), ("group/refused", api::error::Kind::Refused as i32));
    let alone = c.call(Op::GroupLeave(Default::default()));
    assert!(alone.is_ok(), "the main device leaves when it is alone: {alone:?}");
    assert!(!c.hello().in_group);
    e.close();
    let closed = c.call(Op::EngineStatus(Default::default())).unwrap_err();
    assert_eq!(closed.code, "engine/closed");
    let _ = std::fs::remove_dir_all(&d);
}

fn op_create() -> Op {
    Op::ProcessOpen(api::ProcessOpen { kind: Some(api::process_open::Kind::CreateGroup(Default::default())) })
}

#[test]
fn without_a_key_for_the_main_device_there_is_no_new_group() {
    let _calm = crate::guard::no_panics_on_purpose();
    let app = app();
    let d = dir("nokey");
    let e = open(app, &d, false);
    let mut c = Calls { e: &e, id: 0 };
    assert!(!c.hello().capabilities.iter().any(|c| c == "group.create"));
    assert_eq!(c.call(op_create()).unwrap_err().kind, api::error::Kind::Unavailable as i32);
    let card = c.call(Op::HostCard(Default::default())).unwrap_err();
    assert_eq!(card.code, "api/args");
    let settings = c.call(Op::SettingsGet(Default::default())).unwrap_err();
    assert_eq!(settings.code, "engine/unavailable");
    // The app makes the main device's key and names it: a new group may
    // be made then.
    let short = c.call(Op::HostGroupKey(api::HostGroupKey { key: vec![4; 3], offer: false })).unwrap_err();
    assert_eq!(short.code, "api/args");
    c.ok(Op::HostGroupKey(api::HostGroupKey { key: app.root.public(), offer: false }));
    assert!(c.hello().capabilities.iter().any(|c| c == "group.create"));
    let R::ProcessOpen(p) = c.ok(op_create()) else { panic!() };
    assert!(matches!(p.state.unwrap().state, Some(Ps::ShowRecovery(_))));
    e.close();
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn an_engine_needs_a_folder_and_a_device_key_for_a_group() {
    let _calm = crate::guard::no_panics_on_purpose();
    let app = app();
    let kept = dir("keptgroup");
    std::fs::create_dir_all(&kept).unwrap();
    std::fs::write(std::path::Path::new(&kept).join(cbb_member::set::FILE_NAME), b"").unwrap();
    for cfg in [
        api::EngineConfig { device_key: app.device.public(), ..Default::default() },
        api::EngineConfig { dir: dir("shortkey"), device_key: vec![4; 10], ..Default::default() },
        api::EngineConfig { dir: kept.clone(), ..Default::default() },
        api::EngineConfig { dir: dir("shortfolderkey"), folder_key: vec![1; 16], ..Default::default() },
    ] {
        let (e, a) = Engine::open(&cfg.encode_to_vec(), host(app));
        assert!(e.is_none());
        let Some(R::Error(err)) = api::Response::decode(a.as_slice()).unwrap().result else { panic!() };
        assert_eq!(err.code, "api/args");
    }
    let _ = std::fs::remove_dir_all(&kept);
}

#[test]
fn an_engine_without_a_key_answers_the_host_operations_alone() {
    let _calm = crate::guard::no_panics_on_purpose();
    let app = app();
    let d = dir("tools");
    let cfg = api::EngineConfig { dir: d.clone(), ..Default::default() };
    let (e, _) = Engine::open(&cfg.encode_to_vec(), host(app));
    let e = e.expect("an engine without a key opens on a folder without a group");
    let mut c = Calls { e: &e, id: 0 };
    assert!(!c.hello().in_group);
    let R::HostPushKey(k) = c.ok(Op::HostPushKey(Default::default())) else { panic!() };
    assert_eq!(k.slot.len(), 16);
    e.close();
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn the_host_operations_without_a_group_answer() {
    let _calm = crate::guard::no_panics_on_purpose();
    let app = app();
    let d = dir("host");
    let e = open(app, &d, false);
    let mut c = Calls { e: &e, id: 0 };

    let R::HostPushKey(k) = c.ok(Op::HostPushKey(Default::default())) else { panic!() };
    assert_eq!((k.key.len(), k.slot.len()), (32, 16));
    assert!(!k.send_key.is_empty());
    let R::HostPushLimits(l) = c.ok(Op::HostPushLimits(api::HostPushLimits { env: 1 })) else { panic!() };
    assert!(l.token > 0 && l.kinds > 0);
    let off = api::HostPushRegistration { now_ms: 1_762_646_400_000, kinds: 0, ..Default::default() };
    let R::HostPushRegistration(r) = c.ok(Op::HostPushRegistration(off)) else { panic!() };
    assert!(!r.frame.is_empty() && r.seq > 0);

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

    let not = c.call(Op::ProcessReadInvite(api::ProcessReadInvite { invite: "hello".into() })).unwrap_err();
    assert_eq!(not.code, "join/not_invite");
}

#[test]
fn an_opened_push_event_keeps_its_number() {
    let _calm = crate::guard::no_panics_on_purpose();
    let core = |_: serde_json::Value| -> Result<serde_json::Value, api::Error> {
        Ok(serde_json::json!({ "kind": "event", "key_index": 1, "event": 4, "time_ms": 7 }))
    };
    let o = super::push_open(&core, api::HostPushOpen::default()).unwrap();
    let Some(api::host_push_open_result::Kind::Event(e)) = o.kind else { panic!("{o:?}") };
    assert_eq!((o.key_index, e.event, e.time_ms), (1, 4, 7));
}

#[test]
fn a_release_check_passes_its_roots() {
    let _calm = crate::guard::no_panics_on_purpose();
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
    super::release_check(&core, c).unwrap();
    let v = seen.lock().unwrap().clone();
    assert_eq!(v["op"], "release_check_status");
    assert_eq!(v["args"]["roots"], serde_json::json!([{ "alg": 1, "key": "AQI=", "name": "r", "use": "" }]));
}

#[test]
fn a_device_the_apps_own_link_reaches_is_online_and_near() {
    let dev = |id: u8, online: bool, me: bool| api::Device { id: vec![id], online, self_: me, ..Default::default() };
    let near = [vec![2], vec![3], vec![1]];
    let away = super::with_near(dev(2, false, false), &near);
    assert!(away.online && away.near);
    // Seen by the group already: online, not "near".
    let seen = super::with_near(dev(3, true, false), &near);
    assert!(seen.online && !seen.near);
    // This device is never "near" itself.
    assert!(!super::with_near(dev(1, false, true), &near).near);
    // Not reached by the app's link: stays offline.
    let gone = super::with_near(dev(4, false, false), &near);
    assert!(!gone.online && !gone.near);
}
