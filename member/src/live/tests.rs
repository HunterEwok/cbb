// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::sync::mpsc;
use std::time::Instant;

use super::*;
use crate::mesh::tests::{own, two_dirs};
#[cfg(feature = "tunnel")]
use crate::mesh::tests::{root, two_dirs_b_hub, two_dirs_both_hubs};

fn until(what: &str, f: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !f() {
        assert!(Instant::now() < end, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn open(dir: &Path) -> Arc<Live> {
    Live::open(dir, own(dir), Arc::new(|_| {})).unwrap()
}

#[test]
fn device_ids_go_to_discovery_and_back() {
    let id = DeviceId([0xab; 16]);
    let s = shown(&id);
    assert_eq!(s.as_str(), "ab".repeat(16));
    assert_eq!(of(&s), Some(id));
    let st = State { group: DeviceId([1, 2, 3, 4, 5, 6, 7, 8, 9, 9, 9, 9, 9, 9, 9, 9]), ..State::default() };
    assert_eq!(tag(&st), "0102030405060708");
}

/// A pairing window announces the member key's hash as `f`, the key the
/// new device checks the window's TLS by, as the phones' QR code's `fp`.
#[test]
fn a_window_announces_its_member_key_hash() {
    let (a, _) = two_dirs("window-fp");
    let l = open(&a);
    let fp = l.window_fingerprint();
    assert_eq!(fp, cbb_core::bytes::hex(&cbb_core::records::Key::es256(l.mesh.own().member.public()).hash().0));
    assert_eq!(fp.len(), 64);
    assert!(fp.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
    // It is the start of the device ID too.
    assert!(fp.starts_with(&id_text(&l.mesh.device())));
    l.close();
}

#[test]
fn a_copy_goes_through_discovery_s_dial_and_listen_to_the_clipboard() {
    let (da, db) = two_dirs("live");
    let (a, b) = (open(&da), open(&db));
    let (tx, rx) = mpsc::channel();
    let tx = Mutex::new(tx);
    a.on_write(Box::new(move |w| {
        let _ = tx.lock().unwrap().send(w);
    }));
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let port = crate::discovery::listen(a.clone(), 0, log.clone()).unwrap();
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    crate::discovery::start(b.clone(), b.tag(), vec![addr], false, None, log);
    until("the connection", || Peers::connected(&*b, &a.me()) && Peers::connected(&*a, &b.me()));
    // a holds a record b lacks (two_dirs' device c), which syncs over the
    // connection after it came up: both then know the same devices.
    until("the records to sync", || a.known() == b.known() && a.known().len() == 3);
    // The statements cross after the hellos.
    let end = Instant::now() + Duration::from_secs(10);
    loop {
        b.copied("hello from b", Kind::Text, Via::Copy).unwrap();
        if let Ok(w) = rx.recv_timeout(Duration::from_millis(200)) {
            assert_eq!((w.text.as_str(), w.kind, w.from), ("hello from b", Kind::Text, b.mesh.device()));
            break;
        }
        assert!(Instant::now() < end, "the copy never came");
        // Copied again, the same text is no change: something else is.
        b.board.clipboard_is("", Kind::Text);
    }
    assert_eq!(a.board.local().map(|(t, ..)| t).as_deref(), Some("hello from b"));
    // A deliberate send while muted is refused, and says why.
    b.board.set_mute(0);
    assert!(b.send("no", Kind::Text, Via::Copy).unwrap_err().message().contains("muted"));
    b.close();
    a.close();
    assert!(Peers::is_closed(&*a));
}

#[test]
fn a_paused_member_neither_dials_nor_takes() {
    let (da, _) = two_dirs("live-pause");
    let a = open(&da);
    a.pause();
    let err = a.dial_ended(SocketAddr::from(([127, 0, 0, 1], 9)), None).unwrap_err();
    assert!(err.message().contains("paused"));
    a.resume();
    assert!(!Peers::is_paused(&*a));
    let far = a.dial_ended(SocketAddr::from(([8, 8, 8, 8], 9)), None).unwrap_err();
    assert!(far.message().contains("local network"));
    // Found on the local network, and lost.
    let id = shown(&DeviceId([5; 16]));
    a.found(&id, true);
    assert!(a.at_home(&DeviceId([5; 16])));
    a.found(&id, false);
    assert!(!a.at_home(&DeviceId([5; 16])));
}

/// Sync over the internet on the records of 0.6, the device's side: once on,
/// a connection with a device the records make a hub carries `tunnel` with
/// this device's key toward it and the connection's tag; the hub's offer
/// in the `result` that answers is kept, its tag confirming the key.
#[test]
#[cfg(feature = "tunnel")]
fn a_device_sends_its_hub_the_tunnels_key_and_keeps_its_offer() {
    use cbb_core::format::cbor::Value as V;
    use cbb_core::format::frame;
    let (da, db) = two_dirs_b_hub("away-toward");
    let (a, b) = (open(&da), open(&db));
    let me = crate::certs::DeviceId::parse(&id_text(&a.mesh.device())).unwrap();
    let away = Arc::new(crate::away::Away::new(da.clone(), a.tag(), me, Arc::new(|_| {})));
    away.turn_on().unwrap();
    a.with_away(away.clone());
    let (tx, rx) = mpsc::channel();
    let tx = Mutex::new(tx);
    let hub = b.mesh.clone();
    b.mesh.on_other(Box::new(move |from, t, msg| {
        if t != cbb_core::msg::tables::T_TUNNEL {
            return;
        }
        let (key, confirm) = cbb_core::hubkey::read(msg).unwrap();
        let ours = hub.tunnel_psk(from, true).unwrap();
        let _ = tx.lock().unwrap().send((key, confirm == ours.confirm));
        let k = [5u8; 32];
        let offer = V::Map(vec![
            (1, cbb_core::format::Key::new(cbb_core::format::Alg::X25519, &k).to_value()),
            (2, V::Array(vec![V::Text("192.0.2.1:51820")])),
            (8, V::Bytes(&confirm)),
        ]);
        let me = hub.device();
        let id = cbb_core::hubkey::offer_id(&confirm);
        let result = V::Map(vec![
            (frame::FIELD_T, V::Uint(cbb_core::msg::tables::T_RESULT)),
            (2, V::Bytes(&id)),
            (3, V::Bytes(&me.0)),
            (4, V::Uint(1)),
            (6, offer),
        ]);
        hub.send(from, frame::write(&result));
    }));
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let port = crate::discovery::listen(b.clone(), 0, log.clone()).unwrap();
    crate::discovery::start(a.clone(), a.tag(), vec![SocketAddr::from(([127, 0, 0, 1], port))], false, None, log);
    let (key, confirmed) = rx.recv_timeout(Duration::from_secs(10)).unwrap();
    assert!(confirmed, "the tag of the connection's own key");
    let secret = crate::tunnel::State::load(&da).unwrap().unwrap().private_key().unwrap();
    assert_eq!(key, cbb_core::hubkey::key_for(&secret, &cbb_core::format::DeviceId(b.mesh.device().0)).1);
    until("the offer kept", || away.live_status().is_some_and(|s| s.hub_device == id_text(&b.mesh.device())));
    let st = crate::tunnel::State::load(&da).unwrap().unwrap();
    assert_eq!(st.hubs[0].key, vec![5; 32]);
    let toward = &st.toward[&id_text(&b.mesh.device())];
    assert!(!toward.side().to_try().is_empty());
    assert_eq!(away.keys_toward(&b.mesh.device()).first(), toward.side().to_try().first(), "the confirmed key first");
    a.close();
    b.close();
}

/// Sync over the internet on the records of 0.6 end to end: on the local network the hub
/// takes the device's key and answers with its offer; over the internet (the
/// device started again with no way to the hub but the tunnel) the device
/// reaches the hub through its tunnel, AmneziaWG on, under a pre-shared key
/// of their connection on the local network, and the member connection runs through it.
#[test]
#[cfg(feature = "tunnel")]
fn a_device_reaches_its_hub_of_0_6_through_the_tunnel() {
    let (da, db) = two_dirs_b_hub("away-through");
    let (a, b) = (open(&da), open(&db));
    let away_of = |l: &Arc<Live>, dir: &Path| {
        let me = crate::certs::DeviceId::parse(&id_text(&l.mesh.device())).unwrap();
        Arc::new(crate::away::Away::new(dir.to_path_buf(), l.tag(), me, Arc::new(|_| {})))
    };
    let udp = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = udp.local_addr().unwrap().port();
    drop(udp);
    let hub_away = away_of(&b, &db);
    let h = crate::control::Header {
        addrs: vec![format!("127.0.0.1:{port}")],
        port: i64::from(port),
        consent: true,
        obfuscate_on: true,
        ..Default::default()
    };
    hub_away.make_hub(&h).unwrap();
    b.with_away(hub_away.clone());
    let dev_away = away_of(&a, &da);
    dev_away.turn_on().unwrap();
    a.with_away(dev_away.clone());
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let member_port = crate::discovery::listen(b.clone(), 0, log.clone()).unwrap();
    crate::discovery::start(
        a.clone(),
        a.tag(),
        vec![SocketAddr::from(([127, 0, 0, 1], member_port))],
        false,
        None,
        log,
    );
    until("the hub's offer on the local network", || {
        dev_away.live_status().is_some_and(|s| s.hub_device == id_text(&b.mesh.device()))
    });
    let kept = crate::tunnel::State::load(&da).unwrap().unwrap().hubs;
    assert_eq!(kept[0].endpoints, vec![SocketAddr::from(([127, 0, 0, 1], port))]);
    assert!(kept[0].obfuscation.is_some(), "the group's AmneziaWG settings");
    assert!(crate::tunnel::State::load(&db).unwrap().unwrap().held.contains_key(&id_text(&a.mesh.device())));
    a.close();
    // Over the internet: the device again, with no way to the hub but the
    // tunnel.
    let a = open(&da);
    let dev_away = away_of(&a, &da);
    a.with_away(dev_away.clone());
    let end = Instant::now() + Duration::from_secs(40);
    while !a.mesh.connected().contains(&b.mesh.device()) {
        assert!(Instant::now() < end, "never reached the hub through the tunnel: {:?}", dev_away.live_status());
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(dev_away.live_status().unwrap().through, "through the tunnel");
    // Both ends note the key the handshake took.
    let name = id_text(&b.mesh.device());
    let toward = crate::tunnel::State::load(&da).unwrap().unwrap().toward[&name].side();
    assert!(toward.handshaked.is_some());
    until("the hub notes the handshake", || {
        crate::tunnel::State::load(&db).unwrap().unwrap().held[&id_text(&a.mesh.device())].side().handshaked
            == vec![toward.handshaked.unwrap()]
    });
    // The connection through the tunnel sent its own `tunnel`: the hub
    // holds that key too, and the tunnel it rides stays up.
    until("the hub holds the key of the connection through the tunnel", || {
        crate::tunnel::State::load(&db).unwrap().unwrap().held[&id_text(&a.mesh.device())].side().received.len() == 2
    });
    std::thread::sleep(Duration::from_secs(1));
    assert!(a.mesh.connected().contains(&b.mesh.device()), "the tunnel stays up as the hub's keys change");
    assert!(dev_away.live_status().unwrap().through);
    a.close();
    b.close();
}

/// A device connected to a device the records name a hub, before that one
/// serves, gets its offer as soon as it serves: the hub keeps the `tunnel`
/// that came first, so the device does not wait until it sends it again
/// (`RETUNNEL` later).
#[test]
#[cfg(feature = "tunnel")]
fn a_hub_answers_the_tunnel_that_came_before_it_served() {
    let (da, db) = two_dirs_b_hub("away-before");
    let (a, b) = (open(&da), open(&db));
    let away_of = |l: &Arc<Live>, dir: &Path| {
        let me = crate::certs::DeviceId::parse(&id_text(&l.mesh.device())).unwrap();
        Arc::new(crate::away::Away::new(dir.to_path_buf(), l.tag(), me, Arc::new(|_| {})))
    };
    let hub_away = away_of(&b, &db);
    b.with_away(hub_away.clone());
    let dev_away = away_of(&a, &da);
    dev_away.turn_on().unwrap();
    a.with_away(dev_away.clone());
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let member_port = crate::discovery::listen(b.clone(), 0, log.clone()).unwrap();
    crate::discovery::start(
        a.clone(),
        a.tag(),
        vec![SocketAddr::from(([127, 0, 0, 1], member_port))],
        false,
        None,
        log,
    );
    until("the device's tunnel toward the hub that does not serve yet", || {
        a.toward.lock().unwrap().contains_key(&b.mesh.device())
    });
    let udp = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = udp.local_addr().unwrap().port();
    drop(udp);
    let h = crate::control::Header {
        addrs: vec![format!("127.0.0.1:{port}")],
        port: i64::from(port),
        consent: true,
        ..Default::default()
    };
    let made = Instant::now();
    hub_away.make_hub(&h).unwrap();
    until("the hub's offer", || dev_away.live_status().is_some_and(|s| s.hub_device == id_text(&b.mesh.device())));
    assert!(made.elapsed() < super::away::RETUNNEL, "the offer came only with the device's next tunnel");
    a.close();
    b.close();
}

/// Of two hubs of 0.6, the one lower in the order stands by while the one
/// above serves and says so (`hubs`, t 16); once the one above stops being
/// a hub and says so, the lower one serves after its wait.
#[test]
#[cfg(feature = "tunnel")]
fn a_hub_stands_by_while_the_hub_above_serves() {
    let (da, db) = two_dirs_both_hubs("away-ladder");
    let (a, b) = (open(&da), open(&db));
    let hub_of = |l: &Arc<Live>, dir: &Path| {
        let me = crate::certs::DeviceId::parse(&id_text(&l.mesh.device())).unwrap();
        let away = Arc::new(crate::away::Away::new(dir.to_path_buf(), l.tag(), me, Arc::new(|_| {})));
        let udp = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = udp.local_addr().unwrap().port();
        drop(udp);
        let h = crate::control::Header {
            addrs: vec![format!("127.0.0.1:{port}")],
            port: i64::from(port),
            consent: true,
            ..Default::default()
        };
        away.make_hub(&h).unwrap();
        l.with_away(away.clone());
        away
    };
    assert_eq!(a.mesh.hub_order(), vec![b.mesh.device(), a.mesh.device()]);
    let b_away = hub_of(&b, &db);
    until("b serves", || b.hub.lock().unwrap().is_some());
    let _a_away = hub_of(&a, &da);
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let member_port = crate::discovery::listen(b.clone(), 0, log.clone()).unwrap();
    crate::discovery::start(
        a.clone(),
        a.tag(),
        vec![SocketAddr::from(([127, 0, 0, 1], member_port))],
        false,
        None,
        log,
    );
    until("a and b connect", || a.mesh.connected().contains(&b.mesh.device()));
    until("a stands by", || a.hub.lock().unwrap().is_none() && a.stands_by());
    std::thread::sleep(Duration::from_secs(1));
    assert!(a.hub.lock().unwrap().is_none(), "a stays standing by");
    assert!(b.hub.lock().unwrap().is_some(), "b serves");
    b_away.turn_off().unwrap();
    until("b stops", || b.hub.lock().unwrap().is_none());
    until("a serves", || a.hub.lock().unwrap().is_some());
    a.close();
    b.close();
}

/// Once the root chose a relay in the group's settings, two members with
/// sync over the internet on and no other way to each other meet there: each
/// registers under the period's credentials of the relay's face, one dials
/// the other through the relay, and the call is served as a member
/// connection; status shows the relay. With the settings naming no relay
/// the link stops.
#[test]
#[cfg(feature = "tunnel")]
fn members_of_0_6_meet_at_the_groups_relay() {
    use crate::relayd::server;
    let (da, db) = two_dirs("relay-meet");
    let mut oa = own(&da);
    oa.root = Some(Arc::new(root()));
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let a = Live::open(&da, oa, log.clone()).unwrap();
    let b = open(&db);
    let keys = crate::relayd::keys::Keys::new().unwrap();
    let pin = cbb_core::certs::Cert::parse(&keys.cert).unwrap().key_hash();
    let relay = server::Relay::start(server::Config {
        listen: SocketAddr::from(([127, 0, 0, 1], 0)),
        keys,
        groups: Vec::new(),
        open: true,
        limits: crate::relayd::limits::Limits::default(),
        log: Arc::new(|_| {}),
        verbose: false,
        refused: None,
    })
    .unwrap();
    let endpoint = relay.addr().to_string();
    let now = crate::uptime::wall_ms() as u64;
    a.mesh
        .write(|set, k| {
            crate::writers::set_settings(
                set,
                k,
                |s| {
                    s.servers.push(cbb_core::records::body::Server {
                        kind: cbb_core::records::body::SERVER_RELAY,
                        endpoint: endpoint.clone(),
                        pin,
                    });
                },
                now,
            )
        })
        .unwrap();
    // On the local network first: b takes the settings and the period, and the root
    // lists b's server key on the relay's face.
    let member_port = crate::discovery::listen(b.clone(), 0, log.clone()).unwrap();
    let dialer = a.clone();
    std::thread::spawn(move || dialer.mesh.dial(SocketAddr::from(([127, 0, 0, 1], member_port)), None));
    let has_face = |l: &Arc<Live>| {
        let member = l.mesh.own().member.public();
        l.mesh.relay_credentials(&l.mesh.state(), &member, &[pin], crate::uptime::wall_ms() as u64).is_some()
    };
    until("both hold the relay's credentials", || has_face(&a) && has_face(&b));
    until("b takes the settings", || !b.mesh.state().settings.servers.is_empty());
    b.close();
    // Over the internet: b again, with no way to a but the relay.
    let b = open(&db);
    assert!(!a.mesh.connected().contains(&b.mesh.device()));
    let away_of = |l: &Arc<Live>, dir: &Path| {
        let me = crate::certs::DeviceId::parse(&id_text(&l.mesh.device())).unwrap();
        let away = Arc::new(crate::away::Away::new(dir.to_path_buf(), l.tag(), me, Arc::new(|_| {})));
        away.turn_on().unwrap();
        l.with_away(away.clone());
        away
    };
    let a_away = away_of(&a, &da);
    let _b_away = away_of(&b, &db);
    until("a and b meet through the relay", || {
        a.mesh.connected().contains(&b.mesh.device()) && b.mesh.connected().contains(&a.mesh.device())
    });
    let st = a.relay_status().unwrap();
    assert!(st.connected, "{st:?}");
    assert_eq!(st.endpoint, endpoint);
    // Off: the link stops.
    a_away.turn_off().unwrap();
    until("the link stops", || a.relay_status().is_none());
    a.close();
    b.close();
}

/// A hub of 0.6 with a forwarder shows it in its status: where it is and
/// that it has not registered there, while the forwarder does not answer;
/// a hub that stops serving shows none.
#[test]
#[cfg(feature = "tunnel")]
fn a_hub_of_0_6_shows_its_forwarder() {
    use base64::Engine;
    let (_, db) = two_dirs_b_hub("away-forwarder");
    let b = open(&db);
    let me = crate::certs::DeviceId::parse(&id_text(&b.mesh.device())).unwrap();
    let away = Arc::new(crate::away::Away::new(db.clone(), b.tag(), me, Arc::new(|_| {})));
    let udp = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = udp.local_addr().unwrap().port();
    drop(udp);
    let h = crate::control::Header {
        addrs: vec![format!("127.0.0.1:{port}")],
        port: i64::from(port),
        forwarder: "127.0.0.1:9".into(),
        forwarder_key: base64::engine::general_purpose::STANDARD.encode([7u8; 32]),
        consent: true,
        ..Default::default()
    };
    away.make_hub(&h).unwrap();
    assert!(away.live_forwarder(false).is_some_and(|f| f.endpoint == "127.0.0.1:9" && !f.registered));
    b.with_away(away.clone());
    until("the hub serves", || b.hub.lock().unwrap().is_some());
    let f = away.live_forwarder(false).unwrap();
    assert_eq!(f.endpoint, "127.0.0.1:9");
    assert!(!f.registered, "nothing answers there");
    away.turn_off().unwrap();
    until("the hub stops", || b.hub.lock().unwrap().is_none());
    assert!(away.live_forwarder(false).is_none());
    b.close();
}

/// The Hub setting at work: a computer with it on and sync over the
/// internet on becomes a hub by itself, at its forwarder; with it off it
/// stops being one, and stays none.
#[test]
#[cfg(feature = "tunnel")]
fn the_hub_setting_makes_a_computer_a_hub_by_itself() {
    use base64::Engine;
    use std::sync::atomic::Ordering;
    let (_, db) = two_dirs("auto-hub");
    let b = open(&db);
    let me = crate::certs::DeviceId::parse(&id_text(&b.mesh.device())).unwrap();
    let away = Arc::new(crate::away::Away::new(db.clone(), b.tag(), me, Arc::new(|_| {})));
    *b.auto_hub.forwarder.lock().unwrap() =
        ("127.0.0.1:9".into(), base64::engine::general_purpose::STANDARD.encode([7u8; 32]));
    b.auto_hub.on.store(true, Ordering::SeqCst);
    crate::huballow::save(&db, crate::huballow::Settings { on: true }).unwrap();
    b.with_away(away.clone());
    // Sync over the internet off: no hub.
    std::thread::sleep(std::time::Duration::from_millis(1200));
    assert!(!away.is_hub_now(), "sync over the internet is off");
    away.turn_on().unwrap();
    until("it makes itself a hub", || away.is_hub_now());
    assert!(away.live_forwarder(false).is_some_and(|f| f.endpoint == "127.0.0.1:9"));
    crate::huballow::save(&db, crate::huballow::Settings { on: false }).unwrap();
    until("it stops being a hub", || !away.is_hub_now());
    std::thread::sleep(std::time::Duration::from_millis(1200));
    assert!(!away.is_hub_now(), "the setting is off: it stays none");
    b.close();
}

/// A hub of 0.6 with a forwarder registers there under the hubs'
/// credential of the forwarder's face, which the root lists it on: its
/// status shows it registered and where the forwarder saw it, it keeps the
/// VLESS settings the forwarder gave, and setting it again keeping its
/// settings keeps the same VLESS user ID. A forwarder that refuses shows
/// why in short.
#[test]
#[cfg(feature = "tunnel")]
fn a_hub_of_0_6_registers_with_its_forwarder() {
    use crate::nettest::forwarder::{Answer, Forwarder, welcome};
    use base64::Engine;
    let (da, db) = two_dirs_b_hub("away-registers");
    let mut oa = own(&da);
    oa.root = Some(Arc::new(root()));
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let a = Live::open(&da, oa, log.clone()).unwrap();
    let b = open(&db);
    let f = Forwarder::start(welcome(), Some("203.0.113.9:51820"));
    let no = Forwarder::start(Arc::new(|_: &crate::forward::v3::Register| Answer::Refused("full".into())), None);
    // The forwarders as the root's hub command names them: the root makes
    // each a face, which b takes from it.
    let servers = [&f, &no].map(|fw| crate::faces::Server { pin: fw.pin, address: fw.addr.to_string() });
    a.mesh.set_hub_forwarders(b.mesh.device(), servers.to_vec()).unwrap();
    // On the local network: the root lists b's server key on the forwarder's face.
    let member_port = crate::discovery::listen(b.clone(), 0, log.clone()).unwrap();
    let dialer = a.clone();
    std::thread::spawn(move || dialer.mesh.dial(SocketAddr::from(([127, 0, 0, 1], member_port)), None));
    until("b holds the hubs' credential of the forwarder's face", || b.mesh.hub_credential(&f.pin).is_some());
    let me = crate::certs::DeviceId::parse(&id_text(&b.mesh.device())).unwrap();
    let away = Arc::new(crate::away::Away::new(db.clone(), b.tag(), me, Arc::new(|_| {})));
    let udp = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = udp.local_addr().unwrap().port();
    drop(udp);
    let h = crate::control::Header {
        port: i64::from(port),
        forwarder: f.addr.to_string(),
        forwarder_key: base64::engine::general_purpose::STANDARD.encode(f.pin),
        consent: true,
        vless_on: true,
        ..Default::default()
    };
    away.make_hub(&h).unwrap();
    b.with_away(away.clone());
    let end = Instant::now() + Duration::from_secs(20);
    while !away.live_forwarder(false).is_some_and(|fw| fw.registered && fw.seen == "203.0.113.9:51820") {
        assert!(Instant::now() < end, "never registered: {:?}", away.live_forwarder(false));
        std::thread::sleep(Duration::from_millis(50));
    }
    let claim = f.claims()[0].register.clone();
    assert!(claim.vless.is_some() && claim.obfuscation.is_some(), "VLESS comes with AmneziaWG");
    let user = claim.vless.unwrap();
    let id_of = |s: &str| cbb_core::vless::parse_id(s).unwrap();
    let vless_id =
        || crate::tunnel::State::load(&db).unwrap().unwrap().forwarder.map(|fw| fw.vless_id).unwrap_or_default();
    until("the hub keeps the forwarder's VLESS settings", || {
        crate::tunnel::State::load(&db).unwrap().unwrap().forwarder.is_some_and(|fw| fw.vless.is_some())
    });
    assert_eq!(id_of(&vless_id()), user);
    // cbb update reaches the mirror through the hub's own forwarder, with
    // the group's VLESS user ID; a device without sync over the internet has
    // no such way.
    let way_id = || b.update_way().and_then(|v| v.get("id").and_then(|i| i.as_str()).map(id_of));
    assert_eq!(way_id(), Some(user));
    assert!(a.update_way().is_none(), "no sync over the internet");
    // Set again keeping its settings: the same VLESS user ID.
    away.make_hub(&crate::control::Header { keep: true, consent: true, ..Default::default() }).unwrap();
    assert_eq!(id_of(&vless_id()), user);
    // A forwarder that refuses.
    let h = crate::control::Header {
        forwarder: no.addr.to_string(),
        forwarder_key: base64::engine::general_purpose::STANDARD.encode(no.pin),
        vless_on: false,
        vless_off: true,
        ..h
    };
    away.make_hub(&h).unwrap();
    let end = Instant::now() + Duration::from_secs(20);
    while !away.live_forwarder(false).is_some_and(|fw| fw.error.contains("refused the registration: full")) {
        assert!(Instant::now() < end, "no refusal shown: {:?}", away.live_forwarder(false));
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(b.update_way().is_none(), "no VLESS, no way for cbb update");
    a.close();
    b.close();
}

/// `Live::open_invitation`, shared by the service and the phones' ffi:
/// more than a day is refused before anything opens; a device that is no
/// hub with no hub connected says so; a device that serves as the hub
/// opens the guest here, and another device opens it through that hub;
/// `invitation_ended` lets each guest go.
#[test]
#[cfg(feature = "tunnel")]
fn an_invitation_opens_here_on_the_hub_or_through_it() {
    use cbb_core::join::invitation::PathKind;
    let (da, db) = two_dirs_b_hub("open-invitation");
    let (a, b) = (open(&da), open(&db));
    let too_long = b.open_invitation(None, Some(Duration::from_secs(25 * 3600)));
    assert!(too_long.err().unwrap().message().contains("24h0m0s at most"));
    let alone = a.open_invitation(None, None);
    assert!(alone.err().unwrap().message().contains("no hub of the group is connected"));

    let udp = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = udp.local_addr().unwrap().port();
    drop(udp);
    let me = crate::certs::DeviceId::parse(&id_text(&b.mesh.device())).unwrap();
    let hub_away = Arc::new(crate::away::Away::new(db.to_path_buf(), b.tag(), me, Arc::new(|_| {})));
    let h = crate::control::Header {
        addrs: vec![format!("127.0.0.1:{port}")],
        port: i64::from(port),
        consent: true,
        ..Default::default()
    };
    hub_away.make_hub(&h).unwrap();
    b.with_away(hub_away.clone());
    until("the hub serves", || hub_away.is_hub_now() && b.hub.lock().unwrap().is_some());

    let here = b.open_invitation(None, Some(Duration::from_secs(600))).unwrap();
    assert_eq!(here.through, None, "opened on this hub");
    assert_eq!(here.lifetime, Duration::from_secs(600));
    assert!(!here.open.invitation.profile.guarded && !here.open.invitation.profile.home_only);
    let path = &here.open.invitation.paths[0];
    assert_eq!(path.kind, PathKind::Guest);
    assert_eq!(path.endpoints, vec![format!("127.0.0.1:{port}")]);
    assert!(path.guest.is_some() && path.hub_key.is_some());
    b.invitation_ended(&here, None);

    // The admin takes the hub's answers as the service's member does,
    // with its sync over the internet started.
    a.start_away(da.to_path_buf(), None, Arc::new(|_| {})).unwrap();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let member_port = crate::discovery::listen(b.clone(), 0, log.clone()).unwrap();
    crate::discovery::start(
        a.clone(),
        a.tag(),
        vec![SocketAddr::from(([127, 0, 0, 1], member_port))],
        false,
        None,
        log,
    );
    until("a connected to the hub", || a.mesh.connected().contains(&b.mesh.device()));
    // Only an admin opens an invitation through the hub: the root makes a
    // one, and the hub learns it.
    let admin = crate::mesh::tests::root_like(2);
    let now = crate::uptime::wall_ms().max(0) as u64;
    a.mesh
        .write_by(&root(), |set, k| crate::writers::make_admin(set, k, &id_text(&a.mesh.device()), &admin, now))
        .unwrap();
    let ida = a.mesh.device();
    until("the hub knows a as an admin", || b.mesh.state().device(&ida).is_some_and(|d| d.admin.is_some()));
    let through = a.open_invitation(None, None).unwrap();
    assert_eq!(through.through, Some(b.mesh.device()), "opened through the hub");
    assert_eq!(through.lifetime, crate::inviter::DEFAULT_LIFETIME);
    assert_eq!(through.open.invitation.paths[0].endpoints, vec![format!("127.0.0.1:{port}")]);
    a.invitation_ended(&through, None);
    a.close();
    b.close();
}

/// A removed device is no longer dialed although the app still finds it:
/// the dial loops ask may_dial, which only the group's devices pass.
#[test]
fn a_removed_device_is_not_dialed() {
    let (da, db) = two_dirs("may-dial");
    let (a, b) = (open(&da), open(&db));
    let bid = shown(&b.mesh.device());
    assert!(a.may_dial(&bid), "a device of the group");
    assert!(!a.may_dial(&shown(&DeviceId([0x5a; 16]))), "no device of the group");
    // The group's root removes b in a's records.
    let now = uptime::wall_ms().max(0) as u64;
    let root = crate::mesh::tests::root();
    a.mesh
        .write_by(&root, |set, k| crate::writers::remove(set, k, &id_text(&b.mesh.device()), now).map(|(_, r)| r))
        .unwrap();
    assert!(!a.may_dial(&bid), "removed");
    a.close();
    b.close();
}

/// The way through the hub's forwarder over VLESS (D-146): every
/// invitation carries it as a bypass path (it names no kind of device,
/// D-148), on the forwarder's endpoint with the hub's key and the guest's
/// keys, as the hub's offer to an admin gives it; the invitation's text
/// keeps it.
#[test]
#[cfg(feature = "tunnel")]
fn an_invitation_carries_the_hubs_way_over_vless() {
    use cbb_core::format::cbor::Value;
    use cbb_core::join::invitation::{Invitation, Path, PathKind, Profile, VlessWay};
    use cbb_core::records::body::RIGHT_READ;
    let hub_key = [7u8; 32];
    let (key, psk) = ([1u8; 32], [2u8; 32]);
    let way = VlessWay {
        id: [9u8; 16],
        port: Some(443),
        host: Some("cbb.example.org".into()),
        path: Some("/AbC-12_xyz0123456/a-group-of-its-own".into()),
    };
    let hk = cbb_core::format::Key::new(cbb_core::format::Alg::X25519, &hub_key);
    let offer = Value::Map(vec![
        (1, hk.to_value()),
        (2, Value::Array(vec![Value::Text("192.0.2.1:51820"), Value::Text("192.0.2.7:8764")])),
        (4, way.value()),
        (9, Value::Array(vec![Value::Map(vec![(1, Value::Text("192.0.2.7:8764")), (2, hk.to_value())])])),
    ])
    .encode();
    let paths = super::through::paths_of(&offer, key, psk).unwrap();
    assert_eq!(paths.len(), 2);
    assert_eq!(paths[0].kind, PathKind::Guest);
    assert_eq!(paths[0].endpoints, vec!["192.0.2.1:51820".to_string(), "192.0.2.7:8764".to_string()]);
    assert_eq!(paths[0].vless, None);
    let b = &paths[1];
    assert_eq!(b.kind, PathKind::Bypass);
    assert_eq!(b.endpoints, vec!["192.0.2.7:8764".to_string()]);
    assert_eq!((b.hub_key, b.guest), (Some(hub_key), Some((key, psk))));
    assert_eq!(b.vless.as_ref(), Some(&way));

    // The invitation's text keeps both paths.
    let profile = Profile { rights: RIGHT_READ, home_only: false, guarded: false };
    let mut inv = Invitation::new(Vec::new(), profile);
    inv.paths = paths.clone();
    let back = Invitation::parse(&inv.text()).unwrap();
    assert_eq!(back.paths.len(), 2);
    assert_eq!(back.paths[1].vless.as_ref(), Some(&way));

    // Off the host's web, a device joins by the guest path, and by the way
    // over VLESS only when the invitation has no other.
    assert!(!crate::vless::host_web());
    assert_eq!(super::invite::guest_path(&back).unwrap().kind, PathKind::Guest);
    let only: Vec<Path> = paths.iter().filter(|p| p.kind == PathKind::Bypass).cloned().collect();
    let alone = Invitation::new(only, profile);
    assert_eq!(super::invite::guest_path(&alone).unwrap().kind, PathKind::Bypass);

    // A hub with no forwarder's way gives only the guest path.
    let way_of = |bypass: Option<(String, VlessWay)>| crate::away::GuestWay {
        key: hub_key,
        endpoints: vec!["192.0.2.1:51820".into()],
        obfuscation: None,
        bypass,
    };
    assert_eq!(super::invite::paths_of(way_of(None), key, psk).len(), 1);
    let with = || Some(("192.0.2.7:8764".to_string(), way.clone()));
    assert_eq!(super::invite::paths_of(way_of(with()), key, psk).len(), 2);
}
