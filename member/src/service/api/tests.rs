// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::net::{Ipv4Addr, SocketAddr};

use super::*;
use crate::mesh::tests::two_dirs;

fn config(dir: &Path, peers: Vec<SocketAddr>) -> Config {
    Config {
        state_dir: dir.to_path_buf(),
        socket: dir.join("cbb.sock"),
        socket_name: dir.join("cbb.sock").display().to_string(),
        name: "test".into(),
        peers,
        mdns: false,
        port: Some(0),
        tunnel_via: None,
        caps: Vec::new(),
    }
}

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
        self.conn.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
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
    let (da, db) = two_dirs("svc-api");
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let a = Service::new(&config(&da, Vec::new()), log.clone(), false);
    let la = a.start_live(&config(&da, Vec::new())).unwrap();
    let port = a.port.lock().unwrap().unwrap();
    let b = Service::new(&config(&db, Vec::new()), log.clone(), false);
    let lb = b.start_live(&config(&db, vec![SocketAddr::from((Ipv4Addr::LOCALHOST, port))])).unwrap();
    let end = Instant::now() + Duration::from_secs(10);
    while !la.mesh.connected().contains(&lb.mesh.device()) {
        assert!(Instant::now() < end, "no connection");
        std::thread::sleep(Duration::from_millis(20));
    }

    let mut app = App::new(&a, false);
    let R::EngineHello(h) = app.ok(Op::EngineHello(Default::default())) else { panic!("no hello") };
    assert_eq!((h.core.as_str(), h.place.as_str(), h.api), ("0.6", "service", cbb_api::API));
    assert!(h.in_group);
    assert!(h.capabilities.iter().any(|c| c == capability::GROUP_ADMINS));
    assert!(!h.capabilities.iter().any(|c| c == capability::MEDIA_SEND));

    let R::EngineStatus(s) = app.ok(Op::EngineStatus(Default::default())) else { panic!("no status") };
    assert_eq!(s.device.unwrap().id, la.mesh.device().0.to_vec());
    assert_eq!(s.group, la.tag());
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
    assert_eq!(d.devices.len(), 3);
    assert_eq!(d.devices.iter().filter(|d| d.self_).count(), 1);

    let R::GroupSnapshot(g) = app.ok(Op::GroupSnapshot(Default::default())) else { panic!() };
    assert_eq!(g.group, la.tag());
    assert_eq!((g.copy_ttl_ms, g.secret_ttl_ms), (300_000, 60_000));

    // Events on a connection of their own: this device's own sync off
    // needs no admin, and its standing comes as an event.
    let mut events = App::new(&a, false);
    assert!(matches!(events.ok(Op::EventsSubscribe(Default::default())), R::Done(_)));
    let off = Op::ClipSync(api::ClipSync { on: false, for_ms: 0 });
    let R::Standing(st) = app.ok(off) else { panic!() };
    assert!(st.sync_off);
    loop {
        if let Some(E::ClipStanding(s)) = events.event().event {
            assert!(s.sync_off);
            break;
        }
    }
    app.ok(Op::ClipSync(api::ClipSync { on: true, for_ms: 0 }));

    // A copy b sends arrives as an event, and a copy sent here is the
    // group's.
    let end = Instant::now() + Duration::from_secs(10);
    let arrived = loop {
        b.request(&Message::new(Header { op: "copy".into(), ..Default::default() }, b"over".to_vec())).unwrap();
        if let Some(E::ClipArrived(c)) = events.event().event {
            break c;
        }
        assert!(Instant::now() < end, "the copy never came");
    };
    assert_eq!(arrived.text, "over");
    assert_eq!(arrived.origin.unwrap().id, lb.mesh.device().0.to_vec());
    // A copy of images, of files or a secret arrives as what it is, with
    // its parts and a secret's time in the clipboard.
    let part = |kind: &str, path: &str| cbb_core::media::Part {
        kind: kind.into(),
        path: path.into(),
        size: 3,
        ..Default::default()
    };
    let copies = [
        (Some(vec![part("image/png", "")]), Kind::Text, None, api::CopyKind::Media),
        (Some(vec![part("", "/tmp/a.txt")]), Kind::Text, None, api::CopyKind::Files),
        (None, Kind::Secret, Some(Duration::from_secs(60)), api::CopyKind::Secret),
    ];
    for (parts, kind, ttl, want) in copies {
        let media = parts.map(|parts| cbb_core::media::Manifest { size: 3, parts });
        let w =
            crate::live::Write { id: [7; 16], text: "x".into(), kind, media, blob: None, from: lb.mesh.device(), ttl };
        a.api_arrived(&w);
        let c = loop {
            if let Some(E::ClipArrived(c)) = events.event().event {
                break c;
            }
        };
        assert_eq!(c.kind, want as i32, "{c:?}");
        assert_eq!(c.ttl_ms, ttl.map_or(0, |t| t.as_millis() as u64));
        assert!(c.media.iter().all(|p| p.size == 3), "{c:?}");
    }
    let R::ClipCurrent(c) = app.ok(Op::ClipCurrent(Default::default())) else { panic!() };
    assert_eq!(c.copy.unwrap().text, "over");
    let R::ClipSend(sent) = app.ok(Op::ClipSend(api::ClipSend { text: "mine".into(), secret: false })) else {
        panic!()
    };
    assert_eq!(sent.copy.unwrap().text, "mine");

    // Removing a device changes the group: on the control socket the gate
    // asks for the person's confirmation, which this request lacks.
    let other = lb.mesh.device().0.to_vec();
    let e = app.error(Op::MembersRemove(api::MembersRemove { device: other.clone() }));
    assert_eq!(e.kind, api::error::Kind::Refused as i32, "{e:?}");
    let R::HostAdminConfirm(c) = app.ok(Op::HostAdminConfirm(api::HostAdminConfirm {
        request: api::Request {
            api: cbb_api::API,
            op: Some(Op::MembersRemove(api::MembersRemove { device: other.clone() })),
            ..Default::default()
        }
        .encode_to_vec(),
    })) else {
        panic!()
    };
    assert_ne!(c.answer, "none");
    assert!(c.action.starts_with("cbb remove"), "{}", c.action);
    // On the admin socket nothing needs confirming.
    let mut admin = App::new(&a, true);
    let R::HostAdminConfirm(c) = admin.ok(Op::HostAdminConfirm(api::HostAdminConfirm {
        request: api::Request {
            op: Some(Op::MembersRemove(api::MembersRemove { device: other })),
            ..Default::default()
        }
        .encode_to_vec(),
    })) else {
        panic!()
    };
    assert_eq!(c.answer, "none");

    // Operations a computer has elsewhere are unavailable, and bytes that
    // are no request are refused.
    let e = app.error(Op::ClipButton(Default::default()));
    assert_eq!(e.kind, api::error::Kind::Unavailable as i32);
    write_frame(&mut app.conn, &[0xff, 0xff]).unwrap();
    let r = api::Response::decode(read_frame(&mut app.conn, None).unwrap().unwrap().as_slice()).unwrap();
    assert!(matches!(r.result, Some(R::Error(e)) if e.code == "api/decode"));

    la.close();
    lb.close();
}

#[test]
fn the_pairing_window_is_a_process() {
    let base = std::env::temp_dir().join(format!("cbb-svc-api-pair-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let me = crate::founding::Me {
        name: "desk",
        os: 1,
        caps: cbb_core::records::body::CAP_DIALS | cbb_core::records::body::CAP_HUB,
    };
    crate::founding::found_with(&base, &me, uptime::wall_ms() as u64, &|| None).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let a = Service::new(&config(&base, Vec::new()), log, false);
    let la = a.start_live(&config(&base, Vec::new())).unwrap();
    let mut root = App::new(&a, true);
    // The pairing window as a process: its code, then let go.
    let add = api::process_open::AddDevice::default();
    let open = Op::ProcessOpen(api::ProcessOpen { kind: Some(api::process_open::Kind::AddDevice(add)) });
    let R::ProcessOpen(p) = root.ok(open) else { panic!() };
    let mut version = p.state.unwrap().version;
    let code = loop {
        let next = Op::ProcessNext(api::ProcessNext { process: p.process.clone(), version, timeout_ms: 10_000 });
        let R::ProcessState(s) = root.ok(next) else { panic!() };
        assert!(s.version > version, "no new state");
        version = s.version;
        match s.state.unwrap() {
            Ps::ShowCode(c) => break c,
            Ps::Starting(_) => {}
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(code.digits.len(), 6);
    assert!(root.ok(Op::ProcessClose(api::ProcessClose { process: p.process.clone() })) == R::Done(api::Done {}));
    let e = root.error(Op::ProcessNext(api::ProcessNext { process: p.process, version: 0, timeout_ms: 0 }));
    assert_eq!(e.code, "process/unknown");

    // The root renames a device; the answer names its earlier name.
    let rename = api::DevicesDisplayName { device: la.mesh.device().0.to_vec(), name: "far desk".into() };
    let R::DevicesDisplayName(r) = root.ok(Op::DevicesDisplayName(rename)) else { panic!() };
    assert_eq!(r.previous, "desk");
    let R::DevicesList(d) = root.ok(Op::DevicesList(api::DevicesList { offline: true })) else { panic!() };
    assert!(d.devices.iter().any(|x| x.name == "far desk"));
    let e = root.error(Op::DevicesDisplayName(api::DevicesDisplayName { device: vec![1; 16], name: String::new() }));
    assert_eq!(e.code, "api/args");

    // A change of the main device takes the devices that leave before the
    // key; the root itself is refused and may try again.
    let open =
        Op::ProcessOpen(api::ProcessOpen { kind: Some(api::process_open::Kind::ChangeRoot(Default::default())) });
    let R::ProcessOpen(p) = root.ok(open) else { panic!() };
    assert!(matches!(p.state.unwrap().state, Some(Ps::NeedKey(_))));
    let leave = |devices: Vec<Vec<u8>>| {
        Op::ProcessAnswer(api::ProcessAnswer {
            process: p.process.clone(),
            answer: Some(api::process_answer::Answer::LeaveOut(api::process_answer::LeaveOut { devices })),
            ..Default::default()
        })
    };
    assert!(matches!(root.ok(leave(vec![vec![7; 16]])), R::Done(_)));
    assert!(matches!(root.ok(leave(Vec::new())), R::Done(_)));
    let sheet = Op::ProcessAnswer(api::ProcessAnswer {
        process: p.process.clone(),
        answer: Some(api::process_answer::Answer::Sheet(api::process_answer::Sheet {
            sheet: Some(api::process_answer::sheet::Sheet::Text("no sheet".into())),
        })),
        ..Default::default()
    });
    assert!(matches!(root.ok(sheet), R::Done(_)));
    let next = Op::ProcessNext(api::ProcessNext { process: p.process.clone(), version: 0, timeout_ms: 10_000 });
    let R::ProcessState(s) = root.ok(next) else { panic!() };
    let Some(Ps::Failed(f)) = s.state else { panic!("{s:?}") };
    assert!(f.retry);
    assert!(matches!(root.ok(leave(Vec::new())), R::Done(_)), "the list may change before another try");
    // The key on a YubiKey: none here, so it fails and may be tried again.
    let answer = |a: Option<api::process_answer::Answer>| {
        Op::ProcessAnswer(api::ProcessAnswer { process: p.process.clone(), answer: a, ..Default::default() })
    };
    let card =
        api::process_answer::Answer::Card(api::process_answer::Card { pin: "123456".into(), ..Default::default() });
    assert!(matches!(root.ok(answer(Some(card))), R::Done(_)));
    let next = Op::ProcessNext(api::ProcessNext { process: p.process.clone(), version: 0, timeout_ms: 10_000 });
    let R::ProcessState(s) = root.ok(next) else { panic!() };
    assert!(matches!(s.state, Some(Ps::Failed(ps::Failed { retry: true, .. }))), "{s:?}");
    // No sheet, no answer, or an answer this step does not take: refused.
    let no_sheet = api::process_answer::Answer::Sheet(api::process_answer::Sheet { sheet: None });
    assert_eq!(root.error(answer(Some(no_sheet))).code, "api/args");
    assert_eq!(root.error(answer(None)).code, "api/args");
    assert_eq!(root.error(answer(Some(api::process_answer::Answer::Confirm(true)))).code, "process/answer");

    la.close();
}

#[test]
fn a_program_that_is_not_cbb_gets_one_refusal() {
    let base = std::env::temp_dir().join(format!("cbb-svc-api-client-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let lines = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let l = lines.clone();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(move |s| l.lock().unwrap().push(s.to_string()));
    let svc = Service::new(&config(&base, Vec::new()), log, false);
    let (mut cli, mut srv) = UnixStream::pair().unwrap();
    let server = {
        let svc = svc.clone();
        std::thread::spawn(move || {
            let mut mark = [0u8; 1];
            srv.read_exact(&mut mark).unwrap();
            assert_eq!(mark[0], FRAME_MARK);
            let out = srv.try_clone().unwrap();
            serve_checked(&svc, srv, out, false, 0, |_| Err("a stranger".into()));
        })
    };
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
    assert!(lines.lock().unwrap().iter().any(|l| l.contains("api/client") && l.contains("a stranger")));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn a_conflict_names_its_devices_by_id_where_a_name_is_one_devices() {
    let devices = vec![
        json!({ "id": "01".repeat(16), "name": "desk" }),
        json!({ "id": "02".repeat(16), "name": "twin" }),
        json!({ "id": "03".repeat(16), "name": "twin" }),
    ];
    let c = conflicts(&json!([{ "kind": "admins", "devices": ["desk", "twin", "a1b2c3d4"] }]), &devices);
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].kind, "admins");
    let ids: Vec<_> = c[0].devices.iter().map(|d| (d.name.as_str(), d.id.len())).collect();
    assert_eq!(ids, [("desk", 16), ("twin", 0), ("a1b2c3d4", 0)]);
    assert!(conflicts(&Value::Null, &devices).is_empty());
}

#[cfg(unix)]
#[test]
fn a_process_belongs_to_the_user_who_opened_it() {
    let base = std::env::temp_dir().join(format!("cbb-svc-api-owner-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let svc = Service::new(&config(&base, Vec::new()), log, false);
    let start = || Ps::Starting(ps::Starting {});
    let (name, _) = add(&svc, Some(1000), start(), Waits::Nothing, Work::Nothing, None);
    let (other, _) = add(&svc, Some(1000), start(), Waits::Nothing, Work::Nothing, None);
    // Names nobody guesses: 128 random bits each.
    assert_ne!(name, other);
    assert_eq!(name.len(), 33);
    // Another user, or one the system does not name, finds no such process.
    assert!(svc.api.process(&name, Some(1000)).is_ok());
    assert_eq!(svc.api.process(&name, Some(1001)).err().unwrap().code, "process/unknown");
    assert_eq!(svc.api.process(&name, None).err().unwrap().code, "process/unknown");
    // Its states go only to its own user's subscribers.
    let mine = svc.api.subscribe(Some(1000));
    let theirs = svc.api.subscribe(Some(1001));
    let p = svc.api.process(&name, Some(1000)).unwrap();
    p.set(&svc, Ps::Connecting(ps::Connecting { name: String::new(), browse: None }), Waits::Nothing);
    assert!(matches!(mine.try_recv(), Ok(api::Event { event: Some(E::Process(_)) })));
    assert!(theirs.try_recv().is_err());
    let _ = std::fs::remove_dir_all(&base);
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

/// Each operation of the app API that the JSON table carries runs as its
/// request there (docs/core-api.md): the TV remote (`remote`, a Roku with
/// `value: "roku"`), the Bluetooth keyboard, the remote commands, being a
/// hub, the processes. An operation that must say what it does and does
/// not, or reaches a server on the internet without the person's consent
/// (the protos' `consent`), is refused before anything runs; one the
/// table has no request for (core cpb) runs as none.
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
    assert!(
        request_of(&send(C::Attest(Default::default()))).unwrap().is_none(),
        "a command of the core cpb runs as a request"
    );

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
    // With no address and no forwarder, the project's forwarder; one kept
    // or given stays as it is.
    assert_eq!((h["forwarder"].as_str(), h["forwarder_key"].as_str()), (Some("default"), Some("default")));
    let (h, _) = request(Op::AwayServe(api::AwayServe { on: true, keep: true, ..Default::default() }));
    assert!(h["forwarder"].as_str().unwrap_or_default().is_empty(), "kept: {h}");
    let (h, _) = request(Op::AwayServe(api::AwayServe {
        on: true,
        addrs: vec!["203.0.113.9:8764".into()],
        ..Default::default()
    }));
    assert!(h["forwarder"].as_str().unwrap_or_default().is_empty(), "its own address: {h}");
    let (h, _) = request(Op::AwayServe(api::AwayServe::default()));
    assert_eq!((h["name"].as_str(), h["device"].as_str().unwrap_or_default()), (Some("hub-off"), ""));

    use api::process_open::{self as po, Kind as Pk, join::Code};
    let open = |k: Pk| Op::ProcessOpen(api::ProcessOpen { kind: Some(k) });
    let join = |code: Code, consent: bool| open(Pk::Join(po::Join { code: Some(code), name: "Desk".into(), consent }));
    let (h, _) = request(join(Code::Digits("123456".into()), false));
    assert_eq!(
        (h["op"].as_str(), h["code"].as_str(), h["name"].as_str()),
        (Some("join"), Some("123456"), Some("Desk"))
    );
    let (h, _) = request(join(Code::Qr("cbb://pair?x".into()), false));
    assert_eq!((h["code"].as_str(), h.get("invite")), (Some("cbb://pair?x"), None));
    let (h, _) = request(join(Code::OwnCode(Default::default()), false));
    assert_eq!((h["kind"].as_str(), h.get("code")), (Some("own_code"), None));
    assert_eq!(refusal(join(Code::Invite("cbb:invite".into()), false)).code, "away/consent");
    let (h, _) = request(join(Code::Invite("cbb:invite".into()), true));
    assert_eq!((h["invite"].as_str(), h["consent"].as_bool()), (Some("cbb:invite"), Some(true)));
    assert_eq!(refusal(open(Pk::Join(po::Join::default()))).code, "api/args");
    let (h, _) = request(open(Pk::Invite(po::Invite { expires_s: 600, hub: dev.clone() })));
    assert_eq!(
        (h["op"].as_str(), h["expires"].as_u64(), h["device"].as_str()),
        (Some("invite"), Some(600), Some(hexdev.as_str()))
    );
    // An invitation names no kind of device (D-148).
    let (h, _) = request(open(Pk::Invite(po::Invite::default())));
    assert!(h.get("kind").is_none(), "{h}");
    assert!(request_of(&open(Pk::AdmitRequest(Default::default()))).unwrap().is_none());
    assert_eq!(refusal(Op::ProcessOpen(api::ProcessOpen { kind: None })).code, "api/args");
    // A new group: `new`, with no fields.
    let (h, _) = request(open(Pk::CreateGroup(Default::default())));
    assert_eq!(h["op"].as_str(), Some("new"));

    // The admins' operations: `freeze` and `thaw` name the device,
    // `resolve` nothing.
    let (h, _) = request(Op::AdminsFreeze(api::AdminsFreeze { device: dev.clone() }));
    assert_eq!((h["op"].as_str(), h["device"].as_str()), (Some("freeze"), Some(hexdev.as_str())));
    let (h, _) = request(Op::AdminsThaw(api::AdminsThaw { device: dev.clone() }));
    assert_eq!((h["op"].as_str(), h["device"].as_str()), (Some("thaw"), Some(hexdev.as_str())));
    let (h, _) = request(Op::AdminsResolve(api::AdminsResolve {}));
    assert_eq!((h["op"].as_str(), h["device"].as_str()), (Some("resolve"), None));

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
    assert_eq!(
        refusal(Op::DevicesDisplayName(api::DevicesDisplayName { device: dev.clone(), name: String::new() })).code,
        "api/args"
    );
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

/// What an app reads of a device alone on the local network (docs/reference/cli.md,
/// `cbb config`): the largest copy, 100 MiB on the local network and 25 MiB away by
/// default, set within 1 MiB to 1 GiB and away at most the home's; its
/// standing (sync on, not muted), over the internet off, no reasons copies
/// do not flow to report as such, no actions of its user's own; a change
/// of the main device to acknowledge is none.
#[test]
fn an_app_reads_and_sets_a_devices_settings() {
    let (da, _db) = two_dirs("svc-api-settings");
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let a = Service::new(&config(&da, Vec::new()), log, false);
    let _la = a.start_live(&config(&da, Vec::new())).unwrap();
    let mut app = App::new(&a, true);

    let R::Settings(s) = app.ok(Op::SettingsGet(Default::default())) else { panic!("no settings") };
    assert_eq!((s.max_copy, s.max_copy_away), (100 << 20, 25 << 20));
    let R::Settings(s) =
        app.ok(Op::SettingsSet(api::SettingsSet { max_copy: Some(200 << 20), max_copy_away: Some(50 << 20) }))
    else {
        panic!("no settings")
    };
    assert_eq!((s.max_copy, s.max_copy_away), (200 << 20, 50 << 20));
    // Absent fields keep their value.
    let R::Settings(s) = app.ok(Op::SettingsSet(api::SettingsSet { max_copy: Some(300 << 20), max_copy_away: None }))
    else {
        panic!("no settings")
    };
    assert_eq!((s.max_copy, s.max_copy_away), (300 << 20, 50 << 20));
    for (max_copy, max_copy_away) in [(Some(2 << 30), None), (Some(1 << 10), None), (None, Some(400 << 20))] {
        let e = app.error(Op::SettingsSet(api::SettingsSet { max_copy, max_copy_away }));
        assert!(!e.message.is_empty(), "{max_copy:?} {max_copy_away:?} taken");
    }
    let R::Settings(s) = app.ok(Op::SettingsGet(Default::default())) else { panic!("no settings") };
    assert_eq!((s.max_copy, s.max_copy_away), (300 << 20, 50 << 20), "a refused setting changed one");

    let R::Standing(st) = app.ok(Op::ClipStanding(Default::default())) else { panic!("no standing") };
    assert!(!st.sync_off && !st.muted && st.by.is_none(), "{st:?}");
    let R::Away(away) = app.ok(Op::AwayStatus(Default::default())) else { panic!("no away") };
    assert!(!away.on && away.hub.is_none(), "{away:?}");
    let R::ActionsList(acts) = app.ok(Op::ActionsList(Default::default())) else { panic!("no actions") };
    assert!(acts.actions.iter().all(|a| a.by.is_empty()), "{acts:?}");
    assert!(matches!(app.ok(Op::DevicesWhy(Default::default())), R::DevicesWhy(_)));
    assert!(matches!(app.ok(Op::DevicesView(Default::default())), R::DevicesView(_)));
    assert!(matches!(app.ok(Op::GroupNotices(Default::default())), R::GroupNotices(_)));
    assert!(matches!(app.ok(Op::GroupRootChangeSeen(Default::default())), R::Done(_)));

    // The release files (docs/core-api.md): none held yet, release nor
    // entry points; a device that is no hub wants no archives; the way to
    // update answers; a channel file that does not read names no release.
    app.error(Op::HostReleaseHeld(api::HostReleaseHeld { entries: false }));
    app.error(Op::HostReleaseHeld(api::HostReleaseHeld { entries: true }));
    let R::HostReleaseWanted(w) = app.ok(Op::HostReleaseWanted(Default::default())) else { panic!("no wanted") };
    assert!(w.names.is_empty(), "{w:?}");
    assert!(matches!(app.ok(Op::HostReleaseUpdateWay(Default::default())), R::HostReleaseUpdateWay(_)));
    app.error(Op::HostReleaseNamed(api::HostReleaseNamed { channel: b"not a channel".to_vec() }));
}

/// A quick action goes to CBB's agent in the user's session, and the first
/// agent that answers decides (docs/protocol.md, section 15): nobody
/// signed in, or nobody at the screen, refuses it; an agent's refusal
/// stays a refusal, its failure a failure, and an agent that cannot take
/// it leaves it to the next one.
#[cfg(unix)]
#[test]
fn a_quick_action_runs_in_the_session_of_an_agent() {
    use std::sync::mpsc::{Receiver, sync_channel};
    let base = std::env::temp_dir().join(format!("cbb-svc-act-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let svc = Service::new(&config(&base, Vec::new()), log, false);
    let agent = |uid: Option<peer::Who>, size: usize| {
        let (tx, rx) = sync_channel(size);
        let id = svc.next_watcher.fetch_add(1, Ordering::SeqCst);
        svc.watchers.lock().unwrap().push(Watcher {
            id,
            target: String::new(),
            board: false,
            uid,
            act: true,
            images: false,
            files: false,
            html: false,
            tx,
        });
        rx
    };
    // An agent that answers every action with status and reason, and
    // keeps what it was asked.
    let answers = |rx: Receiver<ToWatcher>, status: &'static str, reason: &'static str| {
        std::thread::spawn(move || {
            let mut asked = Vec::new();
            while let Ok(ToWatcher::Act(a)) = rx.recv() {
                asked.push((a.name, a.command));
                let _ = a.done.send(crate::service::Injected {
                    status: status.into(),
                    reason: reason.into(),
                    ..Default::default()
                });
            }
            asked
        })
    };
    let refused = |r: std::result::Result<(), actions::Failure>| match r {
        Err(actions::Failure::Refused(why)) => why,
        other => panic!("not refused: {:?}", other.err().map(|f| matches!(f, actions::Failure::Failed(_)))),
    };
    let failed = |r: std::result::Result<(), actions::Failure>| match r {
        Err(actions::Failure::Failed(e)) => e.to_string(),
        other => panic!("not failed: {:?}", other.err().map(|f| matches!(f, actions::Failure::Refused(_)))),
    };
    let cmd = vec!["true".to_string()];

    assert!(refused(svc.in_session("lock", &cmd)).contains("nobody is signed in"));
    // An agent whose user nobody knows is at no screen.
    let _unknown = agent(None, 1);
    assert!(refused(svc.in_session("lock", &cmd)).contains("not signed in at the screen"));

    // An agent that cannot take more is passed over: with no other, the
    // agent is busy.
    let full = agent(Some(0), 0);
    assert!(failed(svc.in_session("lock", &cmd)).contains("busy"));
    drop(full);
    svc.watchers.lock().unwrap().clear();

    // Two agents that fail say so once.
    let a = answers(agent(Some(0), 1), "failed", "no display");
    let b = answers(agent(Some(0), 1), "failed", "no display");
    assert_eq!(failed(svc.in_session("lock", &cmd)), "no display");
    svc.watchers.lock().unwrap().clear();
    assert_eq!(a.join().unwrap(), [("lock".to_string(), cmd.clone())]);
    assert_eq!(b.join().unwrap().len(), 1);

    // A refusal decides at once; so does a run.
    let r = answers(agent(Some(0), 1), "refused", "the user said no");
    assert_eq!(refused(svc.in_session("lock", &cmd)), "the user said no");
    svc.watchers.lock().unwrap().clear();
    r.join().unwrap();
    let ok = answers(agent(Some(0), 1), "done", "");
    let body = crate::records::Command { id: "c1".into(), action: "lock".into(), ..Default::default() };
    let res = svc.run_action(&body, &cmd);
    assert_eq!((res.id.as_str(), res.status.as_str(), res.reason.as_str()), ("c1", "done", ""));
    svc.watchers.lock().unwrap().clear();
    assert_eq!(ok.join().unwrap(), [("lock".to_string(), cmd.clone())]);

    // run_action reports what the agent said.
    for (status, want) in [("refused", "refused"), ("failed", "failed")] {
        let t = answers(agent(Some(0), 1), status, "why");
        let res = svc.run_action(&body, &cmd);
        assert_eq!((res.status.as_str(), res.reason.as_str()), (want, "why"));
        svc.watchers.lock().unwrap().clear();
        t.join().unwrap();
    }
    std::fs::remove_dir_all(&base).unwrap();
}

/// A remote paste goes to the paste targets here, a desktop session first,
/// then tmux, then a console where its user allowed consoles, until one
/// pastes it; the words of a refusal are those of docs/reference/errors.md,
/// "Refused commands".
#[cfg(unix)]
#[test]
fn a_remote_paste_goes_to_the_targets_in_their_order() {
    use cbb_core::wire::why;
    use std::sync::mpsc::{Receiver, sync_channel};
    let base = std::env::temp_dir().join(format!("cbb-svc-inject-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let svc = Service::new(&config(&base, Vec::new()), log, false);
    let target = |name: &str, uid: Option<peer::Who>, size: usize| {
        let (tx, rx) = sync_channel(size);
        let id = svc.next_watcher.fetch_add(1, Ordering::SeqCst);
        svc.watchers.lock().unwrap().push(Watcher {
            id,
            target: name.into(),
            board: false,
            uid,
            act: false,
            images: false,
            files: false,
            html: false,
            tx,
        });
        rx
    };
    // A target that answers every paste with status, reason and the
    // catalogue's word of a refusal, and keeps what it was handed; reason
    // None hangs up without an answer.
    let answers = |rx: Receiver<ToWatcher>, status: &'static str, reason: Option<&'static str>, word: &'static str| {
        std::thread::spawn(move || {
            let mut got = Vec::new();
            while let Ok(ToWatcher::Inject(i)) = rx.recv() {
                got.push((i.text, i.method, i.enter, i.kind, i.name, !i.keys.is_empty()));
                if let Some(r) = reason {
                    let _ = i.done.send(crate::service::Injected {
                        status: status.into(),
                        reason: r.into(),
                        why: word.into(),
                    });
                }
            }
            got
        })
    };
    let clear = || svc.watchers.lock().unwrap().clear();
    let on = remotepaste::Settings { on: true, ..Default::default() };
    let body = crate::records::Command {
        id: "c1".into(),
        mode: "paste".into(),
        paste_kind: "text".into(),
        ..Default::default()
    };
    let paste = |text: &str, set| {
        let r = svc.inject(&body, text, set, "phone");
        (r.status, r.why, r.reason)
    };

    // Nothing here pastes; a console its user did not allow is no target.
    let (status, word, _) = paste("hi", on);
    assert_eq!(
        (status.as_str(), word.as_str()),
        ("refused", if cfg!(target_os = "macos") { why::APP_CLOSED } else { why::NO_TARGET })
    );
    let _console = target(CONSOLE, Some(0), 1);
    assert_eq!(paste("hi", on).1, why::CONSOLE_OFF);
    clear();

    // A text of control characters only, or with a line break where Enter
    // is not allowed, is refused before any target hears of it.
    let t = answers(target(TMUX, Some(0), 1), "done", Some(""), "");
    assert!(paste("", on).2.contains("only control characters"));
    let (status, word, _) = paste("ls\nrm", on);
    assert_eq!((status.as_str(), word.as_str()), ("refused", why::ENTER_OFF));
    clear();
    assert!(t.join().unwrap().is_empty());

    // A target whose user is at no screen takes nothing.
    let _away = target(TMUX, None, 1);
    let (_, word, reason) = paste("hi", on);
    assert_eq!(word, why::LOCKED);
    assert!(reason.contains("not at the screen"), "{reason}");
    clear();

    // A locked desktop session refuses; tmux, the next in order, pastes.
    let tmux = answers(target(TMUX, Some(0), 1), "done", Some(""), "");
    let desk = answers(target(DESKTOP, Some(0), 1), "refused", Some("the session is locked"), why::LOCKED);
    // Only a refusal carries its word to the sender (on_live/orders.rs,
    // outcome), so a done is its status alone.
    assert_eq!(paste("hi", on).0, "done");
    clear();
    assert_eq!(desk.join().unwrap(), [("hi".into(), "paste".into(), false, "text".into(), "phone".into(), true)]);
    assert_eq!(tmux.join().unwrap(), [("hi".into(), "paste".into(), false, "text".into(), "phone".into(), false)]);
    assert!(svc.grants.lock().unwrap().is_empty(), "a grant ends with the session's answer");

    // Only locked sessions: the sender hears it is locked.
    let desk = answers(target(DESKTOP, Some(0), 1), "refused", Some("the session is locked"), why::LOCKED);
    let (status, word, reason) = paste("hi", on);
    assert_eq!((status.as_str(), word.as_str(), reason.as_str()), ("refused", why::LOCKED, "the session is locked"));
    clear();
    desk.join().unwrap();

    // A target that hangs up failed; one that cannot take more is busy.
    let gone = answers(target(TMUX, Some(0), 1), "", None, "");
    let (status, word, reason) = paste("hi", on);
    assert_eq!((status.as_str(), word.as_str()), ("failed", ""));
    assert!(reason.contains("closed"), "{reason}");
    clear();
    gone.join().unwrap();
    let _full = target(TMUX, Some(0), 0);
    let (status, word, reason) = paste("hi", on);
    assert_eq!((status.as_str(), word.as_str()), ("refused", why::BUSY));
    assert!(reason.contains("busy"), "{reason}");
    clear();

    // With consoles allowed, a console pastes, and Enter lets a line break
    // through.
    let console = answers(target(CONSOLE, Some(0), 1), "done", Some(""), "");
    let set = remotepaste::Settings { console: true, enter: true, ..on };
    assert_eq!(paste("ls\nrm", set).0, "done");
    clear();
    assert_eq!(console.join().unwrap().len(), 1);
    std::fs::remove_dir_all(&base).unwrap();
}

/// A paste another device sends passes this device's own switches first
/// (docs/reference/cli.md, cbb paste-receive; docs/reference/errors.md,
/// "Refused commands"): off, Enter not allowed, secrets stopped, too many
/// from one device; a paste that is let through reaches a target, and the
/// paste log keeps every one but a secret.
#[cfg(unix)]
#[test]
fn a_paste_passes_this_devices_switches_first() {
    use cbb_core::wire::why;
    let base = std::env::temp_dir().join(format!("cbb-svc-paste-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let svc = Service::new(&config(&base, Vec::new()), log, false);
    let (tx, rx) = std::sync::mpsc::sync_channel(4);
    svc.watchers.lock().unwrap().push(Watcher {
        id: 1,
        target: TMUX.into(),
        board: false,
        uid: Some(0),
        act: false,
        images: false,
        files: false,
        html: false,
        tx,
    });
    let tmux = std::thread::spawn(move || {
        let mut n = 0;
        while let Ok(ToWatcher::Inject(i)) = rx.recv() {
            n += 1;
            let _ = i.done.send(crate::service::Injected {
                status: "done".into(),
                reason: String::new(),
                ..Default::default()
            });
        }
        n
    });
    let sender = |key: &str| Sender { key: key.into(), verified: key != "k-unverified", name: "phone".into() };
    let cmd = |kind: &str, enter: bool| crate::records::Command {
        id: "c".into(),
        by: "abcd".into(),
        mode: "paste".into(),
        paste_kind: kind.into(),
        enter,
        text: "hello".into(),
        ..Default::default()
    };
    let media_asked = std::sync::atomic::AtomicUsize::new(0);
    let media = |_: remotepaste::Settings| {
        media_asked.fetch_add(1, Ordering::SeqCst);
        wire::CommandResult { status: "done".into(), ..Default::default() }
    };
    let typed = |_: usize| {};
    let paste = |key: &str, body: &crate::records::Command, stopped: bool| {
        let r = svc.paste_from(&sender(key), body, stopped, &media, &typed);
        (r.status, r.why)
    };
    let refused = |w: &str| ("refused".to_string(), w.to_string());

    // Off until this device's user turns it on.
    assert_eq!(paste("k1", &cmd("text", false), false), refused(why::PASTE_OFF));
    remotepaste::save(&base, remotepaste::Settings { on: true, ..Default::default() }).unwrap();
    assert_eq!(paste("k2", &cmd("text", true), false), refused(why::ENTER_OFF));
    assert_eq!(paste("k3", &cmd("secret", false), true), refused(why::SECRETS_STOPPED));

    // At most one paste a second from one device.
    assert_eq!(paste("k4", &cmd("text", false), false).0, "done");
    assert_eq!(paste("k4", &cmd("text", false), false), refused(why::TOO_MANY));
    assert_eq!(paste("k-unverified", &cmd("secret", false), false).0, "done");
    assert_eq!(paste("k5", &cmd("media", false), false).0, "done");
    assert_eq!(media_asked.load(Ordering::SeqCst), 1);

    // The log keeps the pastes but the secret, each as it ended.
    let entries = remotepaste::read_log(&base).unwrap();
    let kept: Vec<_> = entries.iter().map(|e| (e.result.as_str(), e.reason.is_empty(), e.unverified)).collect();
    assert_eq!(
        kept,
        [
            ("refused", false, false),
            ("refused", false, false),
            ("done", true, false),
            ("refused", false, false),
            ("done", true, false),
        ]
    );
    assert!(entries.iter().all(|e| e.len == 5 && e.method == "paste" && e.by == "abcd" && e.name == "phone"));

    // Settings that do not read fail the paste rather than refuse it.
    std::fs::write(base.join("paste-receive"), b"{").unwrap();
    assert_eq!(paste("k6", &cmd("text", false), false), ("failed".to_string(), String::new()));
    svc.watchers.lock().unwrap().clear();
    assert_eq!(tmux.join().unwrap(), 2);
    std::fs::remove_dir_all(&base).unwrap();
}

/// A paste of a copy of images or files goes only to a desktop whose
/// clipboard takes it whole (docs/apps.md, remote paste of images and
/// files): with none, nothing is fetched and the sender hears there is
/// no target; a copy that does not arrive fails; a desktop that pastes
/// ends it.
#[cfg(unix)]
#[test]
fn a_copy_of_images_or_files_goes_to_a_desktop_that_takes_it() {
    use cbb_core::media::{Manifest, Part};
    use cbb_core::wire::why;
    let base = std::env::temp_dir().join(format!("cbb-svc-inject-copy-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let svc = Service::new(&config(&base, Vec::new()), log, false);
    let watcher = |target: &str, images: bool, files: bool, uid: Option<peer::Who>| {
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        let id = svc.next_watcher.fetch_add(1, Ordering::SeqCst);
        svc.watchers.lock().unwrap().push(Watcher {
            id,
            target: target.into(),
            board: true,
            uid,
            act: false,
            images,
            files,
            html: false,
            tx,
        });
        rx
    };
    let image = Manifest { size: 3, parts: vec![Part { kind: "image/png".into(), size: 3, ..Default::default() }] };
    let body = crate::records::Command {
        id: "c".into(),
        mode: "paste".into(),
        paste_kind: "media".into(),
        text: "0011".into(),
        ..Default::default()
    };
    let set = remotepaste::Settings { on: true, ..Default::default() };
    let fetched = std::sync::atomic::AtomicUsize::new(0);
    let run = |fetch_ok: bool| {
        let start = wire::CommandResult { id: "c".into(), status: "refused".into(), ..Default::default() };
        let r = svc.inject_copy(&body, set, "phone", &image, start, || {
            fetched.fetch_add(1, Ordering::SeqCst);
            if fetch_ok { Ok(()) } else { Err(Error::msg("the hub is gone")) }
        });
        (r.status, r.why, r.reason)
    };

    // No desktop at all.
    let (status, word, reason) = run(true);
    assert_eq!((status.as_str(), word.as_str()), ("refused", why::NO_TARGET));
    assert!(reason.contains("no desktop session"), "{reason}");
    // Targets that take only text: tmux, and a desktop with no images.
    let _tmux = watcher(TMUX, false, false, Some(0));
    let _text_desk = watcher(DESKTOP, false, true, Some(0));
    let (_, word, reason) = run(true);
    assert_eq!(word, why::NO_TARGET);
    assert!(reason.contains("take only text"), "{reason}");
    assert_eq!(fetched.load(Ordering::SeqCst), 0, "nothing is fetched for no target");

    // A desktop that takes images: the copy is fetched first.
    let desk = watcher(DESKTOP, true, false, Some(0));
    let (status, _, reason) = run(false);
    assert_eq!(status, "failed");
    assert!(reason.contains("did not arrive") && reason.contains("the hub is gone"), "{reason}");
    let desk = std::thread::spawn(move || {
        let ToWatcher::Inject(i) = desk.recv().unwrap() else { panic!("not a paste") };
        let _ = i.done.send(crate::service::Injected {
            status: "done".into(),
            reason: String::new(),
            ..Default::default()
        });
        (i.text, i.kind, i.keys.is_empty())
    });
    assert_eq!(run(true).0, "done");
    assert_eq!(desk.join().unwrap(), ("0011".to_string(), "media".to_string(), false));
    assert_eq!(fetched.load(Ordering::SeqCst), 2);
    assert!(svc.grants.lock().unwrap().is_empty(), "a grant ends with the session's answer");
    svc.watchers.lock().unwrap().clear();
    std::fs::remove_dir_all(&base).unwrap();
}

/// The group's and this computer's operations of the app API run as the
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
    let (op, h, _) = op_of(Op::GroupLeave(api::GroupLeave { remove_all: true, ..Default::default() }));
    assert_eq!((op.as_str(), h["force"].as_bool()), ("leave", Some(true)));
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
    assert!(h.get("allow_file_key").is_none(), "{h}");
    let (op, h, _) = op_of(Op::AdminsTake(api::AdminsTake { device: dev.clone() }));
    assert_eq!((op.as_str(), h["device"].as_str()), ("take_admin", Some(hexdev.as_str())));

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

/// The answers of docs/core-api.md's computer requests become the app
/// API's results: `{name}` names the device acted on (resolve's, every
/// device, comma-separated), /// `{leave, reached}` those removed and reached, and `{status}` the
/// switches of remote paste, the keyboard and the TVs; a command that the
/// service took is done.
#[test]
fn the_requests_answers_become_the_apis_results() {
    let base = std::env::temp_dir().join(format!("cbb-svc-answers-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let svc = Service::new(&config(&base, Vec::new()), log, false);
    let c = Conn { svc, caller: Caller { out: None, admin: true, accepted: 0, auth: String::new(), owner: None } };
    let answer = |op: Op, a: Value| c.answer_of(op, &a).unwrap_or_else(|e| panic!("{}", e.message));
    let named = |n: &str| Some(api::DeviceRef { name: n.into(), ..Default::default() });
    let dev = vec![0xef; 16];

    assert_eq!(
        answer(Op::MembersRemove(Default::default()), json!({ "name": "pi" })),
        R::MembersRemove(api::MembersRemoveResult { device: named("pi") })
    );
    assert_eq!(
        answer(Op::AdminsMake(Default::default()), json!({ "name": "mac" })),
        R::AdminsMake(api::AdminsMakeResult { device: named("mac") })
    );
    assert_eq!(
        answer(Op::AdminsTake(Default::default()), json!({ "name": "mac" })),
        R::AdminsTake(api::AdminsTakeResult { device: named("mac") })
    );
    for op in [Op::AdminsFreeze(Default::default()), Op::AdminsThaw(Default::default())] {
        assert_eq!(
            answer(op, json!({ "name": "mac" })),
            R::AdminsFreeze(api::AdminsFreezeResult { device: named("mac") })
        );
    }
    assert_eq!(
        answer(Op::AdminsResolve(Default::default()), json!({ "name": "mac, pi,," })),
        R::AdminsResolve(api::AdminsResolveResult { devices: vec![named("mac").unwrap(), named("pi").unwrap()] })
    );
    assert_eq!(
        answer(Op::DevicesDisplayName(Default::default()), json!({ "name": "old" })),
        R::DevicesDisplayName(api::DevicesDisplayNameResult { previous: "old".into() })
    );
    assert_eq!(answer(Op::GroupKeyLevel(Default::default()), json!({})), R::GroupKeyLevel(api::GroupKeyLevelResult {}));
    assert_eq!(
        answer(Op::GroupLeave(Default::default()), json!({ "leave": ["pi"], "reached": [] })),
        R::GroupLeave(api::GroupLeaveResult { removed: vec!["pi".into()], reached: Vec::new() })
    );

    let R::CommandSend(r) = answer(Op::CommandSend(api::CommandSend { device: dev.clone(), command: None }), json!({}))
    else {
        panic!("not a command's result")
    };
    assert_eq!((r.status, r.device.unwrap().id), (api::CommandStatus::Done as i32, dev.clone()));

    // A relay list the service gives wins over the one asked for.
    let asked = Op::AwayRelays(api::AwayRelays { relays: vec!["a.example:443".into()], consent: true });
    assert_eq!(
        answer(asked.clone(), json!({ "relays": ["b.example:443"] })),
        R::AwayRelays(api::AwayRelaysResult { relays: vec!["b.example:443".into()] })
    );
    assert_eq!(answer(asked, json!({})), R::AwayRelays(api::AwayRelaysResult { relays: vec!["a.example:443".into()] }));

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
    assert_eq!(answer(Op::NetworkHome(Default::default()), json!({})), R::Done(api::Done {}));
    std::fs::remove_dir_all(&base).unwrap();
}

/// cbb global hub allow (docs/reference/cli.md): read anywhere, set only
/// in a group, on or off and nothing else; off by default.
#[test]
fn hub_allow_is_read_anywhere_and_set_in_a_group() {
    let base = std::env::temp_dir().join(format!("cbb-svc-huballow-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let svc = Service::new(&config(&base, Vec::new()), log, false);
    let ask =
        |name: &str| svc.set_hub_allow(&Header { op: "hub_allow".into(), name: name.into(), ..Default::default() });
    let m = ask("").unwrap();
    assert!(!m.header.status.unwrap().hub_allow, "off by default");
    assert!(ask("on").unwrap_err().to_string().contains("no group"));
    assert!(ask("maybe").unwrap_err().to_string().contains("on or off"));
    assert!(!crate::huballow::on(&base), "nothing was set");
    std::fs::remove_dir_all(&base).unwrap();
}

/// On a group's root alone, the requests of docs/core-api.md's computer
/// table refuse what they cannot do, each saying why, and leave the group
/// as it was: a key level its own key store does not meet (only `files`
/// for a root key in a file), making itself an admin or freezing itself,
/// a second group, sync on for a time, a mute that names no device, sync
/// over the internet or a relay without consent, an arrangement that does
/// not read; `relay off` and `files` go through.
#[test]
fn the_root_alone_refuses_what_its_requests_cannot_do() {
    let base = std::env::temp_dir().join(format!("cbb-svc-root-alone-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let me = crate::founding::Me { name: "desk", os: 1, caps: cbb_core::records::body::CAP_ADMIN };
    crate::founding::found_with(&base, &me, uptime::wall_ms() as u64, &|| None).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let a = Service::new(&config(&base, Vec::new()), log, false);
    let la = a.start_live(&config(&base, Vec::new())).unwrap();
    let ask = |h: Header| a.request(&Message::new(h, Vec::new()));
    let op = |op: &str| Header { op: op.into(), ..Default::default() };
    let refused = |h: Header, why: &str| {
        let e = ask(h.clone()).expect_err(&h.op);
        assert!(e.to_string().contains(why), "{}: {e}", h.op);
    };

    refused(Header { value: "strong".into(), ..op("key_level") }, "proven or hardware");
    refused(Header { value: "files".into(), ..op("key_level") }, "proven or hardware");
    // The root's own key is in a file here, which attestation never proves.
    refused(Header { value: "proven".into(), ..op("key_level") }, "root");
    ask(Header { value: "hardware".into(), ..op("key_level") }).unwrap();
    let s = ask(op("status")).unwrap().header.status.unwrap();
    assert_eq!(s.key_level, "hardware");

    refused(Header { device: "desk".into(), ..op("make_admin") }, "the group's root");
    refused(Header { device: "nobody".into(), ..op("make_admin") }, "nobody");
    refused(Header { device: "nobody".into(), ..op("take_admin") }, "nobody");
    refused(Header { device: "desk".into(), ..op("freeze") }, "cannot freeze or unfreeze itself");
    refused(op("new"), "already in a group");

    refused(op("sync"), "on, true or false");
    refused(Header { on: Some(true), for_ms: 60_000, ..op("sync") }, "only with cbb sync off");
    refused(op("mute"), "-on");
    refused(Header { name: "on".into(), ..op("away") }, "consent");
    refused(Header { name: "relay".into(), relay: "relay.example:443".into(), ..op("away") }, "a relay learns");
    let m = ask(Header { name: "relay".into(), relay: "off".into(), ..op("away") }).unwrap();
    assert!(m.header.relays.is_empty(), "the group meets at no relay");
    // The apps name their relays in `relays` alone, with `relay` empty:
    // the project's by name, and none with no relay named.
    let m = ask(Header { name: "relay".into(), relays: vec!["default default".into()], consent: true, ..op("away") })
        .unwrap();
    assert_eq!(m.header.relays.len(), 1, "relays alone set the group's relay: {:?}", m.header.relays);
    let m = ask(Header { name: "relay".into(), consent: true, ..op("away") }).unwrap();
    assert!(m.header.relays.is_empty(), "no relay named meets at none");

    refused(op("arrange"), "which change");
    refused(Header { arrange: Some(json!({ "op": "sideways" })), ..op("arrange") }, "does not read");
    refused(op("paste"), "empty");

    // In a group the user lets admins make this computer a hub, and takes
    // it back (docs/reference/cli.md, cbb global hub allow).
    for (name, on) in [("on", true), ("off", false)] {
        let m = ask(Header { name: name.into(), ..op("hub_allow") }).unwrap();
        assert_eq!(m.header.status.unwrap().hub_allow, on, "{name}");
        assert_eq!(crate::huballow::on(&base), on, "{name} saved");
    }
    // No bug report waits (docs/core-api.md, "Bug reports"): bug answers
    // with nothing, and bug_allow with "always" still goes through.
    assert!(ask(op("bug")).unwrap().payload.is_empty(), "no report waits");
    let allow = Message::new(op("bug_allow"), br#"{"always":true}"#.to_vec());
    assert!(a.request(&allow).is_ok());
    la.close();
    std::fs::remove_dir_all(&base).unwrap();
}

/// Through the app API on a group's root alone (docs/api.md): the snapshot
/// names the key level the root set, the lifetimes are the defaults, an
/// empty clipboard is no copy, the arrangement comes back as the view, and
/// the confirmation of a request says how the person confirms it (on
/// Linux, the process `cbb` runs), none for one that needs no admin, and
/// bytes that are no request are refused.
#[test]
fn an_app_reads_the_root_alone() {
    let base = std::env::temp_dir().join(format!("cbb-svc-api-alone-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let me = crate::founding::Me { name: "desk", os: 1, caps: cbb_core::records::body::CAP_ADMIN };
    crate::founding::found_with(&base, &me, uptime::wall_ms() as u64, &|| None).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let a = Service::new(&config(&base, Vec::new()), log, false);
    let la = a.start_live(&config(&base, Vec::new())).unwrap();
    let mut admin = App::new(&a, true);
    let mut app = App::new(&a, false);

    admin.ok(Op::GroupKeyLevel(api::GroupKeyLevel { level: api::KeyLevel::KeyHardware as i32 }));
    let R::GroupSnapshot(g) = app.ok(Op::GroupSnapshot(Default::default())) else { panic!() };
    assert_eq!(g.key_level, api::KeyLevel::KeyHardware as i32);
    assert_eq!(g.role, api::engine_hello_result::Role::Root as i32);
    assert_eq!(g.stop, api::group_snapshot_result::Stop::None as i32);
    let R::GroupLifetimes(l) =
        admin.ok(Op::GroupLifetimes(api::GroupLifetimes { copy_ms: Some(600_000), secret_ms: None }))
    else {
        panic!()
    };
    assert_eq!((l.copy_ms, l.secret_ms), (600_000, 60_000));

    let R::ClipCurrent(c) = app.ok(Op::ClipCurrent(Default::default())) else { panic!() };
    assert_eq!(c.copy, None, "an empty clipboard is no copy");
    // A secret copied here is the current copy, of its kind.
    let secret =
        Message::new(Header { op: "copy".into(), kind: "secret".into(), ..Default::default() }, b"pin".to_vec());
    a.request(&secret).unwrap();
    let R::ClipCurrent(c) = app.ok(Op::ClipCurrent(Default::default())) else { panic!() };
    let c = c.copy.unwrap();
    assert_eq!((c.kind, c.text.as_str()), (api::CopyKind::Secret as i32, "pin"));

    let reset = api::DevicesArrange { op: Some(api::devices_arrange::Op::Reset(Default::default())) };
    let R::DevicesView(v) = app.ok(Op::DevicesArrange(reset)) else { panic!() };
    assert!(!v.tiles.is_empty(), "this device's tile at least");

    let confirm = |app: &mut App, request: Vec<u8>| app.send(Op::HostAdminConfirm(api::HostAdminConfirm { request }));
    let remove =
        api::Request { op: Some(Op::MembersRemove(api::MembersRemove { device: vec![1; 16] })), ..Default::default() };
    if cfg!(target_os = "linux") {
        let Some(R::HostAdminConfirm(c)) = confirm(&mut app, remove.encode_to_vec()).result else { panic!() };
        assert_eq!(c.answer, "process");
        assert!(c.action.starts_with("cbb remove"), "{}", c.action);
    }
    let sync = api::Request { op: Some(Op::ClipSync(api::ClipSync { on: true, for_ms: 0 })), ..Default::default() };
    let Some(R::HostAdminConfirm(c)) = confirm(&mut app, sync.encode_to_vec()).result else { panic!() };
    assert_eq!(c.answer, "none", "this device's own sync needs no admin");
    let relay = api::Request {
        op: Some(Op::CommandSend(api::CommandSend {
            device: vec![1; 16],
            command: Some(api::command_send::Command::Relay(Default::default())),
        })),
        ..Default::default()
    };
    let Some(R::HostAdminConfirm(c)) = confirm(&mut app, relay.encode_to_vec()).result else { panic!() };
    assert_eq!(c.answer, "none", "a request the table has none for");
    let Some(R::Error(e)) = confirm(&mut app, vec![0xff, 0xff]).result else { panic!() };
    assert_eq!(e.code, "api/decode");
    let Some(R::Error(e)) = confirm(&mut app, api::Request::default().encode_to_vec()).result else { panic!() };
    assert_eq!(e.code, "api/args");
    la.close();
    std::fs::remove_dir_all(&base).unwrap();
}

/// A watcher holds the device's clipboard for the service: it gets each
/// write the engine decides on, in order, with its kind, its way and a
/// secret's lifetime; a write decided while none was connected goes to the
/// next one if the device's own text is still that; what it copies becomes
/// the device's own text. A paste target it does not name, a kind it does
/// not know and an operation it does not send are only logged, and a
/// watcher that only pastes reports no clipboard.
#[test]
fn a_watcher_takes_the_writes_and_reports_its_clipboard() {
    use crate::clip::{Kind, Via};
    let base = std::env::temp_dir().join(format!("cbb-svc-watcher-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let me = crate::founding::Me { name: "desk", os: 1, caps: cbb_core::records::body::CAP_ADMIN };
    crate::founding::found_with(&base, &me, uptime::wall_ms() as u64, &|| None).unwrap();
    let logged = Arc::new(Mutex::new(Vec::<String>::new()));
    let lines = logged.clone();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(move |s| lines.lock().unwrap().push(s.to_string()));
    let a = Service::new(&config(&base, Vec::new()), log, false);
    let la = a.start_live(&config(&base, Vec::new())).unwrap();
    let write = |text: &str, kind, via, seq, ttl| crate::service::WriteReq {
        text: text.into(),
        media: None,
        kind,
        via,
        seq,
        ttl,
    };
    let watch = |h: Header, clip: &[u8]| {
        let (mut cli, srv) = UnixStream::pair().unwrap();
        let svc = a.clone();
        let served = std::thread::spawn(move || svc.serve(srv, false));
        control::write(&mut cli, &Message::new(Header { op: "watch".into(), ..h }, clip.to_vec())).unwrap();
        cli.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        let mut r = control::Reader::new(cli.try_clone().unwrap());
        assert_eq!(r.read().unwrap().unwrap().header.op, "reply");
        (cli, r, served)
    };
    let said = |what: &str| logged.lock().unwrap().iter().any(|l| l.contains(what));

    // Nobody holds the clipboard: the write waits, and goes nowhere once
    // the device's text is another.
    a.deliver(write("early", Kind::Text, Via::Copy, 1, None));
    assert!(a.pending.lock().unwrap().is_some());
    let (mut cli, mut r, served) =
        watch(Header { kind: "text".into(), inject: "carrier-pigeon".into(), ..Default::default() }, b"stale");
    assert!(a.pending.lock().unwrap().is_none());
    assert!(said("\"carrier-pigeon\", which is not known"), "{:?}", logged.lock().unwrap());
    assert_eq!(la.board.local().map(|l| l.0).as_deref(), Some("stale"));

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
    assert!(said("unknown kind \"weird\""));
    assert!(said("a watcher sent \"dance\""));
    assert_eq!(la.board.local().map(|l| l.0).as_deref(), Some("hello"));

    // The device's text is still the write's: the next watcher gets it
    // in place of the stale text its clipboard holds.
    a.deliver(write("hello", Kind::Text, Via::Copy, 4, None));
    let (cli, mut r, served) = watch(Header::default(), b"older");
    let m = r.read().unwrap().unwrap();
    assert_eq!((m.header.op.as_str(), m.header.seq), ("write", 4));
    assert_eq!(m.payload, b"hello");
    assert_eq!(la.board.local().map(|l| l.0).as_deref(), Some("hello"), "the stale text is not taken");
    drop((cli, r));
    served.join().unwrap();

    // A watcher that only pastes holds no clipboard.
    let (mut cli, r, served) = watch(Header { paste_only: true, ..Default::default() }, b"not mine");
    assert_eq!(la.board.local().map(|l| l.0).as_deref(), Some("hello"));
    report(&mut cli, "copied", "text", b"nope");
    drop((cli, r));
    served.join().unwrap();
    assert!(said("which it does not send"));
    assert_eq!(la.board.local().map(|l| l.0).as_deref(), Some("hello"));
    // The group stops before its files go: it may still be writing them.
    la.close();
    std::fs::remove_dir_all(&base).unwrap();
}

/// A streaming request's answers become its process's states, in order
/// (docs/api.md, "Processes"): a fingerprint to show, a code or an
/// invitation with its expiry, a device to confirm, a device that did not
/// pair (which may be tried again), done with the device's name; an error
/// fails it with the request's own words; answers that end without one
/// fail it as ended.
#[test]
fn a_streams_answers_become_the_process_states() {
    let base = std::env::temp_dir().join(format!("cbb-svc-api-follow-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let svc = Service::new(&config(&base, Vec::new()), log, false);
    let open = || {
        let (name, st) = add(&svc, None, Ps::Starting(ps::Starting {}), Waits::Nothing, Work::Nothing, None);
        let (r, w) = std::io::pipe().unwrap();
        let p = svc.api.procs.lock().unwrap().get(&name).cloned().unwrap();
        let s = svc.clone();
        let followed = std::thread::spawn(move || follow(&s, &p, r));
        (name, st.version, w, followed)
    };
    let next = |name: &str, version: &mut u64| {
        let n = api::ProcessNext { process: name.into(), version: *version, timeout_ms: 10_000 };
        let Ok(R::ProcessState(s)) = super::next(&svc, n, None) else { panic!("no state") };
        assert!(s.version > *version, "no new state");
        *version = s.version;
        s.state.unwrap()
    };
    let say = |w: &mut PipeWriter, h: Header| control::write(w, &Message::new(h, Vec::new())).unwrap();

    let (name, mut v, mut w, followed) = open();
    say(&mut w, Header { fingerprint: "AB12".into(), ..Default::default() });
    assert_eq!(next(&name, &mut v), Ps::ShowFingerprint(ps::ShowFingerprint { fingerprint: "AB12".into() }));
    let before = wall_ms();
    say(&mut w, Header { code: "123456".into(), invite: "cbb://pair/x".into(), expires: 60, ..Default::default() });
    let Ps::ShowCode(c) = next(&name, &mut v) else { panic!() };
    assert_eq!((c.qr.as_str(), c.digits.as_str(), c.invite.as_str()), ("cbb://pair/x", "123456", ""));
    assert!(c.expires_ms >= before + 60_000 && c.expires_ms <= wall_ms() + 60_000, "{}", c.expires_ms);
    say(&mut w, Header { invite: "cbb://join/y".into(), ..Default::default() });
    let Ps::ShowCode(c) = next(&name, &mut v) else { panic!() };
    assert_eq!((c.invite.as_str(), c.digits.as_str()), ("cbb://join/y", ""));
    let joining =
        control::Joining { id: "ab".repeat(16), name: "pi".into(), os: "linux".into(), fingerprint: "CD34".into() };
    say(&mut w, Header { joining: Some(joining), ..Default::default() });
    let Ps::Confirm(c) = next(&name, &mut v) else { panic!() };
    assert_eq!((c.name.as_str(), c.os.as_str(), c.fingerprint.as_str()), ("pi", "linux", "CD34"));
    let p = svc.api.procs.lock().unwrap().get(&name).cloned().unwrap();
    assert!(matches!(&p.slot.lock().unwrap().work, Work::Asking(id) if *id == "ab".repeat(16)));
    say(&mut w, Header { refused: true, detail: "the user said no".into(), ..Default::default() });
    let Ps::Failed(f) = next(&name, &mut v) else { panic!() };
    assert!(f.retry);
    assert_eq!(f.error.unwrap().details, "the user said no");
    say(&mut w, Header { done: true, name: "pi".into(), ..Default::default() });
    let Ps::Done(d) = next(&name, &mut v) else { panic!() };
    assert_eq!(d.device.unwrap().name, "pi");
    followed.join().unwrap();

    let (name, mut v, mut w, followed) = open();
    say(
        &mut w,
        Header { error: "the window is closed".into(), details: "closed by the user".into(), ..Default::default() },
    );
    let Ps::Failed(f) = next(&name, &mut v) else { panic!() };
    assert!(!f.retry);
    let e = f.error.unwrap();
    assert_eq!((e.message.as_str(), e.details.as_str()), ("the window is closed", "closed by the user"));
    followed.join().unwrap();

    let (name, mut v, w, followed) = open();
    drop(w);
    let Ps::Failed(f) = next(&name, &mut v) else { panic!() };
    assert_eq!(f.error.unwrap().code, "process/ended");
    followed.join().unwrap();
    std::fs::remove_dir_all(&base).unwrap();
}

/// A new group through the app API (docs/api.md, processes): the process
/// opens on the recovery sheet, which the person saves, and ends naming
/// this device and the group; the service then runs in the group, and a
/// second new group is refused.
#[test]
fn a_new_group_is_a_process_that_shows_its_recovery_sheet() {
    let base = std::env::temp_dir().join(format!("cbb-svc-api-new-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let a = Service::new(&config(&base, Vec::new()), log, false);
    let mut admin = App::new(&a, true);
    let open =
        || Op::ProcessOpen(api::ProcessOpen { kind: Some(api::process_open::Kind::CreateGroup(Default::default())) });
    let R::ProcessOpen(p) = admin.ok(open()) else { panic!() };
    let Some(Ps::ShowRecovery(sheet)) = p.state.unwrap().state else { panic!("not the recovery sheet") };
    assert!(sheet.text.len() >= 4, "{:?}", sheet.text);
    // The QR code is text in QR's alphanumeric mode that starts with CBBR
    // (docs/protocol.md, "The QR code, version 1").
    assert!(sheet.qr.starts_with("CBBR"), "{}", sheet.qr);
    let answer = |a: api::process_answer::Answer| {
        Op::ProcessAnswer(api::ProcessAnswer { process: p.process.clone(), answer: Some(a), ..Default::default() })
    };
    assert_eq!(admin.error(answer(api::process_answer::Answer::Confirm(true))).code, "process/answer");
    assert!(matches!(admin.ok(answer(api::process_answer::Answer::Saved(true))), R::Done(_)));
    let next = Op::ProcessNext(api::ProcessNext { process: p.process.clone(), version: 0, timeout_ms: 10_000 });
    let R::ProcessState(s) = admin.ok(next) else { panic!() };
    let Some(Ps::Done(d)) = s.state else { panic!("{s:?}") };
    assert!(!d.group.is_empty() && d.device.is_some(), "{d:?}");
    assert!(on_live::in_group(&base));
    let live = a.start_live(&config(&base, Vec::new())).unwrap();
    let e = a.request(&Message::new(Header { op: "new".into(), ..Default::default() }, Vec::new())).unwrap_err();
    assert!(e.message().contains("already in a group"), "{}", e.message());
    live.close();
    std::fs::remove_dir_all(&base).unwrap();
}

/// An answer to a confirm state carries that state's version: one for
/// another version is refused with process/stale, so a late answer never
/// admits the next device (docs/api.md, processes); the answer goes to the
/// stream naming the device that asked.
#[test]
fn a_late_consent_is_refused_and_a_current_one_names_the_device() {
    use std::io::BufRead;
    let base = std::env::temp_dir().join(format!("cbb-svc-api-consent-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let svc = Service::new(&config(&base, Vec::new()), log, false);
    let c = Conn {
        svc: svc.clone(),
        caller: Caller { out: None, admin: true, accepted: 0, auth: String::new(), owner: None },
    };
    let id = "cd".repeat(16);
    let confirm = Ps::Confirm(ps::Confirm { name: "pi".into(), ..Default::default() });
    let (r, w) = std::io::pipe().unwrap();
    let (name, st) = add(&svc, None, confirm.clone(), Waits::Confirm, Work::Asking(id.clone()), Some(w));
    let consent = |version: u64, yes: bool| api::ProcessAnswer {
        process: name.clone(),
        version,
        answer: Some(api::process_answer::Answer::Confirm(yes)),
    };
    let e = c.answer(consent(st.version + 1, true)).unwrap_err();
    assert_eq!(e.code, "process/stale");
    assert!(matches!(c.answer(consent(st.version, true)), Ok(R::Done(_))));
    let mut line = String::new();
    std::io::BufReader::new(r).read_line(&mut line).unwrap();
    let said: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(said, json!({ "op": "answer", "args": { "consent": true, "device": id } }));
    let p = svc.api.procs.lock().unwrap().get(&name).cloned().unwrap();
    assert!(matches!(p.state().state, Some(Ps::Connecting(_))));
    // Answered once, the process waits for nothing more.
    assert_eq!(c.answer(consent(p.state().version, false)).unwrap_err().code, "process/answer");

    // A process with no stream to answer takes no answer.
    let (name, st) = add(&svc, None, confirm, Waits::Confirm, Work::Nothing, None);
    let a = api::ProcessAnswer {
        process: name,
        version: st.version,
        answer: Some(api::process_answer::Answer::Confirm(false)),
    };
    assert_eq!(c.answer(a).unwrap_err().code, "process/answer");
    std::fs::remove_dir_all(&base).unwrap();
}

/// group.leave: without remove_all, the main device of a group with other
/// devices is refused with group/root_leaves, whose details name them, one
/// per line (api/src/v1.rs, GroupLeave), and it stays in the group.
#[cfg(unix)]
#[test]
fn the_main_device_with_others_is_refused_its_leave() {
    let (da, db) = crate::mesh::tests::two_dirs_own_b("svc-api-root-leave", &crate::mesh::tests::own);
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let a = Service::new(&config(&da, Vec::new()), log, false);
    let la = a.start_live(&config(&da, Vec::new())).unwrap();
    let mut admin = App::new(&a, true);
    let e = admin.error(Op::GroupLeave(Default::default()));
    assert_eq!(e.code, "group/root_leaves");
    // The fixture's group holds b and c beside the main device.
    let mut named: Vec<&str> = e.details.lines().collect();
    named.sort();
    assert_eq!(named, ["b", "c"]);
    assert!(on_live::in_group(&da), "a refused leave leaves nothing");
    la.close();
    let _ = std::fs::remove_dir_all(&da);
    let _ = std::fs::remove_dir_all(&db);
}

#[test]
fn every_client_of_the_service_sees_the_same_revisions_of_the_state() {
    let (da, db) = two_dirs("svc-state");
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let a = Service::new(&config(&da, Vec::new()), log.clone(), false);
    let la = a.start_live(&config(&da, Vec::new())).unwrap();
    let port = a.port.lock().unwrap().unwrap();
    let b = Service::new(&config(&db, Vec::new()), log.clone(), false);
    let lb = b.start_live(&config(&db, vec![SocketAddr::from((Ipv4Addr::LOCALHOST, port))])).unwrap();
    let end = Instant::now() + Duration::from_secs(10);
    while !la.mesh.connected().contains(&lb.mesh.device()) {
        assert!(Instant::now() < end, "no connection");
        std::thread::sleep(Duration::from_millis(20));
    }
    let next_state = |app: &mut App, want: &dyn Fn(&api::AppState) -> bool| loop {
        if let Some(E::StateChanged(s)) = app.event().event
            && want(&s)
        {
            return s;
        }
    };
    let (mut one, mut two) = (App::new(&a, false), App::new(&a, false));
    for app in [&mut one, &mut two] {
        assert!(matches!(app.ok(Op::EventsSubscribe(Default::default())), R::Done(_)));
    }
    let mut app = App::new(&a, true);
    let R::State(s) = app.ok(Op::StateWatch(Default::default())) else { panic!("no state") };
    assert!(s.epoch != 0 && s.revision >= 1);
    let b_id = lb.mesh.device().0.to_vec();
    assert!(s.devices.iter().any(|d| d.id == b_id && d.online), "{:?}", s.devices);
    assert!(s.pending.is_empty());

    // This device's sync goes off: both clients get it in the same
    // revision.
    app.ok(Op::ClipSync(api::ClipSync { on: false, for_ms: 0 }));
    let named = |s: &api::AppState| s.standing.as_ref().is_some_and(|s| s.sync_off);
    let s1 = next_state(&mut one, &named);
    let s2 = next_state(&mut two, &named);
    assert_eq!((s1.epoch, s1.revision), (s2.epoch, s2.revision));
    let R::State(now) = app.ok(Op::StateGet(Default::default())) else { panic!("no state") };
    assert_eq!(now.revision, s1.revision, "nothing more changed");
    assert_eq!(app.error(Op::IntentCancel(api::IntentCancel { id: "i9".into() })).code, "intent/unknown");
}
