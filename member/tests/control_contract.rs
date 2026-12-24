// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The control socket's contract (docs/protocol.md, section 8) on a real
//! service: every operation gets answers in the envelope {"ok"} or
//! {"error"}, the last done or an error; the operations that change the
//! group are taken only on the admin socket; a broken or hostile client
//! never stops the service, which still answers the next request. The
//! service runs in no group; what the same operations do in one is tested
//! in src/service/group/tests.rs.

#![cfg(unix)]

mod common;

use std::io::Write;
use std::os::unix::net::UnixStream;
use std::time::Duration;

use common::*;
use serde_json::{Value, json};

/// Every operation the service takes, from the command line, the apps, the
/// watchers, cbb update and the helpers (service.rs, serve and request).
const OPS: &[&str] = &[
    "action_on",
    "action_remove",
    "action_set",
    "actions_off",
    "arrange",
    "away",
    "bug",
    "bug_allow",
    "bug_cancel",
    "config",
    "copied_media",
    "copy",
    "copy_media",
    "devices",
    "dismiss",
    "entries",
    "entries_get",
    "freeze",
    "hub_allow",
    "hubs",
    "invite",
    "join",
    "key_level",
    "keyboard",
    "keys",
    "leave",
    "make_admin",
    "mute",
    "muted",
    "network",
    "new",
    "pair",
    "paste",
    "paste_media",
    "paste_on",
    "paste_receive",
    "recover",
    "recovery_key",
    "release",
    "release_file",
    "release_get",
    "release_held",
    "release_want",
    "remote",
    "remove",
    "rename",
    "resolve",
    "status",
    "sync",
    "take_admin",
    "thaw",
    "ttl",
    "unmute",
    "update_way",
    "version",
    "view",
    "watch",
];

/// The operations the control socket takes from any local user: reading
/// and writing the clipboard, the status, the watchers, the signed release
/// and entry points cbb update brings, and the uinput helper's keys
/// (control.rs, is_admin). Every other operation needs the admin socket.
const UNPRIVILEGED: &[&str] = &[
    "arrange",
    "bug",
    "bug_allow",
    "bug_cancel",
    "config",
    "copied_media",
    "copy",
    "copy_media",
    "devices",
    "dismiss",
    "entries",
    "entries_get",
    "keys",
    "muted",
    "paste",
    "paste_media",
    "recovery_key",
    "release",
    "release_get",
    "release_held",
    "status",
    "version",
    "view",
    "watch",
];

/// The operations that wait for a client or answer a bug report, so the
/// sweeps leave them to their own tests.
const SWEPT_APART: &[&str] = &["copy_media", "copied_media", "bug", "bug_allow", "bug_cancel"];

fn has(e: &str, part: &str) {
    assert!(e.contains(part), "{e:?} does not say {part:?}");
}

/// What the control socket answers a change of the group from a user it
/// cannot confirm: where the system has a prompt (confirm.rs), that it
/// cannot confirm the action for this user, as polkit refuses the tests'
/// user on Linux; elsewhere, that only the admin socket takes it.
const NOT_CONFIRMED: &str = "cannot confirm the admin action";

fn refused(e: &str) -> bool {
    e.contains("only on its admin socket") || e.contains(NOT_CONFIRMED)
}

fn has_refusal(e: &str) {
    assert!(refused(e), "{e:?} is no refusal of a change of the group on the control socket");
}

/// Sends one request and checks the contract of its answers: each is an
/// answer's envelope (read checks it), and the last is done or carries an
/// error.
fn answer(svc: &Svc, admin: bool, h: Value) -> Msg {
    let all = svc.ask_all(admin, h.clone(), b"");
    let last = all.last().cloned().unwrap_or_else(|| panic!("no answer to {h}:\n{}", svc.log()));
    for m in &all {
        assert_eq!(m.s("op"), "reply", "{h}: {:?}", m.h);
    }
    assert!(last.done() || !last.error().is_empty(), "{h}: the last answer is not done: {:?}", last.h);
    last
}

/// The control socket refuses every operation that changes the group, and
/// takes the others; the admin socket takes them all.
#[test]
fn the_admin_socket_guards_the_group() {
    let svc = Svc::start("desk", &[], &[]);
    for op in OPS.iter().filter(|op| !SWEPT_APART.contains(op)) {
        let m = answer(&svc, false, json!({"op": op}));
        // This device's own sync, without -on, any user turns, and its Hub
        // setting and its way over the internet any user reads.
        let free = UNPRIVILEGED.contains(op) || matches!(*op, "sync" | "hub_allow" | "away");
        assert_eq!(refused(m.error()), !free, "{op} on the control socket: {:?}", m.h);
        let m = answer(&svc, true, json!({"op": op}));
        assert!(
            !m.error().contains("admin socket") && !m.error().contains(NOT_CONFIRMED),
            "{op} on the admin socket: {:?}",
            m.h
        );
    }
    for (op, name) in [("hub_allow", "on"), ("away", "on"), ("away", "off"), ("away", "hub")] {
        has_refusal(&svc.err(false, json!({"op": op, "name": name})));
    }
    has_refusal(&svc.err(false, json!({"op": "sync", "on": true, "device": "x"})));
}

/// Every operation answers, the service still runs after each, and one it
/// does not know is refused by name.
#[test]
fn every_operation_answers() {
    let mut svc = Svc::start("desk", &[], &[]);
    for op in OPS.iter().filter(|op| !SWEPT_APART.contains(op)) {
        answer(&svc, true, json!({"op": op}));
        answer(&svc, true, json!({"op": op, "name": "x", "device": "nobody", "value": "?", "all": true}));
        assert!(svc.running(), "the service stopped after {op}:\n{}", svc.log());
    }
    let st = svc.status();
    assert_eq!(st["version"], "dev");
    assert!(st["group"].is_null(), "{st}");
    let v = svc.ok(false, json!({"op": "version"})).h["status"].clone();
    assert_eq!((v["role"].as_str(), v["version"].as_str()), (Some("member"), Some("dev")));
    // Nothing to leave, to watch, to copy to or to admit with.
    for (admin, op) in [(true, "leave"), (false, "watch"), (true, "pair"), (true, "invite")] {
        has(&svc.err(admin, json!({"op": op})), "in no group");
    }
    has(&svc.err_with(false, json!({"op": "copy"}), b"x"), "in no group");
    // Images and files need a group too, whatever the client still sends.
    has(&svc.err(false, json!({"op": "copy_media"})), "in no group");
    has(&svc.err(true, json!({"op": "no_such_op"})), "unknown operation \"no_such_op\"");
    has_refusal(&svc.err(false, json!({"op": ""})));
    // A header without op is an answer's envelope, which no client sends.
    has(&svc.err(true, json!({})), "unknown operation \"reply\"");
}

/// What a client that breaks the framing gets: the connection closes, and
/// the service answers the next one.
#[test]
fn a_broken_client_does_not_stop_the_service() {
    let svc = Svc::start("desk", &[], &[]);
    let raw = |bytes: &[u8]| -> Vec<u8> {
        let mut c = UnixStream::connect(svc.socket(false)).unwrap();
        c.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        let _ = c.write_all(bytes);
        let _ = c.shutdown(std::net::Shutdown::Write);
        let mut got = Vec::new();
        let _ = std::io::Read::read_to_end(&mut c, &mut got);
        got
    };
    let cases: Vec<Vec<u8>> = vec![
        b"".to_vec(),
        b"not json\n".to_vec(),
        b"[1,2,3]\n".to_vec(),
        b"{\"op\":\"status\"".to_vec(),
        // A payload longer than any.
        b"{\"op\":\"copy\",\"len\":99999999}\n".to_vec(),
        // A payload shorter than its header says.
        b"{\"op\":\"copy\",\"len\":10}\nabc".to_vec(),
        // A header longer than 64 KiB without its newline.
        vec![b'{'; 70 << 10],
        // A header of a wrong type.
        b"{\"op\":7}\n".to_vec(),
    ];
    for bytes in &cases {
        let got = raw(bytes);
        assert!(got.is_empty(), "{:?}: {:?}", String::from_utf8_lossy(&bytes[..bytes.len().min(40)]), got);
        assert_eq!(svc.status()["version"], "dev");
    }
    // A client that hangs up before its answer.
    for _ in 0..20 {
        let mut c = UnixStream::connect(svc.socket(false)).unwrap();
        send(&mut c, &json!({"op": "status"}), b"");
        drop(c);
    }
    // Many clients at once each get their answer.
    let threads: Vec<_> = (0..16)
        .map(|_| {
            let sock = svc.socket(false);
            std::thread::spawn(move || {
                let mut c = UnixStream::connect(sock).unwrap();
                c.set_read_timeout(Some(ANSWER)).unwrap();
                send(&mut c, &json!({"op": "version"}), b"");
                let mut r = std::io::BufReader::new(c);
                read(&mut r).map(|m| m.error().is_empty())
            })
        })
        .collect();
    for t in threads {
        assert_eq!(t.join().unwrap(), Some(true));
    }
    assert_eq!(svc.status()["version"], "dev");
}

/// cbb config: the largest copy on the local network and away, and what it refuses.
#[test]
fn sets_the_largest_copy() {
    let svc = Svc::start("desk", &[], &[]);
    let m = svc.ok(false, json!({"op": "config"}));
    let before = m.h["status"]["media"].clone();
    assert!(before["max_copy"].as_i64().unwrap() > 0, "{before}");
    let m = svc.ok(false, json!({"op": "config", "name": "max-copy", "value": "10MiB"}));
    assert_eq!(m.h["status"]["media"]["max_copy"], 10 << 20);
    let m = svc.ok(false, json!({"op": "config", "name": "max-copy-away", "value": "1MiB"}));
    assert_eq!(m.h["status"]["media"]["max_copy_away"], 1 << 20);
    assert!(!svc.err(false, json!({"op": "config", "name": "max-copy", "value": "lots"})).is_empty());
    assert!(!svc.err(false, json!({"op": "config", "name": "colour", "value": "blue"})).is_empty());
    // Kept across a restart.
    let mut svc = svc;
    svc.restart(&[], &[]);
    let m = svc.ok(false, json!({"op": "config"}));
    assert_eq!(m.h["status"]["media"]["max_copy"], 10 << 20);
}

/// The signed release cbb update brings, and what a device that holds none
/// answers.
#[test]
fn releases() {
    let svc = Svc::start("desk", &[], &[]);
    has(&svc.err(false, json!({"op": "release_held"})), "no signed release");
    has(&svc.err_with(false, json!({"op": "release"}), b"not json"), "carries no release");
    // Signed by nobody the device trusts: refused.
    assert!(!svc.err_with(false, json!({"op": "release"}), b"{\"v\":1}").is_empty());
    let m = svc.ok(true, json!({"op": "release_want"}));
    assert_eq!(m.payload, b"null");
    has(&svc.err(false, json!({"op": "release_get", "value": "00"})), "does not hold the file");
    assert!(!svc.err(true, json!({"op": "release_file"})).is_empty());
}

/// The Bluetooth keyboard and the TVs' remotes need cbb-helper: without it
/// they say so, and the status still answers.
#[test]
fn peripherals_without_the_helper() {
    let svc = Svc::start("desk", &[], &[]);
    for op in ["keyboard", "remote"] {
        has(&svc.err(true, json!({"op": op, "name": "status"})), "cbb-helper");
    }
    for op in ["keyboard", "remote"] {
        has(&svc.err(true, json!({"op": op})), "cbb-helper");
    }
    assert!(svc.status()["keyboard"].is_null());
}

/// The first start erases the group of 0.6 with its keys, and says so.
#[test]
fn the_first_start_erases_the_group_of_0_6() {
    let mut svc = Svc::start("desk", &[], &[]);
    svc.stop();
    for name in ["group.cbor", "keys.json"] {
        write(&svc.state().join(name), "\u{1}");
    }
    svc.restart(&[], &[]);
    assert_eq!(svc.status()["left_old_group"], true);
    assert!(!svc.state().join("group.cbor").exists() && !svc.state().join("keys.json").exists());
    has(&svc.log(), "was in a group of 0.6");
    svc.restart(&[], &[]);
    assert!(svc.status()["left_old_group"].is_null());
}

/// A second service at the same socket refuses to start, and the first
/// one still answers.
#[test]
fn one_service_at_a_socket() {
    let svc = Svc::start("desk", &[], &[]);
    let second = std::process::Command::new(common::cbb())
        .env("CBB_LANG", "en")
        .arg("-state")
        .arg(svc.dir.join("s2"))
        .arg("-socket")
        .arg(svc.socket(false))
        .args(["service", "-name", "two"])
        .env("CBB_HELPER", "")
        .output()
        .unwrap();
    assert!(!second.status.success());
    has(&String::from_utf8_lossy(&second.stderr), "another cbb service runs");
    assert_eq!(svc.status()["version"], "dev");
}
