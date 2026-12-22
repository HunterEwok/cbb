// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb-helper failing under a real service (docs/design.md, "The service
//! and its helper"): a helper that crashes, hangs, never says hello or
//! writes what is not a message. The service keeps answering, within the
//! helper's time limits, and starts a helper that stopped again.

#![cfg(unix)]

mod common;

use std::io::Write as _;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use common::*;
use serde_json::{Value, json};

/// The environment variable that turns this test program into the fake
/// helper, and says how it misbehaves; the service passes every CBB_
/// variable to its helper.
const MODE: &str = "CBB_FAKE_HELPER_MODE";

/// This test program plays cbb-helper when MODE is set; it answers on
/// descriptor 3, which the script makes its standard output, as the test
/// harness writes its own lines to standard output.
///
/// - `crash`: exits at once.
/// - `silent`: reads its requests and never answers, hello included.
/// - `garbage`: writes a line that is not a message.
/// - `hang`: says hello, then never answers.
/// - `die-on-call`: says hello, then exits at its first request.
/// - `serve`: says hello and answers the keyboard's status; anything else
///   it refuses.
#[test]
fn fake_helper() {
    use std::os::fd::FromRawFd;
    let Ok(mode) = std::env::var(MODE) else { return };
    // SAFETY: the script opens descriptor 3 for this process alone.
    let mut out = unsafe { std::fs::File::from_raw_fd(3) };
    let mut r = std::io::BufReader::new(std::io::stdin());
    match mode.as_str() {
        "crash" => std::process::exit(3),
        "garbage" => {
            out.write_all(b"this is not a message\n").unwrap();
            std::thread::sleep(Duration::from_secs(60));
            std::process::exit(0);
        }
        _ => {}
    }
    let write = |out: &mut std::fs::File, h: Value, payload: &[u8]| {
        let mut h = h;
        h["op"] = json!("reply");
        h["done"] = json!(true);
        h["len"] = json!(payload.len());
        let mut buf = serde_json::to_vec(&h).unwrap();
        buf.push(b'\n');
        buf.extend_from_slice(payload);
        out.write_all(&buf).unwrap();
    };
    while let Some(m) = read_any(&mut r) {
        let seq = m.h["seq"].clone();
        let op = m.h["op"].as_str().unwrap_or("").to_string();
        match (mode.as_str(), op.as_str()) {
            ("silent", _) => continue,
            (_, "hello") => {
                write(&mut out, json!({"seq": seq}), br#"{"version":"cbb fake","ops":["hello"]}"#);
            }
            ("hang", _) => continue,
            ("die-on-call", _) => std::process::exit(4),
            ("serve", "peripheral-status") => write(&mut out, json!({"seq": seq}), br#"{"keyboard":{"layout":"de"}}"#),
            ("serve", _) => write(
                &mut out,
                json!({"seq": seq, "error": "no such thing here", "detail": "no such thing here: a test's helper"}),
                b"",
            ),
            _ => continue,
        }
    }
    std::process::exit(0);
}

/// Reads one message from any reader, as common::read does for sockets.
fn read_any(r: &mut impl std::io::BufRead) -> Option<Msg> {
    let mut line = Vec::new();
    if r.read_until(b'\n', &mut line).ok()? == 0 {
        return None;
    }
    let h: Value = serde_json::from_slice(&line).ok()?;
    let mut payload = vec![0; h["len"].as_u64().unwrap_or(0) as usize];
    r.read_exact(&mut payload).ok()?;
    Some(Msg { h, payload })
}

/// The script that starts fake_helper, in a folder only this user writes,
/// which the service checks before it starts a helper.
fn script() -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    static SCRIPT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    SCRIPT
        .get_or_init(|| {
            let dir = std::env::temp_dir().join(format!("cbbh-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
            let script = dir.join("cbb-helper");
            let exe = std::env::current_exe().unwrap();
            let tmp = dir.join("cbb-helper.tmp");
            std::fs::write(
                &tmp,
                format!(
                    "#!/bin/sh\nexec '{}' --exact fake_helper --nocapture --quiet --test-threads=1 3>&1 >/dev/null\n",
                    exe.display()
                ),
            )
            .unwrap();
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755)).unwrap();
            // Renamed into place, so no other test forks while it is open
            // for writing (ETXTBSY).
            std::fs::rename(&tmp, &script).unwrap();
            script
        })
        .clone()
}

/// A member whose helper misbehaves as mode says.
fn with_helper(mode: &str) -> Svc {
    let s = script();
    let helper = s.to_str().unwrap();
    Svc::start("desk", &[], &[("CBB_HELPER", helper), (MODE, mode)])
}

fn timed<T>(f: impl FnOnce() -> T) -> (T, Duration) {
    let t = Instant::now();
    let v = f();
    (v, t.elapsed())
}

/// A helper that crashes, never says hello, or writes garbage: the
/// operations that need it fail with a reason instead of waiting, and the
/// service runs on.
#[test]
fn a_helper_that_never_starts() {
    for mode in ["crash", "garbage", "silent"] {
        let svc = with_helper(mode);
        // The service itself starts the helper once; the request below
        // starts it again.
        wait_for("the first start fails", || svc.log().contains("cbb-helper stopped").then_some(()), || svc.log());
        let (e, took) = timed(|| svc.err(true, json!({"op": "keyboard", "name": "status"})));
        assert!(e.contains("cbb-helper"), "{mode}: {e}");
        assert!(took < Duration::from_secs(15), "{mode}: keyboard took {took:?}");
        assert_eq!(svc.status()["version"], "dev");
    }
}

/// A helper that says hello and then never answers: the status still comes
/// within its limit for the keyboard's status.
#[test]
fn a_helper_that_hangs() {
    let svc = with_helper("hang");
    write(&svc.state().join("keyboard"), "{}");
    let (st, took) = timed(|| svc.status());
    assert!(st["keyboard"].is_null(), "{st}");
    assert!(took < Duration::from_secs(12), "status took {took:?}");
}

/// A helper that dies at a request: that request fails at once, and the
/// next one after a moment finds it started again.
#[test]
fn a_helper_that_dies_is_started_again() {
    let svc = with_helper("die-on-call");
    let (e, took) = timed(|| svc.err(true, json!({"op": "keyboard", "name": "status"})));
    assert!(e.contains("cbb-helper") && e.contains("stopped"), "{e}");
    assert!(took < Duration::from_secs(12), "took {took:?}");
    std::thread::sleep(Duration::from_secs(3));
    let e = svc.err(true, json!({"op": "remote", "name": "status"}));
    assert!(e.contains("stopped"), "{e}");
    let log = svc.log();
    assert!(log.matches("cbb-helper runs").count() >= 2, "{log}");
    assert!(log.contains("cbb-helper stopped"), "{log}");
}

/// A helper that serves: the keyboard's status is its answer, and what it
/// refuses says its reason.
#[test]
fn a_helper_that_serves() {
    let svc = with_helper("serve");
    write(&svc.state().join("keyboard"), "{}");
    assert_eq!(svc.status()["keyboard"]["layout"], "de");
    let e = svc.err(true, json!({"op": "remote", "name": "code", "value": "1234"}));
    assert!(e.contains("no such thing here"), "{e}");
    assert_eq!(svc.status()["keyboard"]["layout"], "de");
}
