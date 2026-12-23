// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::super::world::{HOST, ONE, TWO, World, op};
use super::*;

fn header(w: &World, h: Header) -> Header {
    let name = h.op.clone();
    w.ask(h).unwrap_or_else(|e| panic!("{name}: {}", e.for_log())).header
}

/// The device named `d`, as a request names one.
fn on(d: &str, h: Header) -> Header {
    Header { device: d.into(), ..h }
}

#[test]
fn the_status_says_the_group_and_what_this_computer_has() {
    for me in [ONE, HOST] {
        let other = if me == ONE { HOST } else { ONE };
        let w = World::with("status", me, &[other]);
        std::fs::write(w.dir.join("actions.json"), "{").unwrap();
        let s = header(&w, op("status")).status.unwrap();
        assert_eq!(s.device, hex(&w.id(me)));
        let host = hex(&w.id(HOST)[..8]);
        assert_eq!(s.group.replace(' ', ""), host, "the group is named by its host");
        assert_eq!((s.role.as_str(), s.version.as_str(), s.key_level.as_str()), ("member", VERSION, "hardware"));
        assert_eq!((s.ttl_ms, s.secret_ttl_ms), (300_000, 60_000));
        assert_eq!(s.peers.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), [format!("device {other}")]);
        assert!(!s.bug && !s.removed && s.stop.is_empty() && s.why.is_empty() && s.update.is_empty());
        assert!(!s.paste.unwrap().on);
        assert_eq!(s.media.unwrap().max_copy, 100 << 20);

        let devices = header(&w, op("devices")).devices;
        assert_eq!(devices.len(), 2, "this device and the one it exchanged with");
        assert!(devices[0].this && devices[0].name == "desk", "this device goes first");
        // What cbb status prints of it (docs/scenario.md, HM18).
        let text = crate::status_text::write_status(&header(&w, op("status")).status.unwrap(), &devices, 0);
        for name in ["desk".to_owned(), format!("device {other}")] {
            assert!(text.contains(&name), "{name}: {text}");
        }
        for d in &devices {
            assert_eq!(d.root, d.id == hex(&w.id(HOST)));
            assert_eq!(d.online, d.this || d.name == format!("device {other}"), "{d:?}");
        }
        let v = header(&w, op("view")).view.unwrap();
        assert_eq!((v["tiles"].as_array().unwrap().len(), &v["online"], &v["others"]), (2, &json!(1), &json!(1)));
        assert_eq!(v["tiles"][0]["device"]["name"], "desk");
    }
}

/// The user's order of the tiles is kept in the state folder; a change that
/// does not read says so.
#[test]
fn the_tiles_are_arranged_and_kept() {
    let w = World::with("arrange", ONE, &[HOST, TWO]);
    let (host, two) = (hex(&w.id(HOST)), hex(&w.id(TWO)));
    let arrange = |v: Value| Header { arrange: Some(v), ..op("arrange") };
    let v = header(&w, arrange(json!({ "op": "new", "name": "Desk", "devices": [host, two] }))).view.unwrap();
    let desk = v["tiles"].as_array().unwrap().iter().find_map(|t| t.get("collection")).unwrap();
    assert_eq!((&desk["name"], desk["devices"].as_array().unwrap().len()), (&json!("Desk"), 2));
    assert_eq!(v["custom"], true);
    // The times the devices were last seen differ from look to look.
    let again = header(&w, op("view")).view.unwrap();
    let again = again["tiles"].as_array().unwrap().iter().find_map(|t| t.get("collection")).unwrap();
    assert_eq!((&again["id"], &again["name"]), (&desk["id"], &desk["name"]), "the next look shows the same");
    assert!(w.dir.join("arrangement.json").exists());
    let v = header(&w, arrange(json!({ "op": "ungroup", "collection": desk["id"] }))).view.unwrap();
    assert!(v["tiles"].as_array().unwrap().iter().all(|t| t.get("device").is_some()), "{v}");
    w.refused(op("arrange"), "which change");
    w.refused(arrange(json!({ "op": "sideways" })), "does not read");
}

/// A copy of this computer goes to the group, and a text another device
/// copied is what `cbb paste` prints; the group's time for a secret is no
/// more than its own.
#[test]
fn copies_go_both_ways() {
    let mut w = World::with("copy", ONE, &[HOST, TWO]);
    let copy = |h: Header, text: &[u8]| Message::new(h, text.to_vec());
    w.refused(op("paste"), "clipboard is empty");
    w.svc.request(&copy(op("copy"), b"from the desk")).unwrap();
    w.until("the others have it", |w| {
        [HOST, TWO].into_iter().all(|d| w.group.shown(d).as_deref() == Some("from the desk")).then_some(())
    });
    assert_eq!(w.ask(op("paste")).unwrap().payload, b"from the desk");
    w.group.now += 1_000;
    w.group.copy(TWO, "from the laptop");
    w.until("the copy is in this computer's clipboard", |w| {
        w.ask(op("paste")).is_ok_and(|m| m.payload == b"from the laptop").then_some(())
    });
    assert!(w.said("wrote a text of 15 bytes from device 2"));
    w.group.now += 1_000;
    w.svc.request(&copy(Header { kind: "secret".into(), ..op("copy") }, b"hunter2")).unwrap();
    w.until("the others have the secret", |w| {
        let now = w.group.now;
        let mut has = |d| w.group.member(d).shown(now).is_some_and(|h| h.secret && h.text.is_some());
        (has(HOST) && has(TWO)).then_some(())
    });

    let bad = |h: Header, text: &[u8], why: &str| {
        let e = w.svc.request(&copy(h, text)).unwrap_err();
        assert!(e.message().contains(why), "{}", e.for_log());
    };
    bad(op("copy"), &[0xff, 0xfe], "not UTF-8");
    bad(Header { kind: "picture".into(), ..op("copy") }, b"x", "unknown kind");
    bad(Header { via: "pigeon".into(), ..op("copy") }, b"x", "unknown via");
    bad(op("copy"), b"", "");
}

/// A program that watches over the control socket, as `cbb watch` and the
/// agent do: its user's copies go to the group, and one that offers a paste
/// target nobody knows is served as well, with a line in the log.
#[test]
fn a_watcher_of_the_control_socket_is_served() {
    let mut w = World::with("json", ONE, &[HOST]);
    let (mut program, socket) = UnixStream::pair().unwrap();
    let svc = w.svc.clone();
    let served = std::thread::spawn(move || svc.serve(socket, false));
    control::write(&mut program, &Message::new(Header { inject: "fax".into(), ..op("watch") }, Vec::new())).unwrap();
    control::write(&mut program, &Message::new(op("copied"), b"from the watcher".to_vec())).unwrap();
    w.until("the host has the watcher's copy", |w| {
        (w.group.shown(HOST).as_deref() == Some("from the watcher")).then_some(())
    });
    assert!(w.said("\"fax\", which is not known"));
    drop(program);
    served.join().unwrap();
}

/// In a group, the requests that wait for the bus or that CBB has not
/// written yet say which of both, and those that say too little or too much
/// are refused in the service's own words before the engine is asked.
#[test]
fn what_cannot_be_done_says_why() {
    let w = World::with("refused", HOST, &[ONE]);
    let one = "device 1";
    for h in [
        on(one, op("remove")),
        on(one, Header { name: "New".into(), ..op("rename") }),
        op("pair"),
        op("invite"),
        op(op::RECOVER),
        op(op::LEAVE),
        Header { force: true, ..op(op::LEAVE) },
    ] {
        assert_eq!(w.code(h.clone()), "bus/not_built", "{h:?}");
    }
    for h in [
        on(one, op(op::MAKE_ADMIN)),
        on(one, op(op::TAKE_ADMIN)),
        Header { value: "10m 30s".into(), ..op("ttl") },
        on(one, Header { on: Some(false), ..op("sync") }),
        on(one, op("mute")),
        on(one, Header { name: "lock".into(), ..op("action_on") }),
        on(one, op("actions_off")),
        on(one, Header { name: "off".into(), ..op("paste_receive") }),
        Header { name: "on".into(), consent: true, ..op("away") },
        Header { name: "hub".into(), ..op("away") },
        Header { name: "on".into(), ..op("hub_allow") },
        Header { hubs: vec![one.into()], ..op("hubs") },
        op("entries"),
        op("update_way"),
    ] {
        assert_eq!(w.code(h.clone()), "engine/not_written", "{h:?}");
    }
    let paste = |h: Header, text: &str| w.svc.request(&Message::new(h, text.as_bytes().to_vec())).unwrap_err();
    let e = paste(on(one, op("paste_on")), "hi");
    assert_eq!(e.find::<EngineError>().unwrap().0.code, "engine/not_written", "{}", e.for_log());
    assert!(paste(on("desk", op("paste_on")), "hi").message().contains("another device"));
    assert!(paste(op("paste_on"), "hi").message().contains("another device"));
    let kind = Header { kind: "smell".into(), ..on(one, op("paste_on")) };
    assert!(paste(kind, "hi").message().contains("a text or a secret"));
    let method = Header { method: "sing".into(), ..on(one, op("paste_on")) };
    assert!(paste(method, "hi").message().contains("pasted or typed"));

    assert_eq!(w.code(op(op::NEW)), "group/already");
    assert_eq!(w.code(op("join")), "group/already");
    assert_eq!(w.code(Header { value: "n1".into(), ..op("dismiss") }), "notice/unknown");

    w.refused(on("nobody", op("remove")), "no device \"nobody\"");
    w.refused(on("device", op("remove")), "no device \"device\"");
    w.refused(Header { value: "strong".into(), ..op(op::KEY_LEVEL) }, "proven or hardware");
    w.refused(Header { value: "1s".into(), ..op("ttl") }, "from 1m to 1h");
    w.refused(op("sync"), "on, true or false");
    w.refused(Header { on: Some(true), for_ms: 60_000, ..op("sync") }, "only with cbb sync off");
    w.refused(on(one, Header { on: Some(false), for_ms: 1, ..op("sync") }), "with no time");
    w.refused(on("desk", Header { on: Some(false), ..op("sync") }), "names this device");
    w.refused(op("mute"), "-on");
    w.refused(on(one, Header { for_ms: -1, ..op("mute") }), "not negative");
    w.refused(on("desk", Header { name: "lock".into(), ..op("action_on") }), "another device");
    w.refused(on(one, Header { name: "no such/name".into(), ..op("action_on") }), "not an action's name");
    w.refused(on("desk", Header { name: "off".into(), ..op("away") }), "names this device");
    w.refused(Header { name: "sideways".into(), ..op("away") }, "unknown operation");
    w.refused(op("dance"), "unknown operation");
    header(&w, op("away"));
    assert!(header(&w, op("muted")).standing.is_some_and(|s| !s.sync_off && !s.muted));
    let standing = |h: Header| header(&w, h).standing.unwrap();
    let s = standing(Header { on: Some(false), for_ms: 60_000, ..op("sync") });
    assert!(s.sync_off && (1..=60_000).contains(&s.sync_off_ms), "{s:?}");
    assert!(standing(Header { on: Some(false), ..op("sync") }).sync_off_ms == 0);
    assert!(!standing(Header { on: Some(true), ..op("sync") }).sync_off);
    assert!(!header(&w, op("hub_allow")).status.unwrap().hub_allow, "off, and asked for by anybody");
}

/// A device is named by its name, in any case where one alone fits, or by
/// the start of its ID.
#[test]
fn a_device_is_found_by_its_name_or_the_start_of_its_id() {
    let w = World::with("find", HOST, &[ONE]);
    let one = hex(&w.id(ONE));
    for name in ["device 1", " Device 1 ", &one[..8], &one.to_uppercase()] {
        assert_eq!(w.svc.find(name).unwrap().id, one, "{name}");
    }
    assert!(w.svc.find(&one[..3]).is_err(), "too short to name one");
}

/// This computer's own switches: on only here, off here and, once CBB sends
/// commands, elsewhere.
#[test]
fn the_switches_of_this_computer_are_its_users() {
    let w = World::with("switches", ONE, &[HOST]);
    let receive = |h: Header| Header { op: "paste_receive".into(), ..h };
    let on_here = receive(Header { name: "on".into(), enter: true, ..Default::default() });
    let p = header(&w, on_here).status.unwrap().paste.unwrap();
    assert!(p.on && p.enter && !p.console);
    w.refused(receive(Header { name: "maybe".into(), ..Default::default() }), "on or off");
    w.refused(receive(on("device 0", Header { name: "on".into(), ..Default::default() })), "own user");
    w.refused(receive(Header { name: "off".into(), enter: true, ..Default::default() }), "go with on");
    let all = receive(Header { name: "off".into(), all: true, ..Default::default() });
    let e = w.ask(all).unwrap_err();
    assert!(e.message().contains("remote paste may still be on"), "{}", e.for_log());
    assert!(!remotepaste::load(&w.dir).unwrap().on, "off here at once");
    let p = header(&w, receive(Header { name: "off".into(), ..Default::default() })).status.unwrap().paste.unwrap();
    assert!(!p.on);

    let set = |a: control::Action| Header { actions: vec![a], ..op("action_set") };
    let own =
        control::Action { name: "backup".into(), on: true, command: vec!["/bin/true".into()], ..Default::default() };
    let actions = header(&w, set(own)).status.unwrap().actions;
    assert!(actions.iter().any(|a| a.name == "backup" && a.on));
    w.refused(op("action_set"), "one quick action at a time");
    w.refused(set(control::Action { name: "nothing".into(), ..Default::default() }), "no action \"nothing\"");
    let actions = header(&w, op("actions_off")).status.unwrap().actions;
    assert!(actions.iter().all(|a| !a.on));
    w.refused(Header { name: "lock".into(), ..op("action_remove") }, "is a preset");
    let actions = header(&w, Header { name: "backup".into(), ..op("action_remove") }).status.unwrap().actions;
    assert!(actions.iter().all(|a| a.name != "backup"));
    w.refused(Header { name: "backup".into(), ..op("action_remove") }, "no action of its user's own");
}

/// A member that is not the group's host changes nothing in it.
#[test]
fn only_the_host_changes_the_group() {
    let w = World::with("member", ONE, &[HOST]);
    for h in [on("device 0", op("remove")), op("pair"), op("invite"), Header { value: "10m".into(), ..op("ttl") }] {
        assert_eq!(w.code(h.clone()), "rights/not_root", "{h:?}");
    }
    assert_eq!(w.code(op(op::LEAVE)), "engine/not_written");
}

#[test]
fn a_computer_in_no_group_says_how_to_be_in_one() {
    let w = World::alone("none");
    let s = header(&w, op("status")).status.unwrap();
    assert!(s.group.is_empty() && s.role.is_empty() && !s.left_old_group);
    assert_eq!(s.why.iter().map(|w| w.code.as_str()).collect::<Vec<_>>(), ["not_in_group"]);
    for h in [
        op("copy"),
        op("devices"),
        op("view"),
        op("muted"),
        op("away"),
        op("network"),
        op("actions_off"),
        op("pair"),
        op(op::LEAVE),
        Header { name: "on".into(), ..op("hub_allow") },
        Header { name: "off".into(), ..op("paste_receive") },
        Header { actions: vec![control::Action::default()], ..op("action_set") },
    ] {
        let e = w.svc.request(&Message::new(h.clone(), b"x".to_vec())).unwrap_err();
        assert!(e.message().contains("cbb pair to join one"), "{h:?}: {}", e.for_log());
        assert_eq!(e.find::<EngineError>().unwrap().0.code, "group/none", "{h:?}");
    }
    for h in [op("join"), op(op::RECOVER)] {
        assert_eq!(w.code(h.clone()), "bus/not_built", "{h:?}");
    }
    header(&w, op("version"));
    header(&w, Header { name: "max-copy".into(), value: "200MB".into(), ..op("config") });
}
