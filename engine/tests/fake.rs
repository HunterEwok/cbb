// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The fake engine through the dispatcher, as an app sees it: the
//! scenarios, the rules a screen depends on, and every process to its end.

use std::sync::{Arc, Mutex};

use cbb_api::v1::{self as api, event, process_state::State as Ps, request::Op, response::Result as R};
use cbb_engine::Engine as _;
use cbb_engine::fake::Fake;
use cbb_engine::{API, Dispatcher, Events};

struct App {
    d: Dispatcher,
    events: Arc<Mutex<Vec<api::Event>>>,
    id: u64,
}

impl App {
    fn new(scenario: &str) -> App {
        let events = Arc::new(Mutex::new(Vec::new()));
        let e = events.clone();
        let sink: Events = Arc::new(move |ev| e.lock().unwrap().push(ev));
        let cfg = api::engine_config::Fake { scenario: scenario.into(), step_ms: 0 };
        let fake = Fake::new(&cfg, "Pixel 10", "android", sink).expect("scenario");
        App { d: Dispatcher::new(Arc::new(fake), api::ErrorMode::Debug, Arc::new(|_: &str| {})), events, id: 0 }
    }

    fn call(&mut self, op: Op) -> Result<R, api::Error> {
        self.id += 1;
        let r = self.d.call(api::Request { api: API, id: self.id, op: Some(op), ..Default::default() });
        assert_eq!(r.id, self.id);
        match r.result.expect("a result") {
            R::Error(e) => Err(e),
            other => Ok(other),
        }
    }

    fn ok(&mut self, op: Op) -> R {
        self.call(op).unwrap_or_else(|e| panic!("refused: {e:?}"))
    }

    fn code(&mut self, op: Op) -> String {
        match self.call(op) {
            Err(e) => e.code,
            Ok(r) => panic!("not refused: {r:?}"),
        }
    }

    fn hello(&mut self) -> api::EngineHelloResult {
        match self.ok(Op::EngineHello(api::EngineHello { app: "test".into(), ..Default::default() })) {
            R::EngineHello(h) => h,
            r => panic!("{r:?}"),
        }
    }

    fn open(&mut self, kind: api::process_open::Kind) -> api::ProcessOpenResult {
        match self.ok(Op::ProcessOpen(api::ProcessOpen { kind: Some(kind), ..Default::default() })) {
            R::ProcessOpen(p) => p,
            r => panic!("{r:?}"),
        }
    }

    fn next(&mut self, p: &str, version: u64) -> api::ProcessState {
        match self.ok(Op::ProcessNext(api::ProcessNext { process: p.into(), version, timeout_ms: 0 })) {
            R::ProcessState(s) => s,
            r => panic!("{r:?}"),
        }
    }

    /// Answers the state the process shows now.
    fn answer(&mut self, p: &str, a: api::process_answer::Answer) -> Result<R, api::Error> {
        let version = self.next(p, 0).version;
        self.answer_at(p, version, a)
    }

    fn answer_at(&mut self, p: &str, version: u64, a: api::process_answer::Answer) -> Result<R, api::Error> {
        self.call(Op::ProcessAnswer(api::ProcessAnswer { process: p.into(), answer: Some(a), version }))
    }

    fn devices(&mut self) -> Vec<api::Device> {
        match self.ok(Op::DevicesList(api::DevicesList { offline: true })) {
            R::DevicesList(l) => l.devices,
            r => panic!("{r:?}"),
        }
    }

    fn process_events(&self) -> Vec<api::ProcessState> {
        let events = self.events.lock().unwrap();
        events
            .iter()
            .filter_map(|e| match &e.event {
                Some(event::Event::Process(s)) => Some(s.clone()),
                _ => None,
            })
            .collect()
    }
}

fn role(r: api::engine_hello_result::Role) -> i32 {
    r as i32
}

#[test]
fn an_unknown_scenario_is_refused() {
    let sink: Events = Arc::new(|_| {});
    let cfg = api::engine_config::Fake { scenario: "moon".into(), step_ms: 0 };
    let e = Fake::new(&cfg, "", "ios", sink).err().expect("refused");
    assert_eq!(e.code, "engine/scenario");
}

#[test]
fn a_new_device_creates_a_group_after_saving_its_sheet() {
    use api::engine_hello_result::Role;
    let mut app = App::new("no_group");
    let h = app.hello();
    assert!(!h.in_group);
    assert_eq!((h.core.as_str(), h.place.as_str(), h.api), ("fake", "fake", API));
    assert_eq!(app.code(Op::ClipSend(api::ClipSend { text: "x".into(), secret: false })), "group/none");

    // The recovery sheet comes first, and there is no group until the person
    // kept it (process.proto, CreateGroup).
    let p = app.open(api::process_open::Kind::CreateGroup(api::process_open::CreateGroup {
        name: "Home".into(),
        ..Default::default()
    }));
    let s = p.state.clone().unwrap();
    let Some(Ps::ShowRecovery(sheet)) = &s.state else { panic!("{s:?}") };
    assert_eq!(sheet.text.len(), 4);
    assert!(!app.hello().in_group);
    // The sheet waits for the person: next does not move it on.
    assert_eq!(app.next(&p.process, s.version).version, s.version);
    let wrong = app.answer(&p.process, api::process_answer::Answer::Confirm(true)).unwrap_err();
    assert_eq!(wrong.code, "process/answer");
    app.answer(&p.process, api::process_answer::Answer::Saved(true)).unwrap();
    let last = app.process_events().pop().unwrap();
    assert!(matches!(last.state, Some(Ps::Done(_))), "{last:?}");

    let h = app.hello();
    assert!(h.in_group);
    assert_eq!(h.role, role(Role::Root));
    let again = app.call(Op::ProcessOpen(api::ProcessOpen {
        replaces: String::new(),
        kind: Some(api::process_open::Kind::CreateGroup(api::process_open::CreateGroup {
            name: "Home".into(),
            ..Default::default()
        })),
    }));
    assert_eq!(again.unwrap_err().code, "group/already");
    // An ended process keeps its last state until the app lets it go.
    let again = app.next(&p.process, 0);
    assert!(matches!(again.state, Some(Ps::Done(_))));
    app.ok(Op::ProcessClose(api::ProcessClose { process: p.process.clone() }));
    assert_eq!(
        app.code(Op::ProcessNext(api::ProcessNext { process: p.process, version: 0, timeout_ms: 0 })),
        "process/unknown"
    );
}

#[test]
fn a_new_device_joins_by_an_invitation_and_sees_the_fingerprint_to_compare() {
    use api::process_open::{Join, join::Code};
    let mut app = App::new("no_group");
    let no_code = app.call(Op::ProcessOpen(api::ProcessOpen {
        replaces: String::new(),
        kind: Some(api::process_open::Kind::Join(Join { code: None, name: "Pixel".into(), consent: false })),
    }));
    assert_eq!(no_code.unwrap_err().code, "api/args");
    let p = app.open(api::process_open::Kind::Join(Join {
        code: Some(Code::Invite("cbb://join#fake".into())),
        name: "Pixel".into(),
        consent: true,
    }));
    let mut version = 1;
    let mut seen = Vec::new();
    for _ in 0..3 {
        let s = app.next(&p.process, version);
        version = s.version;
        seen.push(s.state.unwrap());
    }
    assert!(matches!(seen[0], Ps::Connecting(_)));
    let Ps::ShowFingerprint(f) = &seen[1] else { panic!("{seen:?}") };
    assert_eq!(f.fingerprint.split(' ').count(), 6, "six groups of five digits");
    let Ps::Done(d) = &seen[2] else { panic!("{seen:?}") };
    assert_eq!(d.admitted_by.as_ref().unwrap().name, "Mac");
    assert!(app.hello().in_group);
    assert_eq!(app.devices().len(), 2);
}

#[test]
fn the_main_device_adds_a_device_only_after_the_person_confirms() {
    let mut app = App::new("root");
    let before = app.devices().len();
    let p = app.open(api::process_open::Kind::AddDevice(Default::default()));
    let Some(Ps::ShowCode(code)) = &p.state.as_ref().unwrap().state else { panic!("{p:?}") };
    assert!(code.qr.starts_with("cbb://pair?") && code.digits.is_empty());
    let s = app.next(&p.process, 1);
    let Some(Ps::Confirm(c)) = &s.state else { panic!("{s:?}") };
    assert!(!c.fingerprint.is_empty());
    assert_eq!(app.devices().len(), before);
    // An answer to an earlier state is refused: it was for another question.
    let stale = app.answer_at(&p.process, s.version - 1, api::process_answer::Answer::Confirm(true)).unwrap_err();
    assert_eq!(stale.code, "process/stale");
    assert_eq!(app.devices().len(), before);
    app.answer_at(&p.process, s.version, api::process_answer::Answer::Confirm(true)).unwrap();
    let s = app.next(&p.process, s.version + 1);
    assert!(matches!(s.state, Some(Ps::Done(_))), "{s:?}");
    assert_eq!(app.devices().len(), before + 1);
    let kind = Some(api::process_open::Kind::AddDevice(Default::default()));
    let again = Op::ProcessOpen(api::ProcessOpen { kind, replaces: p.process });
    assert_eq!(app.code(again), "process/unknown", "it ended");
}

#[test]
fn a_declined_device_stays_out() {
    let mut app = App::new("root");
    let before = app.devices().len();
    let p = app.open(api::process_open::Kind::Invite(Default::default()));
    let s = app.next(&p.process, 1);
    app.next(&p.process, s.version);
    app.answer(&p.process, api::process_answer::Answer::Confirm(false)).unwrap();
    let last = app.process_events().pop().unwrap();
    // The invitation is used, so it says what comes next.
    let Some(Ps::Failed(f)) = &last.state else { panic!("{last:?}") };
    assert_eq!((f.error.as_ref().unwrap().code.as_str(), f.retry), ("join/invite_refused", false));
    // It is the end: no later step puts the device in after all.
    for _ in 0..3 {
        assert_eq!(app.next(&p.process, last.version).version, last.version);
    }
    assert_eq!(app.devices().len(), before);
}

#[test]
fn a_member_may_copy_but_not_manage() {
    let mut app = App::new("member");
    let R::ClipCurrent(c) = app.ok(Op::ClipCurrent(Default::default())) else { panic!() };
    let first = c.copy.expect("the scenario's copy");
    assert!(!first.unread, "sealed to this device");
    let R::ClipButton(b) = app.ok(Op::ClipButton(Default::default())) else { panic!() };
    assert_eq!(b.copy.unwrap().id, first.id);
    app.ok(Op::ClipTook(api::ClipTook { copy: first.id.clone() }));
    let R::ClipButton(b) = app.ok(Op::ClipButton(Default::default())) else { panic!() };
    assert!(b.copy.is_none(), "taken already");

    let R::ClipSend(s) = app.ok(Op::ClipSend(api::ClipSend { text: "pa55".into(), secret: true })) else { panic!() };
    let copy = s.copy.unwrap();
    assert_eq!((copy.kind, copy.ttl_ms), (api::CopyKind::Secret as i32, 60_000));

    let office = app.devices().into_iter().find(|d| d.name == "Office PC").unwrap();
    assert_eq!(
        app.code(Op::MembersRemove(api::MembersRemove { device: office.id.clone(), ..Default::default() })),
        "rights/not_admin"
    );
    assert_eq!(
        app.code(Op::MembersRights(api::MembersRights { device: office.id.clone(), rights: None })),
        "rights/not_root"
    );
    assert_eq!(
        app.code(Op::ProcessOpen(api::ProcessOpen {
            replaces: String::new(),
            kind: Some(api::process_open::Kind::AddDevice(Default::default()))
        })),
        "rights/not_admin"
    );
    // Any device mutes another one that is online.
    let mute = api::command_send::Command::Mute(api::command_send::Mute { for_ms: 0 });
    let online = app.devices().into_iter().find(|d| !d.self_ && d.online).unwrap();
    assert!(online.actions.contains(&"mute".to_owned()) && !office.actions.contains(&"mute".to_owned()));
    app.ok(Op::CommandSend(api::CommandSend { device: online.id, command: Some(mute) }));
}

#[test]
fn the_main_device_manages_and_the_group_reports_it() {
    let mut app = App::new("root");
    let devices = app.devices();
    let mac = devices.iter().find(|d| d.name == "Mac").unwrap().clone();
    let office = devices.iter().find(|d| d.name == "Office PC").unwrap().clone();
    let me = devices.iter().find(|d| d.self_).unwrap().clone();
    assert!(me.root);

    let mute = |for_ms| Some(api::command_send::Command::Mute(api::command_send::Mute { for_ms }));
    app.ok(Op::CommandSend(api::CommandSend { device: mac.id.clone(), command: mute(0) }));
    let away = Op::CommandSend(api::CommandSend { device: office.id.clone(), command: mute(0) });
    assert_eq!(app.code(away), "commands/not_done");
    assert_eq!(app.code(Op::CommandSend(api::CommandSend { device: me.id.clone(), command: mute(0) })), "devices/self");

    assert_eq!(app.code(Op::AdminsTake(api::AdminsTake { device: office.id.clone() })), "rights/take_admin");

    let mac_now = |app: &mut App| app.devices().into_iter().find(|d| d.id == mac.id).unwrap();
    let asks = |app: &mut App| app.call(Op::AdminsAskAgain(api::AdminsAskAgain { device: mac.id.clone() }));
    assert_eq!(asks(&mut app).unwrap_err().code, "rights/asks");
    app.ok(Op::AdminsAlone(api::AdminsAlone { on: true }));
    assert!(mac_now(&mut app).adds_alone && mac_now(&mut app).actions.contains(&"ask_again".to_owned()));
    asks(&mut app).unwrap();
    assert!(!mac_now(&mut app).adds_alone && !mac_now(&mut app).actions.contains(&"ask_again".to_owned()));

    app.ok(Op::AdminsTake(api::AdminsTake { device: mac.id.clone() }));
    assert!(!app.devices().iter().find(|d| d.id == mac.id).unwrap().admin);

    let lifetimes = api::GroupLifetimes { copy_ms: Some(10), secret_ms: None };
    assert_eq!(app.code(Op::GroupLifetimes(lifetimes)), "group/lifetime");
    app.ok(Op::GroupLifetimes(api::GroupLifetimes { copy_ms: Some(600_000), secret_ms: None }));
    let refused = app.call(Op::GroupLeave(Default::default())).unwrap_err();
    assert_eq!(refused.code, "group/root_leaves");
    assert!(refused.details.contains("Office PC"), "the others are named: {}", refused.details);

    app.ok(Op::MembersRemove(api::MembersRemove { device: office.id.clone(), ..Default::default() }));
    assert_eq!(app.devices().len(), 2);
    let changes: Vec<_> = app
        .events
        .lock()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.event {
            Some(event::Event::GroupChanged(s)) => Some(s.copy_ttl_ms),
            _ => None,
        })
        .collect();
    assert_eq!(changes.len(), 5, "admins alone, asking again, admin rights, lifetimes, removal");
    assert_eq!(*changes.last().unwrap(), 600_000);

    let others: Vec<String> = app.devices().iter().filter(|d| !d.self_).map(|d| d.name.clone()).collect();
    let refused = app.call(Op::GroupLeave(Default::default())).unwrap_err();
    assert_eq!(refused.details.lines().collect::<Vec<_>>(), others);
    let close = Op::GroupLeave(api::GroupLeave { close: true, ..Default::default() });
    let R::GroupLeave(left) = app.ok(close) else { panic!() };
    assert!(left.closed, "it stays in the closed group");
    let R::EngineStatus(s) = app.ok(Op::EngineStatus(Default::default())) else { panic!() };
    assert_eq!((s.why.len(), s.why[0].code.as_str()), (1, "group_closed"));
    assert_eq!(
        app.code(Op::MembersRemove(api::MembersRemove { device: mac.id.clone(), ..Default::default() })),
        "group/closed"
    );
    let R::GroupLeave(left) = app.ok(Op::GroupLeave(Default::default())) else { panic!() };
    assert!(!left.closed);
    assert_eq!(app.code(Op::GroupLeave(Default::default())), "group/none");
}

#[test]
fn the_main_device_removes_several_devices_at_once() {
    let mut app = App::new("root");
    let id = |app: &mut App, name: &str| app.devices().into_iter().find(|d| d.name == name).unwrap().id;
    let (mac, office) = (id(&mut app, "Mac"), id(&mut app, "Office PC"));
    let remove = |others| Op::MembersRemove(api::MembersRemove { device: mac.clone(), others });
    assert_eq!(app.code(remove(vec![vec![0; 32]])), "devices/unknown");
    assert_eq!(app.devices().len(), 3, "all of them or none");
    let R::MembersRemove(r) = app.ok(remove(vec![office.clone(), mac.clone()])) else { panic!() };
    assert_eq!((r.device.unwrap().id, r.others.len()), (mac.clone(), 1));
    assert_eq!(app.devices().len(), 1);
}

/// The apps put the tiles as they come, and this device stands first among them.
#[test]
fn this_device_is_the_first_tile() {
    for scenario in ["member", "admin", "root"] {
        let mut a = App::new(scenario);
        let me = a.devices().into_iter().find(|d| d.self_).expect("this device").id;
        let R::DevicesView(view) = a.ok(Op::DevicesView(api::DevicesView {})) else { panic!() };
        let tiles: Vec<_> = view.tiles.into_iter().map(|t| t.tile).collect();
        assert_eq!(tiles[0], Some(api::tile::Tile::Device(me.clone())), "{scenario}");
        assert_eq!(tiles.iter().filter(|t| **t == tiles[0]).count(), 1, "{scenario}: it stands there once");
        assert_eq!(tiles.len(), a.devices().len(), "{scenario}");
    }
}

#[test]
fn a_main_device_without_its_key_leaves_when_the_person_agrees() {
    let leave = |close, without_closing| Op::GroupLeave(api::GroupLeave { close, without_closing });
    let mut app = App::new("root");
    assert_eq!(app.code(leave(false, true)), "group/root_leaves", "its key is there");
    let mut app = App::new("root_key_lost");
    let mac = app.devices().iter().find(|d| d.name == "Mac").unwrap().id.clone();
    assert_eq!(
        app.code(Op::MembersRemove(api::MembersRemove { device: mac, ..Default::default() })),
        "records/key_lost"
    );
    assert_eq!(app.code(leave(false, false)), "group/root_leaves");
    assert_eq!(app.code(leave(true, false)), "records/key_lost");
    let R::GroupLeave(left) = app.ok(leave(false, true)) else { panic!() };
    assert!(!left.closed);
    assert_eq!(app.code(leave(false, false)), "group/none");
}

#[test]
fn a_member_takes_the_main_device_with_its_recovery_key() {
    use api::engine_hello_result::Role;
    let mut app = App::new("member");
    let p = app.open(api::process_open::Kind::ChangeRoot(Default::default()));
    assert!(matches!(p.state.as_ref().unwrap().state, Some(Ps::NeedKey(_))));
    let sheet = api::process_answer::Sheet { sheet: Some(api::process_answer::sheet::Sheet::Text("ABCD".into())) };
    app.answer(&p.process, api::process_answer::Answer::Sheet(sheet)).unwrap();
    let preview = app.process_events().pop().unwrap();
    let Some(Ps::Preview(rows)) = preview.state else { panic!("{preview:?}") };
    assert_eq!(rows.rows.iter().map(|r| r.main).collect::<Vec<_>>(), [false, true, false]);
    // Leaving a device out shows the preview again; the yes is to that list.
    let out = rows.rows[1].device.clone().unwrap().id;
    let leave = api::process_answer::LeaveOut { devices: vec![out] };
    app.answer(&p.process, api::process_answer::Answer::LeaveOut(leave)).unwrap();
    let again = app.process_events().pop().unwrap();
    let Some(Ps::Preview(again)) = again.state else { panic!("{again:?}") };
    assert_eq!(again.rows.iter().map(|r| r.outcome.as_str()).collect::<Vec<_>>(), ["stays", "out", "stays"]);
    let stale = app.answer_at(&p.process, preview.version, api::process_answer::Answer::Confirm(true));
    assert_eq!(stale.unwrap_err().code, "process/stale");
    app.answer(&p.process, api::process_answer::Answer::Confirm(true)).unwrap();
    assert_eq!(app.hello().role, role(Role::Member), "the new recovery key comes first");
    app.answer(&p.process, api::process_answer::Answer::Saved(true)).unwrap();
    let h = app.hello();
    assert_eq!((h.role, app.devices().len()), (role(Role::Root), 2));
    let R::GroupSnapshot(g) = app.ok(Op::GroupSnapshot(Default::default())) else { panic!() };
    assert_eq!(g.root_generation, 2);
}

#[test]
fn a_device_in_no_group_takes_the_group_with_its_recovery_key() {
    use api::engine_hello_result::Role;
    use api::process_answer::{Answer as A, Card};
    let mut app = App::new("no_group");
    let p = app.open(api::process_open::Kind::ChangeRoot(Default::default()));
    app.answer(&p.process, A::Card(Card::default())).unwrap();
    app.answer(&p.process, A::Confirm(true)).unwrap();
    app.answer(&p.process, A::Skip(true)).unwrap();
    let h = app.hello();
    assert_eq!((h.in_group, h.role, app.devices().len()), (true, role(Role::Root), 2));
}

#[test]
fn sync_off_reports_the_standing() {
    let mut app = App::new("member");
    let R::Standing(s) = app.ok(Op::ClipSync(api::ClipSync { on: false, for_ms: 3_600_000 })) else { panic!() };
    assert!(s.sync_off);
    assert_eq!(s.sync_off_until_ms, cbb_engine::fake::NOW_MS + 3_600_000);
    let events = app.events.lock().unwrap();
    assert!(matches!(events.last().unwrap().event, Some(event::Event::ClipStanding(_))));
}

#[test]
fn files_wait_until_the_person_has_them() {
    let mut app = App::new("member");
    let list = |app: &mut App| match app.ok(Op::ClipFiles(api::ClipFiles {})) {
        R::ClipFiles(f) => f.files,
        r => panic!("{r:?}"),
    };
    let files = list(&mut app);
    assert_eq!((files.len(), files[0].parts.len()), (1, 2));
    let id = files[0].id.clone();
    let save = Op::ClipMedia(api::ClipMedia { copy: id.clone(), into: "/tmp/new/".into(), max: 0 });
    let R::ClipMedia(m) = app.ok(save.clone()) else { panic!() };
    assert_eq!(m.parts[0].file, "/tmp/new/Trip/beach.jpg");
    let took = Op::ClipFilesTook(api::ClipFilesTook { id });
    app.ok(took.clone());
    assert_eq!(list(&mut app), []);
    assert_eq!(app.call(took).unwrap_err().code, "clip/gone");
    assert_eq!(app.call(save).unwrap_err().code, "clip/no_media");
}

/// Files that go to another device move by a tenth; while its answer is held, half of
/// them are there.
#[test]
fn files_on_their_way_are_told() {
    let events = Arc::new(Mutex::new(Vec::new()));
    let e = events.clone();
    let cfg = api::engine_config::Fake { scenario: "member".into(), step_ms: 0 };
    let fake = Fake::new(&cfg, "Pixel 10", "android", Arc::new(move |ev| e.lock().unwrap().push(ev))).unwrap();
    let fake = Arc::new(fake);
    let Ok(R::DevicesList(l)) = fake.call(Op::DevicesList(api::DevicesList { offline: false })) else { panic!() };
    let to = l.devices.iter().find(|d| d.actions.iter().any(|a| a == "send_files")).unwrap();
    let parts = vec![api::MediaPart { path: "a".into(), data: vec![1; 1000], ..Default::default() }];
    let send = Op::ClipSendMedia(api::ClipSendMedia { parts, device: to.id.clone(), ..Default::default() });
    let moving = || match fake.call(Op::ClipFiles(api::ClipFiles {})) {
        Ok(R::ClipFiles(f)) => f.moving,
        r => panic!("{r:?}"),
    };
    for (yes, last) in [(true, 900), (false, 500)] {
        events.lock().unwrap().clear();
        fake.hold_answers();
        let (f, op) = (fake.clone(), send.clone());
        let asked = std::thread::spawn(move || f.call(op));
        while moving().first().is_none_or(|f| f.done < 500) {
            std::thread::yield_now();
        }
        let half = moving();
        assert_eq!((half.len(), half[0].done, half[0].total, half[0].incoming), (1, 500, 1000, false));
        assert_eq!(half[0].device.as_ref().unwrap().id, to.id);
        fake.answer_now(yes);
        assert_eq!(asked.join().unwrap().is_ok(), yes);
        assert_eq!(moving(), []);
        let done: Vec<_> = std::mem::take(&mut *events.lock().unwrap())
            .into_iter()
            .filter_map(|e| if let Some(event::Event::ClipFilesMoving(m)) = e.event { Some(m.moving) } else { None })
            .map(|m| m.first().map(|f| f.done))
            .collect();
        let want = (0..=last / 100).map(|n| Some(n * 100)).chain([None]).collect::<Vec<_>>();
        assert_eq!(done, want);
    }
}

#[test]
fn processes_step_by_themselves_when_asked() {
    let events = Arc::new(Mutex::new(Vec::new()));
    let (tx, rx) = std::sync::mpsc::channel();
    let e = events.clone();
    // The event is kept before the test is woken, so that it counts it.
    let sink: Events = Arc::new(move |ev: api::Event| {
        let done = matches!(&ev.event, Some(event::Event::Process(s)) if matches!(s.state, Some(Ps::Done(_))));
        e.lock().unwrap().push(ev);
        if done {
            let _ = tx.send(());
        }
    });
    let cfg = api::engine_config::Fake { scenario: "no_group".into(), step_ms: 1 };
    let fake = Fake::new(&cfg, "", "ios", sink).unwrap();
    let d = Dispatcher::new(Arc::new(fake), api::ErrorMode::Debug, Arc::new(|_: &str| {}));
    let join = api::process_open::Join {
        code: Some(api::process_open::join::Code::Qr("cbb://pair?x".into())),
        ..Default::default()
    };
    let op =
        Op::ProcessOpen(api::ProcessOpen { kind: Some(api::process_open::Kind::Join(join)), ..Default::default() });
    d.call(api::Request { api: API, id: 1, op: Some(op), ..Default::default() });
    rx.recv_timeout(std::time::Duration::from_secs(30)).expect("the join ends by itself");
    assert_eq!(events.lock().unwrap().len(), 2);
}

#[test]
fn what_the_fake_cannot_do_is_unavailable() {
    let mut app = App::new("root");
    let e = app.call(Op::HostQrRead(Default::default())).unwrap_err();
    assert_eq!((e.code.as_str(), e.kind), ("engine/unavailable", api::error::Kind::Unavailable as i32));
}

#[test]
fn an_invitation_reads_before_joining() {
    let mut app = App::new("no_group");
    let read = |app: &mut App, t: &str| app.call(Op::ProcessReadInvite(api::ProcessReadInvite { invite: t.into() }));
    let Ok(R::ProcessReadInvite(_)) = read(&mut app, "cbb://join#any") else { panic!() };
    assert_eq!(read(&mut app, "hello").unwrap_err().code, "join/not_invite");
}

#[test]
fn a_bug_report_waits_for_the_answer() {
    let mut app = App::new("member");
    let status = |app: &mut App| match app.ok(Op::EngineStatus(Default::default())) {
        R::EngineStatus(s) => s.bug,
        r => panic!("{r:?}"),
    };
    assert!(!status(&mut app));
    let report = api::EngineBugReport {
        kind: "panic".into(),
        error: Some(api::Error { code: "app/panic".into(), details: "the screen broke".into(), ..Default::default() }),
        ..Default::default()
    };
    let R::EngineBug(b) = app.ok(Op::EngineBugReport(report)) else { panic!() };
    assert_eq!((b.action.as_str(), b.details.as_str()), ("ask", "the screen broke"));
    assert!(status(&mut app));
    app.ok(Op::EngineBugAnswer(api::EngineBugAnswer { allow: false, always: false }));
    let R::EngineBug(none) = app.ok(Op::EngineBug(Default::default())) else { panic!() };
    assert!(none.report.is_empty() && !status(&mut app));
    let R::HostBugOutbox(out) = app.ok(Op::HostBugOutbox(Default::default())) else { panic!() };
    assert!(out.posts.is_empty());
    assert_eq!(app.code(Op::HostBugSent(Default::default())), "bug/unknown");
}

#[test]
fn a_device_the_apps_own_link_reaches_shows_online_and_near() {
    let mut app = App::new("member");
    let office = app.devices().into_iter().find(|d| d.name == "Office PC").unwrap();
    let mac = app.devices().into_iter().find(|d| d.name == "Mac").unwrap();
    let me = app.devices().into_iter().find(|d| d.self_).unwrap();
    assert!(!office.online && !office.near);
    let online = |app: &mut App| -> Vec<String> {
        match app.ok(Op::DevicesList(api::DevicesList { offline: false })) {
            R::DevicesList(l) => l.devices.into_iter().map(|d| d.name).collect(),
            r => panic!("{r:?}"),
        }
    };
    assert!(!online(&mut app).contains(&office.name));

    let changes = |app: &App| {
        app.events.lock().unwrap().iter().filter(|e| matches!(e.event, Some(event::Event::GroupChanged(_)))).count()
    };
    let near = |devices: Vec<Vec<u8>>| Op::HostNear(api::HostNear { devices });
    app.ok(near(vec![office.id.clone(), mac.id.clone(), me.id.clone()]));
    assert_eq!(changes(&app), 1, "the screens read the list again");
    let devices = app.devices();
    let office_now = devices.iter().find(|d| d.id == office.id).unwrap();
    assert!(office_now.online && office_now.near);
    // Seen by the group already, or this device itself: not "near".
    assert!(!devices.iter().find(|d| d.id == mac.id).unwrap().near);
    assert!(!devices.iter().find(|d| d.self_).unwrap().near);
    assert!(online(&mut app).contains(&office.name));

    app.ok(near(vec![office.id.clone(), mac.id.clone(), me.id.clone()]));
    assert_eq!(changes(&app), 1, "the same list changes nothing");

    app.ok(near(Vec::new()));
    assert_eq!(changes(&app), 2);
    let office_now = app.devices().into_iter().find(|d| d.id == office.id).unwrap();
    assert!(!office_now.online && !office_now.near, "reachable only by a push is offline");
}

#[test]
fn a_device_shows_its_own_code_and_the_main_device_takes_it() {
    use api::process_open::{AddDevice, Join, join::Code};
    let mut app = App::new("no_group");
    let by = |code| api::process_open::Kind::Join(Join { code: Some(code), ..Default::default() });
    let p = app.open(by(Code::OwnCode(Default::default())));
    let Some(Ps::ShowCode(own)) = p.state.unwrap().state else { panic!() };
    assert!(own.qr.starts_with("cbb://joiner?") && own.digits.len() == 8);
    let s = app.next(&p.process, 1);
    assert!(matches!(s.state, Some(Ps::SentToRoot(_))), "{s:?}");
    let digits = Op::ProcessOpen(api::ProcessOpen {
        kind: Some(by(Code::Digits(own.digits.clone()))),
        replaces: p.process.clone(),
    });
    assert_eq!(app.code(digits), "join/host_digits");

    let mut root = App::new("root");
    let mut first = |joiner: &str, digits: &str| {
        let a = AddDevice { joiner: joiner.into(), digits: digits.into(), ..Default::default() };
        let opened = root.open(api::process_open::Kind::AddDevice(a));
        opened.state.unwrap().state.unwrap()
    };
    assert!(matches!(first(&own.qr, ""), Ps::Connecting(_)));
    assert!(matches!(first("", &own.digits), Ps::Connecting(_)));
    let Ps::Failed(f) = first("", "00000000") else { panic!() };
    assert!(f.retry && f.error.unwrap().code == "join/wrong_digits");
}

#[test]
fn an_admin_takes_a_code_to_the_main_device() {
    use api::process_open::{AddDevice, AdmitRequest, Kind};
    use api::process_state::carried::Stage;
    let mut root = App::new("root");
    let request = |r: &str| Kind::AdmitRequest(AdmitRequest { request: r.into() });
    let open = |kind| Op::ProcessOpen(api::ProcessOpen { kind: Some(kind), ..Default::default() });
    assert_eq!(root.code(open(request("another"))), "join/request_over");
    let p = root.open(request("fake"));
    let Some(Ps::Confirm(c)) = p.state.unwrap().state else { panic!() };
    assert!(c.accepted_by.is_some(), "{c:?}");
    root.answer(&p.process, api::process_answer::Answer::Confirm(false)).unwrap();
    let s = root.next(&p.process, 1);
    assert!(matches!(&s.state, Some(Ps::Closed(c)) if c.reason == "refused"), "{s:?}");

    let mut admin = App::new("admin");
    assert_eq!(admin.code(open(request("fake"))), "rights/not_root");
    let p = admin.open(Kind::AddDevice(Default::default()));
    assert!(matches!(p.state.unwrap().state, Some(Ps::NeedCode(_))));
    let code = AddDevice { digits: "12345678".into(), ..Default::default() };
    let p = admin.open(Kind::AddDevice(code));
    let Some(Ps::Carried(c)) = p.state.unwrap().state else { panic!() };
    assert_eq!(c.stage(), Stage::Looks);
    let s = admin.next(&p.process, 1);
    assert!(matches!(&s.state, Some(Ps::Carried(c)) if c.stage() == Stage::Asks && c.name == "Pixel"), "{s:?}");
    let s = admin.next(&p.process, s.version);
    assert!(matches!(&s.state, Some(Ps::Done(d)) if d.admitted_by.as_ref().unwrap().name == "Mac"), "{s:?}");
}

/// What the platform says is for the engine alone: no screen changes by it.
#[test]
fn the_fake_hears_the_platform() {
    for scenario in ["no_group", "member", "root"] {
        let mut app = App::new(scenario);
        app.ok(Op::HostPause(Default::default()));
        app.ok(Op::HostResume(Default::default()));
        app.ok(Op::HostNetwork(Default::default()));
        assert!(app.events.lock().unwrap().is_empty(), "{scenario}");
    }
}
