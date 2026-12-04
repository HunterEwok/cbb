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
    let me = crate::founding::Me { name: "desk", os: 1, caps: cbb_core::records::body::CAP_ADMIN };
    crate::founding::found_with(&base, &me, uptime::wall_ms() as u64, &|| None).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let a = Service::new(&config(&base, Vec::new()), log, false);
    let la = a.start_live(&config(&base, Vec::new())).unwrap();
    let mut root = App::new(&a, true);
    // The pairing window as a process: its code, then let go.
    // On the root the window may make the phone that joins an admin.
    let add = api::process_open::AddDevice { admin: true, ..Default::default() };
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
    p.set(&svc, Ps::Connecting(ps::Connecting { name: String::new() }), Waits::Nothing);
    assert!(matches!(mine.try_recv(), Ok(api::Event { event: Some(E::Process(_)) })));
    assert!(theirs.try_recv().is_err());
    let _ = std::fs::remove_dir_all(&base);
}
