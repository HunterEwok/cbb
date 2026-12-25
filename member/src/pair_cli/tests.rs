// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb pair against a service that says one state after another.

use std::collections::VecDeque;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};

use super::*;
use crate::control::{self, Status};
use crate::tests::fake_service;

/// What the service was asked: the operation, what it was to do or which request
/// it answers, the version of the state, and what was typed.
type Asked = Arc<Mutex<Vec<(String, String, u64, String)>>>;

fn state(version: u64, state: &str) -> Process {
    Process { version, state: state.into(), ..Default::default() }
}

/// The state of the process number `n`, whose code is its own.
fn answer(p: &Process, n: u32) -> Message {
    let (mut p, code) = (p.clone(), format!("process {n}"));
    if !p.qr.is_empty() {
        p.qr += &n.to_string();
    }
    control::reply(Header { code, ..Default::default() }, serde_json::to_vec(&p).unwrap())
}

/// A service that begins a process in the first of `says` and goes to the next
/// one at each answer of the person, and at each question but while the person is
/// asked.
fn service(name: &str, group: &'static str, says: Vec<Process>) -> (Global, Asked) {
    let asked = Asked::default();
    let (seen, says, begun) = (asked.clone(), Mutex::new(VecDeque::from(says)), Mutex::new(0));
    let g = fake_service(name, move |m| {
        let h = &m.header;
        if h.op == "status" {
            let asks = serde_json::json!({ "kind": "asks_to_join", "args": { "request": "r1" } });
            let notices = if group == "asked" { vec![asks] } else { Vec::new() };
            let s = Status { group: group.into(), notices, ..Default::default() };
            return vec![control::reply(Header { status: Some(s), ..Default::default() }, Vec::new())];
        }
        let typed = String::from_utf8(m.payload.clone()).unwrap();
        if h.name != "next" {
            let name = if h.op == "pair" { &h.code } else { &h.name };
            seen.lock().unwrap().push((h.op.clone(), name.clone(), h.seq, typed.clone()));
        }
        let mut says = says.lock().unwrap();
        if h.name == "close" {
            return vec![control::reply(Header::default(), Vec::new())];
        }
        if h.op != op::PROCESS {
            *begun.lock().unwrap() += 1;
        }
        let n = *begun.lock().unwrap();
        // The question stands until the person answers.
        let asks = says.front().is_some_and(|p| p.state == "confirm");
        if (h.op == op::PROCESS) && !(h.name == "next" && asks) {
            says.pop_front();
        }
        vec![says.front().map_or_else(|| control::failure(&Error::msg("it failed")), |p| answer(p, n))]
    });
    (g, asked)
}

/// Runs cbb pair with the lines `typed`, and answers what it showed.
fn run(g: &Global, in_group: bool, first: &str, typed: &[&str]) -> (Result<bool>, String) {
    let (tx, rx): (Sender<_>, _) = channel();
    for line in typed {
        tx.send(Zeroizing::new((*line).to_owned())).unwrap();
    }
    drop(tx);
    let mut out = Vec::new();
    let ends = Pairing { g, typed: rx, out: &mut out, in_group, shown: String::new() }.run(first, "");
    (ends, String::from_utf8(out).unwrap())
}

fn take(asked: &Asked) -> Vec<(String, String, u64, String)> {
    std::mem::take(&mut *asked.lock().unwrap())
}

fn did(op: &str, name: &str, seq: u64, typed: &str) -> (String, String, u64, String) {
    (op.into(), name.into(), seq, typed.into())
}

/// A device in no group shows its code and digits, other digits when the
/// person asks for them, and says when it is in.
#[test]
fn a_new_device_shows_its_digits_until_it_is_in() {
    let shows = |version, digits: &str| Process {
        qr: "cbb://joiner?x".into(),
        digits: digits.into(),
        ..state(version, "show")
    };
    let over = Process { error: "the digits are over".into(), ..shows(3, "55667788") };
    let says = vec![shows(1, "12344321"), shows(2, "55667788"), over, state(4, "asked"), state(5, "done")];
    let (g, asked) = service("pair-new", "", says);
    let (ends, out) = run(&g, false, "", &[""]);
    assert!(ends.unwrap());
    for shown in ["cbb://joiner?x", "1234 4321", "5566 7788", "the digits are over", "Confirm it there", "in the group"]
    {
        assert!(out.contains(shown), "{shown}: {out}");
    }
    for once in ["cbb://joiner?x", "5566 7788"] {
        assert_eq!(out.matches(once).count(), 1, "{once}: {out}");
    }
    let want = [did("join", "", 0, ""), did("process", "digits", 1, ""), did("process", "close", 0, "")];
    assert_eq!(take(&asked), want);
    std::fs::remove_dir_all(&g.state).unwrap();
}

/// The main device lets a device in by the digits the person types, once
/// the person said yes to its name; what was typed before that question does
/// not answer it.
#[test]
fn the_main_device_asks_before_it_lets_a_device_in() {
    let named = |version, s: &str| Process { name: "Laptop".into(), ..state(version, s) };
    let asks = || Process { kind: "phone".into(), store: "file".into(), ..named(2, "confirm") };
    let says = || vec![state(1, "connecting"), asks(), named(3, "connecting"), named(4, "done")];
    let (g, asked) = service("pair-host", "home", says());
    let (tx, rx) = channel();
    let (mut shown, out) = std::io::pipe().unwrap();
    let ends = std::thread::scope(|s| {
        let g = &g;
        let runs =
            s.spawn(move || Pairing { g, typed: rx, out, in_group: true, shown: String::new() }.run("5566 7788", ""));
        let mut seen = Vec::new();
        let mut byte = [0; 1];
        while !seen.ends_with(b"[y/N]") {
            std::io::Read::read_exact(&mut shown, &mut byte).unwrap();
            seen.push(byte[0]);
        }
        let seen = String::from_utf8(seen).unwrap();
        assert!(seen.contains("The device says: Phone · Keys in a file\nAdd Laptop to the group?"), "{seen}");
        for line in ["what", "yes"] {
            tx.send(Zeroizing::new(line.to_owned())).unwrap();
        }
        runs.join().unwrap()
    });
    assert!(ends.unwrap());
    let want = [did("pair", "", 0, "5566 7788"), did("process", "yes", 2, ""), did("process", "close", 0, "")];
    assert_eq!(take(&asked), want);
    std::fs::remove_dir_all(&g.state).unwrap();

    let (g, asked) = service("pair-host-early", "home", says());
    let (ends, _) = run(&g, true, "5566 7788", &[]);
    assert!(ends.unwrap_err().message().contains("no answer"), "nobody is there to answer");
    assert_eq!(take(&asked).pop(), Some(did("process", "close", 0, "")));
    std::fs::remove_dir_all(&g.state).unwrap();
}

/// A device that says nothing is not shown as one with its keys in hardware.
#[test]
fn a_silent_device_is_shown_as_unknown() {
    assert_eq!(says(&Process::default()), "The device says: Kind unknown · Key location unknown");
    let p = Process { kind: "computer".into(), store: "hardware".into(), ..Default::default() };
    assert_eq!(says(&p), "The device says: Computer · Keys in hardware");
}

/// Beside its own code the main device takes digits; ones that no device
/// shows are said, and others are asked for.
#[test]
fn the_main_device_takes_digits_beside_its_code() {
    let code = Process { qr: "cbb://pair?x".into(), ..state(1, "show") };
    let wrong = Process { error: "these are not the digits of a new device".into(), ..state(2, "failed") };
    let (g, asked) = service("pair-both", "home", vec![code, wrong]);
    let (ends, out) = run(&g, true, "", &["", "1"]);
    assert_eq!(ends.unwrap_err().message(), "it failed");
    assert!(out.contains("not the digits of a new device"), "{out}");
    assert_eq!(out.matches("Scan this code").count(), 1, "{out}");
    assert!(out.ends_with("press Enter: "), "{out}");
    let want = [did("pair", "", 0, ""), did("process", "typed", 0, "1"), did("process", "close", 0, "")];
    assert_eq!(take(&asked), want);
    std::fs::remove_dir_all(&g.state).unwrap();
}

/// An admin has no code to show: it asks for the one of the new device, and says
/// how far the main device is with it.
#[test]
fn an_admin_takes_the_digits_to_the_main_device() {
    let at = |version, s: &str, name: &str| Process { main: "Mac".into(), name: name.into(), ..state(version, s) };
    let wrong = Process { error: "these are not the digits".into(), ..state(3, "failed") };
    let says = vec![
        state(1, "code"),
        at(2, "waits", ""),
        wrong,
        at(4, "looks", ""),
        at(5, "asks", "Pixel"),
        at(6, "done", "Pixel"),
    ];
    let (g, asked) = service("pair-admin", "home", says);
    let (ends, out) = run(&g, true, "", &["5566 7788"]);
    assert!(ends.unwrap(), "{out}");
    let shown = [
        "Type the digits that the new device shows",
        "Open CBB on Mac.",
        "these are not the digits",
        "Mac is looking for the new device…",
        "Confirm Pixel on Mac.",
        "Pixel is in the group.",
    ];
    for line in shown {
        assert!(out.contains(line), "{line}: {out}");
    }
    assert!(!out.contains("cbb://"), "{out}");
    let want = [did("pair", "", 0, ""), did("process", "typed", 0, "5566 7788"), did("process", "close", 0, "")];
    assert_eq!(take(&asked), want);
    std::fs::remove_dir_all(&g.state).unwrap();
}

/// A device whose code an admin brought waits at the main one for the answer:
/// that question comes first, and says who brought the code.
#[test]
fn the_main_device_answers_the_request_of_an_admin_first() {
    let asks = Process { name: "Pixel".into(), by: "Office PC".into(), ..state(1, "confirm") };
    let says = || vec![asks.clone(), Process { name: "Pixel".into(), ..state(2, "done") }];
    let (g, asked) = service("pair-request", "asked", says());
    let (ends, out) = run(&g, true, "", &[]);
    assert!(ends.is_err() && out.contains("Forwarded by Office PC\nThe device says:"), "{out}");
    assert!(out.ends_with("Add Pixel to the group? [y/N] ") && !out.contains("After your yes"), "{out}");
    std::fs::remove_dir_all(&g.state).unwrap();

    // The yes is good for the next devices of that admin too.
    let alone = vec![Process { then_alone: true, ..asks.clone() }, state(2, "done")];
    let (g, _) = service("pair-request-alone", "asked", alone);
    let (_, out) = run(&g, true, "", &[]);
    assert!(out.contains("After your yes, the devices that Office PC adds next come in without"), "{out}");
    std::fs::remove_dir_all(&g.state).unwrap();

    let file = |g: &Global| {
        let file = g.state.join("window");
        std::fs::write(&file, b"").unwrap();
        file.to_str().unwrap().to_owned()
    };
    take(&asked);
    let (g, asked) = service("pair-request-app", "asked", says());
    // A window cannot say who brought it, so it is not asked there.
    pair(&g, &["-app".to_owned(), file(&g)]).unwrap();
    assert_eq!(take(&asked), [did("pair", "", 0, "")]);
    std::fs::remove_dir_all(&g.state).unwrap();
}

/// A window gets the code of the process.
#[test]
fn a_window_follows_the_process_by_its_code() {
    let (g, asked) = service("pair-app", "", vec![state(1, "show")]);
    let file = g.state.join("window");
    std::fs::write(&file, b"").unwrap();
    let args = |v: &[&str]| v.iter().map(ToString::to_string).collect::<Vec<_>>();
    pair(&g, &args(&["-app", file.to_str().unwrap()])).unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), b"process 1");
    assert_eq!(take(&asked), [did("join", "", 0, "")]);
    assert!(pair(&g, &args(&["-app", g.state.to_str().unwrap()])).is_err());
    assert!(take(&asked).is_empty());
    std::fs::remove_dir_all(&g.state).unwrap();
}

/// Another program takes the place of this one, and the code of the main
/// device is of no use in a network that the group does not know.
#[test]
fn the_person_hears_why_the_code_is_of_no_use() {
    let code = Process { qr: "cbb://pair?x".into(), strange: vec!["eth1".into(), "wlan0".into()], ..state(1, "show") };
    let (g, asked) = service("pair-replaced", "home", vec![code, state(2, "closed")]);
    let (ends, out) = run(&g, true, "", &[]);
    assert_eq!(ends.unwrap_err().message(), "another program began to add a device, or to join a group");
    assert_eq!(out.matches("none of the group's (eth1, wlan0)").count(), 1, "{out}");
    assert!(out.contains("sudo cbb network"), "{out}");
    assert_eq!(take(&asked).len(), 2);
    std::fs::remove_dir_all(&g.state).unwrap();
}
