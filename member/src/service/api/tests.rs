// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::super::world::{HOST, ONE, PATIENCE, TWO, World};
use super::*;

/// An app on one connection to the service's socket, the admin socket when
/// admin.
struct App {
    conn: UnixStream,
    id: u64,
}

impl App {
    fn new(svc: &Arc<Service>, admin: bool) -> App {
        let (cli, srv) = UnixStream::pair().unwrap();
        let svc = svc.clone();
        std::thread::spawn(move || svc.serve(srv, admin));
        App { conn: cli, id: 0 }
    }

    fn send(&mut self, op: Op) -> api::Response {
        self.id += 1;
        let r = api::Request { api: cbb_api::API, id: self.id, op: Some(op), ..Default::default() };
        write_frame(&mut self.conn, &r.encode_to_vec()).unwrap();
        let b = read_frame(&mut self.conn, None).unwrap().unwrap();
        let a = api::Response::decode(b.as_slice()).unwrap();
        assert_eq!(a.id, self.id);
        a
    }

    fn ok(&mut self, op: Op) -> R {
        match self.send(op).result.unwrap() {
            R::Error(e) => panic!("{} {}: {}", e.code, e.message, e.details),
            r => r,
        }
    }

    fn error(&mut self, op: Op) -> api::Error {
        match self.send(op).result.unwrap() {
            R::Error(e) => e,
            r => panic!("not an error: {r:?}"),
        }
    }

    fn event(&mut self) -> api::Event {
        self.conn.set_read_timeout(Some(PATIENCE)).unwrap();
        let b = read_frame(&mut self.conn, None).unwrap().unwrap();
        api::Event::decode(b.as_slice()).unwrap()
    }
}

#[test]
fn frames_are_bounded() {
    let mut b = Vec::new();
    write_frame(&mut b, b"abc").unwrap();
    assert_eq!(b, [0, 0, 0, 3, b'a', b'b', b'c']);
    assert_eq!(read_frame(&mut &b[..], None).unwrap().unwrap(), b"abc");
    assert_eq!(read_frame(&mut &b[1..], Some(0)).unwrap().unwrap(), b"abc");
    assert!(read_frame(&mut &[][..], None).unwrap().is_none());
    assert!(read_frame(&mut &[0, 0, 0, 0][..], None).is_err());
    let over = u32::try_from(FRAME_MAX + 1).unwrap().to_be_bytes();
    assert!(read_frame(&mut &over[..], None).is_err());
    assert!(read_frame(&mut &[0, 0, 0, 5, 1][..], None).is_err());
    assert!(write_frame(&mut Vec::new(), &vec![0; FRAME_MAX + 1]).is_err());
}

#[test]
fn an_app_runs_on_the_service_socket() {
    let mut w = World::with("api", ONE, &[HOST, TWO]);
    let mut app = App::new(&w.svc, false);
    let R::EngineHello(h) = app.ok(Op::EngineHello(Default::default())) else { panic!("no hello") };
    assert_eq!((h.core.as_str(), h.place.as_str(), h.api), ("cpb", "service", cbb_api::API));
    assert!(h.in_group);
    assert!(h.capabilities.iter().any(|c| c == cbb_engine::capability::PASTE_RECEIVE));
    assert!(!h.capabilities.iter().any(|c| c == cbb_engine::capability::MEDIA_SEND));

    let R::EngineStatus(s) = app.ok(Op::EngineStatus(Default::default())) else { panic!("no status") };
    assert_eq!(s.device.unwrap().id, w.id(ONE));
    assert!(!s.group.is_empty() && !s.paste.unwrap().on);
    assert!(!s.bug && s.update.is_empty(), "nothing broke and no newer release");

    // No bug report waits: an empty report, and the answer changes nothing.
    let R::EngineBug(bug) = app.ok(Op::EngineBug(Default::default())) else { panic!("no bug answer") };
    assert!(bug.report.is_empty() && bug.action.is_empty());
    assert!(matches!(app.ok(Op::EngineBugAnswer(api::EngineBugAnswer { allow: false, always: false })), R::Done(_)));
    // The Mac app files its own break as the phones do; this build has no
    // robot key, so the core skips it and none waits.
    let report = api::EngineBugReport {
        kind: "error".into(),
        error: Some(api::Error { code: "app/broke".into(), details: "the window broke".into(), ..Default::default() }),
        app: "mac".into(),
        ..Default::default()
    };
    let R::EngineBug(bug) = app.ok(Op::EngineBugReport(report)) else { panic!("no bug answer") };
    assert!(["ask", ""].contains(&bug.action.as_str()), "{bug:?}");

    let R::DevicesList(d) = app.ok(Op::DevicesList(api::DevicesList { offline: true })) else { panic!() };
    assert_eq!((d.devices.len(), d.devices.iter().filter(|d| d.self_).count()), (3, 1));
    let R::GroupSnapshot(g) = app.ok(Op::GroupSnapshot(Default::default())) else { panic!() };
    assert_eq!((g.group, g.copy_ttl_ms, g.secret_ttl_ms), (s.group, 300_000, 60_000));

    // A copy of another device comes as an event, on a connection of its
    // own, and one sent here goes to the group.
    let mut events = App::new(&w.svc, false);
    assert!(matches!(events.ok(Op::EventsSubscribe(Default::default())), R::Done(_)));
    w.group.copy(TWO, "over");
    w.until("the copy is the group's", |_| {
        let R::ClipCurrent(c) = app.ok(Op::ClipCurrent(Default::default())) else { panic!() };
        c.copy.filter(|c| c.text == "over")
    });
    let arrived = loop {
        if let Some(E::ClipArrived(c)) = events.event().event {
            break c;
        }
    };
    assert_eq!((arrived.text.as_str(), arrived.origin.unwrap().id), ("over", w.id(TWO)));
    w.group.now += 1_000;
    let mine = Op::ClipSend(api::ClipSend { text: "mine".into(), secret: false });
    let sent = std::thread::scope(|s| {
        let asked = s.spawn(|| app.ok(mine));
        w.until("the copy went", |_| asked.is_finished().then_some(()));
        asked.join().unwrap()
    });
    let R::ClipSend(sent) = sent else { panic!() };
    assert_eq!(sent.copy.unwrap().text, "mine");
    w.until("the others have it", |w| {
        [HOST, TWO].into_iter().all(|d| w.group.shown(d).as_deref() == Some("mine")).then_some(())
    });
    let e = app.error(Op::ClipSend(api::ClipSend { text: String::new(), secret: false }));
    assert_eq!(e.code, "clip/text");

    // The service opens no file and makes no folder for a program: images and
    // files go over the control socket.
    let mut admin = App::new(&w.svc, true);
    for app in [&mut app, &mut admin] {
        for op in [Op::ClipMedia(Default::default()), Op::ClipSendMedia(Default::default())] {
            assert_eq!(app.error(op).code, "engine/unavailable");
        }
    }
    // What CBB has not written on the bus says so.
    let away = Op::AwayRelays(api::AwayRelays { relays: vec!["relay.example:443".into()], consent: true });
    assert_eq!(admin.error(away).code, "engine/not_written");
    // A command to another device goes over the admin socket only.
    let off = api::command_send::Command::PasteOff(Default::default());
    let off = Op::CommandSend(api::CommandSend { device: w.id(TWO), command: Some(off) });
    assert_eq!(app.error(off).code, "core/refused");
    // The person's own switch needs no confirmation.
    let R::Standing(s) = app.ok(Op::ClipSync(api::ClipSync { on: false, for_ms: 0 })) else { panic!() };
    assert!(s.sync_off && s.sync_off_until_ms == 0);
    let R::Standing(s) = app.ok(Op::ClipSync(api::ClipSync { on: true, for_ms: 0 })) else { panic!() };
    assert!(!s.sync_off);

    // Operations of the phones' apps are unavailable, and bytes that are no
    // request are refused.
    let e = app.error(Op::HostPushKey(Default::default()));
    assert_eq!(e.kind, api::error::Kind::Unavailable as i32);
    write_frame(&mut app.conn, &[0xff, 0xff]).unwrap();
    let r = api::Response::decode(read_frame(&mut app.conn, None).unwrap().unwrap().as_slice()).unwrap();
    assert!(matches!(r.result, Some(R::Error(e)) if e.code == "api/decode"));
}

/// On the control socket a process begins only once the person confirmed it,
/// and an ID that no process has opens none. The admin socket needs nobody.
#[test]
fn a_process_begins_past_the_gate() {
    use api::process_open::{AddDevice, AdmitRequest, CreateGroup, Join, Kind, join};
    let (host, alone) = (World::with("api-open", HOST, &[ONE]), World::alone("api-open-alone"));
    let add = AddDevice { digits: "55667788".into(), ..Default::default() };
    let own = Join { code: Some(join::Code::OwnCode(join::OwnCode {})), ..Default::default() };
    let request = AdmitRequest { request: "r1".into() };
    let kinds = [
        (&host, Kind::AddDevice(add)),
        (&host, Kind::AdmitRequest(request)),
        (&alone, Kind::Join(own)),
        (&alone, Kind::CreateGroup(CreateGroup { keys_in_file: true, ..Default::default() })),
    ];
    for (w, kind) in kinds {
        let (mut app, mut admin) = (App::new(&w.svc, false), App::new(&w.svc, true));
        let open =
            |replaces: &str| Op::ProcessOpen(api::ProcessOpen { kind: Some(kind.clone()), replaces: replaces.into() });
        let e = app.error(open(""));
        assert_eq!(e.code, "core/refused", "{kind:?}: {e:?}");
        assert_eq!(app.error(open("another")).code, "process/unknown", "{kind:?}");
        // A computer with no network joins nothing, which the engine says.
        match admin.send(open("")).result.unwrap() {
            R::ProcessOpen(p) => drop(admin.ok(Op::ProcessClose(api::ProcessClose { process: p.process }))),
            R::Error(e) if matches!(kind, Kind::Join(_)) => assert_eq!(e.code, "join/no_network"),
            // No admin brought a code here.
            R::Error(e) if matches!(kind, Kind::AdmitRequest(_)) => assert_eq!(e.code, "join/request_over"),
            r => panic!("{r:?}"),
        }
    }
}

/// On the control socket only who began a process goes on with it, and nobody
/// once it ended.
#[test]
fn another_process_takes_the_place_of_one_that_goes_on() {
    let w = World::with("api-replaces", HOST, &[ONE]);
    let (mut app, mut admin) = (App::new(&w.svc, false), App::new(&w.svc, true));
    let open = |replaces: &str| {
        let add = api::process_open::AddDevice { digits: "55667788".into(), ..Default::default() };
        let kind = Some(api::process_open::Kind::AddDevice(add));
        Op::ProcessOpen(api::ProcessOpen { kind, replaces: replaces.into() })
    };
    let next = |id: &str| Op::ProcessNext(api::ProcessNext { process: id.into(), ..Default::default() });
    let R::ProcessOpen(p) = admin.ok(open("")) else { panic!() };
    assert_eq!(app.error(open("another")).code, "process/unknown");
    let R::ProcessOpen(q) = app.ok(open(&p.process)) else { panic!() };
    assert_eq!(app.error(open(&p.process)).code, "process/unknown");
    app.ok(Op::ProcessClose(api::ProcessClose { process: q.process.clone() }));
    assert_eq!(app.error(open(&q.process)).code, "process/unknown");
    assert_eq!(admin.error(next(&q.process)).code, "process/unknown");
}

/// A change of the group needs the person at the screen on the control
/// socket: the gate refuses it before the engine hears of it; on the admin
/// socket it goes to the engine. `host.admin.confirm` says how the person
/// confirms a request, and none where it needs nobody.
#[test]
fn a_change_of_the_group_passes_the_gate_first() {
    let w = World::with("api-gate", HOST, &[ONE]);
    let (mut app, mut admin) = (App::new(&w.svc, false), App::new(&w.svc, true));
    let remove = Op::MembersRemove(api::MembersRemove { device: w.id(ONE), ..Default::default() });
    let e = app.error(remove.clone());
    assert_eq!(e.kind, api::error::Kind::Refused as i32, "{e:?}");
    let has = |w: &World| w.svc.devices().unwrap().iter().any(|d| d.id == hex(&w.id(ONE)));
    assert!(has(&w), "the gate let it through");
    let R::MembersRemove(r) = admin.ok(remove.clone()) else { panic!() };
    assert_eq!(r.device.unwrap().id, w.id(ONE));
    assert!(!has(&w));

    let confirm = |app: &mut App, op: Option<Op>| {
        let request = api::Request { api: cbb_api::API, op, ..Default::default() }.encode_to_vec();
        app.send(Op::HostAdminConfirm(api::HostAdminConfirm { request })).result.unwrap()
    };
    let R::HostAdminConfirm(c) = confirm(&mut admin, Some(remove.clone())) else { panic!() };
    assert_eq!(c.answer, "none", "nothing to confirm on the admin socket");
    let R::HostAdminConfirm(c) = confirm(&mut app, Some(remove)) else { panic!() };
    assert!(c.answer != "none" && c.action.starts_with("cbb remove"), "{c:?}");
    if cfg!(target_os = "linux") {
        assert_eq!(c.answer, "process");
    }
    let relay = Op::CommandSend(api::CommandSend {
        device: vec![1; 32],
        command: Some(api::command_send::Command::Relay(Default::default())),
    });
    for own in [Op::ClipSync(api::ClipSync { on: true, for_ms: 0 }), relay] {
        let R::HostAdminConfirm(c) = confirm(&mut app, Some(own.clone())) else { panic!() };
        assert_eq!(c.answer, "none", "{own:?}");
    }
    let R::Error(e) = confirm(&mut app, None) else { panic!() };
    assert_eq!(e.code, "api/args");
    let e = app.error(Op::HostAdminConfirm(api::HostAdminConfirm { request: vec![0xff, 0xff] }));
    assert_eq!(e.code, "api/decode");
}

#[test]
fn a_program_that_is_not_cbb_gets_one_refusal() {
    let w = World::alone("api-client");
    let svc = w.svc.clone();
    let (mut cli, mut srv) = UnixStream::pair().unwrap();
    let server = std::thread::spawn(move || {
        let mut mark = [0u8; 1];
        srv.read_exact(&mut mark).unwrap();
        assert_eq!(mark[0], FRAME_MARK);
        let out = srv.try_clone().unwrap();
        serve_checked(&svc, srv, out, false, 0, |_| Err("a stranger".into()));
    });
    let r =
        api::Request { api: cbb_api::API, id: 9, op: Some(Op::ClipCurrent(Default::default())), ..Default::default() };
    write_frame(&mut cli, &r.encode_to_vec()).unwrap();
    let b = read_frame(&mut cli, None).unwrap().unwrap();
    let a = api::Response::decode(b.as_slice()).unwrap();
    let Some(R::Error(e)) = a.result else { panic!("{a:?}") };
    assert_eq!((a.id, e.code.as_str(), e.kind), (9, "api/client", api::error::Kind::Refused as i32));
    assert_eq!(e.details, "a stranger");
    // Nothing more: the connection closes.
    server.join().unwrap();
    assert!(read_frame(&mut cli, None).unwrap().is_none());
    assert!(w.said("api/client") && w.said("a stranger"));
}

/// The request of the JSON table an operation runs as (docs/core-api.md,
/// "The JSON table"): its op and the fields it carries.
fn request(op: Op) -> (Value, Vec<u8>) {
    let (h, payload) = request_of(&op).unwrap_or_else(|e| panic!("{op:?}: {}", e.message)).expect("a request");
    (serde_json::to_value(&h).unwrap(), payload)
}

fn refusal(op: Op) -> api::Error {
    match request_of(&op) {
        Err(e) => e,
        Ok(r) => panic!("{op:?} was taken as {r:?}"),
    }
}

/// Each operation of the app API that the JSON table carries is its
/// request there, which the gate asks about and this computer's own run as (docs/core-api.md): the TV remote (`remote`, a Roku with
/// `value: "roku"`), the Bluetooth keyboard, the remote commands, being a
/// hub, the processes. An operation that must say what it does and does
/// not, or reaches a server on the internet without the person's consent
/// (the protos' `consent`), is refused before anything runs; one the
/// table has no request for is none.
#[test]
fn operations_run_as_the_json_tables_requests() {
    use api::computer_tv::{self as tv, Op as Tv};
    let dev = vec![0xab; 16];
    let hexdev = "ab".repeat(16);

    let (h, _) = request(Op::ComputerTv(api::ComputerTv {
        op: Some(Tv::Add(tv::Add {
            address: "192.168.1.30".into(),
            kind: "roku".into(),
            name: "Den".into(),
            consent: true,
        })),
    }));
    assert_eq!(
        (h["op"].as_str(), h["name"].as_str(), h["value"].as_str()),
        (Some("remote"), Some("add"), Some("roku"))
    );
    assert_eq!(
        (h["address"].as_str(), h["new_name"].as_str(), h["consent"].as_bool()),
        (Some("192.168.1.30"), Some("Den"), Some(true))
    );
    let (h, _) = request(Op::ComputerTv(api::ComputerTv {
        op: Some(Tv::Add(tv::Add { address: "192.168.1.31".into(), kind: "android".into(), ..Default::default() })),
    }));
    assert_eq!(h["value"].as_str().unwrap_or_default(), "", "an Android TV is the default kind");
    let (h, payload) = request(Op::ComputerTv(api::ComputerTv {
        op: Some(Tv::Type(tv::Type { name: "Den".into(), text: "hello".into() })),
    }));
    assert_eq!(
        (h["name"].as_str(), h["value"].as_str(), payload.as_slice()),
        (Some("type"), Some("Den"), &b"hello"[..])
    );
    for (op, name) in [
        (Tv::List(Default::default()), ""),
        (Tv::Code("12AB34".into()), "code"),
        (Tv::Cancel(Default::default()), "cancel"),
        (Tv::Remove("Den".into()), "remove"),
        (Tv::Pastes(tv::Pastes { name: "Den".into(), on: true }), "pastes"),
    ] {
        let (h, _) = request(Op::ComputerTv(api::ComputerTv { op: Some(op) }));
        assert_eq!((h["op"].as_str(), h["name"].as_str().unwrap_or_default()), (Some("remote"), name));
    }
    assert_eq!(refusal(Op::ComputerTv(api::ComputerTv { op: None })).code, "api/args");

    use api::computer_keyboard::{Op as Kb, Settings};
    let (h, _) = request(Op::ComputerKeyboard(api::ComputerKeyboard {
        op: Some(Kb::On(Settings { layout: "ru".into(), rate: 20, pastes: true })),
    }));
    assert_eq!((h["op"].as_str(), h["name"].as_str()), (Some("keyboard"), Some("on")));
    assert_eq!(h["keyboard"], json!({ "layout": "ru", "rate": 20, "pastes": true }));
    let (h, payload) = request(Op::ComputerKeyboard(api::ComputerKeyboard { op: Some(Kb::Type("typed".into())) }));
    assert_eq!((h["name"].as_str(), payload.as_slice()), (Some("type"), &b"typed"[..]));
    for (op, name) in [
        (Kb::Status(Default::default()), ""),
        (Kb::Off(Default::default()), "off"),
        (Kb::Pair(Default::default()), "pair"),
    ] {
        let (h, _) = request(Op::ComputerKeyboard(api::ComputerKeyboard { op: Some(op) }));
        assert_eq!((h["op"].as_str(), h["name"].as_str().unwrap_or_default()), (Some("keyboard"), name));
    }
    assert_eq!(refusal(Op::ComputerKeyboard(api::ComputerKeyboard { op: None })).code, "api/args");

    use api::command_send::{Command as C, Mute, Paste, paste::What};
    let send = |c: C| Op::CommandSend(api::CommandSend { device: dev.clone(), command: Some(c) });
    for (c, op) in [
        (C::Mute(Mute { for_ms: 60_000 }), "mute"),
        (C::Unmute(Default::default()), "unmute"),
        (C::SyncOff(Default::default()), "sync"),
        (C::SyncOn(Default::default()), "sync"),
        (C::PasteOff(Default::default()), "paste_receive"),
        (C::ActionsOff(Default::default()), "actions_off"),
        (C::AwayOff(Default::default()), "away"),
    ] {
        let (h, _) = request(send(c));
        assert_eq!((h["op"].as_str(), h["device"].as_str()), (Some(op), Some(hexdev.as_str())));
    }
    let (h, payload) =
        request(send(C::Paste(Paste { what: Some(What::Text("pw".into())), secret: true, r#type: true, enter: true })));
    assert_eq!(
        (h["op"].as_str(), h["kind"].as_str(), h["method"].as_str(), h["enter"].as_bool()),
        (Some("paste_on"), Some("secret"), Some("type"), Some(true))
    );
    assert_eq!(payload, b"pw");
    let (h, payload) = request(send(C::Paste(Paste { what: Some(What::Copy(vec![1])), ..Default::default() })));
    assert_eq!((h["kind"].as_str(), h["method"].as_str(), payload.len()), (Some("media"), Some("paste"), 0));
    assert_eq!(refusal(send(C::Paste(Paste::default()))).code, "api/args");
    assert_eq!(refusal(Op::CommandSend(api::CommandSend { device: dev.clone(), command: None })).code, "api/args");
    assert!(request_of(&send(C::Attest(Default::default()))).unwrap().is_none(), "a computer proves nothing");

    // on the internet only with the person's consent.
    assert_eq!(refusal(Op::AwaySet(api::AwaySet { on: true, consent: false })).code, "away/consent");
    let (h, _) = request(Op::AwaySet(api::AwaySet { on: false, consent: false }));
    assert_eq!((h["op"].as_str(), h["name"].as_str()), (Some("away"), Some("off")));
    assert_eq!(
        refusal(Op::AwayRelays(api::AwayRelays { relays: vec!["relay.example:443".into()], consent: false })).code,
        "away/consent"
    );
    let (h, _) = request(Op::AwayRelays(api::AwayRelays { relays: Vec::new(), consent: false }));
    assert_eq!(h["name"].as_str(), Some("relay"));
    let (h, _) = request(Op::AwayServe(api::AwayServe {
        device: dev.clone(),
        on: true,
        port: 8443,
        consent: true,
        ..Default::default()
    }));
    assert_eq!(
        (h["op"].as_str(), h["name"].as_str(), h["device"].as_str()),
        (Some("away"), Some("hub"), Some(hexdev.as_str()))
    );
    assert_eq!(h["consent"].as_bool(), Some(true));
    let (h, _) = request(Op::AwayServe(api::AwayServe {
        on: true,
        addrs: vec!["203.0.113.9:8764".into()],
        ..Default::default()
    }));
    assert_eq!(h["addrs"], json!(["203.0.113.9:8764"]));
    let (h, _) = request(Op::AwayServe(api::AwayServe::default()));
    assert_eq!((h["name"].as_str(), h["device"].as_str().unwrap_or_default()), (Some("hub-off"), ""));

    use api::process_open::{self as po, Kind as Pk, join::Code};
    let open = |k: Pk| Op::ProcessOpen(api::ProcessOpen { kind: Some(k), ..Default::default() });
    let join = |code: Code, consent: bool| open(Pk::Join(po::Join { code: Some(code), name: "Desk".into(), consent }));
    // The gate asks whether this device may join; the code goes to the
    // engine alone.
    for code in [Code::Digits("123456".into()), Code::Qr("cbb://pair?x".into()), Code::OwnCode(Default::default())] {
        let (h, _) = request(join(code, false));
        assert_eq!((h["op"].as_str(), h.get("code"), h.get("invite")), (Some("join"), None, None));
    }
    assert_eq!(refusal(join(Code::Invite("cbb:invite".into()), false)).code, "away/consent");
    assert_eq!(request(join(Code::Invite("cbb:invite".into()), true)).0["op"], "join");
    let (h, _) = request(open(Pk::Invite(po::Invite { expires_s: 600, hub: dev.clone() })));
    assert_eq!(
        (h["op"].as_str(), h["expires"].as_u64(), h["device"].as_str()),
        (Some("invite"), Some(600), Some(hexdev.as_str()))
    );
    // An invitation names no kind of device.
    let (h, _) = request(open(Pk::Invite(po::Invite::default())));
    assert!(h.get("kind").is_none(), "{h}");
    // The answer to an admin's request lets a device in as well.
    let (h, _) = request(open(Pk::AdmitRequest(po::AdmitRequest { request: "r1".into() })));
    assert_eq!((h["op"].as_str(), h["code"].as_str()), (Some("pair"), Some("r1")));
    assert_eq!(refusal(Op::ProcessOpen(api::ProcessOpen { kind: None, ..Default::default() })).code, "api/args");
    // A new group: `new`, with no fields.
    let (h, _) = request(open(Pk::CreateGroup(Default::default())));
    assert_eq!(h["op"].as_str(), Some("new"));

    // Quick actions: `action_on` with `name` and `device`, `action_remove`
    // with `name`.
    let (h, _) = request(send(C::Action(api::command_send::Action { id: "lock".into() })));
    assert_eq!(
        (h["op"].as_str(), h["name"].as_str(), h["device"].as_str()),
        (Some("action_on"), Some("lock"), Some(hexdev.as_str()))
    );
    let (h, _) = request(Op::ActionsRemove(api::ActionsRemove { id: "lock".into() }));
    assert_eq!((h["op"].as_str(), h["name"].as_str()), (Some("action_remove"), Some("lock")));

    // The group's settings.
    let (h, _) = request(Op::GroupLifetimes(api::GroupLifetimes { copy_ms: Some(300_000), secret_ms: None }));
    assert_eq!((h["op"].as_str(), h["value"].as_str()), (Some("ttl"), Some("300000ms -")));
    let (h, _) = request(Op::GroupKeyLevel(api::GroupKeyLevel { level: api::KeyLevel::KeyHardware as i32 }));
    assert_eq!(h["value"].as_str(), Some("hardware"));
    assert_eq!(refusal(Op::GroupKeyLevel(api::GroupKeyLevel { level: 999 })).code, "api/args");
    let (h, _) = request(Op::DevicesDisplayName(api::DevicesDisplayName { device: dev.clone(), name: "Den".into() }));
    assert_eq!((h["op"].as_str(), h["name"].as_str()), (Some("rename"), Some("Den")));
    assert_eq!(refusal(Op::HostReleaseOffer(api::HostReleaseOffer { what: None })).code, "api/args");
    let (h, payload) = request(Op::HostReleaseOffer(api::HostReleaseOffer {
        what: Some(api::host_release_offer::What::Entries(b"{}".to_vec())),
    }));
    assert_eq!((h["op"].as_str(), payload.as_slice()), (Some("entries"), &b"{}"[..]));
    assert_eq!(refusal(Op::ActionsSet(api::ActionsSet { action: None })).code, "api/args");
    let (h, _) = request(Op::ComputerHubAllow(api::ComputerHubAllow { on: Some(false) }));
    assert_eq!((h["op"].as_str(), h["name"].as_str()), (Some("hub_allow"), Some("off")));
}

/// The group's and this computer's operations of the app API as the
/// computer's requests of docs/core-api.md: `sync`, `dismiss`, `leave`
/// with `force`, `ttl` with `-` for a lifetime kept, `key_level`,
/// `make_admin` and `take_admin`, `action_set` with one action, `hubs`,
/// `network`, `paste_receive`, `release` and `entries`, and the admin
/// key's registration; one that does not say enough is refused.
#[test]
fn group_and_computer_operations_run_as_their_requests() {
    let dev = vec![0xcd; 16];
    let hexdev = "cd".repeat(16);
    let op_of = |op: Op| {
        let (h, payload) = request(op);
        (h["op"].as_str().unwrap_or_default().to_string(), h, payload)
    };

    let (op, h, _) = op_of(Op::ClipSync(api::ClipSync { on: false, for_ms: 60_000 }));
    assert_eq!((op.as_str(), h["on"].as_bool(), h["for_ms"].as_i64()), ("sync", Some(false), Some(60_000)));
    let (_, h, _) = op_of(Op::ClipSync(api::ClipSync { on: true, for_ms: 60_000 }));
    assert_eq!((h["on"].as_bool(), h["for_ms"].as_i64().unwrap_or_default()), (Some(true), 0), "on lasts");

    let (op, h, _) = op_of(Op::GroupDismiss(api::GroupDismiss { id: "AAEC".into() }));
    assert_eq!((op.as_str(), h["value"].as_str()), ("dismiss", Some("AAEC")));
    let card = Some(api::process_answer::Card { pin: "123456".into(), ..Default::default() });
    let (op, h, payload) = op_of(Op::RecoveryErase(api::RecoveryErase { id: "AAEC".into(), card }));
    assert_eq!((op.as_str(), h["value"].as_str(), &payload[..]), ("recovery_erase", Some("AAEC"), &b"123456"[..]));
    assert!(!h.to_string().contains("123456"), "the PIN is in no header, which the log may show");
    let (op, h, _) = op_of(Op::GroupLeave(api::GroupLeave { close: true, without_closing: false }));
    assert_eq!((op.as_str(), h["close"].as_bool(), h["without_closing"].as_bool()), ("leave", Some(true), None));
    let (_, h, _) = op_of(Op::GroupLeave(api::GroupLeave { close: false, without_closing: true }));
    assert_eq!((h["close"].as_bool(), h["without_closing"].as_bool()), (None, Some(true)));
    let (_, h, _) = op_of(Op::GroupLifetimes(api::GroupLifetimes { copy_ms: None, secret_ms: Some(30_000) }));
    assert_eq!(h["value"].as_str(), Some("- 30000ms"));

    for (level, want) in [(api::KeyLevel::KeyProven, "proven"), (api::KeyLevel::KeyHardware, "hardware")] {
        let (op, h, _) = op_of(Op::GroupKeyLevel(api::GroupKeyLevel { level: level as i32 }));
        assert_eq!((op.as_str(), h["value"].as_str()), ("key_level", Some(want)));
    }
    for level in [api::KeyLevel::Unspecified, api::KeyLevel::KeyFiles] {
        let no_level = refusal(Op::GroupKeyLevel(api::GroupKeyLevel { level: level as i32 }));
        assert_eq!(no_level.code, "api/args", "{level:?}");
    }

    let (op, h, _) = op_of(Op::AdminsMake(api::AdminsMake { device: dev.clone() }));
    assert_eq!((op.as_str(), h["device"].as_str()), ("make_admin", Some(hexdev.as_str())));
    let (op, h, _) = op_of(Op::AdminsTake(api::AdminsTake { device: dev.clone() }));
    assert_eq!((op.as_str(), h["device"].as_str()), ("take_admin", Some(hexdev.as_str())));
    for on in [true, false] {
        let (op, h, _) = op_of(Op::AdminsAlone(api::AdminsAlone { on }));
        assert_eq!((op.as_str(), h["on"].as_bool()), ("admins_alone", Some(on)));
    }
    let (op, h, _) = op_of(Op::AdminsAskAgain(api::AdminsAskAgain { device: dev.clone() }));
    assert_eq!((op.as_str(), h["device"].as_str()), ("ask_again", Some(hexdev.as_str())));

    // action_set takes one action: the preset by its ID, the person's own
    // by its name, with its command.
    let action = |id: &str, command: &str| api::ActionInfo {
        id: id.into(),
        name: "Backup".into(),
        on: true,
        by: vec![dev.clone()],
        any_device: false,
        command: command.into(),
        ..Default::default()
    };
    let (op, h, _) = op_of(Op::ActionsSet(api::ActionsSet { action: Some(action("lock", "")) }));
    assert_eq!(op, "action_set");
    // The header leaves out what is false or empty.
    assert_eq!(h["actions"], json!([{ "name": "lock", "on": true, "by": [hexdev] }]));
    let (_, h, _) = op_of(Op::ActionsSet(api::ActionsSet { action: Some(action("", "/usr/local/bin/backup")) }));
    assert_eq!(
        (h["actions"][0]["name"].as_str(), &h["actions"][0]["command"]),
        (Some("Backup"), &json!(["/usr/local/bin/backup"]))
    );
    assert_eq!(refusal(Op::ActionsSet(api::ActionsSet { action: None })).code, "api/args");

    let (op, h, _) = op_of(Op::AwayHubs(api::AwayHubs { hubs: vec![dev.clone(), vec![0x01; 16]] }));
    assert_eq!((op.as_str(), h["hubs"].clone()), ("hubs", json!([hexdev, "01".repeat(16)])));
    assert_eq!(op_of(Op::NetworkHome(Default::default())).0, "network");

    let (op, h, _) = op_of(Op::ComputerPasteReceive(api::ComputerPasteReceive {
        on: true,
        enter: true,
        console: false,
        no_lock_check: true,
    }));
    assert_eq!(
        (op.as_str(), h["name"].as_str(), h["enter"].as_bool(), h["no_lock_check"].as_bool()),
        ("paste_receive", Some("on"), Some(true), Some(true))
    );
    let (_, h, _) = op_of(Op::ComputerPasteReceive(Default::default()));
    assert_eq!(h["name"].as_str(), Some("off"));

    use api::host_release_offer::What;
    let offer = |w| Op::HostReleaseOffer(api::HostReleaseOffer { what: w });
    let (op, _, payload) = op_of(offer(Some(What::Release(b"rel".to_vec()))));
    assert_eq!((op.as_str(), payload.as_slice()), ("release", &b"rel"[..]));
    let (op, _, payload) = op_of(offer(Some(What::Entries(b"ent".to_vec()))));
    assert_eq!((op.as_str(), payload.as_slice()), ("entries", &b"ent"[..]));
    assert_eq!(refusal(offer(None)).code, "api/args");

    let (op, h, _) =
        op_of(Op::HostAdminRegisterKey(api::HostAdminRegisterKey { user: "ewok".into(), key: vec![1, 2, 3] }));
    assert_eq!(
        (op.as_str(), h["name"].as_str(), h["value"].as_str()),
        (crate::confirm::OP_REGISTER, Some("ewok"), Some("AQID"))
    );
}

/// The answers of this computer's own requests become the app API's
/// results: `{status}` has the switches of remote paste, the keyboard and
/// the TVs.
#[test]
fn the_requests_answers_become_the_apis_results() {
    let w = World::alone("api-answers");
    let c = Conn { svc: w.svc.clone(), caller: Caller { out: None, admin: true, accepted: 0, auth: String::new() } };
    let answer = |op: Op, a: Value| c.answer_of(op, &a).unwrap_or_else(|e| panic!("{}", e.message));

    let paste = json!({ "status": { "paste": { "on": true, "console": true } } });
    assert_eq!(
        answer(Op::ComputerPasteReceive(Default::default()), paste),
        R::ComputerPasteReceive(api::ComputerPasteReceiveResult {
            state: Some(api::ComputerPasteReceive { on: true, enter: false, console: true, no_lock_check: false })
        })
    );
    assert_eq!(
        answer(Op::ComputerHubAllow(Default::default()), json!({ "status": { "hub_allow": true } })),
        R::ComputerHubAllow(api::ComputerHubAllowResult { on: true })
    );
    let kb = json!({ "status": { "keyboard": { "on": true, "paired": true, "layout": "us", "rate": 25 } } });
    assert_eq!(
        answer(Op::ComputerKeyboard(Default::default()), kb),
        R::ComputerKeyboard(api::ComputerKeyboardResult {
            on: true,
            paired: true,
            connected: false,
            settings: Some(api::computer_keyboard::Settings { layout: "us".into(), rate: 25, pastes: false }),
        })
    );
    let tvs =
        json!({ "status": { "tvs": [{ "name": "Den", "kind": "roku", "host": "192.168.1.30", "pastes": true }] } });
    assert_eq!(
        answer(Op::ComputerTv(Default::default()), tvs),
        R::ComputerTv(api::ComputerTvResult {
            tvs: vec![api::computer_tv_result::Tv {
                name: "Den".into(),
                kind: "roku".into(),
                host: "192.168.1.30".into(),
                pastes: true,
                pairing: false,
            }]
        })
    );
    let actions = json!({ "status": { "actions": [{ "name": "backup", "on": true, "by": ["01ff"],
        "any_key": true, "command": ["/bin/tar", "-c"] }, { "name": "lock" }] } });
    let R::ActionsList(l) = answer(Op::ActionsSet(Default::default()), actions) else { panic!() };
    let own = api::ActionInfo {
        id: "backup".into(),
        name: "backup".into(),
        on: true,
        by: vec![vec![1, 0xff]],
        any_device: true,
        command: "/bin/tar -c".into(),
        ..Default::default()
    };
    assert_eq!(l.actions[0], own);
    assert!(l.actions[1].preset && !l.actions[1].on);
    assert_eq!(answer(Op::HostReleaseOffer(Default::default()), json!({})), R::Done(api::Done {}));
}

/// This computer's settings (docs/reference/cli.md, `cbb config`): the
/// largest copy, 100 MiB on the local network and 25 MiB away by default,
/// set within 1 MiB to 1 GiB and away at most the home's; its remote paste,
/// quick actions and release files answer whether or not CBB sends to the
/// others yet.
#[test]
fn an_app_reads_and_sets_a_computers_settings() {
    let w = World::with("api-settings", ONE, &[HOST]);
    let mut app = App::new(&w.svc, true);
    let settings = |app: &mut App, op: Op| {
        let R::Settings(s) = app.ok(op) else { panic!("no settings") };
        (s.max_copy >> 20, s.max_copy_away >> 20)
    };
    let set = |home: Option<u64>, away: Option<u64>| {
        Op::SettingsSet(api::SettingsSet { max_copy: home.map(|m| m << 20), max_copy_away: away.map(|m| m << 20) })
    };
    assert_eq!(settings(&mut app, Op::SettingsGet(Default::default())), (100, 25));
    assert_eq!(settings(&mut app, set(Some(200), Some(50))), (200, 50));
    // Absent fields keep their value.
    assert_eq!(settings(&mut app, set(Some(300), None)), (300, 50));
    for (home, away) in [(Some(2 << 10), None), (Some(0), None), (None, Some(400))] {
        assert!(!app.error(set(home, away)).message.is_empty(), "{home:?} {away:?} taken");
    }
    assert_eq!(settings(&mut app, Op::SettingsGet(Default::default())), (300, 50), "a refused setting changed one");

    let R::Standing(st) = app.ok(Op::ClipStanding(Default::default())) else { panic!("no standing") };
    assert!(!st.sync_off && !st.muted && st.by.is_none(), "{st:?}");
    let R::Away(away) = app.ok(Op::AwayStatus(Default::default())) else { panic!("no away") };
    assert!(!away.on && !away.serving && away.hub.is_none() && away.relay.is_none(), "{away:?}");
    let R::ActionsList(acts) = app.ok(Op::ActionsList(Default::default())) else { panic!("no actions") };
    assert!(acts.actions.iter().all(|a| a.by.is_empty()), "{acts:?}");
    let receive = api::ComputerPasteReceive { on: true, console: true, ..Default::default() };
    let R::ComputerPasteReceive(p) = app.ok(Op::ComputerPasteReceive(receive)) else { panic!("no paste") };
    assert_eq!(p.state, Some(receive));
    for (set, on) in [(None, true), (Some(false), false), (None, false)] {
        let R::ComputerHubAllow(h) = app.ok(Op::ComputerHubAllow(api::ComputerHubAllow { on: set })) else { panic!() };
        assert_eq!(h.on, on, "{set:?}");
    }
    assert!(matches!(app.ok(Op::DevicesWhy(Default::default())), R::DevicesWhy(_)));
    assert!(matches!(app.ok(Op::GroupNotices(Default::default())), R::GroupNotices(_)));
    let reset = api::DevicesArrange { op: Some(api::devices_arrange::Op::Reset(Default::default())) };
    let R::DevicesView(v) = app.ok(Op::DevicesArrange(reset)) else { panic!("no view") };
    assert_eq!(v.tiles.len(), 2);

    // The release files (docs/core-api.md): none held yet, release nor
    // entry points; a channel file that does not read names no release.
    app.error(Op::HostReleaseHeld(api::HostReleaseHeld { entries: false }));
    assert_eq!(app.error(Op::HostReleaseHeld(api::HostReleaseHeld { entries: true })).code, "engine/not_written");
    let R::HostReleaseWanted(names) = app.ok(Op::HostReleaseWanted(Default::default())) else { panic!("no wanted") };
    assert!(names.names.is_empty(), "{names:?}");
    app.error(Op::HostReleaseNamed(api::HostReleaseNamed { channel: b"not a channel".to_vec() }));
}

/// A watcher holds the device's clipboard for the service: it gets each
/// write the service decides on, in order, with its kind, its way and a
/// secret's lifetime; a write decided while none was connected goes to the
/// next one if what the clipboard holds is still that; what it copies becomes
/// what the clipboard holds. A paste target it does not name, a kind it does
/// not know and an operation it does not send are only logged, and a
/// watcher that only pastes reports no clipboard.
#[test]
fn a_watcher_takes_the_writes_and_reports_its_clipboard() {
    let mut w = World::with("watcher", ONE, &[HOST]);
    let a = w.svc.clone();
    let holds = || a.clipboard.text().map(|t| t.0.to_string());
    let write = |text: &str, kind, via, seq, ttl| crate::service::WriteReq {
        text: text.into(),
        kind,
        media: None,
        via,
        seq,
        ttl,
    };
    let watch = |h: Header, clip: &[u8]| {
        let (mut cli, srv) = UnixStream::pair().unwrap();
        let svc = a.clone();
        let served = std::thread::spawn(move || svc.serve(srv, false));
        control::write(&mut cli, &Message::new(Header { op: "watch".into(), ..h }, clip.to_vec())).unwrap();
        cli.set_read_timeout(Some(PATIENCE)).unwrap();
        let mut r = control::Reader::new(cli.try_clone().unwrap());
        assert_eq!(r.read().unwrap().unwrap().header.op, "reply");
        (cli, r, served)
    };

    // Nobody holds the clipboard: the write waits, and goes nowhere once
    // the clipboard's text is another.
    a.deliver(write("early", Kind::Text, Via::Copy, 1, None));
    assert!(a.pending.lock().unwrap().is_some());
    let (mut cli, mut r, served) =
        watch(Header { kind: "text".into(), inject: "carrier-pigeon".into(), ..Default::default() }, b"stale");
    assert!(a.pending.lock().unwrap().is_none());
    assert!(w.said("\"carrier-pigeon\", which is not known"));
    assert_eq!(holds().as_deref(), Some("stale"));

    a.deliver(write("pw", Kind::Secret, Via::Phone, 2, Some(Duration::from_secs(60))));
    a.deliver(write("plain", Kind::Text, Via::Copy, 3, None));
    let m = r.read().unwrap().unwrap();
    assert_eq!(
        (m.header.op.as_str(), m.header.kind.as_str(), m.header.via.as_str(), m.header.seq, m.header.ttl_ms),
        ("write", "secret", "phone", 2, 60_000)
    );
    assert_eq!(m.payload, b"pw");
    let m = r.read().unwrap().unwrap();
    assert_eq!((m.header.kind.as_str(), m.header.via.as_str(), m.header.seq, m.header.ttl_ms), ("text", "", 3, 0));
    assert_eq!(m.payload, b"plain");

    let report = |cli: &mut UnixStream, op: &str, kind: &str, text: &[u8]| {
        let h = Header { op: op.into(), kind: kind.into(), ..Default::default() };
        control::write(cli, &Message::new(h, text.to_vec())).unwrap();
    };
    report(&mut cli, "copied", "weird", b"x");
    report(&mut cli, "dance", "text", b"x");
    report(&mut cli, "clipboard", "text", b"seen");
    report(&mut cli, "copied", "text", b"hello");
    drop((cli, r));
    served.join().unwrap();
    assert!(a.watchers.lock().unwrap().is_empty(), "a watcher that closed is no longer one");
    assert!(w.said("unknown kind \"weird\""));
    assert!(w.said("a watcher sent \"dance\""));
    w.until("the user's copy is the group's", |w| (w.group.shown(HOST).as_deref() == Some("hello")).then_some(()));
    assert_eq!(holds().as_deref(), Some("hello"));

    // The device's text is still the write's: the next watcher gets it
    // in place of the stale text its clipboard holds.
    a.deliver(write("hello", Kind::Text, Via::Copy, 4, None));
    let (cli, mut r, served) = watch(Header::default(), b"older");
    let m = r.read().unwrap().unwrap();
    assert_eq!((m.header.op.as_str(), m.header.seq), ("write", 4));
    assert_eq!(m.payload, b"hello");
    assert_eq!(holds().as_deref(), Some("hello"), "the stale text is not taken");
    drop((cli, r));
    served.join().unwrap();

    // A watcher that only pastes holds no clipboard.
    let (mut cli, r, served) = watch(Header { paste_only: true, ..Default::default() }, b"not mine");
    assert_eq!(holds().as_deref(), Some("hello"));
    report(&mut cli, "copied", "text", b"nope");
    drop((cli, r));
    served.join().unwrap();
    assert!(w.said("which it does not send"));
    assert_eq!(holds().as_deref(), Some("hello"));
}

/// A copy of another device goes to the watcher that holds this computer's
/// clipboard, and its echo from there is no copy of the user's.
#[test]
fn a_copy_of_the_group_goes_to_the_watcher_and_does_not_come_back() {
    let mut w = World::with("watcher-group", ONE, &[HOST]);
    let (mut cli, srv) = UnixStream::pair().unwrap();
    let svc = w.svc.clone();
    let served = std::thread::spawn(move || svc.serve(srv, false));
    control::write(&mut cli, &Message::new(Header { op: "watch".into(), ..Default::default() }, Vec::new())).unwrap();
    cli.set_read_timeout(Some(PATIENCE)).unwrap();
    let mut r = control::Reader::new(cli.try_clone().unwrap());
    assert_eq!(r.read().unwrap().unwrap().header.op, "reply");
    w.group.copy(HOST, "from the phone");
    w.until("it is in the clipboard", |w| w.svc.clipboard.text());
    let m = r.read().unwrap().unwrap();
    assert_eq!((m.header.op.as_str(), m.payload.as_slice()), ("write", &b"from the phone"[..]));
    let copied = Header { op: "copied".into(), ..Default::default() };
    control::write(&mut cli, &Message::new(copied.clone(), b"from the phone".to_vec())).unwrap();
    control::write(&mut cli, &Message::new(copied, b"typed here".to_vec())).unwrap();
    w.group.arrived(HOST);
    w.until("the user's own copy is the group's", |w| {
        (w.group.shown(HOST).as_deref() == Some("typed here")).then_some(())
    });
    assert_eq!(w.group.arrived(HOST).len(), 1, "the echo is not sent");

    // A hidden text stays in the clipboard no longer than its minute, and its
    // echo stays one.
    w.group.now += 1_000;
    w.group.hidden_copy(HOST, "hunter2");
    let m = w.until("the hidden text is in the clipboard", |w| {
        w.svc.clipboard.text().filter(|t| t.1 == Kind::Secret).map(|_| r.read().unwrap().unwrap())
    });
    assert_eq!((m.header.kind.as_str(), m.payload.as_slice()), ("secret", &b"hunter2"[..]));
    assert!((1..=60_000).contains(&m.header.ttl_ms), "{}", m.header.ttl_ms);
    let copied = Header { op: "copied".into(), kind: "secret".into(), ..Default::default() };
    control::write(&mut cli, &Message::new(copied.clone(), b"hunter2".to_vec())).unwrap();
    control::write(&mut cli, &Message::new(copied, b"a code of the user".to_vec())).unwrap();
    w.until("the user's hidden text is the group's", |w| {
        let now = w.group.now;
        let shown = w.group.member(HOST).shown(now)?;
        (shown.hidden && shown.text.as_ref().is_some_and(|t| t.as_str() == "a code of the user")).then_some(())
    });
    assert_eq!(w.group.arrived(HOST).len(), 1, "the echo is not sent");
    drop((cli, r));
    served.join().unwrap();
}

#[test]
fn every_client_of_the_service_sees_the_same_revisions_of_the_state() {
    let mut w = World::with("api-state", ONE, &[HOST]);
    let next_state = |app: &mut App, want: &dyn Fn(&api::AppState) -> bool| loop {
        if let Some(E::StateChanged(s)) = app.event().event
            && want(&s)
        {
            return s;
        }
    };
    let (mut one, mut two) = (App::new(&w.svc, false), App::new(&w.svc, false));
    for app in [&mut one, &mut two] {
        assert!(matches!(app.ok(Op::EventsSubscribe(Default::default())), R::Done(_)));
    }
    let mut app = App::new(&w.svc, true);
    let R::State(s) = app.ok(Op::StateWatch(Default::default())) else { panic!("no state") };
    assert!(s.epoch != 0 && s.revision >= 1);
    assert!(s.devices.iter().any(|d| d.id == w.id(HOST) && d.online), "{:?}", s.devices);
    assert!(s.pending.is_empty());

    // Another device comes: both clients get it in the same revision.
    let new = w.id(TWO);
    let there = |s: &api::AppState| s.devices.iter().any(|d| d.id == new && d.online && !d.version.is_empty());
    w.group.start(TWO).unwrap();
    w.until("the device is there", |_| {
        let R::State(s) = app.ok(Op::StateGet(Default::default())) else { panic!("no state") };
        there(&s).then_some(())
    });
    let (s1, s2) = (next_state(&mut one, &there), next_state(&mut two, &there));
    assert_eq!((s1.epoch, s1.revision), (s2.epoch, s2.revision));
    assert_eq!(app.error(Op::IntentCancel(api::IntentCancel { id: "i9".into() })).code, "intent/unknown");
}
