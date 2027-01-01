// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use cbb_core::bus::command::{Order, Outcome, Paste, Set, Switch, What};
use cbb_core::bus::member;
use cbb_core::bus::message::{Carries, Text};
use cbb_core::bus::node::StopReason;
use zeroize::Zeroizing;

use cbb_engine::cpb::disk::KEY_LOST;

use super::super::world::{HOST, ONE, OUTSIDE, TWO, World, op};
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
        assert!(!s.bug && s.update.is_empty());
        // Only the host knows of the devices that are off.
        let why = if me == HOST { vec!["devices_offline"] } else { vec![] };
        assert_eq!(s.why.iter().map(|w| w.code.as_str()).collect::<Vec<_>>(), why);
        assert!(!s.paste.unwrap().on);
        assert_eq!(s.media.unwrap().max_copy, 100 << 20);

        let devices = header(&w, op("devices")).devices;
        let all = if me == HOST { 4 } else { 2 };
        assert_eq!(devices.len(), all, "this device and the one it exchanged with, and on the host the whole group");
        assert!(devices[0].this && devices[0].name == "desk", "this device goes first");
        // What cbb status prints of it (docs/scenario.md, HM18).
        let text = crate::status_text::write_status(&header(&w, op("status")).status.unwrap(), &devices, 0, "");
        for name in ["desk".to_owned(), format!("device {other}")] {
            assert!(text.contains(&name), "{name}: {text}");
        }
        for d in &devices {
            assert_eq!(d.root, d.id == hex(&w.id(HOST)));
            assert_eq!(d.online, d.this || d.name == format!("device {other}"), "{d:?}");
        }
        let v = header(&w, op("view")).view.unwrap();
        assert_eq!(
            (v["tiles"].as_array().unwrap().len(), &v["online"], &v["others"]),
            (all, &json!(1), &json!(all - 1))
        );
        assert_eq!(v["tiles"][0]["device"]["name"], "desk");
    }
}

/// `cbb remove` on the host: the device is out of the group and hears of it,
/// and so is one that the host has not met since it started.
#[test]
fn the_host_removes_devices() {
    let mut w = World::with("remove", HOST, &[ONE]);
    let named = |w: &World| header(w, op("devices")).devices.into_iter().map(|d| d.name).collect::<Vec<_>>();
    assert_eq!(named(&w), ["desk", "device 1", "device 2", "device 3"]);
    let out = |w: &World, d: &str| header(w, on(d, op("remove"))).name;
    assert_eq!(out(&w, "device 1"), "device 1");
    w.until("the removed device hears of it", |w| {
        (w.group.member(ONE).waiting() == Some(member::Waiting::Stopped(StopReason::Removed))).then_some(())
    });
    let lost = hex(&w.id(OUTSIDE));
    assert_eq!(out(&w, &lost[..12]), "device 3");
    assert_eq!(named(&w), ["desk", "device 2"]);
    w.refused(on("device 1", op("remove")), "no device \"device 1\"");
}

/// `cbb remove` with several devices: all of them go, or none when one is not
/// there.
#[test]
fn the_host_removes_devices_together() {
    let w = World::with("remove-both", HOST, &[ONE]);
    let named = |w: &World| header(w, op("devices")).devices.into_iter().map(|d| d.name).collect::<Vec<_>>();
    let both = |other: &str| Header { leave: vec![other.into()], ..on("device 1", op("remove")) };
    w.refused(both("nobody"), "no device \"nobody\"");
    assert_eq!(named(&w).len(), 4);
    assert_eq!(header(&w, both("device 3")).name, "device 1, device 3");
    assert_eq!(named(&w), ["desk", "device 2"]);
}

/// `cbb leave -close` on the host: the others erase the group, the host is
/// still in it and says why nothing syncs, and leaves when its user says so.
#[test]
fn the_host_closes_its_group_and_leaves_later() {
    let mut w = World::with("close", HOST, &[ONE]);
    assert!(header(&w, Header { close: true, ..op(op::LEAVE) }).close);
    w.until("the other one hears of it", |w| {
        (w.group.member(ONE).waiting() == Some(member::Waiting::Stopped(StopReason::GroupClosed))).then_some(())
    });
    let s = header(&w, op("status")).status.unwrap();
    assert!(!s.group.is_empty());
    let text = crate::status_text::write_status(&s, &[], 0, "");
    assert!(text.contains("Why it does not sync: The group was closed. Devices that were off learn it"), "{text}");
    assert!(!text.contains("until its main device decides") && !text.contains("Sync is on"), "{text}");
    assert!(crate::status_text::sync_line(&s).starts_with("The group was closed. Devices that were off learn it"));
    w.refused(on("device 1", op("remove")), "the group is closed");
    assert!(!header(&w, op(op::LEAVE)).close);
    let s = header(&w, op("status")).status.unwrap();
    assert!(s.group.is_empty());
    assert_eq!(s.why.iter().map(|w| w.code.as_str()).collect::<Vec<_>>(), ["not_in_group"]);
}

/// `cbb leave -without-closing` reaches the engine as the user's word, which
/// the engine does not take while the key for closing opens. Where that key is
/// gone, cbb knows it by the code in the service's answer.
#[test]
fn the_host_leaves_without_closing_only_when_its_key_is_gone() {
    let w = World::with("behind", HOST, &[ONE]);
    let behind = || Header { without_closing: true, ..op(op::LEAVE) };
    assert_eq!(w.code(behind()), "group/root_leaves");
    assert_eq!(w.code(Header { close: true, ..behind() }), "api/args", "the engine hears both words");
    assert!(!header(&w, op("status")).status.unwrap().group.is_empty());

    for details in ["", "another TPM"] {
        let (code, message) = (KEY_LOST.into(), "This device does not have the key.".into());
        let gone = api::Error { code, message, details: details.into(), ..Default::default() };
        let answer = crate::check(control::failure(&error(gone))).unwrap_err();
        assert!(answer.details().starts_with(KEY_LOST), "{}", answer.for_log());
    }
}

/// What the person can put right says how, in the words of cbb; the engine's
/// code stays in the details.
#[test]
fn a_full_disk_and_damaged_records_say_what_to_do() {
    for (code, says) in [
        ("records/full", "free up some space, then try again"),
        ("records/damaged", "leave the group here (cbb leave)"),
        ("bus/broken_record", "take the group back with its recovery key (cbb recovery)"),
    ] {
        let e = api::Error { code: code.into(), message: "No.".into(), ..Default::default() };
        let answer = crate::check(control::failure(&error(e))).unwrap_err();
        assert!(answer.message().contains(says) && answer.details().starts_with(code), "{}", answer.for_log());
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
    w.refused(op("paste"), "clipboard is empty");
    w.copy(op("copy"), b"from the desk").unwrap();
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
    w.copy(Header { kind: "secret".into(), ..op("copy") }, b"hunter2").unwrap();
    w.until("the others have the hidden text", |w| {
        let now = w.group.now;
        let mut has = |d| w.group.member(d).shown(now).is_some_and(|h| h.hidden && h.text.is_some());
        (has(HOST) && has(TWO)).then_some(())
    });

    let bad = |h: Header, text: &[u8], why: &str| {
        let e = w.svc.request(&Message::new(h, text.to_vec())).unwrap_err();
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

/// cbb pair on the main device: a process goes on while somebody asks about
/// it, and is left when nobody does.
#[test]
fn the_main_device_looks_for_a_new_one_while_somebody_asks() {
    let w = World::with("pairing", HOST, &[ONE]);
    let pair = |typed: &str| w.svc.request(&Message::new(op("pair"), typed.into()));
    let e = pair("12345678").unwrap_err();
    assert_eq!(e.find::<EngineError>().unwrap().0.code, "join/digits");
    assert!(e.message().contains("type all that it shows"), "{}", e.for_log());
    let state = |m: &Message| serde_json::from_slice::<control::Process>(&m.payload).unwrap();

    let begun = pair("5566 7788").unwrap();
    let (code, first) = (begun.header.code.clone(), state(&begun));
    assert_eq!((first.state.as_str(), first.qr.as_str()), ("connecting", ""));
    let asks =
        |code: &str, name: &str| Header { code: code.into(), name: name.into(), seq: first.version, ..op(op::PROCESS) };
    let next = w.ask(asks(&code, "next")).unwrap();
    assert_eq!((next.header.code.as_str(), state(&next).version), (code.as_str(), first.version));
    assert_eq!(w.code(asks(&code, "yes")), "process/answer");
    w.refused(asks(&code, "dance"), "no such answer");

    // The code of the other device, typed while this one goes on.
    let typed = |code: &str, what: &str| w.svc.request(&Message::new(asks(code, "typed"), what.into()));
    let said = |e: Error| e.find::<EngineError>().unwrap().0.code.clone();
    for no in ["another", ""] {
        assert_eq!(said(typed(no, "5566 7788").unwrap_err()), "process/unknown", "{no:?}");
    }
    let wrong = typed(&code, "1234").unwrap();
    let (code, p) = (wrong.header.code.clone(), state(&wrong));
    assert_eq!((p.state.as_str(), p.reason.as_str()), ("failed", "join/digits"));
    assert!(p.error.contains("type all"), "{}", p.error);
    let next = typed(&code, "5566 7788").unwrap().header.code;
    assert_ne!(next, code);
    // Whoever follows the one before hears that another took its place.
    assert_eq!(state(&w.ask(asks(&code, "next")).unwrap()).state, "closed");
    assert_eq!(w.code(asks(&code, "yes")), "process/unknown");
    let code = next;

    let me = Arc::downgrade(&w.svc);
    let leave = |code: &str| super::pairing::leave_unasked(&me, code, Duration::ZERO);
    leave("another");
    w.ask(asks(&code, "next")).unwrap();
    leave(&code);
    assert_eq!(w.code(asks(&code, "next")), "process/unknown");
    assert!(w.said("nobody waits for the device"));

    let code = pair("5566 7788").unwrap().header.code;
    w.ask(asks(&code, "close")).unwrap();
    assert_eq!(w.code(asks(&code, "next")), "process/unknown");
}

/// In a group, the requests that change the group and the others that CBB
/// has not written yet say which of both they are, and those that say too little or too much
/// are refused in the service's own words before the engine is asked.
#[test]
fn what_cannot_be_done_says_why() {
    let w = World::with("refused", HOST, &[ONE]);
    let one = "device 1";
    assert_eq!(w.code(on(one, Header { name: "New".into(), ..op("rename") })), "bus/not_built");
    assert_eq!(w.code(op(op::RECOVER)), "move/host");
    let e = w.svc.request(&Message::new(op(op::LEAVE), Vec::new())).unwrap_err();
    assert_eq!(e.find::<EngineError>().unwrap().0.code, "group/root_leaves");
    assert!(e.message().contains("cbb leave -close"), "{}", e.for_log());
    assert_eq!(w.code(Header { value: "hardware".into(), ..op(op::KEY_LEVEL) }), "engine/not_written");
    let e = w.svc.request(&Message::new(op("invite"), Vec::new())).unwrap_err();
    assert_eq!(e.find::<EngineError>().unwrap().0.code, "away/off");
    assert!(e.message().contains("cbb global on"), "{}", e.for_log());
    let paste = |h: Header, text: &str| w.svc.request(&Message::new(h, text.as_bytes().to_vec())).unwrap_err();
    let media = Header { kind: "media".into(), ..on(one, op("paste_on")) };
    assert!(paste(media, "").message().contains("holds no images or files"));
    assert!(paste(on("desk", op("paste_on")), "hi").message().contains("another device"));
    assert!(paste(op("paste_on"), "hi").message().contains("another device"));
    let kind = Header { kind: "smell".into(), ..on(one, op("paste_on")) };
    assert!(paste(kind, "hi").message().contains("a text or a hidden text"));
    let method = Header { method: "sing".into(), ..on(one, op("paste_on")) };
    assert!(paste(method, "hi").message().contains("pasted or typed"));

    assert_eq!(w.code(op(op::NEW)), "group/already");
    assert_eq!(w.code(op("join")), "group/already");
    assert_eq!(w.code(Header { value: "n1".into(), ..op("dismiss") }), "notice/unknown");
    let used = Header { value: "former_recovery_key/00".into(), ..op(op::RECOVERY_ERASE) };
    assert_eq!(w.code(used), "notice/unknown", "no recovery key moved this group");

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
    assert_eq!(w.code(Header { name: "on".into(), ..op("away") }), "away/consent");
    let server = Header { name: "server".into(), ..op("away") };
    let link = |link: &str, consent| Header { link: link.into(), consent, ..server.clone() };
    assert_eq!(w.code(link("cbb://server?addr=127.0.0.1:9", false)), "away/consent");
    assert_eq!(w.code(link("cbb://server?addr=127.0.0.1:9", true)), "server/unreachable");
    assert_eq!(w.code(link("https://server.example/", true)), "server_link/start");
    w.refused(op("dance"), "unknown operation");
    header(&w, op("away"));
    assert!(header(&w, op("muted")).standing.is_some_and(|s| !s.sync_off && !s.muted));
    let standing = |h: Header| header(&w, h).standing.unwrap();
    let s = standing(Header { on: Some(false), for_ms: 60_000, ..op("sync") });
    assert!(s.sync_off && (1..=60_000).contains(&s.sync_off_ms), "{s:?}");
    assert!(standing(Header { on: Some(false), ..op("sync") }).sync_off_ms == 0);
    assert!(!standing(Header { on: Some(true), ..op("sync") }).sync_off);
}

/// The host's settings of the group, and what `cbb status` shows of them.
#[test]
fn the_host_sets_the_lifetimes_and_makes_admins() {
    let mut w = World::with("settings", HOST, &[ONE]);
    header(&w, Header { value: "10m 30s".into(), ..op("ttl") });
    let s = header(&w, op("status")).status.unwrap();
    assert_eq!((s.ttl_ms, s.secret_ttl_ms), (600_000, 30_000));
    header(&w, Header { value: "- 20s".into(), ..op("ttl") });
    let s = header(&w, op("status")).status.unwrap();
    assert_eq!((s.ttl_ms, s.secret_ttl_ms), (600_000, 20_000));
    let admin = |w: &World| header(w, op("devices")).devices.iter().any(|d| d.name == "device 1" && d.admin);
    assert_eq!(header(&w, on("device 1", op(op::MAKE_ADMIN))).name, "device 1");
    assert!(admin(&w));
    w.until("the device knows it", |w| {
        let id = w.group.ids[ONE];
        w.group.member(ONE).settings().is_admin(id).then_some(())
    });
    assert_eq!(header(&w, on("device 1", op(op::TAKE_ADMIN))).name, "device 1");
    assert!(!admin(&w));
}

/// `cbb paste -on`, `cbb action -on`, `cbb mute` and the switches of
/// another device, each as that device ends it.
#[test]
fn a_command_goes_to_another_device_and_its_end_is_said() {
    let mut w = World::with("commands", ONE, &[HOST, TWO]);
    let (two, done) = ("device 2", Outcome::Done);
    w.copy(op("copy"), b"from the desk").unwrap();
    let Ok(R::ClipCurrent(now)) = w.svc.engine().call(Op::ClipCurrent(api::ClipCurrent {})) else { panic!() };
    let current = cbb_core::bytes::hex(&now.copy.unwrap().id);
    let turn = |switch, on, for_ms| Order::Set(Set { switch, on, for_ms });
    let mut told = |h: Header, payload: &[u8], order: Order| {
        w.orders.clear();
        assert_eq!(w.tell(h.clone(), payload, &done).unwrap().header.name, two, "{h:?}");
        assert_eq!(w.orders, [order], "{h:?}");
    };
    let text = |t: &str| What::Text(Text::Here(Zeroizing::new(t.into())));
    told(
        Header { kind: "secret".into(), method: "type".into(), enter: true, ..on(two, op("paste_on")) },
        b"hunter2",
        Order::Paste(Paste { what: text("hunter2"), hidden: true, typed: true, enter: true }),
    );
    told(Header { name: "backup".into(), ..on(two, op("action_on")) }, b"", Order::Action("backup".into()));
    // What this computer's clipboard has goes as what it is.
    let copy = Header { kind: "media".into(), value: current, ..on(two, op("paste_on")) };
    told(copy, b"", Order::Paste(Paste { what: text("from the desk"), hidden: false, typed: false, enter: false }));

    // What turns something off everywhere turns it off here too.
    let off = Header { name: "off".into(), all: true, ..op("paste_receive") };
    w.tell(off, b"", &done).unwrap();
    assert!(w.orders.ends_with(&[turn(Switch::Paste, false, 0), turn(Switch::Paste, false, 0)]));
    w.tell(on(two, op("actions_off")), b"", &done).unwrap();
    assert_eq!(w.orders.last(), Some(&turn(Switch::Actions, false, 0)));

    // The group itself mutes a device and turns its exchange off.
    w.tell(on(two, Header { for_ms: 60_000, ..op("mute") }), b"", &done).unwrap();
    assert!(w.group.member(TWO).muted().is_some());
    w.tell(on(two, op("unmute")), b"", &done).unwrap();
    assert!(w.group.member(TWO).muted().is_none());
    w.tell(on(two, Header { on: Some(false), ..op("sync") }), b"", &done).unwrap();
    assert!(w.group.member(TWO).off().is_some());

    // This computer's own mute, which its user ends too.
    assert_eq!(header(&w, on("desk", op("mute"))).name, "desk");
    assert!(header(&w, op("muted")).standing.unwrap().muted);
    assert_eq!(header(&w, op("status")).status.unwrap().why[0].code, "muted");
    header(&w, on("desk", op("unmute")));
    assert!(!header(&w, op("muted")).standing.unwrap().muted);

    // Refused, and not done.
    let lock = Header { name: "lock".into(), ..on(two, op("action_on")) };
    let locked = Outcome::Refused { word: "locked".into(), reason: "nobody is at it".into() };
    let e = w.tell(lock.clone(), b"", &locked).unwrap_err();
    assert_eq!(e.find::<EngineError>().unwrap().0.code, "command/locked");
    assert!(e.message().starts_with("device 2: "), "{}", e.for_log());
    w.group.stop(TWO);
    w.until("it is away", |w| w.svc.devices().unwrap().iter().any(|d| d.name == two && !d.online).then_some(()));
    let e = w.ask(lock).unwrap_err();
    assert_eq!(e.find::<EngineError>().unwrap().0.code, "commands/not_done");
    assert!(e.for_log().contains("the device is offline"), "{}", e.for_log());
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

/// This computer's own switches: on only here, off here and elsewhere.
#[test]
fn the_switches_of_this_computer_are_its_users() {
    use cbb_core::bus::command::Outcome;
    let mut w = World::with("switches", ONE, &[HOST]);
    let receive = |h: Header| Header { op: "paste_receive".into(), ..h };
    let on_here = receive(Header { name: "on".into(), enter: true, ..Default::default() });
    let p = header(&w, on_here).status.unwrap().paste.unwrap();
    assert!(p.on && p.enter && !p.console);
    w.refused(receive(Header { name: "maybe".into(), ..Default::default() }), "on or off");
    w.refused(receive(on("device 0", Header { name: "on".into(), ..Default::default() })), "own user");
    w.refused(receive(Header { name: "off".into(), enter: true, ..Default::default() }), "go with on");
    let all = receive(Header { name: "off".into(), all: true, ..Default::default() });
    let no = Outcome::refused("no_command");
    let e = w.tell(all, b"", &no).unwrap_err();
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
    for h in [on("device 0", op("remove")), op("invite"), Header { value: "10m".into(), ..op("ttl") }] {
        assert_eq!(w.code(h.clone()), "rights/not_root", "{h:?}");
    }
    assert_eq!(w.code(op("pair")), "rights/not_admin", "an admin adds a device too");
}

/// A computer that leaves keeps nothing of the group: the order of the tiles,
/// the logs of what others did here and what they were allowed all go, its
/// other settings stay.
#[test]
fn a_computer_leaves_its_group() {
    let mut w = World::with("leaves", ONE, &[HOST]);
    let pastes = remotepaste::Settings { on: true, enter: true, ..Default::default() };
    remotepaste::save(&w.dir, pastes).unwrap();
    let mut set = actions::Settings::default();
    let backup =
        actions::Action { name: "backup".into(), on: true, command: vec!["true".into()], ..Default::default() };
    set.set(backup.clone());
    actions::save(&w.dir, &set).unwrap();
    header(&w, Header { name: "max-copy".into(), value: "200MB".into(), ..op("config") });
    let gone = ["arrangement.json", remotepaste::LOG_FILE, actions::LOG_FILE, "networks.json"];
    gone.iter().for_each(|f| std::fs::write(w.dir.join(f), "{}").unwrap());

    w.tell(op(op::LEAVE), b"", &Outcome::Done).unwrap();
    let one = w.group.ids[ONE];
    assert!(w.group.member(HOST).devices().iter().any(|d| d.peer.id == one && d.left), "the host knows");
    let s = header(&w, op("status")).status.unwrap();
    assert!(s.group.is_empty() && s.role.is_empty(), "{s:?}");
    assert_eq!(s.why.iter().map(|w| w.code.as_str()).collect::<Vec<_>>(), ["not_in_group"]);
    for f in gone {
        assert!(!w.dir.join(f).exists(), "{f}");
    }
    assert_eq!(remotepaste::load(&w.dir).unwrap(), remotepaste::Settings::default());
    assert_eq!(actions::load(&w.dir).unwrap().own(), [actions::Action { on: false, ..backup }]);
    assert!(std::fs::read_dir(&w.dir).unwrap().any(|f| f.unwrap().file_name() == "limits"), "a setting stays");
    assert_eq!(w.code(op(op::LEAVE)), "group/none");
}

/// The group is closed while the service runs: the computer keeps nothing of
/// it, as after a leave, and its status and `cbb status` say why.
#[test]
fn a_computer_whose_group_was_closed_erases_it() {
    let mut w = World::with("closed", ONE, &[HOST]);
    remotepaste::save(&w.dir, remotepaste::Settings { on: true, ..Default::default() }).unwrap();
    std::fs::write(w.dir.join("arrangement.json"), "{}").unwrap();
    // The folder of its records, which the test group has in the memory.
    std::fs::create_dir(w.dir.join(cbb_engine::cpb::disk::FOLDER)).unwrap();
    let closure = w.group.closure();
    w.group.give(HOST, &closure);
    let s = w.until("the group is erased", |w| {
        header(w, op("status")).status.filter(|s| s.group.is_empty() && !w.dir.join("arrangement.json").exists())
    });
    assert_eq!(s.why.iter().map(|w| w.code.as_str()).collect::<Vec<_>>(), ["group_closed"]);
    let text = crate::status_text::write_status(&s, &[], 0, "");
    assert!(text.contains("The group was closed.\nNot in a group."), "{text}");
    assert_eq!(remotepaste::load(&w.dir).unwrap(), remotepaste::Settings::default());
    assert_eq!(w.code(op(op::LEAVE)), "group/none");
}

/// The other devices know what this computer's user lets them do here, from
/// its start on and after each change.
#[test]
fn the_others_hear_what_the_user_lets_them_do() {
    let mut w = World::with("carries", ONE, &[HOST]);
    let me = w.group.ids[ONE];
    let hears = |w: &mut World, paste, actions| {
        w.until("the other one hears it", |w| {
            let one = w.group.member(HOST).devices().into_iter().find(|d| d.peer.id == me)?;
            (one.carries == Carries { paste, actions }).then_some(())
        });
    };
    let lock = |on| {
        let a = control::Action { name: "lock".into(), on, ..Default::default() };
        Header { actions: vec![a], ..op("action_set") }
    };
    hears(&mut w, false, false);
    header(&w, Header { name: "on".into(), ..op("paste_receive") });
    hears(&mut w, true, false);
    header(&w, lock(true));
    hears(&mut w, true, true);
    header(&w, Header { name: "off".into(), ..op("paste_receive") });
    hears(&mut w, false, true);
    // Another device turns them off.
    let off = Order::Set(Set { switch: Switch::Actions, on: false, for_ms: 0 });
    assert_eq!(w.told(HOST, off), Outcome::Done);
    hears(&mut w, false, false);
}

/// A command refused for a switch of this computer's user is a notice, until
/// the user hides it or turns the switch on.
#[test]
fn a_refusal_the_user_can_lift_is_a_notice() {
    let mut w = World::with("notice", ONE, &[HOST]);
    let paste = || {
        let what = What::Text(Text::Here(Zeroizing::new("ls".into())));
        Order::Paste(Paste { what, hidden: false, typed: false, enter: false })
    };
    let notices = |w: &World| header(w, op("status")).status.unwrap().notices;
    assert_eq!(notices(&w), Vec::<Value>::new());
    for turn in 0..2 {
        assert!(matches!(w.told(HOST, paste()), Outcome::Refused { word, .. } if word == "paste_off"));
        let n = notices(&w);
        assert_eq!(n.len(), 1, "{n:?}");
        assert_eq!((&n[0]["kind"], &n[0]["dismissable"]), (&json!("refused"), &json!(true)));
        assert_eq!((&n[0]["args"]["why"], &n[0]["args"]["by"]), (&json!("paste_off"), &json!("device 0")));
        let id = n[0]["id"].as_str().unwrap().to_owned();
        if turn == 0 {
            header(&w, Header { value: id, ..op("dismiss") });
        } else {
            header(&w, Header { name: "on".into(), ..op("paste_receive") });
        }
        assert_eq!(notices(&w), Vec::<Value>::new(), "turn {turn}");
    }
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
        Header { name: "server".into(), consent: true, ..op("away") },
        Header { name: "off".into(), ..op("paste_receive") },
        Header { actions: vec![control::Action::default()], ..op("action_set") },
    ] {
        let e = w.svc.request(&Message::new(h.clone(), b"x".to_vec())).unwrap_err();
        assert!(e.message().contains("cbb pair to join one"), "{h:?}: {}", e.for_log());
        assert_eq!(e.find::<EngineError>().unwrap().0.code, "group/none", "{h:?}");
    }
    let invite = Header { kind: "invite".into(), ..op("join") };
    assert_eq!(w.code(invite), "join/not_invite");
    header(&w, op("version"));
    header(&w, Header { name: "max-copy".into(), value: "200MB".into(), ..op("config") });
}

/// The secret path of the server below.
#[cfg(not(windows))]
pub(in crate::service) const SECRET: &str = "0123456789abcdefghjkmnpqrs";

/// A server of the person's own with a secret path, for `w`, with its address
/// and its link. Windows runs none.
#[cfg(not(windows))]
pub(in crate::service) fn own_server(w: &World) -> (cbb_mailbox::server::Server, String, String) {
    use cbb_core::mailbox::address::{Address, SecretPath};
    use cbb_mailbox::server as mailbox;
    let dir = w.dir.join("mailboxes");
    std::fs::create_dir_all(&dir).unwrap();
    let path = SecretPath::read(SECRET);
    let runs = mailbox::Server::start(mailbox::Config {
        listen: ([127, 0, 0, 1], 0).into(),
        dir,
        front: mailbox::Front::Tls(cbb_mailbox::tls::Keys::Own),
        paths: Vec::from_iter(path.clone()),
        shares: false,
        tiers: vec![cbb_mailbox::limits::Tier::OWN],
        totals: cbb_mailbox::limits::Totals::OWN,
        times: cbb_mailbox::limits::Times::PAGE,
        debug: true,
        clock: Arc::new(cbb_mailbox::clock::System),
        log: Arc::new(|_| ()),
    })
    .unwrap();
    let at = format!("127.0.0.1:{}", runs.port());
    let link = Address { path, key: runs.key(), ..Address::typed(&at).unwrap() }.link();
    (runs, at, link)
}

/// An invitation goes to the program that asked for it alone: the log, the
/// status and what a bug report takes hold neither its text nor the secret path
/// of the server, also when it is given back broken.
#[cfg(not(windows))]
#[test]
fn an_invitation_stays_out_of_what_the_service_says() {
    let mut w = World::with("invites", HOST, &[ONE]);
    let (runs, _, link) = own_server(&w);
    header(&w, Header { name: "server".into(), link, consent: true, ..op("away") });
    header(&w, Header { name: "on".into(), consent: true, ..op("away") });
    w.until("it is connected", |w| header(w, op("status")).status.unwrap().away.unwrap().connected.then_some(()));

    let asked = Header { expires: 3600, ..op("invite") };
    let begun = w.until("it invites", |w| w.svc.request(&Message::new(asked.clone(), Vec::new())).ok());
    let process = |m: &Message| serde_json::from_slice::<control::Process>(&m.payload).unwrap();
    let (code, mut p) = (begun.header.code.clone(), process(&begun));
    while p.invite.is_empty() {
        assert!(p.reason.is_empty(), "{}: {}", p.reason, p.error);
        let next = Header { code: code.clone(), name: "next".into(), seq: p.version, ..op(op::PROCESS) };
        p = process(&w.ask(next).unwrap());
    }
    let invite = p.invite.to_string();
    let secret = invite.strip_prefix("cbb://join#").unwrap().to_owned();
    let secret = &secret[secret.len() - 40..];

    let mut said = vec![format!("{:?}", begun.header)];
    said.push(serde_json::to_string(&header(&w, op("status"))).unwrap());
    let away = Header { kind: "invite".into(), consent: true, ..op("join") };
    let broken = format!("{}{secret}", &invite[..20]);
    for text in [&invite, &broken] {
        said.push(w.svc.request(&Message::new(away.clone(), text.clone().into())).unwrap_err().for_log());
    }
    w.ask(Header { code, name: "close".into(), ..op(op::PROCESS) }).unwrap();
    drop(runs);
    w.until("it lost the server", |w| (!header(w, op("status")).status.unwrap().away.unwrap().connected).then_some(()));
    said.push(format!("{:?}", header(&w, op("status"))));
    said.push(cbb_core::bug::recent().join("\n"));
    for s in &said {
        assert!(!s.contains(secret) && !s.contains(SECRET), "{s}");
    }
    assert!(!w.said(secret) && !w.said(SECRET));
}

/// The person gives the group a server of its own by its link, and takes it
/// back: the others hear of it, and nothing here says its secret path. Windows
/// runs no server.
#[cfg(not(windows))]
#[test]
fn the_group_gets_a_server_of_its_own() {
    let mut w = World::with("server", HOST, &[ONE]);
    let (_runs, at, link) = own_server(&w);
    assert!(link.contains(SECRET));

    let away = |w: &World| header(w, op("status")).status.unwrap();
    let server = |link: String| Header { name: "server".into(), link, consent: true, ..op("away") };
    let heard = |w: &mut World, at: &str| {
        w.until("the other device hears of it", |w| {
            (w.group.member(ONE).settings().server().to_string() == at).then_some(())
        });
    };
    let project = away(&w).away.unwrap();
    assert!(project.project && !project.secret_path && project.servers.is_empty(), "{project:?}");
    assert_eq!(project.address, "cbb.tools:443");

    let said = header(&w, server(link)).status.unwrap();
    let now = said.away.clone().unwrap();
    assert_eq!((now.address.as_str(), now.project, now.secret_path), (at.as_str(), false, true));
    heard(&mut w, &at);
    let text = crate::status_text::server_text(&now);
    assert_eq!(text, format!("{at}, the group's own server, with a secret path"));
    header(&w, Header { name: "on".into(), consent: true, ..op("away") });
    w.until("it is connected", |w| away(w).away.unwrap().connected.then_some(()));
    let on = away(&w);
    assert_eq!(on.away.as_ref().unwrap().servers, ["127.0.0.1"], "what the system lets it reach");
    for said in [format!("{said:?}{on:?}"), serde_json::to_string(&on).unwrap()] {
        assert!(!said.contains(SECRET), "{said}");
    }
    assert!(!w.said(SECRET));

    header(&w, server(String::new()));
    assert!(away(&w).away.unwrap().project);
    heard(&mut w, "cbb.tools:443");
}
