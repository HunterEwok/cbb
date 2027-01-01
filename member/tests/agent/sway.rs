// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The agent in a session of a real compositor, a headless sway, with real
//! programs: wl-copy, wl-paste and the terminal foot.

use std::os::unix::fs::PermissionsExt as _;
use std::process::{Command, Stdio};
use std::time::Duration;

use serde_json::json;

use crate::session::{Server, Session, until};

/// Starts sway for the session; None where it is not installed, which CI
/// does not take.
fn start(s: &mut Session) -> Option<Server> {
    let there = |p: &str| Command::new(p).arg("--version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok();
    if let Some(p) = ["sway", "wl-copy", "foot"].iter().find(|p| !there(p)) {
        assert!(std::env::var_os("CI").is_none(), "{p} is not installed");
        eprintln!("not tested: {p} is not installed");
        return None;
    }
    s.set("WLR_BACKENDS", "headless");
    s.set("WLR_LIBINPUT_NO_DEVICES", "1");
    s.set("WLR_RENDERER", "pixman");
    let conf = s.dir.join("sway.conf");
    // It says its display once it runs.
    std::fs::write(&conf, "xwayland disable\nexec echo $WAYLAND_DISPLAY >&3\n").unwrap();
    let mut sway = s.command("sh");
    // sway refuses to run as root without a word; its programs' own output
    // goes to no one.
    sway.args(["-c", "exec sway --unsupported-gpu -c \"$0\" 3>&1 >/dev/null 2>\"$0.log\""]).arg(&conf);
    let (server, display) = Server::start(&mut sway);
    s.set("WAYLAND_DISPLAY", &display);
    Some(server)
}

/// Copies both ways between the agent and real programs.
#[test]
fn copies_both_ways() {
    let mut s = Session::new();
    let Some(_sway) = start(&mut s) else { return };
    let a = s.agent();
    a.says("cbb: linked the clipboard through Wayland data-control\n");
    let mut w = s.service.watch(0);
    assert_eq!(w.first.s("inject"), "desktop");
    let text = "from wl-copy \u{e9} \u{20ac}";
    s.run("wl-copy", &[], text.as_bytes());
    assert_eq!(w.expect("copied").payload, text.as_bytes());
    let text = "0123456789abcdef".repeat((1 << 20) / 16);
    w.send(&json!({"op": "write", "seq": 1}), text.as_bytes());
    until("the text on both selections", || {
        let paste = |args: &[&str]| s.try_run("wl-paste", args, b"").1 == text.as_bytes();
        (paste(&["-n"]) && paste(&["-n", "-p"])).then_some(())
    });
    s.run("wl-copy", &["-t", "image/png"], b"\x89PNG");
    assert_eq!(s.service.next("copied_media").take()[0].1, b"\x89PNG");
    w.send(&json!({"op": "write", "seq": 2, "kind": "secret", "ttl_ms": 1000}), b"hunter2");
    until("the secret with its hint", || {
        let types = String::from_utf8(s.try_run("wl-paste", &["-l"], b"").1).unwrap();
        types.contains("x-kde-passwordManagerHint").then_some(())
    });
    until("the secret gone", || (!s.try_run("wl-paste", &["-l"], b"").0.success()).then_some(()));
}

/// Pastes and types into a real terminal.
#[test]
fn pastes_into_a_terminal() {
    let mut s = Session::new();
    let Some(_sway) = start(&mut s) else { return };
    s.consent(true, false);
    let _a = s.agent();
    let mut w = s.service.watch(0);
    let out = s.dir.join("out");
    let script = s.dir.join("bin/field");
    std::fs::write(&script, format!("#!/bin/sh\nstty -echo\nexec cat >'{}'\n", out.display())).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let mut foot = s.command("foot").arg(&script).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let got = || std::fs::read_to_string(&out).unwrap_or_default();
    // The window takes the focus when the compositor gets to it.
    let before = until("the terminal has the focus", || {
        w.inject(json!({"seq": 1, "method": "type", "enter": true}), "focus");
        std::thread::sleep(Duration::from_millis(100));
        got().ends_with("focus\n").then(got)
    });
    let paste = "pasted \u{e9} \u{3b1}\u{3b2}\u{20ac}";
    let typed: String = (0..300).map(|i| char::from_u32(0x4e00 + i).unwrap()).collect();
    for (seq, method, text) in [(2, "paste", paste), (3, "type", "Typed: ~|\\{}"), (4, "type", &typed)] {
        let m = w.inject(json!({"seq": seq, "method": method, "enter": true}), text);
        assert_eq!(m.h, json!({"op": "injected", "seq": seq}));
    }
    let want = format!("{paste}\nTyped: ~|\\{{}}\n{typed}\n");
    until("the texts in the terminal", || (got().len() >= before.len() + want.len()).then_some(()));
    assert_eq!(&got()[before.len()..], want);
    let _ = foot.kill();
    let _ = foot.wait();
}
