// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::net::{Ipv4Addr, SocketAddr};

use super::*;
use crate::live::NotYet;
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

fn ask(svc: &Service, op: &str, f: impl FnOnce(&mut Header)) -> Result<Message> {
    let mut h = Header { op: op.into(), ..Default::default() };
    f(&mut h);
    svc.request(&Message { header: h, payload: Vec::new() })
}

fn until(what: &str, f: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !f() {
        assert!(Instant::now() < end, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_group_of_0_6_runs_the_clipboard_status_and_devices() {
    let (da, db) = two_dirs("svc-live");
    assert!(in_group(&da));
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let a = Service::new(&config(&da, Vec::new()), log.clone(), false);
    let la = a.start_live(&config(&da, Vec::new())).unwrap();
    let port = a.port.lock().unwrap().unwrap();
    let b = Service::new(&config(&db, Vec::new()), log.clone(), false);
    let lb = b.start_live(&config(&db, vec![SocketAddr::from((Ipv4Addr::LOCALHOST, port))])).unwrap();
    until("the connection", || la.mesh.connected().contains(&lb.mesh.device()));

    let st = ask(&a, "status", |_| {}).unwrap().header.status.unwrap();
    assert_eq!(st.device, id_text(&la.mesh.device()));
    assert_eq!(st.group, la.tag());
    assert!(!st.removed);
    // A new group tells nothing; a notice hidden stays hidden in the set.
    assert!(st.notices.is_empty(), "{:?}", st.notices);
    for bad in ["", "AAAA"] {
        let e = ask(&a, "dismiss", |h| h.value = bad.into()).unwrap_err();
        assert!(e.message().contains("a notice's id"), "{}", e.message());
    }
    let id = cbb_core::bytes::b64::encode(&[9; 32]);
    assert!(ask(&a, "dismiss", |h| h.value = id.clone()).unwrap().header.done);
    let rid = crate::notices::record_id(&id).unwrap();
    assert!(la.mesh.set().lock().unwrap().dismissed().any(|d| *d == rid));
    let devs = ask(&a, "devices", |_| {}).unwrap().header.devices;
    assert_eq!(devs.len(), 3);
    until("b's hello", || ask(&a, "devices", |_| {}).unwrap().header.devices.iter().any(|d| d.online && !d.this));

    // A copy b sends is the clipboard's on a, which paste gives.
    let end = Instant::now() + Duration::from_secs(10);
    while la.board.local().is_none() {
        let m = Message { header: Header { op: "copy".into(), ..Default::default() }, payload: b"over".to_vec() };
        b.request(&m).unwrap();
        assert!(Instant::now() < end, "the copy never came");
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(ask(&a, "paste", |_| {}).unwrap().payload, b"over");

    // Sync off on this device, and the standing says so.
    let s = ask(&a, "sync", |h| h.on = Some(false)).unwrap().header.standing.unwrap();
    assert!(s.sync_off);
    ask(&a, "sync", |h| h.on = Some(true)).unwrap();

    // This device mutes itself, by its name.
    ask(&a, "mute", |h| h.device = "a".into()).unwrap();
    assert!(ask(&a, "muted", |_| {}).unwrap().header.standing.unwrap().muted);
    ask(&a, "unmute", |h| h.device = "a".into()).unwrap();

    // Neither holds the root key nor an admin key: the devices list is
    // refused, and says why.
    let e = ask(&a, "rename", |h| (h.device, h.name) = ("b".into(), "bee".into())).unwrap_err();
    assert!(e.message().contains("only an admin can change the devices list"), "{}", e.message());

    // Neither invites: an invitation comes from the root or an admin.
    let e = invite_now(&a, &la, |_| {}).unwrap_err();
    assert!(e.message().contains("only the group's root or an admin adds devices"), "{}", e.message());
    // No hub to stop or move here: a device that serves not is told so,
    // with or without -yes, rather than that it is the last hub.
    let e = ask(&a, "away", |h| h.name = "hub-off".into()).unwrap_err();
    assert!(e.message().contains("no hub of the group"), "{}", e.message());
    let e = ask(&a, "away", |h| (h.name, h.force) = ("hub-off".into(), true)).unwrap_err();
    assert!(e.message().contains("no hub of the group"), "{}", e.message());
    let e = ask(&a, "away", |h| h.name = "move".into()).unwrap_err();
    assert!(e.message().contains("names the device"), "{}", e.message());
    // A hub command that names another device's key as the hub is not for
    // this device: refused, whoever signed it.
    let order = crate::orders::Order::Hub(crate::orders::Hub {
        hub: Some(("127.0.0.1:9".into(), [9; 32])),
        forwarders: Vec::new(),
        stop: false,
    });
    let t = crate::commands::Taken {
        kind: order.kind(),
        id: [1; 16],
        signer: cbb_core::records::KeyHash([2; 32]),
        orders: order.orders().unwrap(),
    };
    let e = a.live_command(&la, &t).unwrap_err();
    assert!(e.message().contains("names another device as the hub"), "{}", e.message());
    let stop = crate::orders::Order::Hub(crate::orders::Hub { stop: true, ..Default::default() });
    let t = crate::commands::Taken { kind: stop.kind(), orders: stop.orders().unwrap(), ..t };
    // A hub command that stops a device that serves not turns its Hub
    // setting off all the same, so that it does not become one.
    crate::huballow::save(&a.state_dir, crate::huballow::Settings { on: true }).unwrap();
    a.live_command(&la, &t).unwrap();
    assert!(!crate::huballow::on(&a.state_dir), "the Hub setting is off");
    // A small device's own command: this device has none.
    let open = crate::orders::Order::Device { name: "open".into(), args: None };
    let t = crate::commands::Taken { kind: open.kind(), orders: open.orders().unwrap(), ..t };
    let e = a.live_command(&la, &t).unwrap_err();
    assert!(e.find::<NotYet>().is_none(), "{}", e.for_log());
    assert_eq!(e.message(), "this device has no command open");
    assert_eq!(e.find::<crate::commands::Refuse>().map(|r| r.0), Some(cbb_core::wire::why::NO_COMMAND));
    // A hub command for this device while sync over the internet is off
    // here: its Hub setting goes on, and the sender's app hears that the
    // device becomes a hub once its user turns sync over the internet on.
    let own = crate::orders::Order::Hub(crate::orders::Hub {
        hub: Some(("127.0.0.1:9".into(), la.mesh.own().hash().0)),
        forwarders: Vec::new(),
        stop: false,
    });
    let t = crate::commands::Taken { kind: own.kind(), orders: own.orders().unwrap(), ..t };
    let e = a.live_command(&la, &t).unwrap_err();
    assert_eq!(e.find::<crate::commands::Refuse>().map(|r| r.0), Some(cbb_core::wire::why::HUB_OFF), "{}", e.message());
    assert!(crate::huballow::on(&a.state_dir), "the Hub setting is on");
    // Its own hub request with no address and no forwarder is refused.
    let e = ask(&a, "away", |h| (h.name, h.consent) = ("hub".into(), true)).unwrap_err();
    assert!(e.message().contains("an address on the internet or a forwarder"), "{}", e.message());
    // Sync over the internet turns on, with consent to keys in files, and
    // off; cbb global shows it.
    assert!(ask(&a, "away", |_| {}).unwrap().header.status.unwrap().away.is_none(), "off");
    let e = ask(&a, "away", |h| h.name = "on".into()).unwrap_err();
    assert!(e.message().contains("needs your consent"), "{}", e.message());
    let on = ask(&a, "away", |h| (h.name, h.consent) = ("on".into(), true)).unwrap();
    assert!(on.header.status.unwrap().away.unwrap().keys_in_file);
    assert!(ask(&a, "away", |_| {}).unwrap().header.status.unwrap().away.is_some(), "on");
    let off = ask(&a, "away", |h| h.name = "off".into()).unwrap();
    assert!(off.header.status.unwrap().away.is_none());
    // The signed release and entry points have moved: none is held yet.
    for (op, says) in [("release_held", "no signed release"), ("entries_get", "no signed entry points")] {
        let e = ask(&a, op, |_| {}).unwrap_err();
        assert!(e.find::<NotYet>().is_none() && e.message().contains(says), "{op}: {}", e.for_log());
    }
    // Muting another device takes an admin.
    let e = ask(&a, "mute", |h| h.device = "b".into()).unwrap_err();
    assert!(e.message().contains("only an admin mutes a device"), "{}", e.message());
    // A request that needs no group is answered as ever.
    assert_eq!(ask(&a, "version", |_| {}).unwrap().header.status.unwrap().version, VERSION);
    lb.close();
    la.close();
}

/// The client's side of a pairing: reads the service's answers to the
/// last, and gives the tries it was told failed and that last answer.
/// cbb invite on svc, answered at once: an error, before anything opens.
fn invite_now(svc: &Service, live: &Arc<Live>, f: impl FnOnce(&mut Header)) -> Result<()> {
    let (_cli, srv) = UnixStream::pair().unwrap();
    let mut h = Header { op: "invite".into(), ..Default::default() };
    f(&mut h);
    let mut out = srv.try_clone().unwrap();
    svc.live_invite(live, &Message::new(h, Vec::new()), control::Reader::new(srv), &mut out)
}

fn client(conn: UnixStream) -> std::thread::JoinHandle<(usize, Message)> {
    std::thread::spawn(move || {
        let mut r = control::Reader::new(conn);
        let mut failed = 0;
        loop {
            let m = r.read().unwrap().unwrap();
            assert!(m.header.error.is_empty(), "{}", m.header.error);
            if m.header.done {
                return (failed, m);
            }
            if m.header.refused {
                failed += 1;
            }
        }
    })
}

#[test]
fn a_computer_pairs_with_the_window_of_a_new_group() {
    let base = std::env::temp_dir().join(format!("cbb-svc-pair-{}", std::process::id()));
    let (da, dc) = (base.join("a"), base.join("c"));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&da).unwrap();
    std::fs::create_dir_all(&dc).unwrap();
    let me = crate::founding::Me {
        name: "desk",
        os: 1,
        caps: cbb_core::records::body::CAP_DIALS | cbb_core::records::body::CAP_HUB,
    };
    let f = crate::founding::found_with(&da, &me, uptime::wall_ms() as u64, &|| None).unwrap();
    assert!(!f.sheet.is_empty());
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let a = Service::new(&config(&da, Vec::new()), log.clone(), false);
    let la = a.start_live(&config(&da, Vec::new())).unwrap();
    let port = a.port.lock().unwrap().unwrap();

    // The window: opened with its six digits, a failed try, then the
    // device's name.
    let (a_cli, a_srv) = UnixStream::pair().unwrap();
    let opened = {
        let mut r = control::Reader::new(a_cli.try_clone().unwrap());
        let (a2, la2) = (a.clone(), la.clone());
        std::thread::spawn(move || {
            let mut out = a_srv.try_clone().unwrap();
            a2.live_pair_window(&la2, control::Reader::new(a_srv), &mut out).unwrap();
        });
        r.read().unwrap().unwrap()
    };
    let digits = opened.header.code.clone();
    assert!(cbb_core::join::invitation::home_secret(&digits).is_some(), "six digits");
    assert_eq!(opened.header.kind, crate::admit_cli::HOME_WINDOW);
    assert!(opened.header.expires > 0);
    until("the window to open", || la.window_open());
    // Its mDNS announcement names its ID, and the QR code carries it with
    // the digits and the member key.
    let id = crate::discovery::Peers::window_id(&*la);
    assert_eq!(id.len(), 32);
    if !opened.header.invite.is_empty() {
        let link = cbb_core::join::invitation::WindowLink::parse(&opened.header.invite).unwrap();
        assert_eq!(
            (cbb_core::bytes::hex(&link.id), &link.digits, link.fp),
            (id.clone(), &digits, la.mesh.own().hash())
        );
    }
    let at_a = client(a_cli);
    let link = |digits: &str| {
        cbb_core::join::invitation::WindowLink {
            addrs: vec![format!("127.0.0.1:{port}")],
            fp: la.mesh.own().hash(),
            id: cbb_core::join::invitation::hex_bytes(&id).unwrap(),
            digits: digits.to_string(),
        }
        .text()
    };

    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|l| eprintln!("{l}"));
    let c = Service::new(&config(&dc, Vec::new()), log, false);
    let join = |code: String| {
        let (c_cli, c_srv) = UnixStream::pair().unwrap();
        let h = Header { op: "join".into(), code, name: "laptop".into(), ..Default::default() };
        let mut out = c_srv.try_clone().unwrap();
        let got = c.live_join(&Message::new(h, Vec::new()), &mut out);
        drop(c_cli);
        got
    };
    // Wrong digits: refused, the window stays open and says so.
    let wrong = if digits == "000000" { "000001" } else { "000000" };
    let e = join(link(wrong)).unwrap_err();
    assert!(e.message().contains("not the window's"), "{}", e.for_log());
    assert!(!in_group(&dc));
    assert!(la.window_open());
    // The window's digits.
    join(link(&digits)).unwrap();

    let (failed, done) = at_a.join().unwrap();
    assert_eq!(failed, 1, "the window told of the wrong try");
    assert_eq!(done.header.name, "laptop");
    assert!(in_group(&dc));
    until("the record", || la.mesh.state().devices.iter().any(|d| d.name == "laptop"));
    assert!(!la.window_open());
    // A second window may open now.
    assert!(a.pairing.lock().unwrap().is_none());
    // The new device starts in its group and dials the address it joined at.
    let lc = c.start_live(&config(&dc, Vec::new())).unwrap();
    until("the new device's connection", || {
        la.mesh.connected().contains(&lc.mesh.device()) && lc.mesh.connected().contains(&la.mesh.device())
    });
    lc.close();
    la.close();
}

/// A device that offers an admin key as it pairs joins as a plain member
/// (D-148): the root keeps its offer and makes it an admin afterwards.
#[test]
fn a_device_joins_as_a_plain_member_and_the_root_makes_it_an_admin_later() {
    let base = std::env::temp_dir().join(format!("cbb-svc-pair-admin-{}", std::process::id()));
    let (da, dc) = (base.join("a"), base.join("c"));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&da).unwrap();
    std::fs::create_dir_all(&dc).unwrap();
    let me = crate::founding::Me {
        name: "desk",
        os: 1,
        caps: cbb_core::records::body::CAP_DIALS | cbb_core::records::body::CAP_HUB,
    };
    crate::founding::found_with(&da, &me, uptime::wall_ms() as u64, &|| None).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let a = Service::new(&config(&da, Vec::new()), log.clone(), false);
    let la = a.start_live(&config(&da, Vec::new())).unwrap();
    let port = a.port.lock().unwrap().unwrap();
    let (a_cli, a_srv) = UnixStream::pair().unwrap();
    let opened = {
        let mut r = control::Reader::new(a_cli.try_clone().unwrap());
        let (a2, la2) = (a.clone(), la.clone());
        std::thread::spawn(move || {
            let mut out = a_srv.try_clone().unwrap();
            a2.live_pair_window(&la2, control::Reader::new(a_srv), &mut out).unwrap();
        });
        r.read().unwrap().unwrap()
    };
    until("the window to open", || la.window_open());
    let id = crate::discovery::Peers::window_id(&*la);
    let at_a = client(a_cli);
    let link = cbb_core::join::invitation::WindowLink {
        addrs: vec![format!("127.0.0.1:{port}")],
        fp: la.mesh.own().hash(),
        id: cbb_core::join::invitation::hex_bytes(&id).unwrap(),
        digits: opened.header.code.clone(),
    }
    .text();
    // A computer that may be an admin offers its admin key as it pairs.
    let c = Service::new(&Config { caps: vec!["admin".into()], ..config(&dc, Vec::new()) }, log, false);
    let (c_cli, c_srv) = UnixStream::pair().unwrap();
    let h = Header { op: "join".into(), code: link, name: "laptop".into(), ..Default::default() };
    let mut out = c_srv.try_clone().unwrap();
    c.live_join(&Message::new(h, Vec::new()), &mut out).unwrap();
    drop(c_cli);
    let (_, done) = at_a.join().unwrap();
    assert_eq!(done.header.name, "laptop");
    assert!(done.header.detail.is_empty(), "{}", done.header.detail);
    let laptop = la.mesh.state().devices.iter().find(|d| d.name == "laptop").cloned().unwrap();
    assert!(laptop.admin.is_none() && laptop.powers == 0, "a plain member");
    // Its offer stays: cbb admin makes it one, once it keeps its keys in
    // hardware (D-151; the test's laptop keeps them in a file).
    let id = crate::roster::id_text(&laptop.id);
    assert!(crate::offered::get(&da, &id).unwrap().is_some());
    let h = Header { device: id, ..Default::default() };
    let e = a.live_make_admin(&la, &h).unwrap_err().to_string();
    assert!(e.contains("keeps its keys in a file") && e.contains("hub"), "{e}");
    in_hardware(&la, &laptop.id);
    a.live_make_admin(&la, &h).unwrap();
    assert!(la.mesh.state().devices.iter().any(|d| d.name == "laptop" && d.admin.is_some()));
    la.close();
}

/// D-141 without a restart: when the root takes an admin's rights back, the
/// device forgets the taken-back key, makes a new one and offers it the
/// root on the member that runs, so the root makes it an admin again.
#[test]
fn a_device_whose_admin_key_is_taken_back_offers_a_new_one_without_a_restart() {
    let base = std::env::temp_dir().join(format!("cbb-svc-take-back-{}", std::process::id()));
    let (da, dc) = (base.join("a"), base.join("c"));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&da).unwrap();
    std::fs::create_dir_all(&dc).unwrap();
    let me = crate::founding::Me {
        name: "desk",
        os: 1,
        caps: cbb_core::records::body::CAP_DIALS | cbb_core::records::body::CAP_HUB,
    };
    crate::founding::found_with(&da, &me, uptime::wall_ms() as u64, &|| None).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let a = Service::new(&config(&da, Vec::new()), log, false);
    let la = a.start_live(&config(&da, Vec::new())).unwrap();
    let (_c, lc) = pair_at_home(&a, &la, &dc, "laptop", &["admin"]);
    let id = crate::roster::id_text(&lc.mesh.device());
    until("the laptop's offer", || crate::offered::get(&da, &id).is_ok_and(|o| o.is_some()));
    in_hardware(&la, &lc.mesh.device());
    let make = || a.live_make_admin(&la, &Header { device: id.clone(), ..Default::default() });
    make().unwrap();
    let old = lc.mesh.own().admin.clone().unwrap().public();
    until("the laptop learns it is an admin", || {
        lc.mesh.state().device(&lc.mesh.device()).is_some_and(|d| d.admin.is_some())
    });
    a.live_take_admin(&la, &Header { device: id.clone(), ..Default::default() }).unwrap();
    until("the laptop forgets the taken-back key", || lc.mesh.own().admin.as_ref().is_none_or(|k| k.public() != old));
    assert!(!lc.is_closed(), "the laptop's member stopped");
    if lc.mesh.own().admin.is_some() {
        // A device that may hold the group's keys made a new one: the root
        // keeps its offer and makes it an admin again.
        until("the root keeps the new offer", || crate::offered::get(&da, &id).is_ok_and(|o| o.is_some()));
        make().unwrap();
        assert!(la.mesh.state().device(&lc.mesh.device()).is_some_and(|d| d.admin.is_some()));
    }
    lc.close();
    la.close();
}

/// cbb global relay on the group's root signs the relay in the group's
/// settings (D-121), and the group shows it a face; `default` leaves the
/// project's alone. A device that is not the root is refused.
#[test]
fn the_root_sets_the_groups_relay() {
    use cbb_core::records::body::{SERVER_RELAY, Server};
    let base = std::env::temp_dir().join(format!("cbb-svc-relay-{}", std::process::id()));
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
    // The group as `cbb relay -group` takes it, which status gives (cbb
    // status -relay): the relay reads it back.
    let group = a.live_status(&la).relay_group;
    #[cfg(feature = "tunnel")]
    assert!(crate::relayd::register3::Listed::parse(&group).is_ok(), "{group}");
    assert_eq!(group.split(':').count(), 3, "{group}");
    let pin = [9u8; 32];
    let key = {
        use base64::Engine as _;
        base64::engine::general_purpose::STANDARD.encode(pin)
    };
    let relay = |addr: &str, key: &str, consent: bool| {
        ask(&a, "away", |h| {
            (h.name, h.relay, h.relay_key, h.consent) = ("relay".into(), addr.into(), key.into(), consent);
        })
    };

    let e = relay("203.0.113.9:8764", &key, false).unwrap_err();
    assert!(e.message().contains("a relay learns"), "{}", e.message());
    let e = relay("203.0.113.9:8764", "short", true).unwrap_err();
    assert!(e.message().contains("not a relay's key"), "{}", e.message());
    let e = relay("203.0.113.9", &key, true).unwrap_err();
    assert!(e.message().contains("with a port"), "{}", e.message());
    assert!(la.mesh.state().settings.servers.is_empty());

    let m = relay("203.0.113.9:8764", &key, true).unwrap();
    assert_eq!(m.header.relays, ["203.0.113.9:8764"]);
    let want = vec![Server { kind: SERVER_RELAY, endpoint: "203.0.113.9:8764".into(), pin }];
    assert_eq!(la.mesh.state().settings.servers, want);
    #[cfg(feature = "tunnel")]
    {
        let face = crate::faces::Server { pin, address: "203.0.113.9:8764".into() };
        la.mesh.refresh_faces(&la.mesh.state());
        assert!(la.mesh.faces().servers().contains(&face), "a face for the group's relay");
    }
    // Another relay takes its place.
    relay("198.51.100.7:8764", &key, true).unwrap();
    let st = la.mesh.state();
    assert_eq!(st.settings.servers.len(), 1);
    assert_eq!(st.settings.servers[0].endpoint, "198.51.100.7:8764");
    // Several relays, each once.
    let m = ask(&a, "away", |h| {
        (h.name, h.relay, h.relay_key, h.consent) = ("relay".into(), "203.0.113.9:8764".into(), key.clone(), true);
        h.relays = vec![format!("198.51.100.7:8764 {key}")];
    })
    .unwrap();
    assert_eq!(m.header.relays, ["203.0.113.9:8764", "198.51.100.7:8764"]);
    assert_eq!(la.mesh.state().settings.servers.len(), 2);
    let e = ask(&a, "away", |h| {
        (h.name, h.relay, h.relay_key, h.consent) = ("relay".into(), "203.0.113.9:8764".into(), key.clone(), true);
        h.relays = vec![format!("203.0.113.9:8764 {key}")];
    })
    .unwrap_err();
    assert!(e.message().contains("given twice"), "{}", e.message());
    // The project's relay: the group's own go, and the settings name the
    // project's by name with its key's pin, so the root's consent is
    // recorded; it takes consent as any relay.
    let e = relay("cbb.tools:8765", "default", false).unwrap_err();
    assert!(e.message().contains("a relay learns"), "{}", e.message());
    let m = relay("cbb.tools:8765", "default", true).unwrap();
    assert_eq!(m.header.relays, [crate::faces::PROJECT_RELAY]);
    let servers = la.mesh.state().settings.servers;
    assert_eq!(servers.len(), 1);
    assert_eq!((servers[0].kind, servers[0].endpoint.as_str()), (SERVER_RELAY, crate::faces::PROJECT_RELAY));
    let built_in = crate::faces::project_servers(None, uptime::wall_ms());
    assert!(built_in.iter().any(|s| s.address == crate::faces::PROJECT_RELAY && s.pin == servers[0].pin));
    // The key alone names it too, as the Go tests and cbb global relay
    // default send it; the app's empty pair beside its list is no relay.
    let m = relay("", "default", true).unwrap();
    assert_eq!(m.header.relays, [crate::faces::PROJECT_RELAY]);
    let m = ask(&a, "away", |h| {
        (h.name, h.consent) = ("relay".into(), true);
        h.relays = vec![format!("198.51.100.7:8764 {key}")];
    })
    .unwrap();
    assert_eq!(m.header.relays, ["198.51.100.7:8764"]);
    // Off: no relay, which needs no consent; no entries never mean the
    // project's relay.
    let m = relay("off", "", false).unwrap();
    assert!(m.header.relays.is_empty());
    assert!(la.mesh.state().settings.servers.is_empty());
    la.close();

    // A device that holds neither the root key nor an admin key.
    let (da, _db) = two_dirs("svc-relay");
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let b = Service::new(&config(&da, Vec::new()), log, false);
    let lb = b.start_live(&config(&da, Vec::new())).unwrap();
    let e = ask(&b, "away", |h| {
        (h.name, h.relay, h.relay_key, h.consent) = ("relay".into(), "203.0.113.9:8764".into(), key.clone(), true);
    })
    .unwrap_err();
    assert!(e.message().contains("only the group's root sets the group's relay"), "{}", e.message());
    lb.close();
}

/// A remote invitation of 0.6 end to end (docs/protocol.md, section 12):
/// the root, a hub, invites a computer that shares no network with it. The
/// computer pairs through the invitation's guest tunnel at the hub's guest
/// address; the admin declines its first attempt and admits the second,
/// each after the computer proved the secret, so nothing was written for
/// the first. The new member then reaches the hub through the guest tunnel,
/// hands it its tunnel key, forgets the invitation, and reaches the hub
/// with its own key from then on.
#[test]
fn a_computer_joins_from_afar_with_an_invitation() {
    let base = std::env::temp_dir().join(format!("cbb-svc-invite-{}", std::process::id()));
    let (da, dc) = (base.join("a"), base.join("c"));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&da).unwrap();
    std::fs::create_dir_all(&dc).unwrap();
    let me = crate::founding::Me {
        name: "desk",
        os: 1,
        caps: cbb_core::records::body::CAP_ADMIN | cbb_core::records::body::CAP_HUB,
    };
    crate::founding::found_with(&da, &me, uptime::wall_ms() as u64, &|| None).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|l| eprintln!("a: {l}"));
    let a = Service::new(&config(&da, Vec::new()), log, false);
    let la = a.start_live(&config(&da, Vec::new())).unwrap();
    // No hub yet, this device included: refused, and nothing opens.
    let e = invite_now(&a, &la, |_| {}).unwrap_err();
    assert!(e.message().contains("no hub of the group is connected"), "{}", e.message());
    let e = invite_now(&a, &la, |h| h.device = "desk".into()).unwrap_err();
    assert!(e.message().contains("this device is none"), "{}", e.message());
    // The root is the hub, with an address on the internet.
    let udp = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let hub_port = udp.local_addr().unwrap().port();
    drop(udp);
    let h = Header {
        addrs: vec![format!("127.0.0.1:{hub_port}")],
        port: i64::from(hub_port),
        consent: true,
        obfuscate_on: true,
        ..Default::default()
    };
    la.away().unwrap().make_hub(&h).unwrap();
    ask(&a, "hubs", |h| h.hubs = vec!["desk".into()]).unwrap();
    // Through a device the group does not have: refused.
    let e = invite_now(&a, &la, |h| h.device = "00112233445566778899aabbccddeeff".into()).unwrap_err();
    assert!(e.message().contains("no device"), "{}", e.for_log());
    assert!(invite_now(&a, &la, |h| h.expires = 25 * 3600).is_err(), "a day at most");

    let (a_cli, a_srv) = UnixStream::pair().unwrap();
    let inviting = {
        let (a2, la2) = (a.clone(), la.clone());
        std::thread::spawn(move || {
            let h = Header { op: "invite".into(), expires: 600, ..Default::default() };
            let mut out = a_srv.try_clone().unwrap();
            a2.live_invite(&la2, &Message::new(h, Vec::new()), control::Reader::new(a_srv), &mut out)
        })
    };
    let mut r = control::Reader::new(a_cli.try_clone().unwrap());
    let opened = r.read().unwrap().unwrap();
    assert!(opened.header.error.is_empty(), "{}", opened.header.error);
    assert_eq!(opened.header.expires, 600);
    let text = opened.header.invite.clone();
    let inv = cbb_core::join::invitation::Invitation::parse(&text).unwrap();
    let path = crate::live::invite::guest_path(&inv).unwrap();
    assert_eq!(path.endpoints, vec![format!("127.0.0.1:{hub_port}")]);
    assert!(path.obfuscation.is_some(), "the group's AmneziaWG settings");
    assert!(!inv.profile.home_only && !inv.profile.guarded);
    // The admin: no to the first device, yes to the second.
    let admin = {
        let mut w = a_cli;
        std::thread::spawn(move || {
            let (mut asked, mut refused, mut prints) = (0, 0, Vec::new());
            loop {
                let m = r.read().unwrap().unwrap();
                assert!(m.header.error.is_empty(), "{}", m.header.error);
                if m.header.done {
                    return (asked, refused, prints, m.header.name);
                }
                if m.header.refused {
                    refused += 1;
                }
                if let Some(j) = m.header.joining {
                    prints.push(j.fingerprint);
                    let yes = asked > 0;
                    asked += 1;
                    let answer = Header { op: "answer".into(), consent: yes, device: j.id, ..Default::default() };
                    control::write(&mut w, &Message::new(answer, Vec::new())).unwrap();
                }
            }
        })
    };

    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|l| eprintln!("c: {l}"));
    let c = Service::new(&config(&dc, Vec::new()), log, false);
    let join = || {
        let (c_cli, c_srv) = UnixStream::pair().unwrap();
        let h =
            Header { op: "join".into(), invite: text.clone(), consent: true, name: "far".into(), ..Default::default() };
        let mut out = c_srv.try_clone().unwrap();
        let got = c.live_join(&Message::new(h, Vec::new()), &mut out);
        let shown = control::Reader::new(c_cli).read().unwrap().unwrap().header.fingerprint;
        (got, shown)
    };
    let (got, _) = join();
    let e = got.unwrap_err();
    assert!(e.message().contains("did not admit"), "{}", e.for_log());
    assert!(!in_group(&dc));
    assert!(!la.mesh.state().devices.iter().any(|d| d.name == "far"), "nothing written for a no");
    let (got, shown) = join();
    got.unwrap();
    let (asked, refused, prints, name) = admin.join().unwrap();
    assert_eq!((asked, refused, name.as_str()), (2, 1, "far"));
    assert_eq!(prints[1], shown, "the admin sees the fingerprint the device shows");
    inviting.join().unwrap().unwrap();
    assert!(in_group(&dc));
    assert!(dc.join(crate::live::invite::GUEST_FILE).exists(), "kept until the hub's offer");
    until("the record", || la.mesh.state().devices.iter().any(|d| d.name == "far"));

    // The new member knows no address of the hub's on the local network: it reaches the
    // hub through the guest tunnel first, then with its own key.
    let lc = c.start_live(&config(&dc, Vec::new())).unwrap();
    let a_id = id_text(&la.mesh.device());
    let away = lc.away().unwrap().clone();
    let end = Instant::now() + Duration::from_secs(60);
    while !away.live_status().is_some_and(|s| s.hub_device == a_id) {
        assert!(Instant::now() < end, "never took the hub's offer: {:?}", away.live_status());
        std::thread::sleep(Duration::from_millis(100));
    }
    let end = Instant::now() + Duration::from_secs(60);
    while dc.join(crate::live::invite::GUEST_FILE).exists()
        || !lc.mesh.connected().contains(&la.mesh.device())
        || !away.live_status().is_some_and(|s| s.through)
    {
        assert!(Instant::now() < end, "never reached the hub with its own key: {:?}", away.live_status());
        std::thread::sleep(Duration::from_millis(100));
    }
    lc.close();
    la.close();
}

/// Pairs a computer named name with the home window of a: it joins the
/// group into dir, with caps, and starts there, dialing a. Gives its
/// service and its member.
fn pair_at_home(a: &Arc<Service>, la: &Arc<Live>, dir: &Path, name: &str, caps: &[&str]) -> (Arc<Service>, Arc<Live>) {
    let port = a.port.lock().unwrap().unwrap();
    let (a_cli, a_srv) = UnixStream::pair().unwrap();
    let opened = {
        let mut r = control::Reader::new(a_cli.try_clone().unwrap());
        let (a2, la2) = (a.clone(), la.clone());
        std::thread::spawn(move || {
            let mut out = a_srv.try_clone().unwrap();
            let _ = a2.live_pair_window(&la2, control::Reader::new(a_srv), &mut out);
        });
        r.read().unwrap().unwrap()
    };
    let at_a = client(a_cli);
    let link = cbb_core::join::invitation::WindowLink {
        addrs: vec![format!("127.0.0.1:{port}")],
        fp: la.mesh.own().hash(),
        id: cbb_core::join::invitation::hex_bytes(&crate::discovery::Peers::window_id(&**la)).unwrap(),
        digits: opened.header.code.clone(),
    };
    let who = name.to_string();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(move |l| eprintln!("{who}: {l}"));
    let c = Service::new(&config(dir, Vec::new()), log, false);
    let (c_cli, c_srv) = UnixStream::pair().unwrap();
    let h = Header {
        op: "join".into(),
        code: link.text(),
        name: name.into(),
        caps: Some(caps.iter().map(ToString::to_string).collect()),
        ..Default::default()
    };
    let mut out = c_srv.try_clone().unwrap();
    c.live_join(&Message::new(h, Vec::new()), &mut out).unwrap();
    drop(c_cli);
    assert_eq!(at_a.join().unwrap().1.header.name, name);
    let lc = c.start_live(&config(dir, vec![SocketAddr::from((Ipv4Addr::LOCALHOST, port))])).unwrap();
    until("the new device's connection", || la.mesh.connected().contains(&lc.mesh.device()));
    (c, lc)
}

/// A remote invitation of 0.6 through a hub (docs/protocol.md, section 12,
/// "Through the hub"): the root, which is no hub, invites through the
/// group's hub; the hub lets the guest in and passes its pairing to the
/// root, which confirms and admits the device. The new member then reaches
/// the hub through the guest tunnel, and with its own key from then on.
#[test]
fn a_computer_joins_from_afar_through_the_hub() {
    let base = std::env::temp_dir().join(format!("cbb-svc-through-{}", std::process::id()));
    let (da, db, dc) = (base.join("a"), base.join("b"), base.join("c"));
    let _ = std::fs::remove_dir_all(&base);
    for d in [&da, &db, &dc] {
        std::fs::create_dir_all(d).unwrap();
    }
    let me = crate::founding::Me {
        name: "desk",
        os: 1,
        caps: cbb_core::records::body::CAP_DIALS | cbb_core::records::body::CAP_HUB,
    };
    crate::founding::found_with(&da, &me, uptime::wall_ms() as u64, &|| None).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|l| eprintln!("a: {l}"));
    let a = Service::new(&config(&da, Vec::new()), log, false);
    let la = a.start_live(&config(&da, Vec::new())).unwrap();
    // No hub yet: nothing to invite through.
    let e = invite_now(&a, &la, |_| {}).unwrap_err();
    assert!(e.message().contains("no hub of the group is connected"), "{}", e.message());
    // b, paired on the local network, is the group's hub.
    let (_b, lb) = pair_at_home(&a, &la, &db, "box", &["hub"]);
    ask(&a, "hubs", |h| h.hubs = vec!["box".into()]).unwrap();
    // The hubs record's b first, then the root's own device (protocol
    // section 11, "Several hubs").
    until("b knows it may be the hub", || lb.mesh.hub_order() == vec![lb.mesh.device(), la.mesh.device()]);
    let udp = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let hub_port = udp.local_addr().unwrap().port();
    drop(udp);
    let h = Header {
        addrs: vec![format!("127.0.0.1:{hub_port}")],
        port: i64::from(hub_port),
        consent: true,
        ..Default::default()
    };
    lb.away().unwrap().make_hub(&h).unwrap();

    let (a_cli, a_srv) = UnixStream::pair().unwrap();
    let inviting = {
        let (a2, la2) = (a.clone(), la.clone());
        std::thread::spawn(move || {
            let h = Header { op: "invite".into(), expires: 600, ..Default::default() };
            let mut out = a_srv.try_clone().unwrap();
            a2.live_invite(&la2, &Message::new(h, Vec::new()), control::Reader::new(a_srv), &mut out)
        })
    };
    let mut r = control::Reader::new(a_cli.try_clone().unwrap());
    let opened = r.read().unwrap().unwrap();
    assert!(opened.header.error.is_empty(), "{}", opened.header.error);
    let text = opened.header.invite.clone();
    let inv = cbb_core::join::invitation::Invitation::parse(&text).unwrap();
    let path = crate::live::invite::guest_path(&inv).unwrap();
    assert_eq!(path.endpoints, vec![format!("127.0.0.1:{hub_port}")], "the hub's address");
    let admin = {
        let mut w = a_cli;
        std::thread::spawn(move || {
            loop {
                let m = r.read().unwrap().unwrap();
                assert!(m.header.error.is_empty(), "{}", m.header.error);
                if m.header.done {
                    return m.header.name;
                }
                if let Some(j) = m.header.joining {
                    let answer = Header { op: "answer".into(), consent: true, device: j.id, ..Default::default() };
                    control::write(&mut w, &Message::new(answer, Vec::new())).unwrap();
                }
            }
        })
    };
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|l| eprintln!("c: {l}"));
    let c = Service::new(&config(&dc, Vec::new()), log, false);
    let (c_cli, c_srv) = UnixStream::pair().unwrap();
    let h = Header { op: "join".into(), invite: text.clone(), consent: true, name: "far".into(), ..Default::default() };
    let mut out = c_srv.try_clone().unwrap();
    c.live_join(&Message::new(h, Vec::new()), &mut out).unwrap();
    drop(c_cli);
    assert_eq!(admin.join().unwrap(), "far");
    inviting.join().unwrap().unwrap();
    assert!(in_group(&dc));
    until("the record", || la.mesh.state().devices.iter().any(|d| d.name == "far"));

    // The new member reaches the hub through the guest tunnel, then with
    // its own key.
    let lc = c.start_live(&config(&dc, Vec::new())).unwrap();
    let away = lc.away().unwrap().clone();
    let end = Instant::now() + Duration::from_secs(60);
    while dc.join(crate::live::invite::GUEST_FILE).exists()
        || !lc.mesh.connected().contains(&lb.mesh.device())
        || !away.live_status().is_some_and(|s| s.through && s.hub_device == id_text(&lb.mesh.device()))
    {
        assert!(
            Instant::now() < end,
            "never reached the hub with its own key: {:?}; the hub knows the device: {}, connected to the root: {}",
            away.live_status(),
            lb.mesh.state().devices.iter().any(|d| d.name == "far"),
            lb.mesh.connected().contains(&la.mesh.device())
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    lc.close();
    lb.close();
    la.close();
}

/// A device that joined dials the member it joined through at once only
/// when the rule has it dial that member anyway: its ID is the lower.
#[test]
fn the_lower_id_dials_the_member_it_joined_through() {
    let low = cbb_core::format::DeviceId([1; 16]);
    let high = cbb_core::format::DeviceId([2; 16]);
    assert!(dials_first(&low, &high));
    assert!(!dials_first(&high, &low));
    assert!(!dials_first(&low, &low));
}

/// The conflicts as `cbb status` gives them (docs/core-api.md, "status"):
/// each kind by its name, and a signer no device of the group has by the
/// first four bytes of its key in hex.
#[test]
fn conflicts_by_their_kinds_and_signers() {
    use cbb_core::records::eval::{Conflict, ConflictKind};
    use cbb_core::records::{KeyHash, State};
    let conflict = |kind, signer: u8| Conflict {
        kind,
        records: Vec::new(),
        signers: vec![KeyHash([signer; 32])],
        blocked: Vec::new(),
    };
    let st = State {
        conflicts: vec![
            conflict(ConflictKind::Admins, 0x0a),
            conflict(ConflictKind::Fork, 0x0b),
            conflict(ConflictKind::TwoHistories, 0x0c),
            conflict(ConflictKind::Admits, 0x0d),
            conflict(ConflictKind::Ids, 0x0e),
        ],
        ..Default::default()
    };
    let got: Vec<(String, Vec<String>)> = live_conflicts(&st).into_iter().map(|c| (c.kind, c.devices)).collect();
    let want: Vec<(String, Vec<String>)> = [
        ("admins", "0a0a0a0a"),
        ("fork", "0b0b0b0b"),
        ("two_histories", "0c0c0c0c"),
        ("admits", "0d0d0d0d"),
        ("ids", "0e0e0e0e"),
    ]
    .iter()
    .map(|(k, d)| (k.to_string(), vec![d.to_string()]))
    .collect();
    assert_eq!(got, want);
}

/// What only an admin does on the records of 0.6: a write of the devices
/// list (rename, remove, freeze, thaw, a conflict's resolution, the hubs)
/// and the copy lifetime set, whoever it is for; this device's own sync,
/// mute, away, actions and remote paste only when they are for another
/// device; a read never.
#[test]
fn an_admin_alone_writes_the_records_and_commands_another_device() {
    let h = |op: &str, value: &str| Header { op: op.into(), value: value.into(), ..Default::default() };
    for op in ["rename", "remove", "freeze", "thaw", "resolve", "hubs"] {
        assert!(super::writes(&h(op, ""), false), "{op}");
    }
    assert!(super::writes(&h("ttl", "10m"), false), "a lifetime set");
    assert!(!super::writes(&h("ttl", ""), false), "the lifetime read");
    for op in ["mute", "unmute", "sync", "away", "action_on", "actions_off", "paste_receive", "paste_on"] {
        assert!(super::writes(&h(op, ""), true), "{op} for another device");
        assert!(!super::writes(&h(op, ""), false), "{op} for this device");
    }
    for op in ["status", "devices", "paste", "copy"] {
        assert!(!super::writes(&h(op, ""), true), "{op}");
    }
}

/// The root records that device keeps its keys in hardware, as its hello
/// would say on a computer with a TPM, so that it may be an admin (D-151).
fn in_hardware(root: &Live, device: &cbb_core::format::DeviceId) {
    let now = uptime::wall_ms() as u64;
    let hw = cbb_core::records::body::STORE_HARDWARE;
    root.mesh.write(|set, k| writers::store_from_hello(set, k, device, hw, now)).unwrap().unwrap();
}
