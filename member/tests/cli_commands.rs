// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The command line against a fake service: each case runs `cbb` with its
//! arguments and standard input, the fake answers every request on the
//! control and the admin socket with the case's header, and the case checks
//! what was sent, what was printed and the exit code (2 for a usage error).

#![cfg(unix)]

#[path = "common/bin.rs"]
mod bin;

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};

/// A request the fake service took: its header and payload.
#[derive(Debug, Clone)]
struct Sent {
    h: Value,
    payload: Vec<u8>,
}

impl Sent {
    fn op(&self) -> &str {
        self.h["op"].as_str().unwrap_or("")
    }
    fn s(&self, k: &str) -> &str {
        self.h[k].as_str().unwrap_or("")
    }
    fn b(&self, k: &str) -> bool {
        self.h[k].as_bool().unwrap_or(false)
    }
    fn i(&self, k: &str) -> i64 {
        self.h[k].as_i64().unwrap_or(0)
    }
    fn list(&self, k: &str) -> Vec<String> {
        self.h[k]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default()
    }
}

type Check = fn(&Sent) -> bool;

struct Case {
    name: &'static str,
    args: &'static [&'static str],
    stdin: &'static str,
    /// The service's answer to every request; op and done are set.
    answer: Value,
    payload: &'static [u8],
    /// The op the command must send and a check of that request; None
    /// when the command must send nothing.
    sent: Option<(&'static str, Option<Check>)>,
    code: i32,
    stdout: &'static str,
    stderr: &'static str,
}

impl Default for Case {
    fn default() -> Case {
        Case {
            name: "",
            args: &[],
            stdin: "",
            answer: json!({}),
            payload: b"",
            sent: None,
            code: 0,
            stdout: "",
            stderr: "",
        }
    }
}

/// The fake service's answers to one request, each a header (op is set to
/// reply) and a payload.
type Answers = Vec<(Value, Vec<u8>)>;
type Handler = Arc<dyn Fn(&Sent) -> Answers + Send + Sync>;

/// A request's envelope, {"op", "args", "len", "seq"}, as one flat object,
/// so that the checks read its fields by name.
fn flatten(v: Value) -> Value {
    let mut flat = v["args"].as_object().cloned().unwrap_or_default();
    for k in ["op", "len", "seq"] {
        if let Some(x) = v.get(k) {
            flat.insert(k.into(), x.clone());
        }
    }
    Value::Object(flat)
}

/// A flat answer put in its envelope: error, detail, done, len and seq
/// beside, the rest in ok unless it failed; one marked pushed goes as a
/// message of the service's own.
fn answer_envelope(a: Value) -> Value {
    let mut fields = a.as_object().cloned().unwrap_or_default();
    // A message the service sends on its own (an inject to a watcher) has
    // the shape of a request: its op, its args, and len and seq beside.
    if fields.remove("pushed").is_some() {
        let mut out = serde_json::Map::new();
        for k in ["op", "len", "seq"] {
            if let Some(x) = fields.remove(k) {
                out.insert(k.into(), x);
            }
        }
        out.insert("args".into(), Value::Object(fields));
        return Value::Object(out);
    }
    fields.remove("op");
    let mut out = serde_json::Map::new();
    for k in ["error", "detail", "details", "why", "done", "len", "seq"] {
        if let Some(x) = fields.remove(k) {
            out.insert(k.into(), x);
        }
    }
    if !out.contains_key("error") {
        out.insert("ok".into(), Value::Object(fields));
    }
    Value::Object(out)
}

/// Serves one socket: every request on every connection gets handle's
/// answers.
fn serve(l: UnixListener, handle: Handler, got: Arc<Mutex<Vec<Sent>>>) {
    std::thread::spawn(move || {
        for conn in l.incoming() {
            let Ok(conn) = conn else { return };
            let (handle, got) = (handle.clone(), got.clone());
            std::thread::spawn(move || {
                let mut w = conn.try_clone().unwrap();
                let mut r = BufReader::new(conn);
                loop {
                    let mut line = Vec::new();
                    if r.read_until(b'\n', &mut line).unwrap_or(0) == 0 {
                        return;
                    }
                    let Ok(h) = serde_json::from_slice::<Value>(&line).map(flatten) else { return };
                    let mut body = vec![0u8; h["len"].as_u64().unwrap_or(0) as usize];
                    if r.read_exact(&mut body).is_err() {
                        return;
                    }
                    let sent = Sent { h, payload: body };
                    got.lock().unwrap().push(sent.clone());
                    for (mut a, payload) in handle(&sent) {
                        if !payload.is_empty() {
                            a["len"] = json!(payload.len());
                        }
                        let mut out = serde_json::to_vec(&answer_envelope(a)).unwrap();
                        out.push(b'\n');
                        out.extend_from_slice(&payload);
                        if w.write_all(&out).is_err() {
                            return;
                        }
                    }
                }
            });
        }
    });
}

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
    sent: Vec<Sent>,
}

/// Answers every request with answer, done.
fn always(answer: Value, payload: &[u8]) -> Handler {
    let payload = payload.to_vec();
    Arc::new(move |_: &Sent| {
        let mut a = answer.clone();
        a["done"] = json!(true);
        vec![(a, payload.clone())]
    })
}

/// Runs cbb with args against a fake service in dir that answers every
/// request with answer.
fn run_in(dir: &Path, args: &[&str], stdin: &str, answer: Value, payload: &[u8]) -> Run {
    run_with(dir, args, stdin, always(answer, payload), &[])
}

/// Runs cbb with args and env against a fake service in dir.
fn run_with(dir: &Path, args: &[&str], stdin: &str, handle: Handler, env: &[(&str, &str)]) -> Run {
    run_on(dir, args, stdin, handle, env, false)
}

/// Runs cbb as run_with does with a terminal for its standard input, as a
/// person at a terminal runs it: stdin is typed into the terminal.
fn run_tty(dir: &Path, args: &[&str], stdin: &str, handle: Handler) -> Run {
    run_on(dir, args, stdin, handle, &[], true)
}

/// A new terminal: the side that types and the side a program reads.
fn terminal() -> (std::fs::File, std::fs::File) {
    use std::os::fd::FromRawFd;
    let (mut typing, mut reading) = (0, 0);
    // SAFETY: openpty writes the two descriptors it opens; the names and
    // settings may be null.
    let rc = unsafe {
        libc::openpty(&mut typing, &mut reading, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())
    };
    assert_eq!(rc, 0, "openpty: {}", std::io::Error::last_os_error());
    // SAFETY: both descriptors are new and owned by nothing else.
    unsafe { (std::fs::File::from_raw_fd(typing), std::fs::File::from_raw_fd(reading)) }
}

fn run_on(dir: &Path, args: &[&str], stdin: &str, handle: Handler, env: &[(&str, &str)], tty: bool) -> Run {
    let sock = dir.join("control.sock");
    let admin = dir.join("admin.sock");
    let _ = std::fs::remove_file(&sock);
    let _ = std::fs::remove_file(&admin);
    let got = Arc::new(Mutex::new(Vec::new()));
    serve(UnixListener::bind(&sock).unwrap(), handle.clone(), got.clone());
    serve(UnixListener::bind(&admin).unwrap(), handle, got.clone());
    let mut cmd = Command::new(bin::cbb());
    // The tests read cbb's English texts, whatever the language here.
    cmd.env("CBB_LANG", "en");
    cmd.args(args)
        .current_dir(dir)
        .env("CBB_SOCKET", &sock)
        .env("CBB_STATE", dir.join("state"))
        .env("LANG", "C")
        .env("LC_ALL", "C")
        .env_remove("LANGUAGE")
        .env_remove("CBB_DEBUG")
        .env("HOME", dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in env {
        cmd.env(k, v);
    }
    let typing = tty.then(|| {
        let (typing, reading) = terminal();
        cmd.stdin(Stdio::from(reading));
        typing
    });
    let mut child = cmd.spawn().unwrap();
    // The command's own copy of the terminal goes with it.
    drop(cmd);
    let input = stdin.as_bytes().to_vec();
    match &typing {
        Some(t) => {
            let mut t = t.try_clone().unwrap();
            std::thread::spawn(move || t.write_all(&input));
        }
        None => {
            let mut pipe = child.stdin.take().unwrap();
            std::thread::spawn(move || pipe.write_all(&input));
        }
    }
    // A command that hangs fails its case rather than the whole run.
    let pid = child.id();
    let watchdog = std::thread::spawn(move || {
        for _ in 0..300 {
            std::thread::sleep(Duration::from_millis(100));
            if !Path::new(&format!("/proc/{pid}")).exists() {
                return;
            }
        }
        let _ = Command::new("kill").arg(pid.to_string()).status();
    });
    let out = child.wait_with_output().unwrap();
    drop((watchdog, typing));
    std::thread::sleep(Duration::from_millis(20));
    let sent = got.lock().unwrap().clone();
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        sent,
    }
}

fn tempdir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("cbb-cli-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Runs each case and reports every one that fails.
fn run_cases(group: &str, cases: Vec<Case>) {
    let dir = tempdir(group);
    let mut failed = Vec::new();
    for c in cases {
        let r = run_in(&dir, c.args, c.stdin, c.answer.clone(), c.payload);
        let mut why = Vec::new();
        if r.code != c.code {
            why.push(format!("exit code {}, want {}", r.code, c.code));
        }
        if !r.stdout.contains(c.stdout) {
            why.push(format!("stdout lacks {:?}", c.stdout));
        }
        if !r.stderr.contains(c.stderr) {
            why.push(format!("stderr lacks {:?}", c.stderr));
        }
        // Reading the status to learn whether the device is in a group,
        // or the devices to learn where its keys are before asking for
        // consent, is no request of the command's own.
        let own: Vec<&Sent> = r
            .sent
            .iter()
            .filter(|s| c.sent.is_some_and(|(op, _)| s.op() == op) || !matches!(s.op(), "status" | "devices"))
            .collect();
        match c.sent {
            None if !own.is_empty() => why.push(format!("sent {:?}, want no request", own[0].h)),
            None => {}
            Some((op, check)) => match own.iter().find(|s| s.op() == op) {
                None => why.push(format!("sent no {op}: {:?}", r.sent.iter().map(|s| &s.h).collect::<Vec<_>>())),
                Some(s) if check.is_some_and(|f| !f(s)) => why.push(format!("sent {:?}, want other fields", s.h)),
                Some(_) => {}
            },
        }
        if !why.is_empty() {
            failed.push(format!(
                "{}: cbb {}: {}\n  stdout {:?}\n  stderr {:?}",
                c.name,
                c.args.join(" "),
                why.join("; "),
                r.stdout,
                r.stderr
            ));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// A request's payload as text.
fn text(s: &Sent) -> String {
    String::from_utf8_lossy(&s.payload).into_owned()
}

/// A status as the service sends it: the fields it always has, then st's.
fn status(st: Value) -> Value {
    let mut full = json!({"device": "d1", "role": "full", "version": "0.6.0", "port": 0});
    for (k, v) in st.as_object().unwrap() {
        full[k] = v.clone();
    }
    json!({ "status": full })
}

fn in_group(mut st: Value) -> Value {
    st["os"] = json!("linux");
    st["group"] = json!("g1");
    status(st)
}

fn err(e: &str) -> Value {
    json!({ "error": e })
}

#[test]
fn device_commands() {
    let refused = err("only the group's root makes admins");
    run_cases(
        "device",
        vec![
            Case {
                name: "remove",
                args: &["remove", "laptop"],
                answer: json!({"name": "laptop"}),
                sent: Some(("remove", Some(|s| s.s("device") == "laptop"))),
                stdout: "Removed laptop from the group",
                ..Case::default()
            },
            Case {
                name: "remove refused",
                args: &["remove", "laptop"],
                answer: err("no device laptop in the group"),
                sent: Some(("remove", None)),
                code: 1,
                stderr: "no device laptop in the group",
                ..Case::default()
            },
            Case {
                name: "rename",
                args: &["rename", "laptop", " work "],
                answer: json!({"name": "laptop"}),
                sent: Some(("rename", Some(|s| s.s("device") == "laptop" && s.s("name") == " work "))),
                stdout: "Renamed laptop to work.",
                ..Case::default()
            },
            Case {
                name: "rename without a new name",
                args: &["rename", "laptop"],
                code: 2,
                stderr: "usage: cbb rename",
                ..Case::default()
            },
            Case {
                name: "takeover delay",
                args: &["takeover", "-delay", "24h"],
                answer: err("the group's root changes only with its recovery key (cbb recovery)"),
                sent: Some(("takeover_delay", Some(|s| s.s("value") == "24h"))),
                code: 1,
                stderr: "only with its recovery key (cbb recovery)",
                ..Case::default()
            },
            Case {
                name: "takeover delay without a duration",
                args: &["takeover", "-delay"],
                code: 2,
                stderr: "usage: cbb takeover -delay",
                ..Case::default()
            },
            Case {
                name: "key level",
                args: &["keys", "proven"],
                answer: json!({}),
                sent: Some(("key_level", Some(|s| s.s("value") == "proven"))),
                stdout: "Attestation required",
                ..Case::default()
            },
            Case {
                name: "key level shown",
                args: &["keys"],
                answer: status(json!({"group": "g", "key_level": "hardware"})),
                sent: Some(("status", None)),
                stdout: "Admins keep their keys in hardware",
                ..Case::default()
            },
            Case {
                name: "key level files is gone",
                args: &["keys", "files"],
                code: 2,
                stderr: "usage: cbb keys",
                ..Case::default()
            },
            Case {
                name: "key level with two",
                args: &["keys", "proven", "hardware"],
                code: 2,
                stderr: "usage: cbb keys",
                ..Case::default()
            },
            Case {
                name: "ttl",
                args: &["ttl", "90s", "-"],
                answer: status(json!({"group": "g", "ttl_ms": 90_000, "secret_ttl_ms": 60_000})),
                sent: Some(("ttl", Some(|s| s.s("value") == "90s -"))),
                stdout: "A copy lives 1m30s in the group and a secret 1m",
                ..Case::default()
            },
            Case {
                name: "ttl shown",
                args: &["ttl"],
                answer: status(json!({"group": "g", "ttl_ms": 3_600_000, "secret_ttl_ms": 5_000})),
                sent: Some(("status", None)),
                stdout: "A copy lives 1h in the group and a secret 5s",
                ..Case::default()
            },
            Case {
                name: "ttl not a duration",
                args: &["ttl", "soon"],
                code: 2,
                stderr: "usage: cbb ttl",
                ..Case::default()
            },
            Case {
                name: "ttl of a secret past a minute",
                args: &["ttl", "5m", "2m"],
                code: 2,
                stderr: "a secret lives from 5s to 1m",
                ..Case::default()
            },
            Case {
                name: "hubs",
                args: &["global", "hubs", "deck", "pi"],
                sent: Some(("hubs", Some(|s| s.list("hubs") == ["deck", "pi"]))),
                stdout: "deck, pi, in this order",
                ..Case::default()
            },
            Case {
                name: "hubs without a device",
                args: &["global", "hubs"],
                code: 2,
                stderr: "usage: cbb global hubs",
                ..Case::default()
            },
            Case {
                name: "freeze",
                args: &["freeze", "desk"],
                answer: json!({"name": "desk"}),
                sent: Some(("freeze", Some(|s| s.s("device") == "desk"))),
                stdout: "Froze desk",
                ..Case::default()
            },
            Case {
                name: "unfreeze",
                args: &["unfreeze", "desk"],
                answer: json!({"name": "desk"}),
                sent: Some(("thaw", None)),
                stdout: "Unfroze desk: it is an admin again.",
                ..Case::default()
            },
            Case {
                name: "resolve",
                args: &["resolve"],
                answer: json!({"name": "desk"}),
                sent: Some(("resolve", None)),
                stdout: "Voided both histories of desk",
                ..Case::default()
            },
            Case {
                name: "resolve with an argument",
                args: &["resolve", "desk"],
                code: 2,
                stderr: "usage: cbb resolve",
                ..Case::default()
            },
            Case {
                name: "admin",
                args: &["admin", "desk"],
                answer: json!({"name": "desk"}),
                sent: Some(("make_admin", Some(|s| s.s("device") == "desk" && !s.b("allow_file_key")))),
                stdout: "desk is an admin now",
                ..Case::default()
            },
            Case {
                name: "admin with a file key is gone",
                args: &["admin", "-allow-file-key", "desk"],
                code: 2,
                stderr: "usage: cbb admin",
                ..Case::default()
            },
            Case {
                name: "admin refused",
                args: &["admin", "desk"],
                answer: refused,
                sent: Some(("make_admin", None)),
                code: 1,
                stderr: "only the group's root",
                ..Case::default()
            },
            Case {
                name: "admin without a device",
                args: &["admin"],
                code: 2,
                stderr: "usage: cbb admin",
                ..Case::default()
            },
            Case { name: "takeover without a device", args: &["takeover"], code: 2, ..Case::default() },
            Case {
                name: "takeover",
                args: &["takeover", "old"],
                answer: err("the group's root changes only with its recovery key (cbb recovery)"),
                sent: Some(("take_over", Some(|s| s.s("device") == "old"))),
                code: 1,
                stderr: "only with its recovery key (cbb recovery)",
                ..Case::default()
            },
            Case {
                name: "handover",
                args: &["handover", "phone"],
                answer: err("the group's root changes only with its recovery key (cbb recovery)"),
                sent: Some(("hand_over", Some(|s| s.s("device") == "phone"))),
                code: 1,
                stderr: "only with its recovery key (cbb recovery)",
                ..Case::default()
            },
        ],
    );
}

#[test]
fn sync_and_network() {
    run_cases(
        "sync",
        vec![
            Case {
                name: "sync",
                args: &["sync"],
                answer: in_group(json!({"mode": "shared"})),
                sent: Some(("status", None)),
                stdout: "Sync is on",
                ..Case::default()
            },
            Case {
                name: "sync in no group",
                args: &["sync"],
                answer: status(json!({"role": "full", "os": "linux"})),
                sent: Some(("status", None)),
                code: 1,
                stderr: "in no group",
                ..Case::default()
            },
            Case {
                name: "sync with no status",
                args: &["sync"],
                sent: Some(("status", None)),
                code: 1,
                stderr: "in no group",
                ..Case::default()
            },
            Case {
                name: "sync off",
                args: &["sync", "off"],
                answer: in_group(json!({"mode": "own"})),
                sent: Some(("sync", Some(|s| s.h["on"] == false && s.s("device").is_empty() && s.i("for_ms") == 0))),
                stdout: "Sync is off until cbb sync on",
                ..Case::default()
            },
            Case {
                name: "sync off for an hour",
                args: &["sync", "-for", "1h", "off"],
                answer: in_group(json!({"mode": "own", "sync_until_ms": 1})),
                sent: Some(("sync", Some(|s| s.h["on"] == false && s.i("for_ms") == 3_600_000))),
                stdout: "Sync is off until",
                ..Case::default()
            },
            Case {
                name: "sync off, then the time",
                args: &["sync", "off", "-for", "15m"],
                answer: in_group(json!({"mode": "own", "sync_until_ms": 1})),
                sent: Some(("sync", Some(|s| s.h["on"] == false && s.i("for_ms") == 900_000))),
                stdout: "Sync is off until",
                ..Case::default()
            },
            Case {
                name: "sync on with a time",
                args: &["sync", "on", "-for", "15m"],
                code: 2,
                stderr: "-for goes with cbb sync off",
                ..Case::default()
            },
            Case {
                name: "sync on",
                args: &["sync", "on"],
                answer: in_group(json!({"mode": "shared"})),
                sent: Some(("sync", Some(|s| s.h["on"] == true))),
                stdout: "Sync is on",
                ..Case::default()
            },
            Case {
                name: "sync elsewhere",
                args: &["sync", "-on", "tv", "off"],
                sent: Some(("sync", Some(|s| s.h["on"] == false && s.s("device") == "tv"))),
                stdout: "Sync is off on tv now.",
                ..Case::default()
            },
            Case {
                name: "sync -on without on or off",
                args: &["sync", "-on", "tv"],
                code: 2,
                stderr: "usage: cbb sync",
                ..Case::default()
            },
            Case {
                name: "sync with a mode",
                args: &["sync", "own"],
                code: 2,
                stderr: "usage: cbb sync",
                ..Case::default()
            },
            Case {
                name: "sync on for a while",
                args: &["sync", "-for", "1h", "on"],
                code: 2,
                stderr: "-for goes with cbb sync off",
                ..Case::default()
            },
            Case {
                name: "sync off elsewhere for a while",
                args: &["sync", "-on", "tv", "-for", "1h", "off"],
                code: 2,
                stderr: "-for goes with cbb sync off",
                ..Case::default()
            },
            Case {
                name: "network",
                args: &["network"],
                sent: Some(("network", None)),
                stdout: "publishes itself and takes connections here",
                ..Case::default()
            },
            Case {
                name: "network refused",
                args: &["network"],
                answer: err("this network is not known"),
                sent: Some(("network", None)),
                code: 1,
                stderr: "not known",
                ..Case::default()
            },
            Case {
                name: "network with an argument",
                args: &["network", "x"],
                code: 2,
                stderr: "usage: cbb network",
                ..Case::default()
            },
        ],
    );
}

/// The quick actions' commands and the lines that list them.
#[test]
fn action_commands() {
    let list = in_group(json!({"actions": [
        {"name": "lock", "on": true},
        {"name": "reboot", "on": true, "by": ["root", "phone"]},
        {"name": "shutdown", "on": true, "any_key": true},
        {"name": "sleep"},
        {"name": "backup", "on": true, "command": ["/usr/bin/backup", "--now"]},
        {"name": "hibernate", "on": true, "any_key": true, "by": ["root"]},
    ]}));
    run_cases(
        "action",
        vec![
            Case {
                name: "list",
                args: &["action"],
                answer: list,
                sent: Some(("status", None)),
                stdout: "lock             on, for every admin\n",
                ..Case::default()
            },
            Case {
                name: "list in no group",
                args: &["action"],
                answer: status(json!({})),
                sent: Some(("status", None)),
                code: 1,
                stderr: "in no group",
                ..Case::default()
            },
            Case {
                name: "run on another device",
                args: &["action", "-on", "desk", "lock"],
                sent: Some(("action_on", Some(|s| s.s("device") == "desk" && s.s("name") == "lock"))),
                stdout: "desk ran lock.",
                ..Case::default()
            },
            Case {
                name: "run refused",
                args: &["action", "-on", "desk", "lock"],
                answer: err("lock is off on desk"),
                sent: Some(("action_on", None)),
                code: 1,
                stderr: "lock is off on desk",
                ..Case::default()
            },
            Case {
                name: "a name without -on",
                args: &["action", "lock"],
                code: 2,
                stderr: "usage: cbb action",
                ..Case::default()
            },
            // Answering anything but yes changes nothing and sends nothing.
            Case {
                name: "enable declined",
                args: &["action", "enable", "reboot", "-by", "root"],
                stdin: "no\n",
                code: 1,
                stdout: "Turning reboot on lets the group's admins of the kinds root whose keys are in hardware",
                ..Case::default()
            },
            Case {
                name: "enable a bad kind",
                args: &["action", "enable", "lock", "-by", "toaster"],
                code: 1,
                stderr: "toaster",
                ..Case::default()
            },
            Case {
                name: "enable with an argument",
                args: &["action", "enable", "lock", "extra"],
                code: 2,
                stderr: "usage: cbb action",
                ..Case::default()
            },
            Case {
                name: "disable with -yes",
                args: &["action", "disable", "lock", "-yes"],
                code: 2,
                stderr: "usage: cbb action",
                ..Case::default()
            },
            Case {
                name: "enable without a name",
                args: &["action", "enable"],
                code: 2,
                stderr: "usage: cbb action",
                ..Case::default()
            },
            Case {
                name: "add declined",
                args: &["action", "add", "backup", "--", "/usr/bin/backup"],
                stdin: "\n",
                code: 1,
                stdout: "run /usr/bin/backup here as the user signed in",
                ..Case::default()
            },
            Case {
                name: "add",
                args: &["action", "add", "backup", "-by", "phone", "-yes", "--", "/usr/bin/backup", "--now"],
                sent: Some((
                    "action_set",
                    Some(|s| {
                        let a = &s.h["actions"];
                        a.as_array().map(|a| a.len()) == Some(1)
                            && a[0]["name"] == "backup"
                            && a[0]["on"] == true
                            && a[0]["command"] == json!(["/usr/bin/backup", "--now"])
                            && a[0]["by"] == json!(["phone"])
                    }),
                )),
                stdout: "backup: on, for phone: /usr/bin/backup --now.",
                ..Case::default()
            },
            Case {
                name: "add with yes typed",
                args: &["action", "add", "backup", "--", "/usr/bin/backup"],
                stdin: "YES\n",
                sent: Some(("action_set", None)),
                stdout: "backup: on, for every admin",
                ..Case::default()
            },
            Case {
                name: "add refused",
                args: &["action", "add", "backup", "-yes", "--", "/usr/bin/backup"],
                answer: err("too many actions"),
                sent: Some(("action_set", None)),
                code: 1,
                stderr: "too many actions",
                ..Case::default()
            },
            Case {
                name: "add without a program",
                args: &["action", "add", "backup", "-yes"],
                code: 1,
                ..Case::default()
            },
            Case {
                name: "add without a name",
                args: &["action", "add"],
                code: 2,
                stderr: "usage: cbb action",
                ..Case::default()
            },
            Case {
                name: "remove",
                args: &["action", "remove", "backup"],
                sent: Some(("action_remove", Some(|s| s.s("name") == "backup"))),
                stdout: "backup is removed.",
                ..Case::default()
            },
            Case {
                name: "remove without a name",
                args: &["action", "remove"],
                code: 2,
                stderr: "usage: cbb action",
                ..Case::default()
            },
            Case {
                name: "off elsewhere",
                args: &["action", "off", "-on", "desk"],
                sent: Some(("actions_off", Some(|s| s.s("device") == "desk" && !s.b("all")))),
                stdout: "off on desk.",
                ..Case::default()
            },
            Case {
                name: "off everywhere",
                args: &["action", "off", "-all"],
                sent: Some(("actions_off", Some(|s| s.b("all")))),
                stdout: "off on every device of the group.",
                ..Case::default()
            },
            Case {
                name: "off with both",
                args: &["action", "off", "-all", "-on", "desk"],
                code: 2,
                stderr: "usage: cbb action",
                ..Case::default()
            },
            Case {
                name: "off refused",
                args: &["action", "off", "-all"],
                answer: err("only admins"),
                sent: Some(("actions_off", None)),
                code: 1,
                stderr: "only admins",
                ..Case::default()
            },
        ],
    );
}

/// Each action's line in cbb action: off, its command, who may run it and
/// whether the key must be in hardware.
#[test]
fn action_lines() {
    let list = in_group(json!({"actions": [
        {"name": "lock"},
        {"name": "backup", "command": ["b", "-x"]},
        {"name": "sleep", "on": true},
        {"name": "reboot", "on": true, "by": ["root"], "any_key": true},
        {"name": "shutdown", "on": true},
    ]}));
    let dir = tempdir("action-lines");
    let r = run_in(&dir, &["action"], "", list, b"");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(r.code, 0, "{}", r.stderr);
    for want in [
        "lock             off\n",
        "backup           off: b -x\n",
        "sleep            on, for every admin\n",
        "reboot           on, for root\n",
        "shutdown         on, for every admin, keys in hardware only\n",
    ] {
        assert!(r.stdout.contains(want), "{want:?} not in {:?}", r.stdout);
    }
}

/// A handler from a closure.
fn handler(f: impl Fn(&Sent) -> Answers + Send + Sync + 'static) -> Handler {
    Arc::new(f)
}

fn done(mut h: Value) -> (Value, Vec<u8>) {
    h["done"] = json!(true);
    (h, Vec::new())
}

/// Answers a status request in group g (none when empty), and every other
/// request with rest.
fn group_then(g: &'static str, rest: impl Fn(&Sent) -> Answers + Send + Sync + 'static) -> Handler {
    handler(move |s| if s.op() == "status" { vec![done(status(json!({"os": "linux", "group": g})))] } else { rest(s) })
}

/// Checks a run and names the case when it fails.
fn want(what: &str, r: &Run, code: i32, stdout: &str, stderr: &str) {
    assert!(
        r.code == code && r.stdout.contains(stdout) && r.stderr.contains(stderr),
        "{what}: exit code {} (want {code}), stdout {:?} (want {stdout:?}), stderr {:?} (want {stderr:?})",
        r.code,
        r.stdout,
        r.stderr
    );
}

fn ops(r: &Run) -> Vec<&str> {
    r.sent.iter().map(|s| s.op()).collect()
}

#[test]
fn copy() {
    run_cases(
        "copy",
        vec![
            Case {
                name: "copy -secret",
                args: &["copy", "-secret"],
                stdin: "hunter2",
                sent: Some(("copy", Some(|s| s.s("kind") == "secret" && s.payload == b"hunter2"))),
                ..Case::default()
            },
            Case {
                name: "copy",
                args: &["copy"],
                stdin: "plain",
                sent: Some(("copy", Some(|s| matches!(s.s("kind"), "" | "text") && s.payload == b"plain"))),
                ..Case::default()
            },
            // An argument is a file to send, never a text.
            Case {
                name: "copy -secret FILE",
                args: &["copy", "-secret", "hello"],
                code: 2,
                stderr: "not for files",
                ..Case::default()
            },
            Case {
                name: "copy -type without a file",
                args: &["copy", "-type", "png"],
                code: 2,
                stderr: "go with FILE",
                ..Case::default()
            },
            Case {
                name: "copy of a missing file",
                args: &["copy", "no-such-file"],
                code: 1,
                stderr: "no-such-file",
                ..Case::default()
            },
        ],
    );
}

/// cbb pair -code takes the code from standard input, never from the
/// command line: without an address the service joins by the window mDNS
/// finds; with one, cbb joins itself before its service starts.
#[test]
fn pair_with_a_code() {
    run_cases(
        "pair-code",
        vec![
            // The window's six digits from standard input, never the
            // command line; the service finds the window.
            Case {
                name: "pair -code",
                args: &["pair", "-code"],
                stdin: "123 456\n",
                sent: Some(("join", Some(|s| s.s("code") == "123456" && s.s("address").is_empty()))),
                stdout: "Joined the group",
                ..Case::default()
            },
            // With the service running, it joins, at the address, and
            // takes the service's -name and -caps unless cbb pair gives them.
            Case {
                name: "pair -code ADDRESS",
                args: &["pair", "-code", "127.0.0.1:1"],
                stdin: "123456\n",
                sent: Some((
                    "join",
                    Some(|s| {
                        s.s("code") == "123456"
                            && s.s("address") == "127.0.0.1:1"
                            && s.s("name").is_empty()
                            && s.h.get("caps").is_none()
                    }),
                )),
                stdout: "Joined the group",
                ..Case::default()
            },
            Case {
                name: "pair -name -caps -code ADDRESS",
                args: &["pair", "-name", "den", "-caps", "dials", "-code", "127.0.0.1:1"],
                stdin: "123456\n",
                sent: Some(("join", Some(|s| s.s("name") == "den" && s.h.get("caps") == Some(&json!(["dials"]))))),
                stdout: "Joined the group",
                ..Case::default()
            },
            Case {
                name: "pair -caps none -code",
                args: &["pair", "-caps", "none", "-code"],
                stdin: "123456\n",
                sent: Some(("join", Some(|s| s.h.get("caps") == Some(&json!([]))))),
                stdout: "Joined the group",
                ..Case::default()
            },
            // The window's QR code text goes as it is.
            Case {
                name: "pair -code with the QR code's text",
                args: &["pair", "-code"],
                stdin: WINDOW_LINK,
                sent: Some(("join", Some(|s| s.s("code") == WINDOW_LINK.trim()))),
                stdout: "Joined the group",
                ..Case::default()
            },
            // Without a service, cbb joins by itself.
            Case {
                name: "pair -code ADDRESS, no service",
                args: &["-socket", "no-service.sock", "pair", "-code", "127.0.0.1:1"],
                stdin: WINDOW_LINK,
                code: 1,
                stderr: "cannot reach 127.0.0.1:1",
                ..Case::default()
            },
            Case {
                name: "a code as the address",
                args: &["pair", "-code", "123456"],
                code: 2,
                stderr: "usage",
                ..Case::default()
            },
            Case {
                name: "a code in two",
                args: &["pair", "-code", "123", "456"],
                code: 2,
                stderr: "usage",
                ..Case::default()
            },
            // On 0.6 no device waits for a phone to dial it (D-119): the
            // QR code's old flags say to dial a pairing window instead.
            Case {
                name: "pair -port -addr",
                args: &["pair", "-port", "0", "-addr", "192.0.2.7"],
                code: 1,
                stderr: "open a pairing window",
                ..Case::default()
            },
            Case {
                name: "an address without -code",
                args: &["pair", "192.168.1.5:4000"],
                code: 2,
                stderr: "usage",
                ..Case::default()
            },
            Case {
                name: "-code after -invite",
                args: &["pair", "-invite", "x", "-code"],
                code: 2,
                stderr: "usage",
                ..Case::default()
            },
            // The invitation is a secret: never on the command line, where
            // other users and the system's log see it.
            Case {
                name: "an invitation's text as an argument",
                args: &["pair", "-invite", "cbb://join#abc"],
                code: 1,
                stderr: "never on the command line",
                ..Case::default()
            },
            Case {
                name: "an invitation on standard input",
                args: &["pair", "-invite", "-"],
                stdin: "cbb://join#not-one\n",
                code: 1,
                stderr: "invitation",
                ..Case::default()
            },
            // Not six digits: refused here, before the service hears of it.
            Case {
                name: "five digits on standard input",
                args: &["pair", "-code"],
                stdin: "12345\n",
                code: 1,
                stderr: "six digits",
                ..Case::default()
            },
        ],
    );
}

/// A home window's QR code text, as standard input gives it.
const WINDOW_LINK: &str = "cbb://pair?addr=192.168.1.5:8764&fp=1111111111111111111111111111111111111111111111111111111111111111&i=22222222222222222222222222222222&c=123456\n";

/// A join of 0.6 needs no answer: the six digits are CPace's password. A
/// home window shows its digits, its address, each failed try, and the
/// device's name.
#[test]
fn pairing_by_a_home_window() {
    let dir = tempdir("compare");
    let r = run_with(&dir, &["pair", "-code"], "123456\n", group_then("", |_| vec![done(json!({}))]), &[]);
    want("join", &r, 0, "Joined the group", "");
    assert!(!r.sent.iter().any(|s| s.op() == "answer"), "nothing to answer");
    let window = group_then("g1", |s| match s.op() {
        "pair" => vec![
            (
                json!({"kind": "home-window", "code": "654321", "expires": 300, "address": "192.168.1.5:8764",
                       "invite": WINDOW_LINK.trim()}),
                Vec::new(),
            ),
            (json!({"refused": true, "detail": "the code did not match (pairing error 1)"}), Vec::new()),
            done(json!({"name": "laptop"})),
        ],
        "devices" => vec![done(json!({}))],
        _ => Vec::new(),
    });
    let r = run_with(&dir, &["pair"], "", window, &[]);
    want("window", &r, 0, "cbb pair -code 192.168.1.5:8764", "");
    for part in ["Pairing code: 654 321", "scan this QR code", "A device did not pair", "laptop joined the group"] {
        assert!(r.stdout.contains(part), "{part}: {:?}", r.stdout);
    }
    // A window the service names no address for gives its line alone,
    // and the root that is the group's only admin hears that it should
    // make another. No window admits an admin (D-148): -admin is gone.
    let window = || {
        group_then("g1", |s| match s.op() {
            "pair" => vec![
                (
                    json!({"kind": "home-window", "code": "654321", "expires": 300, "invite": WINDOW_LINK.trim()}),
                    Vec::new(),
                ),
                done(json!({"name": "phone"})),
            ],
            "devices" => {
                vec![done(
                    json!({"devices": [{"name": "desk", "id": "d1", "self": true, "root": true, "admin": true}]}),
                )]
            }
            _ => vec![done(json!({"error": "not a window"}))],
        })
    };
    let r = run_with(&dir, &["pair", "-admin"], "", window(), &[]);
    want("pair -admin", &r, 2, "", "usage: cbb pair [-app FILE]");
    let r = run_with(&dir, &["pair"], "", window(), &[]);
    want("window without an address", &r, 0, "phone joined the group", "");
    for part in ["type this line instead of the code:", "the group's only admin"] {
        assert!(r.stdout.contains(part), "{part}: {:?}", r.stdout);
    }
    assert!(!r.stdout.contains("scan this QR code"), "no QR code without an address: {:?}", r.stdout);
    // The code typed: six digits or the QR code's text, at most 1024 bytes.
    let joiner = || group_then("", |_| vec![done(json!({}))]);
    let r = run_with(&dir, &["pair", "-code"], "12345\n", joiner(), &[]);
    want("five digits", &r, 1, "", "type the six digits the pairing window shows");
    let long = format!("{}\n", "1".repeat(1025));
    let r = run_with(&dir, &["pair", "-code"], &long, joiner(), &[]);
    want("too long", &r, 1, "", "the input is longer than 1024 bytes");
    let _ = std::fs::remove_dir_all(&dir);
}

/// cbb pair in no group (D-154): the computer shows its own code, the
/// QR code and its text, while a phone of the group scans it and opens a
/// window for it; with -app FILE the code goes into the app's file as one
/// line of JSON, rewritten with done once the computer joined.
#[test]
fn pairing_by_its_own_code() {
    let dir = tempdir("pair-own");
    const CODE: &str = "cbb://joiner?s=c2VjcmV0&fp=0011&n=laptop";
    let own = || {
        group_then("", |s| match (s.op(), s.s("kind")) {
            ("join", "own_code") => {
                vec![(json!({"kind": "own_code", "invite": CODE}), Vec::new()), done(json!({"kind": "own_code"}))]
            }
            _ => Vec::new(),
        })
    };
    let r = run_with(&dir, &["pair"], "", own(), &[]);
    want("pair in no group", &r, 0, "Joined the group.", "");
    assert!(r.stdout.contains("Add a device") && r.stdout.contains(CODE), "pair shows no code: {:?}", r.stdout);
    let file = dir.join("join.json");
    let path = file.to_str().unwrap().to_string();
    let r = run_with(&dir, &["pair", "-app", &path], "", own(), &[]);
    want("pair -app without its file", &r, 1, "", "");
    std::fs::write(&file, "").unwrap();
    let r = run_with(&dir, &["pair", "-app", &path], "", own(), &[]);
    want("pair -app", &r, 0, "Joined the group.", "");
    let line: Value = serde_json::from_str(std::fs::read_to_string(&file).unwrap().trim()).unwrap();
    assert!(line["code"] == CODE && line["done"] == true, "{line}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// cbb pair -app FILE, for the desktop apps: the window goes into the
/// app's own file as one line of JSON, rewritten when a device fails and
/// when one joins; cbb writes only over a file the app made.
#[test]
fn pairing_window_for_an_app() {
    let dir = tempdir("pair-app");
    let window = || {
        group_then("g1", |s| match s.op() {
            "pair" => vec![
                (
                    json!({"kind": "home-window", "code": "654321", "expires": 300, "address": "192.168.1.5:8764",
                           "invite": WINDOW_LINK.trim()}),
                    Vec::new(),
                ),
                (json!({"refused": true, "detail": "the code did not match (pairing error 1)"}), Vec::new()),
                done(json!({"name": "laptop"})),
            ],
            _ => Vec::new(),
        })
    };
    let file = dir.join("window.json");
    let path = file.to_str().unwrap().to_string();
    let r = run_with(&dir, &["pair", "-app", &path], "", window(), &[]);
    want("pair -app without its file", &r, 1, "", "");
    std::fs::write(&file, "").unwrap();
    let r = run_with(&dir, &["pair", "-app", &path], "", window(), &[]);
    want("pair -app", &r, 0, "", "");
    let line: Value = serde_json::from_str(std::fs::read_to_string(&file).unwrap().trim()).unwrap();
    assert_eq!(line["code"], "654321", "{line}");
    assert_eq!(line["qr"], WINDOW_LINK.trim(), "{line}");
    assert_eq!(line["address"], "192.168.1.5:8764", "{line}");
    assert_eq!(line["expires"], 300, "{line}");
    assert!(line["done"] == true && line["name"] == "laptop", "{line}");
    assert!(r.sent.iter().any(|s| s.op() == "pair"), "pair -app sent {:?}", ops(&r));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn new_group() {
    let dir = tempdir("new");
    let r = run_with(&dir, &["new"], "", group_then("g1", |_| vec![done(status(json!({"group": "g1"})))]), &[]);
    want("new", &r, 0, "group g1", "");
    assert!(ops(&r).contains(&"new"), "new sent {:?}", ops(&r));
    // The recovery sheet shows, once, as the service gives it.
    let sheet = json!({"sheet": "AAAA BBBB CCCC DDDD\nEEEE FFFF GGGG HHHH", "qr": "CBBR1XYZ"}).to_string();
    let with_sheet = group_then("g1", move |_| {
        let (h, _) = done(status(json!({"group": "g1", "key_level": "hardware"})));
        vec![(h, sheet.clone().into_bytes())]
    });
    let r = run_with(&dir, &["new"], "", with_sheet, &[]);
    want("new with its sheet", &r, 0, "EEEE FFFF GGGG HHHH", "");
    assert!(r.stdout.contains("recovery key") && !r.stdout.contains("root key is a file"), "{:?}", r.stdout);
    let r = run_in(&dir, &["new", "x"], "", json!({}), b"");
    want("new with an argument", &r, 2, "", "");
    let _ = std::fs::remove_dir_all(&dir);
}

/// cbb pair in a group opens a home window of 0.6 and shows its code and
/// address.
#[test]
fn pair_in_a_group() {
    let dir = tempdir("pair-group");
    let r = run_with(
        &dir,
        &["pair"],
        "",
        group_then("g1", |_| {
            vec![
                (
                    json!({"kind": "home-window", "code": "123456", "expires": 300, "address": "192.168.1.5:8764"}),
                    Vec::new(),
                ),
                done(json!({"name": "deck"})),
            ]
        }),
        &[],
    );
    let _ = std::fs::remove_dir_all(&dir);
    want("pair", &r, 0, "Pairing code: 123 456", "");
    want("pair", &r, 0, "cbb pair -code 192.168.1.5:8764", "");
    want("pair", &r, 0, "deck joined", "");
    assert_eq!(ops(&r).first(), Some(&"status"), "pair asked first {:?}", ops(&r));
    assert!(ops(&r).contains(&"pair"), "pair sent {:?}", ops(&r));
}

#[test]
fn status_lines() {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    let dir = tempdir("status");
    for (st, want_line) in [
        (json!({"os": "linux"}), "Run cbb new here to start one"),
        (json!({"os": "macos"}), "Run cbb new here to start one"),
        (json!({"os": "windows", "device": "d1", "group": "g1"}), "Device d1 (Windows, full), group g1"),
        (
            json!({"os": "macos", "device": "d2", "group": "g1", "removed": true}),
            "This device was removed from the group",
        ),
        (json!({"os": "linux", "device": "d2", "group": "g1", "frozen": true}), "froze this computer's admin key"),
        (
            json!({"os": "linux", "device": "d3", "group": "g1", "cert_ends_ms": now - 3_600_000}),
            "This device's certificate ended on",
        ),
        (
            json!({"os": "linux", "device": "d3", "group": "g1", "cert_ends_ms": now + 7 * 86_400_000}),
            "no admin has renewed it",
        ),
        (json!({"os": "linux", "group": "g1", "mode": "shared"}), "the group's copies come here."),
        (json!({"os": "linux", "group": "g1", "mode": "own"}), "Sync is off until cbb sync on"),
        (
            json!({"os": "linux", "group": "g1", "mode": "own", "sync_until_ms": 1_800_000_000_000i64}),
            "Sync is off until 20",
        ),
        (json!({"os": "linux", "group": "g1", "quiet": ["wlan0", "eth1"]}), "Quiet on wlan0, eth1"),
    ] {
        let r = run_in(&dir, &["status"], "", status(st.clone()), b"");
        want(&format!("status of {st}"), &r, 0, want_line, "");
    }
    // A certificate with a year left, or none, gets no line; quiet
    // interfaces in no group neither.
    for st in [
        json!({"os": "linux", "device": "d3", "group": "g1", "cert_ends_ms": now + 365 * 86_400_000}),
        json!({"os": "linux", "device": "d3", "group": "g1"}),
    ] {
        let r = run_in(&dir, &["status"], "", status(st.clone()), b"");
        assert!(r.code == 0 && !r.stdout.contains("certificate"), "status of {st}: {:?}", r.stdout);
    }
    let r = run_in(&dir, &["status"], "", status(json!({"os": "linux", "quiet": ["wlan0"]})), b"");
    assert!(r.code == 0 && !r.stdout.contains("Quiet"), "quiet in no group: {:?}", r.stdout);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[cfg_attr(target_os = "macos", ignore = "macOS has no /dev/full")]
fn paste_write_error() {
    let dir = tempdir("paste-full");
    let sock = dir.join("control.sock");
    serve(UnixListener::bind(&sock).unwrap(), always(json!({}), b"text"), Arc::new(Mutex::new(Vec::new())));
    let out = Command::new(bin::cbb())
        .env("CBB_LANG", "en")
        .arg("paste")
        .env("CBB_SOCKET", &sock)
        .env("LC_ALL", "C")
        .env("CBB_DEBUG", "1") // the cause shows in a release build too
        .stdout(std::fs::OpenOptions::new().write(true).open("/dev/full").unwrap())
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.code() == Some(1) && stderr.contains("No space"),
        "paste to a full disk: {:?}, {stderr:?}",
        out.status
    );
}

#[test]
fn paste_terminal() {
    let dir = tempdir("paste-terminal");
    let secret = || handler(|_| vec![(json!({"kind": "secret", "done": true}), b"hunter2\n".to_vec())]);
    let r = run_with(&dir, &["paste", "-terminal"], "", secret(), &[]);
    assert!(r.code == 1 && r.stdout.is_empty(), "a secret without -secret: {} {:?} {:?}", r.code, r.stdout, r.stderr);
    let r = run_with(&dir, &["paste", "-terminal", "-secret"], "", secret(), &[]);
    assert!(r.code == 0 && r.stdout == "hunter2", "a secret with -secret: {} {:?}", r.code, r.stdout);
    let r = run_in(&dir, &["paste", "-terminal"], "", json!({}), b"cd /tmp\nrm -rf *\n");
    assert!(
        r.code == 0 && r.stdout == "cd /tmp" && r.stderr.contains("1 more"),
        "two lines: {} {:?} {:?}",
        r.code,
        r.stdout,
        r.stderr
    );
    let r = run_in(&dir, &["paste", "-lines"], "", json!({}), b"");
    want("-lines without -terminal", &r, 2, "", "");
    let _ = std::fs::remove_dir_all(&dir);
}

/// An error's cause shows in debug mode only, which CBB_DEBUG turns on and
/// off.
#[test]
fn fail_details() {
    let dir = tempdir("fail");
    for (debug, detail) in [("0", false), ("1", true)] {
        let out = Command::new(bin::cbb())
            .env("CBB_LANG", "en")
            .arg("status")
            .env("CBB_SOCKET", dir.join("none.sock"))
            .env("CBB_DEBUG", debug)
            .env("LC_ALL", "C")
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{stderr}");
        assert!(stderr.contains("cannot reach"), "CBB_DEBUG={debug}: {stderr:?}");
        assert_eq!(stderr.contains("details:"), detail, "CBB_DEBUG={debug}: {stderr:?}");
    }
    // The service's own details of an error, the same way.
    let refused = json!({ "error": "the group refused it", "details": "records: rule 12" });
    for (debug, detail) in [("0", false), ("1", true)] {
        let r = run_with(&dir, &["status"], "", always(refused.clone(), b""), &[("CBB_DEBUG", debug)]);
        assert_eq!(r.code, 1, "{}", r.stderr);
        assert!(r.stderr.contains("the group refused it"), "CBB_DEBUG={debug}: {:?}", r.stderr);
        assert_eq!(r.stderr.contains("records: rule 12"), detail, "CBB_DEBUG={debug}: {:?}", r.stderr);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn paste_receive_flags() {
    let answer =
        || json!({"status": {"device": "d1", "role": "full", "version": "0.6.0", "port": 0, "paste": {"on": true}}});
    run_cases(
        "paste_receive",
        vec![
            // The usage's order, on before its flags, and the flags first.
            Case {
                name: "on, then flags",
                args: &["paste-receive", "on", "-console", "-enter"],
                answer: answer(),
                sent: Some(("paste_receive", Some(|s| s.s("name") == "on" && s.b("console") && s.b("enter")))),
                ..Case::default()
            },
            Case {
                name: "flags, then on",
                args: &["paste-receive", "-console", "-enter", "on"],
                answer: answer(),
                sent: Some(("paste_receive", Some(|s| s.s("name") == "on" && s.b("console") && s.b("enter")))),
                ..Case::default()
            },
            Case {
                name: "off elsewhere",
                args: &["paste-receive", "off", "-on", "deck"],
                answer: answer(),
                sent: Some(("paste_receive", Some(|s| s.s("name") == "off" && s.s("device") == "deck"))),
                ..Case::default()
            },
            Case { name: "on and off", args: &["paste-receive", "on", "off"], code: 2, ..Case::default() },
            Case { name: "a flag alone", args: &["paste-receive", "-console"], code: 2, ..Case::default() },
            Case {
                name: "an extra argument",
                args: &["paste-receive", "on", "-console", "x"],
                code: 2,
                ..Case::default()
            },
        ],
    );
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

#[test]
fn remote_commands() {
    let tvs = || {
        status(json!({"tvs": [
            {"name": "Living room", "kind": "androidtv", "host": "10.0.0.5", "pastes": true},
            {"name": "Bedroom", "kind": "roku", "host": "10.0.0.6"},
            {"kind": "androidtv", "host": "10.0.0.7", "pairing": true},
            {"name": "Lounge", "kind": "appletv", "host": "10.0.0.9"},
            {"kind": "appletv", "host": "10.0.0.10", "pairing": true},
        ]}))
    };
    run_cases(
        "remote",
        vec![
            Case {
                name: "list",
                args: &["remote"],
                answer: tvs(),
                sent: Some(("remote", Some(|s| s.s("name").is_empty()))),
                stdout: "Living room (Android TV) at 10.0.0.5: remote pastes go to it.\nBedroom (Roku, plain HTTP) at 10.0.0.6.\nPairing with the TV at 10.0.0.7: it shows a code for cbb remote code.\nLounge (Apple TV) at 10.0.0.9.\nPairing with the TV at 10.0.0.10: it shows a PIN",
                ..Case::default()
            },
            Case {
                name: "list of none",
                args: &["remote"],
                sent: Some(("remote", None)),
                stdout: "the remote of no TV",
                ..Case::default()
            },
            Case {
                name: "add an Android TV",
                args: &["remote", "add", "-name", "Den", "10.0.0.8"],
                sent: Some((
                    "remote",
                    Some(|s| {
                        s.s("name") == "add"
                            && s.s("address") == "10.0.0.8"
                            && s.s("new_name") == "Den"
                            && s.s("value").is_empty()
                            && !s.b("consent")
                    }),
                )),
                stdout: "The TV shows a code now",
                ..Case::default()
            },
            Case {
                name: "add an Apple TV",
                args: &["remote", "add", "-appletv", "10.0.0.9"],
                sent: Some((
                    "remote",
                    Some(|s| s.s("name") == "add" && s.s("value") == "appletv" && s.s("address") == "10.0.0.9"),
                )),
                stdout: "The Apple TV shows a PIN now",
                ..Case::default()
            },
            Case {
                name: "an Apple TV and a Roku",
                args: &["remote", "add", "-appletv", "-roku", "10.0.0.9"],
                code: 2,
                stderr: "usage: cbb remote",
                ..Case::default()
            },
            // Flags may follow the words.
            Case {
                name: "add a Roku",
                args: &["remote", "add", "10.0.0.6", "-roku", "-consent"],
                answer: tvs(),
                sent: Some((
                    "remote",
                    Some(|s| s.s("value") == "roku" && s.b("consent") && s.s("address") == "10.0.0.6"),
                )),
                stdout: "Bedroom (Roku",
                ..Case::default()
            },
            Case {
                name: "code",
                args: &["remote", "code"],
                stdin: "A1B2C3\n",
                sent: Some(("remote", Some(|s| s.s("name") == "code" && s.s("code") == "A1B2C3"))),
                ..Case::default()
            },
            Case {
                name: "cancel",
                args: &["remote", "cancel"],
                sent: Some(("remote", Some(|s| s.s("name") == "cancel"))),
                ..Case::default()
            },
            Case {
                name: "remove",
                args: &["remote", "remove", "Bedroom"],
                sent: Some(("remote", Some(|s| s.s("device") == "Bedroom"))),
                ..Case::default()
            },
            Case {
                name: "pastes on",
                args: &["remote", "pastes", "Den", "on"],
                sent: Some(("remote", Some(|s| s.s("device") == "Den" && s.s("value") == "on"))),
                ..Case::default()
            },
            Case {
                name: "type",
                args: &["remote", "type", "-tv", "Den", "hello"],
                sent: Some(("remote", Some(|s| s.s("device") == "Den" && s.payload == b"hello"))),
                stdout: "Typed.",
                ..Case::default()
            },
            Case {
                name: "type from stdin",
                args: &["remote", "type"],
                stdin: "from stdin\n",
                sent: Some(("remote", Some(|s| s.payload == b"from stdin"))),
                stdout: "Typed.",
                ..Case::default()
            },
            Case {
                name: "refused",
                args: &["remote", "code"],
                stdin: "000000\n",
                answer: err("the TV took no code"),
                sent: Some(("remote", None)),
                code: 1,
                stderr: "took no code",
                ..Case::default()
            },
            Case {
                name: "pastes maybe",
                args: &["remote", "pastes", "Den", "maybe"],
                code: 2,
                stderr: "usage: cbb remote",
                ..Case::default()
            },
            Case {
                name: "roku without add",
                args: &["remote", "-roku"],
                code: 2,
                stderr: "usage: cbb remote",
                ..Case::default()
            },
            Case {
                name: "tv without type",
                args: &["remote", "cancel", "-tv", "Den"],
                code: 2,
                stderr: "usage: cbb remote",
                ..Case::default()
            },
            Case {
                name: "add without an address",
                args: &["remote", "add"],
                code: 2,
                stderr: "usage: cbb remote",
                ..Case::default()
            },
            Case { name: "code without one", args: &["remote", "code"], code: 2, ..Case::default() },
            Case { name: "code on the command line", args: &["remote", "code", "A1B2C3"], code: 2, ..Case::default() },
            Case { name: "cancel with an argument", args: &["remote", "cancel", "x"], code: 2, ..Case::default() },
            Case { name: "remove without a TV", args: &["remote", "remove"], code: 2, ..Case::default() },
            Case { name: "type with two texts", args: &["remote", "type", "a", "b"], code: 2, ..Case::default() },
            Case { name: "list with an argument", args: &["remote", "", "x"], code: 2, ..Case::default() },
            Case {
                name: "an unknown verb",
                args: &["remote", "volume"],
                code: 2,
                stderr: "usage: cbb remote",
                ..Case::default()
            },
        ],
    );
}

#[test]
fn keyboard_commands() {
    let on =
        || status(json!({"keyboard": {"on": true, "layout": "ru", "rate": 30, "pastes": true, "connected": true}}));
    run_cases(
        "keyboard",
        vec![
            Case {
                name: "status",
                args: &["keyboard"],
                answer: on(),
                sent: Some(("keyboard", Some(|s| s.s("name").is_empty()))),
                stdout: "on, typing in the ru layout at 30 characters a second; remote pastes go to the device it types into. A device is connected.",
                ..Case::default()
            },
            Case {
                name: "on",
                args: &["keyboard", "-layout", "ru", "-rate", "30", "-pastes", "on"],
                answer: on(),
                sent: Some((
                    "keyboard",
                    Some(|s| {
                        s.s("name") == "on"
                            && s.h["keyboard"]["layout"] == "ru"
                            && s.h["keyboard"]["rate"] == 30
                            && s.h["keyboard"]["pastes"] == true
                    }),
                )),
                ..Case::default()
            },
            Case {
                name: "off",
                args: &["keyboard", "off"],
                answer: status(json!({"keyboard": {}})),
                sent: Some(("keyboard", Some(|s| s.s("name") == "off" && s.h["keyboard"].is_null()))),
                stdout: "The Bluetooth keyboard is off",
                ..Case::default()
            },
            Case {
                name: "on before its flags",
                args: &["keyboard", "on", "-layout", "us"],
                answer: on(),
                sent: Some((
                    "keyboard",
                    Some(|s| {
                        s.s("name") == "on"
                            && s.h["keyboard"]["layout"] == "us"
                            && s.h["keyboard"]["rate"].as_i64().unwrap_or(0) == 0
                            && s.h["keyboard"]["pastes"] != true
                    }),
                )),
                ..Case::default()
            },
            Case {
                name: "type a text like a flag",
                args: &["keyboard", "type", "-rate"],
                sent: Some(("keyboard", Some(|s| s.payload == b"-rate"))),
                stdout: "Typed.",
                ..Case::default()
            },
            Case {
                name: "pair",
                args: &["keyboard", "pair"],
                answer: on(),
                sent: Some(("keyboard", Some(|s| s.s("name") == "pair"))),
                ..Case::default()
            },
            Case {
                name: "type",
                args: &["keyboard", "type", "hi"],
                sent: Some(("keyboard", Some(|s| s.payload == b"hi"))),
                stdout: "Typed.",
                ..Case::default()
            },
            Case {
                name: "type from stdin",
                args: &["keyboard", "type"],
                stdin: "typed\n",
                sent: Some(("keyboard", Some(|s| s.payload == b"typed"))),
                ..Case::default()
            },
            Case {
                name: "no keyboard here",
                args: &["keyboard"],
                answer: status(json!({})),
                sent: Some(("keyboard", None)),
                code: 1,
                stderr: "cannot be a Bluetooth keyboard",
                ..Case::default()
            },
            Case {
                name: "refused",
                args: &["keyboard", "pair"],
                answer: err("Bluetooth is off"),
                sent: Some(("keyboard", None)),
                code: 1,
                stderr: "Bluetooth is off",
                ..Case::default()
            },
            Case {
                name: "layout without on",
                args: &["keyboard", "-layout", "us", "off"],
                code: 2,
                stderr: "usage: cbb keyboard",
                ..Case::default()
            },
            Case {
                name: "unknown verb",
                args: &["keyboard", "loud"],
                code: 2,
                stderr: "usage: cbb keyboard",
                ..Case::default()
            },
            // What the keyboard's line says when it does not run, and while
            // new devices find it.
            Case {
                name: "a problem",
                args: &["keyboard"],
                answer: status(
                    json!({"keyboard": {"on": true, "layout": "us", "rate": 20, "problem": "no Bluetooth adapter"}}),
                ),
                sent: Some(("keyboard", None)),
                stdout: ".\nIt does not run: no Bluetooth adapter",
                ..Case::default()
            },
            Case {
                name: "visible",
                args: &["keyboard"],
                answer: status(
                    json!({"keyboard": {"on": true, "layout": "us", "rate": 20, "visible_until_ms": 4_102_444_800_000i64}}),
                ),
                sent: Some(("keyboard", None)),
                stdout: "No device is connected; pair one with cbb keyboard pair, then connect it from the device. New devices find it until ",
                ..Case::default()
            },
        ],
    );
}

#[test]
fn paste_on_another_device() {
    run_cases(
        "paste_on",
        vec![
            Case {
                name: "paste",
                args: &["paste", "-on", "desk"],
                stdin: "hello",
                sent: Some((
                    "paste_on",
                    Some(|s| {
                        s.s("device") == "desk"
                            && s.s("method") == "paste"
                            && matches!(s.s("kind"), "" | "text")
                            && !s.b("enter")
                            && s.payload == b"hello"
                    }),
                )),
                stdout: "Pasted on desk.",
                ..Case::default()
            },
            Case {
                name: "typed secret with Enter",
                args: &["paste", "-on", "desk", "-type", "-enter", "-secret"],
                stdin: "pw",
                sent: Some(("paste_on", Some(|s| s.s("method") == "type" && s.s("kind") == "secret" && s.b("enter")))),
                ..Case::default()
            },
            Case {
                name: "too long to type",
                args: &["paste", "-on", "desk", "-type"],
                stdin: leak("x".repeat((4 << 10) + 1)),
                code: 1,
                stderr: "too long to type",
                ..Case::default()
            },
            Case {
                name: "larger than 1 MiB",
                args: &["paste", "-on", "desk"],
                stdin: leak("x".repeat((1 << 20) + 1)),
                code: 1,
                stderr: "larger than 1 MiB",
                ..Case::default()
            },
            Case {
                name: "refused",
                args: &["paste", "-on", "desk"],
                stdin: "x",
                answer: err("remote paste is off on desk"),
                sent: Some(("paste_on", None)),
                code: 1,
                stderr: "off on desk",
                ..Case::default()
            },
            // The group's current copy of images or files.
            Case {
                name: "-copy",
                args: &["paste", "-on", "desk", "-enter", "-copy"],
                sent: Some(("paste_on", Some(|s| s.s("kind") == "media" && s.b("enter") && s.payload.is_empty()))),
                stdout: "Pasted on desk.",
                ..Case::default()
            },
            Case {
                name: "-image of another type",
                args: &["paste", "-on", "desk", "-image", "a.gif"],
                code: 1,
                stderr: "-image takes a .png or .jpg file, not a.gif",
                ..Case::default()
            },
            Case {
                name: "no device",
                args: &["paste", "-on"],
                code: 2,
                stderr: "usage: cbb paste -on",
                ..Case::default()
            },
            Case { name: "unknown flag", args: &["paste", "-on", "desk", "-loud"], code: 2, ..Case::default() },
            Case {
                name: "-copy and files",
                args: &["paste", "-on", "desk", "-copy", "a.txt"],
                code: 2,
                ..Case::default()
            },
            Case {
                name: "-type and -copy",
                args: &["paste", "-on", "desk", "-type", "-copy"],
                code: 2,
                ..Case::default()
            },
            Case {
                name: "-secret and files",
                args: &["paste", "-on", "desk", "-secret", "a.txt"],
                code: 2,
                ..Case::default()
            },
            Case {
                name: "-image of two",
                args: &["paste", "-on", "desk", "-image", "a.png", "b.png"],
                code: 2,
                ..Case::default()
            },
        ],
    );
}

/// How cbb global tells each state of sync over the internet: the hub, its
/// forwarder, the relay and the client's way to the hub; an error's detail
/// only in debug mode.
#[test]
fn away_states() {
    let dir = tempdir("away");
    for (name, debug, away, want, not) in [
        (
            "a hub reached directly",
            "",
            json!({"hub": true, "port": 8764, "clients": 3, "obfuscated": true, "endpoints": ["203.0.113.7:8764"]}),
            &[
                "this device is the hub, on UDP port 8764, for 3 devices.",
                "Obfuscated",
                "Reached at 203.0.113.7:8764.",
                "forward UDP port 8764",
            ][..],
            &[][..],
        ),
        (
            "a hub without an address",
            "",
            json!({"hub": true, "port": 8764}),
            &["The hub has no address on the internet"][..],
            &[][..],
        ),
        (
            "registered, port seen",
            "",
            json!({"hub": true, "port": 8764, "vless": true, "forwarder": {"endpoint": "198.51.100.9:8764", "registered": true, "seen": "203.0.113.7:40000"}}),
            &[
                "reach the forwarder over VLESS, which looks like HTTPS",
                "Registered with the forwarder at 198.51.100.9:8764, which reaches this hub at 203.0.113.7:40000.",
            ][..],
            &["tunnel goes inside VLESS"][..],
        ),
        (
            "registered, port not heard",
            "",
            json!({"hub": true, "forwarder": {"endpoint": "f:1", "registered": true}}),
            &["it has not heard the hub's UDP port yet"][..],
            &[][..],
        ),
        (
            "registering",
            "",
            json!({"hub": true, "forwarder": {"endpoint": "f:1"}}),
            &["Registering with the forwarder at f:1."][..],
            &[][..],
        ),
        (
            "not registered, release",
            "0",
            json!({"hub": true, "forwarder": {"endpoint": "f:1", "error": "the forwarder refused the group", "detail": "tls: bad certificate"}}),
            &["Not registered with the forwarder at f:1: the forwarder refused the group."][..],
            &["bad certificate"][..],
        ),
        (
            "not registered, debug",
            "1",
            json!({"hub": true, "forwarder": {"endpoint": "f:1", "error": "the forwarder refused the group", "detail": "tls: bad certificate"}}),
            &["tls: bad certificate"][..],
            &[][..],
        ),
        (
            "a standby hub looking",
            "",
            json!({"hub": true, "standby": true}),
            &["It looks for the hubs above it, and serves if none answers."][..],
            &[][..],
        ),
        (
            "a standby hub with a forwarder",
            "",
            json!({"hub": true, "standby": true, "hub_device": "deck", "port": 8764, "forwarder": {"endpoint": "198.51.100.9:8764", "error": "the hub is not running"}}),
            &["stands by as its client"][..],
            &["this device is the hub", "not running"][..],
        ),
        (
            "relay, through",
            "",
            json!({"through": true, "relay": {"endpoint": "r:1", "connected": true, "online": ["a"]}}),
            &["connected to the relay at r:1 and through it to other devices."][..],
            &[][..],
        ),
        (
            "relay, alone",
            "",
            json!({"relay": {"endpoint": "r:1", "connected": true}}),
            &["no other device of the group is there now."][..],
            &[][..],
        ),
        (
            "relay, with others",
            "",
            json!({"relay": {"endpoint": "r:1", "connected": true, "online": ["a", "b"]}}),
            &["with 2 other devices of the group there."][..],
            &[][..],
        ),
        (
            "relay, connecting",
            "",
            json!({"relay": {"endpoint": "r:1"}}),
            &["connecting to the relay at r:1."][..],
            &[][..],
        ),
        (
            "relay, failed, debug",
            "1",
            json!({"relay": {"endpoint": "r:1", "error": "the relay is full", "detail": "quota"}}),
            &["not connected to the relay at r:1: the relay is full.", "quota"][..],
            &[][..],
        ),
        (
            "relay, failed, release",
            "0",
            json!({"relay": {"endpoint": "r:1", "error": "the relay is full", "detail": "quota"}}),
            &[][..],
            &["quota"][..],
        ),
        ("waiting for the hub", "", json!({}), &["waiting to meet the group's hub on the local network"][..], &[][..]),
        (
            "through the tunnel",
            "",
            json!({"hub_device": "deck", "through": true}),
            &["connected to the hub deck through the tunnel."][..],
            &[][..],
        ),
        (
            "over VLESS",
            "",
            json!({"hub_device": "deck", "vless": true}),
            &["reached over VLESS through its forwarder", "the tunnel goes inside VLESS"][..],
            &[][..],
        ),
        (
            "a problem, keys in files",
            "0",
            json!({"hub_device": "abc", "endpoints": ["203.0.113.7:8764"], "keys_in_file": true, "error": "the hub did not answer at 203.0.113.7:8764", "detail": "i/o timeout"}),
            &["the hub did not answer"][..],
            &["keys in files", "i/o timeout"][..],
        ),
    ] {
        let mut env = vec![];
        if !debug.is_empty() {
            env.push(("CBB_DEBUG", debug));
        }
        let r = run_with(&dir, &["global"], "", always(in_group(json!({"away": away})), b""), &env);
        assert_eq!(r.code, 0, "{name}: {:?}", r.stderr);
        for w in want {
            assert!(r.stdout.contains(w), "{name}: no {w:?} in {:?}", r.stdout);
        }
        for w in not {
            assert!(!r.stdout.contains(w), "{name}: {w:?} in {:?}", r.stdout);
        }
    }
    let r = run_in(&dir, &["global"], "", in_group(json!({})), b"");
    want("off", &r, 0, "Sync over the internet: off", "");
    let _ = std::fs::remove_dir_all(&dir);
}

/// cbb global's commands. The project's own servers are a name that needs
/// DNS, which global_cli's project_servers and addresses check without the
/// network; these cases name addresses.
#[test]
fn global_commands() {
    let away = |a: Value| in_group(json!({ "away": a }));
    run_cases(
        "global",
        vec![
            Case {
                name: "status",
                args: &["global"],
                answer: away(json!({"hub_device": "deck", "through": true})),
                sent: Some(("status", None)),
                stdout: "connected to the hub deck",
                ..Case::default()
            },
            Case {
                name: "status in no group",
                args: &["global"],
                answer: status(json!({})),
                sent: Some(("status", None)),
                code: 1,
                stderr: "in no group",
                ..Case::default()
            },
            Case {
                name: "on, declined",
                args: &["global", "on"],
                stdin: "no\n",
                code: 1,
                stdout: "Nothing changed.",
                ..Case::default()
            },
            Case {
                name: "on",
                args: &["global", "on"],
                stdin: "yes\n",
                answer: away(json!({})),
                sent: Some(("away", Some(|s| s.s("name") == "on" && s.b("consent")))),
                stdout: "waiting to meet the group's hub",
                ..Case::default()
            },
            Case {
                name: "off elsewhere",
                args: &["global", "off", "-on", "tv"],
                sent: Some(("away", Some(|s| s.s("name") == "off" && s.s("device") == "tv"))),
                ..Case::default()
            },
            Case {
                name: "hub",
                args: &[
                    "global",
                    "hub",
                    "-port",
                    "9000",
                    "-firewall",
                    "no",
                    "-no-obfuscate",
                    "-no-vless",
                    "203.0.113.7:9000",
                ],
                answer: away(json!({"hub": true, "port": 9000, "endpoints": ["203.0.113.7:9000"]})),
                sent: Some((
                    "away",
                    Some(|s| {
                        s.s("name") == "hub"
                            && s.i("port") == 9000
                            && s.b("obfuscate_off")
                            && s.b("vless_off")
                            && s.list("addrs") == ["203.0.113.7:9000"]
                    }),
                )),
                stdout: "The hub does not have to stay on.",
                ..Case::default()
            },
            Case {
                name: "hub through a forwarder",
                args: &[
                    "global",
                    "hub",
                    "-firewall",
                    "no",
                    "-forwarder",
                    "198.51.100.9:8764",
                    "-forwarder-key",
                    "KEY",
                    "-no-vless",
                ],
                sent: Some((
                    "away",
                    Some(|s| {
                        s.s("forwarder") == "198.51.100.9:8764"
                            && s.s("forwarder_key") == "KEY"
                            && s.b("vless_off")
                            && !s.b("obfuscate_off")
                            && s.list("addrs").is_empty()
                    }),
                )),
                ..Case::default()
            },
            Case {
                name: "the project's forwarder takes no key",
                args: &["global", "hub", "-forwarder", "default", "-forwarder-key", "K"],
                code: 1,
                stderr: "takes no -forwarder-key",
                ..Case::default()
            },
            Case {
                name: "default is no key of another forwarder",
                args: &["global", "hub", "-forwarder", "198.51.100.9:8764", "-forwarder-key", "default"],
                code: 1,
                stderr: "goes with -forwarder default",
                ..Case::default()
            },
            Case {
                name: "hub with sync over the internet, declined",
                args: &["global", "hub", "-away-on", "203.0.113.7:9000"],
                stdin: "no\n",
                code: 1,
                stdout: "Nothing changed.",
                ..Case::default()
            },
            Case {
                name: "hub off",
                args: &["global", "hub", "off"],
                answer: away(json!({})),
                sent: Some(("away", Some(|s| s.s("name") == "hub-off" && s.s("device").is_empty() && !s.b("force")))),
                stdout: "no hub of the group any more",
                ..Case::default()
            },
            Case {
                name: "hub off anyway elsewhere",
                args: &["global", "hub", "off", "-on", "desk", "-yes"],
                sent: Some(("away", Some(|s| s.s("name") == "hub-off" && s.s("device") == "desk" && s.b("force")))),
                stdout: "desk is no hub of the group any more.",
                ..Case::default()
            },
            Case {
                name: "hub off takes no address",
                args: &["global", "hub", "off", "203.0.113.8:8764"],
                code: 2,
                ..Case::default()
            },
            Case {
                name: "hub elsewhere at an address",
                args: &["global", "hub", "-on", "desk", "203.0.113.8:8764"],
                sent: Some((
                    "away",
                    Some(|s| {
                        s.s("name") == "hub"
                            && s.s("device") == "desk"
                            && s.s("forwarder").is_empty()
                            && s.list("addrs") == ["203.0.113.8:8764"]
                    }),
                )),
                stdout: "desk is a hub of the group now.",
                ..Case::default()
            },
            Case {
                name: "hub elsewhere takes none of this hub's settings",
                args: &["global", "hub", "-on", "desk", "-no-obfuscate"],
                code: 2,
                stderr: "-on takes only",
                ..Case::default()
            },
            Case {
                name: "hub with the strict networks' switches",
                args: &["global", "hub", "-firewall", "no", "-keep", "-obfuscate", "-vless"],
                sent: Some((
                    "away",
                    Some(|s| {
                        s.s("name") == "hub"
                            && s.b("keep")
                            && s.b("obfuscate_on")
                            && s.b("vless_on")
                            && !s.b("obfuscate_off")
                            && !s.b("vless_off")
                    }),
                )),
                ..Case::default()
            },
            Case {
                name: "another device's hub takes no strict networks' switch",
                args: &["global", "hub", "-on", "mac", "-vless"],
                code: 2,
                stderr: "its own settings stay its own",
                ..Case::default()
            },
            Case {
                name: "hub keeps its settings",
                args: &["global", "hub", "-firewall", "no", "-keep", "-no-obfuscate"],
                sent: Some((
                    "away",
                    Some(|s| {
                        s.s("name") == "hub"
                            && s.b("keep")
                            && s.b("obfuscate_off")
                            && s.s("forwarder").is_empty()
                            && s.list("addrs").is_empty()
                    }),
                )),
                ..Case::default()
            },
            Case {
                name: "-keep is for this hub",
                args: &["global", "hub", "-on", "desk", "-keep"],
                code: 2,
                stderr: "-keep changes this hub",
                ..Case::default()
            },
            Case {
                name: "hub with a strange firewall",
                args: &["global", "hub", "-firewall", "maybe", "a:1"],
                code: 2,
                ..Case::default()
            },
            Case {
                name: "move",
                args: &["global", "move", "desk", "203.0.113.8:8764"],
                sent: Some(("away", Some(|s| s.s("device") == "desk" && s.list("addrs") == ["203.0.113.8:8764"]))),
                ..Case::default()
            },
            Case {
                name: "move without a device",
                args: &["global", "move", "-forwarder", "x:1"],
                code: 2,
                ..Case::default()
            },
            Case {
                name: "relay, declined",
                args: &["global", "relay", "198.51.100.9:8765", "-key", "K"],
                stdin: "no\n",
                answer: away(json!({})),
                code: 1,
                stdout: "A blind relay is a meeting point",
                ..Case::default()
            },
            Case {
                name: "relay",
                args: &["global", "relay", "-key", "K", "-yes", "198.51.100.9:8765"],
                sent: Some((
                    "away",
                    Some(|s| s.s("relay") == "198.51.100.9:8765" && s.s("relay_key") == "K" && s.b("consent")),
                )),
                ..Case::default()
            },
            Case {
                name: "relay without a key",
                args: &["global", "relay", "198.51.100.9:8765"],
                code: 2,
                ..Case::default()
            },
            Case {
                name: "relay off",
                args: &["global", "relay", "off"],
                sent: Some(("away", Some(|s| s.s("relay") == "off" && !s.b("consent")))),
                ..Case::default()
            },
            Case {
                name: "the project's relay takes no key",
                args: &["global", "relay", "default", "-key", "K"],
                code: 2,
                stderr: "takes no -key",
                ..Case::default()
            },
            Case {
                name: "default is no key of another relay",
                args: &["global", "relay", "198.51.100.9:8765", "-key", "default"],
                code: 2,
                stderr: "goes with the project's relay",
                ..Case::default()
            },
            Case {
                name: "on, no answer on standard input",
                args: &["global", "on"],
                code: 1,
                stderr: "no answer on standard input",
                ..Case::default()
            },
            Case {
                name: "forward-only for this device",
                args: &["global", "hub", "-forward-only", "203.0.113.7:9000"],
                code: 2,
                stderr: "-forward-only goes with -on DEVICE",
                ..Case::default()
            },
            Case {
                name: "away-on with keep",
                args: &["global", "hub", "-away-on", "-keep"],
                code: 2,
                stderr: "-away-on comes with making this device a hub",
                ..Case::default()
            },
            Case {
                name: "a switch given false, and the addresses after --",
                args: &["global", "hub", "-no-vless=false", "-no-obfuscate=1", "--", "203.0.113.7:9000"],
                answer: away(json!({})),
                sent: Some((
                    "away",
                    Some(|s| {
                        s.s("name") == "hub"
                            && !s.b("vless_off")
                            && s.b("obfuscate_off")
                            && s.list("addrs") == ["203.0.113.7:9000"]
                    }),
                )),
                ..Case::default()
            },
            Case {
                name: "a switch given what is no truth value",
                args: &["global", "hub", "-keep=maybe"],
                code: 2,
                stderr: "usage: cbb global",
                ..Case::default()
            },
            Case {
                name: "a port that is no number",
                args: &["global", "hub", "-port", "high", "203.0.113.7:9000"],
                code: 2,
                stderr: "usage: cbb global",
                ..Case::default()
            },
            Case { name: "allow with an argument", args: &["global", "allow", "x"], code: 2, ..Case::default() },
            Case { name: "on with an argument", args: &["global", "on", "x"], code: 2, ..Case::default() },
            Case {
                name: "refused",
                args: &["global", "on"],
                stdin: "yes\n",
                answer: err("this device is in no group"),
                sent: Some(("away", None)),
                code: 1,
                stderr: "in no group",
                ..Case::default()
            },
            Case {
                name: "unknown",
                args: &["global", "sideways"],
                code: 2,
                stderr: "usage: cbb global",
                ..Case::default()
            },
        ],
    );
}

/// cbb invite writes the invitation to a file of its own, asks before each
/// device that uses it, and deletes the file at the end.
#[test]
fn invite() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let dir = tempdir("invite");
    let out = dir.join("guest.cbb");
    let seen = Arc::new(Mutex::new(None::<String>));
    let answers = Arc::new(AtomicUsize::new(0));
    let (o, sn, n) = (out.clone(), seen.clone(), answers.clone());
    let joining = json!({"joining": {"id": "0123456789abcdef", "name": "stranger", "os": "linux", "fingerprint": "sha256:00112233445566778899"}});
    let h = handler(move |s| match s.op() {
        "invite" => {
            vec![(json!({"invite": "the-invitation", "expires": 3600}), Vec::new()), (joining.clone(), Vec::new())]
        }
        "answer" => {
            // The command wrote the file before it read what came.
            sn.lock().unwrap().get_or_insert_with(|| std::fs::read_to_string(&o).unwrap_or_default());
            if n.fetch_add(1, Ordering::SeqCst) == 0 {
                vec![(joining.clone(), Vec::new())]
            } else {
                vec![done(json!({"name": "stranger"}))]
            }
        }
        _ => vec![done(json!({}))],
    });
    let r = run_with(&dir, &["invite", "-for", "2h", "-o", out.to_str().unwrap()], "no\nyes\n", h, &[]);
    assert_eq!(r.code, 0, "{:?} {:?}", r.stdout, r.stderr);
    let inv = r.sent.iter().find(|s| s.op() == "invite").expect("no invite");
    assert_eq!(inv.i("expires"), 7200, "{:?}", inv.h);
    let a: Vec<&Sent> = r.sent.iter().filter(|s| s.op() == "answer").collect();
    assert!(
        a.len() == 2 && !a[0].b("consent") && a[1].b("consent"),
        "the answers: {:?}",
        a.iter().map(|s| &s.h).collect::<Vec<_>>()
    );
    assert_eq!(seen.lock().unwrap().as_deref(), Some("the-invitation\n"));
    assert!(!out.exists(), "the invitation file is still there");
    for w in [
        format!("cbb pair -invite {}", out.display()),
        "stranger (Linux, device 0123456789abcdef) used the invitation".into(),
        "Not admitted.".into(),
        "stranger joined the group.".into(),
    ] {
        assert!(r.stdout.contains(&w), "no {w:?} in {:?}", r.stdout);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn invite_refusals() {
    let dir = tempdir("invite-taken");
    let existing = dir.join("taken.cbb");
    std::fs::write(&existing, "mine").unwrap();
    let path = leak(existing.to_str().unwrap().to_string());
    run_cases(
        "invite-refusals",
        vec![
            Case {
                name: "more than a day",
                args: &["invite", "-for", "25h"],
                code: 2,
                stderr: "valid for up to 24h",
                ..Case::default()
            },
            Case { name: "no time", args: &["invite", "-for", "0s"], code: 2, ..Case::default() },
            Case { name: "an argument", args: &["invite", "x"], code: 2, ..Case::default() },
            Case {
                name: "refused",
                args: &["invite"],
                answer: err("only an admin invites"),
                sent: Some(("invite", None)),
                code: 1,
                stderr: "only an admin invites",
                ..Case::default()
            },
            // A file already there is never overwritten.
            Case {
                name: "the file is there",
                args: leak_args(&["invite", "-o", path]),
                answer: json!({"invite": "x", "expires": 60}),
                sent: Some(("invite", None)),
                code: 1,
                stderr: "writing the invitation",
                ..Case::default()
            },
        ],
    );
    assert_eq!(std::fs::read_to_string(&existing).unwrap(), "mine");
    let _ = std::fs::remove_dir_all(&dir);
}

fn leak_args(a: &[&'static str]) -> &'static [&'static str] {
    Box::leak(a.to_vec().into_boxed_slice())
}

#[test]
fn config_command() {
    let media = || in_group(json!({"media": {"max_copy": 200 << 20, "max_copy_away": 20 << 20}}));
    run_cases(
        "config",
        vec![
            Case {
                name: "show",
                args: &["config"],
                answer: media(),
                sent: Some(("config", Some(|s| s.s("name").is_empty() && s.s("value").is_empty()))),
                stdout: "max-copy       200 MiB",
                ..Case::default()
            },
            Case {
                name: "set",
                args: &["config", "max-copy-away", "20MiB"],
                answer: media(),
                sent: Some(("config", Some(|s| s.s("name") == "max-copy-away" && s.s("value") == "20MiB"))),
                stdout: "max-copy-away  20 MiB",
                ..Case::default()
            },
            Case {
                name: "in no group",
                args: &["config"],
                sent: Some(("config", None)),
                code: 1,
                stderr: "in no group",
                ..Case::default()
            },
            Case {
                name: "refused",
                args: &["config", "max-copy", "lots"],
                answer: err("not a size"),
                sent: Some(("config", None)),
                code: 1,
                stderr: "not a size",
                ..Case::default()
            },
            Case {
                name: "one argument",
                args: &["config", "max-copy"],
                code: 2,
                stderr: "usage: cbb config",
                ..Case::default()
            },
        ],
    );
}

/// The flags of cbb update that are refused before it looks at anything on
/// the system.
#[test]
fn update_usage() {
    run_cases(
        "update",
        vec![
            Case {
                name: "unknown flag",
                args: &["update", "-now"],
                code: 2,
                stderr: "usage: cbb update",
                ..Case::default()
            },
            // There is no -to: cbb update takes no version.
            Case { name: "-to", args: &["update", "-to"], code: 2, stderr: "usage: cbb update", ..Case::default() },
            Case {
                name: "-auto maybe",
                args: &["update", "-auto", "maybe"],
                code: 2,
                stderr: "usage: cbb update -auto [on|off]",
                ..Case::default()
            },
            Case {
                name: "-installed-by a stranger",
                args: &["update", "-installed-by", "snap"],
                code: 2,
                stderr: "usage: cbb update -installed-by get",
                ..Case::default()
            },
            Case {
                name: "two modes",
                args: &["update", "-check", "-auto", "on"],
                code: 2,
                stderr: "usage: cbb update",
                ..Case::default()
            },
            Case {
                name: "check and timer",
                args: &["update", "-check", "-timer"],
                code: 2,
                stderr: "usage: cbb update",
                ..Case::default()
            },
            Case {
                name: "mirror and to",
                args: &["update", "-mirror", "-to", "0.6.1"],
                code: 2,
                stderr: "usage: cbb update",
                ..Case::default()
            },
        ],
    );
}

/// What cbb status says when the records stop the exchange: the stop, each
/// conflict with what ends it, and the records of a later version.
#[test]
fn stop_lines() {
    let dir = tempdir("stop");
    let st = json!({"os": "linux", "device": "d1", "group": "g1", "stop": "full", "newer": 2,
    "conflicts": [{"kind": "admins", "devices": ["Laptop", "Desk"]}, {"kind": "two_histories", "devices": ["Pi"]}]});
    let r = run_in(&dir, &["status"], "", status(st), b"");
    for w in [
        "exchange records only",
        "Laptop, Desk",
        "cbb remove NAME",
        "Pi signed two histories",
        "cbb resolve",
        "2 records of a later version",
    ] {
        assert!(r.stdout.contains(w), "no {w:?} in {:?}", r.stdout);
    }
    let r = run_in(
        &dir,
        &["status"],
        "",
        status(json!({"os": "linux", "device": "d1", "group": "g1", "stop": "secrets"})),
        b"",
    );
    assert!(r.stdout.contains("no secrets"), "{:?}", r.stdout);
    let r = run_in(&dir, &["status"], "", status(json!({"os": "linux", "device": "d1", "group": "g1"})), b"");
    assert!(!r.stdout.contains("stopped") && !r.stdout.contains("conflict"), "{:?}", r.stdout);
    let _ = std::fs::remove_dir_all(&dir);
}

/// cbb pair -qr admitted a device that waited for the group to dial it,
/// which is gone on 0.6 (D-119): it says so, reads nothing and sends
/// nothing to the service.
#[test]
fn pair_qr_is_gone() {
    let dir = tempdir("pair-qr");
    let r = run_with(&dir, &["pair", "-qr"], "123456\n", group_then("g1", |_| vec![done(json!({}))]), &[]);
    let _ = std::fs::remove_dir_all(&dir);
    want("pair -qr", &r, 1, "", "no device waits for the group to dial it");
    assert!(!r.sent.iter().any(|s| s.op() == "pair"), "pair -qr sent {:?}", ops(&r));
}

/// The service's side of cbb copy FILE: it takes the copy-media request, its
/// parts and their bytes, and answers once the last part came (with refused
/// as the error, if any).
fn copy_service(refused: &'static str) -> Handler {
    handler(move |s| match (s.op(), s.b("done")) {
        ("part", true) if refused.is_empty() => vec![done(json!({}))],
        ("part", true) => vec![done(err(refused))],
        _ => vec![],
    })
}

/// What cbb copy sent: the text alternative and each part with its bytes.
fn copied(r: &Run) -> (String, Vec<(Value, Vec<u8>)>) {
    let text = r.sent.iter().find(|s| s.op() == "copy_media").map(text).unwrap_or_default();
    let mut parts: Vec<(Value, Vec<u8>)> = Vec::new();
    for s in &r.sent {
        match s.op() {
            "part" if !s.b("done") => parts.push((s.h["part"].clone(), Vec::new())),
            "data" => parts.last_mut().expect("bytes before a part").1.extend_from_slice(&s.payload),
            _ => {}
        }
    }
    (text, parts)
}

#[test]
fn copy_files() {
    let dir = tempdir("copy-files");
    let write = |name: &str, body: &str| {
        let p = dir.join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, body).unwrap();
        p.to_str().unwrap().to_string()
    };
    let notes = write("notes.txt", "hello");
    write("photos/a.jpg", "jpeg bytes");
    write("photos/deep/b.jpg", "more bytes");
    let photos = dir.join("photos").to_str().unwrap().to_string();

    let r = run_with(&dir, &["copy", "-text", "alt", &notes], "", copy_service(""), &[]);
    want("copy FILE", &r, 0, "Copied notes.txt (5 bytes) to the group.", "");
    let (text, parts) = copied(&r);
    assert!(
        text == "alt" && parts.len() == 1 && parts[0].0["path"] == "notes.txt" && parts[0].1 == b"hello",
        "{text:?} {parts:?}"
    );

    let r = run_with(&dir, &["copy", &photos, &notes], "", copy_service(""), &[]);
    want("copy DIR FILE", &r, 0, "Copied 3 files in 2 folders", "");
    let (_, parts) = copied(&r);
    let body = |p: &str| parts.iter().find(|(h, _)| h["path"] == p).map(|(_, b)| b.clone()).unwrap_or_default();
    assert!(body("photos/deep/b.jpg") == b"more bytes" && body("photos/a.jpg") == b"jpeg bytes", "{parts:?}");

    let r = run_with(&dir, &["copy", "-type", "JPG", &notes], "", copy_service(""), &[]);
    want("copy -type", &r, 0, "Copied the image/jpeg (5 bytes)", "");
    let (_, parts) = copied(&r);
    assert!(parts.len() == 1 && parts[0].0["type"] == "image/jpeg" && parts[0].1 == b"hello", "{parts:?}");

    let r = run_with(&dir, &["copy", &notes], "", copy_service("this device sends copies of at most 1 MiB"), &[]);
    want("a refused copy", &r, 1, "", "at most 1 MiB");

    for (what, args, code, stderr) in [
        ("-type with two files", vec!["copy", "-type", "png", &notes, &notes], 2, "takes one file"),
        ("-type of a stranger", vec!["copy", "-type", "webp", &notes], 2, "-type is png, jpeg, gif or html"),
        ("-type of a folder", vec!["copy", "-type", "html", &photos], 1, "is not a file"),
        ("-type of nothing", vec!["copy", "-type", "png", "none"], 1, ""),
        ("a special file", vec!["copy", "/dev/null"], 1, "/dev/null is not a file or a folder"),
    ] {
        let r = run_with(&dir, &args, "", copy_service(""), &[]);
        want(what, &r, code, "", stderr);
        assert!(r.sent.is_empty(), "{what}: sent {:?}", ops(&r));
    }

    // A link in a folder is neither followed nor sent, and cbb says so.
    std::os::unix::fs::symlink(&notes, dir.join("photos/link.txt")).unwrap();
    let r = run_with(&dir, &["copy", &photos], "", copy_service(""), &[]);
    want("a folder with a link", &r, 0, "Copied 2 files", "left out 1 links and special files");
    let (_, parts) = copied(&r);
    assert!(!parts.iter().any(|(h, _)| h["path"] == "photos/link.txt"), "{parts:?}");

    // cbb paste -on DEVICE -image FILE copies the image, then pastes the
    // group's copy there; -image takes a .png or .jpg file alone.
    let shot = write("shot.PNG", "png bytes");
    let paste_on = || {
        handler(|s| match (s.op(), s.b("done")) {
            ("part", true) | ("paste_on", _) => vec![done(json!({}))],
            _ => vec![],
        })
    };
    let r = run_with(&dir, &["paste", "-on", "desk", "-image", &shot], "", paste_on(), &[]);
    want("paste -on -image", &r, 0, "Pasted on desk.", "");
    let (_, parts) = copied(&r);
    assert!(parts.len() == 1 && parts[0].0["type"] == "image/png" && parts[0].1 == b"png bytes", "{parts:?}");
    let pasted = r.sent.iter().find(|s| s.op() == "paste_on").expect("a paste_on");
    assert!(pasted.s("kind") == "media" && pasted.s("device") == "desk", "{:?}", pasted.h);
    let r = run_with(&dir, &["paste", "-on", "desk", "-image", &notes], "", paste_on(), &[]);
    want("paste -on -image of a text", &r, 1, "", "-image takes a .png or .jpg file");
    assert!(r.sent.is_empty(), "sent {:?}", ops(&r));
    // At a terminal cbb pastes this device's clipboard there, a secret as one.
    let clipboard = handler(|s| match s.op() {
        "paste" => vec![(json!({"kind": "secret", "done": true}), b"pw".to_vec())],
        _ => vec![done(json!({}))],
    });
    let r = run_tty(&dir, &["paste", "-on", "desk"], "", clipboard);
    want("paste -on at a terminal", &r, 0, "Pasted on desk.", "");
    let pasted = r.sent.iter().find(|s| s.op() == "paste_on").expect("a paste_on");
    assert!(pasted.s("kind") == "secret" && pasted.payload == b"pw", "{:?}", pasted.h);
    let _ = std::fs::remove_dir_all(&dir);
}

/// cbb paste -o saves what the service sends, never over a file that is
/// there; a paste that fails takes away what it made.
#[test]
fn paste_files() {
    let dir = tempdir("paste-files");
    let out = dir.join("out");
    std::fs::create_dir(&out).unwrap();
    let o = out.to_str().unwrap().to_string();
    let serve = |parts: Vec<(Value, &'static [u8])>| {
        handler(move |s| {
            if s.op() != "paste_media" {
                return vec![];
            }
            let mut a = vec![(json!({}), Vec::new())];
            for (h, b) in &parts {
                a.push((h.clone(), b.to_vec()));
            }
            a.push(done(json!({})));
            a
        })
    };
    let part = |p: Value| (json!({ "part": p }), &b""[..]);
    let data = |b: &'static [u8]| (json!({}), b);
    let r = run_with(
        &dir,
        &["paste", "-o", &o],
        "",
        serve(vec![
            part(json!({"path": "docs", "dir": true})),
            part(json!({"path": "docs/a.txt", "size": 3})),
            data(b"abc"),
            part(json!({"type": "image/png", "size": 2})),
            data(b"pn"),
        ]),
        &[],
    );
    want("paste -o", &r, 0, "", "");
    assert_eq!(std::fs::read(out.join("docs/a.txt")).unwrap(), b"abc");
    assert_eq!(std::fs::read(out.join("image.png")).unwrap(), b"pn");
    assert_eq!(r.stdout, format!("{}\n{}\n", out.join("docs").display(), out.join("image.png").display()));

    // Again: image.png is there now, so nothing is replaced and what the
    // second paste made is taken away.
    let r = run_with(
        &dir,
        &["paste", "-o", &o],
        "",
        serve(vec![
            part(json!({"path": "b.txt", "size": 1})),
            data(b"b"),
            part(json!({"type": "image/png", "size": 2})),
            data(b"xx"),
        ]),
        &[],
    );
    assert_eq!(r.code, 1, "paste -o over a file: {:?}", r.stderr);
    assert_eq!(std::fs::read(out.join("image.png")).unwrap(), b"pn");
    assert!(!out.join("b.txt").exists(), "the failed paste left b.txt");
    let a = out.join("docs/a.txt");
    let r = run_in(&dir, &["paste", "-o", a.to_str().unwrap()], "", json!({}), b"");
    want("paste -o FILE", &r, 1, "", "is not a folder");
    let _ = std::fs::remove_dir_all(&dir);
}

/// What cbb status says of a copy of images or files: why the last one was
/// not fetched.
#[test]
fn media_lines() {
    let dir = tempdir("media-lines");
    let media = json!({"max_copy": 1, "max_copy_away": 1, "failed": "it is larger than 1 MiB"});
    let r = run_in(
        &dir,
        &["status"],
        "",
        status(json!({"os": "linux", "device": "d1", "group": "g1", "media": media})),
        b"",
    );
    let line = "The last copy of images or files was not fetched: it is larger than 1 MiB.";
    assert!(r.stdout.contains(line), "no {line:?} in {:?}", r.stdout);
    let r = run_in(
        &dir,
        &["status"],
        "",
        status(json!({"os": "linux", "device": "d1", "group": "g1", "media": {"max_copy": 1, "max_copy_away": 1}})),
        b"",
    );
    assert!(!r.stdout.contains("not fetched"), "{:?}", r.stdout);
    let _ = std::fs::remove_dir_all(&dir);
}

/// cbb global off asks first on a device that reaches its hub only through
/// the tunnel: its new keys would reach the hub only on the local network.
#[test]
fn global_off_away() {
    let through = || in_group(json!({"away": {"hub_device": "deck", "through": true}}));
    run_cases(
        "global-off",
        vec![
            Case {
                name: "off, answered no",
                args: &["global", "off"],
                stdin: "no\n",
                answer: through(),
                code: 1,
                stdout: "only once it is on the local network",
                ..Case::default()
            },
            Case {
                name: "off -yes",
                args: &["global", "off", "-yes"],
                answer: through(),
                sent: Some(("away", Some(|s| s.s("name") == "off"))),
                ..Case::default()
            },
        ],
    );
}

/// The program's own words: no command, version, help, an unknown command,
/// the program's name typed twice, and -h after a command.
#[test]
fn run_basics() {
    run_cases(
        "run",
        vec![
            Case { name: "no command", args: &[], code: 2, stderr: "Usage: cbb", ..Case::default() },
            Case { name: "version", args: &["version"], stdout: "cbb ", ..Case::default() },
            Case { name: "version flag", args: &["--version"], stdout: "cbb ", ..Case::default() },
            Case { name: "help", args: &["help"], stdout: "Usage: cbb", ..Case::default() },
            Case { name: "help flag", args: &["-h"], stdout: "Usage: cbb", ..Case::default() },
            Case {
                name: "help advanced",
                args: &["help", "advanced"],
                stdout: "Admins (on the group's main device",
                ..Case::default()
            },
            Case { name: "help all", args: &["help", "all"], stdout: "Rarely needed\n  resolve", ..Case::default() },
            Case {
                name: "help one command",
                args: &["help", "global"],
                stdout: "  global hubs <name or ID>...",
                ..Case::default()
            },
            Case {
                name: "help an unknown command",
                args: &["help", "frobnicate"],
                code: 1,
                stderr: "no command \"frobnicate\"; cbb help all lists every command",
                ..Case::default()
            },
            Case {
                name: "help two topics",
                args: &["help", "all", "pair"],
                code: 2,
                stderr: "usage: cbb help",
                ..Case::default()
            },
            Case {
                name: "unknown command",
                args: &["frobnicate"],
                code: 2,
                stderr: "unknown command \"frobnicate\"; cbb help lists the commands",
                ..Case::default()
            },
            Case {
                name: "cbb twice",
                args: &["cbb", "status"],
                code: 2,
                stderr: "the command comes right after the program: cbb status",
                ..Case::default()
            },
            Case {
                name: "remove -h",
                args: &["remove", "-h"],
                code: 2,
                stderr: "usage: cbb remove",
                ..Case::default()
            },
            Case {
                name: "takeover -help",
                args: &["takeover", "-help"],
                code: 2,
                stderr: "usage: cbb takeover",
                ..Case::default()
            },
            Case {
                name: "freeze --help",
                args: &["freeze", "--help"],
                code: 2,
                stderr: "usage: cbb freeze",
                ..Case::default()
            },
            Case {
                name: "unfreeze -h",
                args: &["unfreeze", "-h"],
                code: 2,
                stderr: "usage: cbb unfreeze",
                ..Case::default()
            },
        ],
    );
}

/// cbb own-command writes the user's own command in the user's settings
/// folder, refuses a link there, and under sudo writes only as the user
/// who ran it: what that user cannot write stays unwritten.
#[test]
fn own_command_as_the_user() {
    let dir = tempdir("own-command");
    // The user's settings folder for a home (actions::user_config_dir): on
    // a Mac ~/Library/Application Support; elsewhere XDG_CONFIG_HOME, set
    // here so the runner's own does not count.
    let settings = |home: &Path| -> (PathBuf, Vec<(&'static str, String)>) {
        if cfg!(target_os = "macos") {
            (home.join("Library/Application Support"), vec![("HOME", home.to_str().unwrap().to_string())])
        } else {
            let c = home.join(".config");
            let v = c.to_str().unwrap().to_string();
            (c, vec![("XDG_CONFIG_HOME", v)])
        }
    };
    let (config, env) = settings(&dir);
    let env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let none = || always(json!({}), b"");
    let r = run_with(&dir, &["own-command", "backup", "--", "/usr/local/bin/backup", "--quick"], "", none(), &env);
    want("own-command", &r, 0, "", "");
    let raw: Value = serde_json::from_slice(&std::fs::read(config.join("cbb/own-actions.json")).unwrap()).unwrap();
    assert_eq!(raw["backup"], json!(["/usr/local/bin/backup", "--quick"]));
    let r = run_with(&dir, &["own-command", "backup", "--"], "", none(), &env);
    want("own-command removing", &r, 0, "", "");
    let raw: Value = serde_json::from_slice(&std::fs::read(config.join("cbb/own-actions.json")).unwrap()).unwrap();
    assert!(raw.get("backup").is_none());
    let r = run_with(&dir, &["own-command", "backup"], "", none(), &env);
    assert_eq!(r.code, 2, "{}", r.stderr);

    // A link in place of the folder is not followed.
    let elsewhere = dir.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let (linked, env) = settings(&dir.join("linked"));
    let env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (*k, v.as_str())).collect();
    std::fs::create_dir_all(&linked).unwrap();
    std::os::unix::fs::symlink(&elsewhere, linked.join("cbb")).unwrap();
    let r = run_with(&dir, &["own-command", "backup", "--", "/usr/bin/true"], "", none(), &env);
    assert_ne!(r.code, 0);
    assert!(!elsewhere.join("own-actions.json").exists());

    // As root under sudo, the write is the other user's: nobody cannot
    // create a folder in its own (missing) home, and root does not either.
    // SAFETY: geteuid has no preconditions.
    if unsafe { libc::geteuid() } == 0 {
        let home = Path::new("/nonexistent");
        if !home.exists() {
            let env = [("SUDO_USER", "nobody"), ("SUDO_UID", "65534"), ("SUDO_GID", "65534")];
            let r = run_with(&dir, &["own-command", "backup", "--", "/usr/bin/true"], "", none(), &env);
            assert_ne!(r.code, 0, "{}", r.stderr);
            assert!(!home.exists());
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// cbb own-paste-consent writes the user's consent to a remote paste's
/// Enter and to pasting when the lock cannot be told (docs/apps.md, remote
/// paste) in the user's settings folder, where the session's helper reads
/// it; a word it does not know is a usage error.
#[test]
fn own_paste_consent_as_the_user() {
    let dir = tempdir("own-paste-consent");
    let (config, env): (PathBuf, Vec<(&str, String)>) = if cfg!(target_os = "macos") {
        (dir.join("Library/Application Support"), vec![("HOME", dir.to_str().unwrap().to_string())])
    } else {
        let c = dir.join(".config");
        let v = c.to_str().unwrap().to_string();
        (c, vec![("XDG_CONFIG_HOME", v)])
    };
    let env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let none = || always(json!({}), b"");
    let read =
        || -> Value { serde_json::from_slice(&std::fs::read(config.join("cbb/paste-consent.json")).unwrap()).unwrap() };
    let r = run_with(&dir, &["own-paste-consent", "enter", "no-lock-check"], "", none(), &env);
    want("own-paste-consent", &r, 0, "", "");
    assert_eq!((read()["enter"].clone(), read()["no_lock_check"].clone()), (json!(true), json!(true)));
    let r = run_with(&dir, &["own-paste-consent", "enter"], "", none(), &env);
    want("own-paste-consent enter", &r, 0, "", "");
    assert_eq!((read()["enter"].clone(), read()["no_lock_check"].clone()), (json!(true), json!(false)));
    let r = run_with(&dir, &["own-paste-consent", "always"], "", none(), &env);
    assert_eq!(r.code, 2, "{}", r.stderr);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The ZX Spectrum Next's commands (member/README.md, "ZX Spectrum Next"):
/// each answer ends in one status line, CBBOK or CBBERR.
#[test]
fn next_commands() {
    run_cases(
        "next",
        vec![
            Case {
                name: "next paste",
                args: &["next", "paste"],
                payload: b"Hi",
                sent: Some(("paste", None)),
                stdout: "CBB1 2 4d170e0e\rHi\rCBBOK\r",
                ..Case::default()
            },
            Case {
                name: "next paste -max",
                args: &["next", "paste", "-max", "1"],
                payload: b"Hi",
                sent: Some(("paste", None)),
                stdout: "CBB1 1 ",
                ..Case::default()
            },
            Case {
                name: "next paste -max not a number",
                args: &["next", "paste", "-max", "x"],
                code: 1,
                stdout: "CBBERR the -max value is a number",
                ..Case::default()
            },
            Case {
                name: "next paste refused",
                args: &["next", "paste"],
                answer: err("no text yet\nsecond line"),
                sent: Some(("paste", None)),
                code: 1,
                stdout: "CBBERR no text yet; second line\r",
                ..Case::default()
            },
            Case {
                name: "next copy",
                args: &["next", "copy", "5", "3610a686"],
                stdin: "hello",
                sent: Some(("copy", Some(|s| s.payload == b"hello" && s.s("kind").is_empty()))),
                stdout: "CBBGO\rCBBOK\r",
                ..Case::default()
            },
            Case {
                name: "next copy -secret",
                args: &["next", "copy", "-secret", "5", "3610a686"],
                stdin: "hello",
                sent: Some(("copy", Some(|s| s.s("kind") == "secret"))),
                stdout: "CBBOK",
                ..Case::default()
            },
            Case {
                name: "next copy damaged",
                args: &["next", "copy", "5", "00000000"],
                stdin: "hello",
                code: 1,
                stdout: "CBBERR the text arrived damaged",
                ..Case::default()
            },
            Case {
                name: "next copy cut short",
                args: &["next", "copy", "5", "3610a686"],
                stdin: "he",
                code: 1,
                stdout: "CBBERR the Next sent 2 of 5 bytes and stopped",
                ..Case::default()
            },
            Case {
                name: "next copy too long",
                args: &["next", "copy", "999999999", "3610a686"],
                code: 1,
                stdout: "CBBERR the text is too long",
                ..Case::default()
            },
            Case {
                name: "next copy bad CRC",
                args: &["next", "copy", "5", "xyz"],
                code: 1,
                stdout: "CBBERR the CRC-32 is 8 hex digits",
                ..Case::default()
            },
            Case {
                name: "next copy bad length",
                args: &["next", "copy", "five", "3610a686"],
                code: 1,
                stdout: "CBBERR the length is a number",
                ..Case::default()
            },
            Case {
                name: "next copy usage",
                args: &["next", "copy"],
                code: 1,
                stdout: "CBBERR usage: cbb next",
                ..Case::default()
            },
            Case { name: "next alone", args: &["next"], code: 1, stdout: "CBBERR usage", ..Case::default() },
            Case {
                name: "next speed",
                args: &["next", "speed", "115200", "4"],
                stdout: "CBBS 115200 4 ",
                ..Case::default()
            },
            Case {
                name: "next speed of no such baud",
                args: &["next", "speed", "1200", "4"],
                code: 1,
                stdout: "CBBERR the Pi's line takes no such speed",
                ..Case::default()
            },
            Case {
                name: "next speed too long",
                args: &["next", "speed", "115200", "2000000"],
                code: 1,
                stdout: "CBBERR at most 1 MiB",
                ..Case::default()
            },
            Case {
                name: "next speed not numbers",
                args: &["next", "speed", "fast", "4"],
                code: 1,
                stdout: "CBBERR the speed is a number",
                ..Case::default()
            },
            Case {
                name: "next speed bad length",
                args: &["next", "speed", "115200", "many"],
                code: 1,
                stdout: "CBBERR the length is a number",
                ..Case::default()
            },
            Case {
                name: "next speed-in",
                args: &["next", "speed-in", "115200", "4"],
                stdin: "abcd",
                stdout: "CBBGO\r\nCBBR 4 ed82cd11\rCBBOK\r",
                ..Case::default()
            },
            Case {
                name: "next speed-in short",
                args: &["next", "speed-in", "115200", "8"],
                stdin: "abcd",
                stdout: "CBBR 4 ed82cd11\r",
                ..Case::default()
            },
            Case {
                name: "next check-list of no file",
                args: &["next", "check-list", "no-such-list"],
                code: 1,
                stdout: "CBBERR cannot read no-such-list",
                ..Case::default()
            },
            Case {
                name: "next check-list usage",
                args: &["next", "check-list"],
                code: 1,
                stdout: "CBBERR usage",
                ..Case::default()
            },
            Case {
                name: "next image bad mode",
                args: &["next", "image", "-mode", "huge"],
                code: 1,
                stdout: "CBBERR usage",
                ..Case::default()
            },
            Case {
                name: "next image bad flag",
                args: &["next", "image", "-big"],
                code: 1,
                stdout: "CBBERR usage",
                ..Case::default()
            },
        ],
    );
}

/// A PNG of w × h pixels in one colour.
fn png(w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut e = png::Encoder::new(&mut out, w, h);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        let mut wr = e.write_header().unwrap();
        wr.write_image_data(&vec![0x40; (w * h * 3) as usize]).unwrap();
    }
    out
}

/// cbb next image: the latest copy's first PNG or JPEG, for Layer 2, sent
/// once the Next asks with a byte.
#[test]
fn next_image() {
    let dir = tempdir("next-image");
    let img: &'static [u8] = Box::leak(png(8, 8).into_boxed_slice());
    let serve = |parts: Vec<(Value, &'static [u8])>| {
        handler(move |s| {
            if s.op() != "paste_media" {
                return vec![];
            }
            let mut a = vec![(json!({}), Vec::new())];
            for (h, b) in &parts {
                a.push((h.clone(), b.to_vec()));
            }
            a.push(done(json!({})));
            a
        })
    };
    let part = |p: Value| (json!({ "part": p }), &b""[..]);
    let data = |b: &'static [u8]| (json!({}), b);
    let n = img.len() as i64;
    for (mode, letter) in [("lo", "L"), ("hi", "H"), ("auto", "")] {
        let r = run_with(
            &dir,
            &["next", "image", "-mode", mode],
            "g",
            serve(vec![
                part(json!({"path": "a.txt", "size": 1})),
                data(b"a"),
                part(json!({"type": "image/png", "size": n})),
                data(img),
            ]),
            &[],
        );
        want(&format!("next image -mode {mode}"), &r, 0, &format!("CBBI {letter}"), "");
        assert!(r.stdout.ends_with("\rCBBOK\r"), "{:?}", &r.stdout[r.stdout.len().saturating_sub(20)..]);
    }
    // The Next never asks.
    let r = run_with(
        &dir,
        &["next", "image"],
        "",
        serve(vec![part(json!({"type": "image/png", "size": n})), data(img)]),
        &[],
    );
    want("next image unasked", &r, 1, "CBBERR the Next did not ask for the image", "");
    // No image in the copy, an image that is not one, and parts that do
    // not come as said.
    let r =
        run_with(&dir, &["next", "image"], "g", serve(vec![part(json!({"path": "a", "size": 1})), data(b"a")]), &[]);
    want("next image of files", &r, 1, "CBBERR the latest copy has no PNG or JPEG image", "");
    let r = run_with(
        &dir,
        &["next", "image"],
        "g",
        serve(vec![part(json!({"type": "image/png", "size": 3})), data(b"abc")]),
        &[],
    );
    want("next image broken", &r, 1, "CBBERR", "");
    let r = run_with(
        &dir,
        &["next", "image"],
        "g",
        serve(vec![part(json!({"type": "image/png", "size": 2})), data(b"abc")]),
        &[],
    );
    want("next image too long a part", &r, 1, "CBBERR the copy's parts did not come as said", "");
    let r = run_with(&dir, &["next", "image"], "g", serve(vec![data(b"abc")]), &[]);
    want("next image without a part", &r, 1, "CBBERR the copy's parts did not come as said", "");
    // -tape plays the image through the Pi's sound (aplay), then answers
    // with a lone CR; a byte 3 from the Next stops it early.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let bin = dir.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let heard = dir.join("heard");
        let aplay = bin.join("aplay");
        // The arguments land whole or not at all (written aside, then
        // moved): when the Next stops the tape, cbb may kill aplay at any
        // moment, before it wrote anything.
        std::fs::write(
            &aplay,
            format!(
                "#!/bin/sh\necho \"$*\" > '{0}.part'\n/bin/mv '{0}.part' '{0}'\nexec /bin/cat > /dev/null\n",
                heard.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&aplay, std::fs::Permissions::from_mode(0o755)).unwrap();
        let path = bin.display().to_string();
        let png_part = || serve(vec![part(json!({"type": "image/png", "size": n})), data(img)]);
        for (stdin, name) in [("g", "played through"), ("g\u{3}", "stopped")] {
            let r = run_with(&dir, &["next", "image", "-tape"], stdin, png_part(), &[("PATH", &path)]);
            want(&format!("next image -tape {name}"), &r, 0, "CBBI ", "");
            assert!(r.stdout.ends_with("\r\rCBBOK\r"), "{name}: {:?}", &r.stdout[r.stdout.len().saturating_sub(20)..]);
            match std::fs::read_to_string(&heard) {
                Ok(args) => assert_eq!(args.trim(), "-q -t raw -f S16_LE -c 2 -r 44100 -", "{name}"),
                // Only a stopped tape may have killed aplay before it wrote.
                Err(e) => assert!(name == "stopped" && e.kind() == std::io::ErrorKind::NotFound, "{name}: {e}"),
            }
            let _ = std::fs::remove_file(&heard);
            let _ = std::fs::remove_file(dir.join("heard.part"));
        }
        let empty = dir.join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        let r = run_with(&dir, &["next", "image", "-tape"], "g", png_part(), &[("PATH", empty.to_str().unwrap())]);
        want("next image -tape without aplay", &r, 1, "CBBERR the Pi cannot play sound (aplay)", "");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// cbb global entries: the signed entry points shown, given as a string
/// or a QR code, and taken from one.
#[test]
fn global_entries() {
    const HELD: &[u8] = br#"{"entries":{"body":"eyJzZXEiOiAzLCAiZXhwaXJlc19tcyI6IDE4OTM0NTYwMDAwMDAsICJmb3J3YXJkZXJzIjogW3sibmFtZSI6ICJmdzEiLCAidmxlc3MiOiBbeyJzZXJ2ZXJfbmFtZSI6ICJzLmV4YW1wbGUiLCAicG9ydCI6IDQ0MywgInBhdGgiOiAiL3AifV19XX0="}}"#;
    // The string of HELD, as export gives it.
    let dir = tempdir("entries");
    let r = run_in(&dir, &["global", "entries"], "", json!({}), HELD);
    want("entries", &r, 0, "Signed entry points 3, valid until 2030-01-01", "");
    assert!(r.stdout.contains("  the forwarder fw1\n    over VLESS: XHTTP at s.example, port 443, /p"), "{}", r.stdout);
    let r = run_in(&dir, &["global", "entries", "export"], "", json!({}), HELD);
    want("entries export", &r, 0, "cbb-entries:", "");
    let s = r.stdout.trim().to_string();
    let r = run_in(&dir, &["global", "entries", "export", "-qr"], "", json!({}), HELD);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.lines().count() > 10, "{}", r.stdout);
    let r = run_in(&dir, &["global", "entries", "import", &s], "", json!({}), b"");
    want("entries import", &r, 0, "The signed entry points check out", "");
    let imported = r.sent.iter().find(|m| m.op() == "entries").expect("no entries request");
    let v: Value = serde_json::from_slice(&imported.payload).unwrap();
    assert_eq!(v, serde_json::from_slice::<Value>(HELD).unwrap());
    for (bad, why) in [
        ("entries:abc", "that is not a string of signed entry points"),
        ("cbb-entries:!!!", "is damaged"),
        ("cbb-entries:WzFd", "is damaged"), // [1], not an object
    ] {
        let r = run_in(&dir, &["global", "entries", "import", bad], "", json!({}), b"");
        want(bad, &r, 1, "", why);
    }
    let r = run_in(&dir, &["global", "entries"], "", json!({}), b"not json");
    want("entries undecodable", &r, 1, "", "do not decode");
    let r = run_in(&dir, &["global", "entries"], "", json!({}), br#"{"entries":{"body":"e30="}}"#);
    want("entries without fields", &r, 0, "Signed entry points 0", "");
    let r = run_in(&dir, &["global", "entries", "nonsense"], "", json!({}), b"");
    want("entries usage", &r, 2, "", "cbb global entries export");
    let _ = std::fs::remove_dir_all(&dir);
}

/// cbb update's settings in a rootless install, whose user owns the
/// updater's folder: where updates come from, and what installed this copy.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "rootless installs are Linux only (D-79)")]
fn update_settings_rootless() {
    let dir = tempdir("update-rootless");
    let state = dir.join("xdg-state");
    let env = [("CBB_ROOTLESS", "1"), ("XDG_STATE_HOME", state.to_str().unwrap())];
    let run = |args: &[&str]| run_with(&dir, args, "", always(json!({}), b""), &env);
    let r = run(&["update", "-mirror"]);
    want("-mirror", &r, 0, "Updates come from GitHub, or https://dl.cbb.tools when GitHub does not answer.", "");
    let r = run(&["update", "-mirror", "https://example.org/cbb/"]);
    want("-mirror URL", &r, 0, "", "");
    let r = run(&["update", "-mirror"]);
    want("-mirror after", &r, 0, "Updates come from https://example.org/cbb.", "");
    let r = run(&["update", "-mirror", "http://example.org/cbb"]);
    want("-mirror http", &r, 1, "", "");
    let r = run(&["update", "-mirror", "default"]);
    want("-mirror default", &r, 0, "", "");
    let r = run(&["update", "-mirror"]);
    want("-mirror back", &r, 0, "Updates come from GitHub", "");
    let r = run(&["update", "-auto"]);
    want("-auto unset", &r, 0, "unset", "");
    let r = run(&["update", "-installed-by", "brew"]);
    want("-installed-by brew", &r, 0, "", "");
    let r = run(&["update", "-auto", "on"]);
    want("-auto on from brew", &r, 1, "", "this copy is updated by Homebrew: brew upgrade cbb && sudo sh");
    let r = run(&["update", "-installed-by", "winget"]);
    want("-installed-by winget", &r, 0, "", "");
    let r = run(&["update", "-auto", "on"]);
    want(
        "-auto on from winget",
        &r,
        1,
        "",
        "this copy is updated by winget: winget upgrade HunterEwok.cbb, then cbb install",
    );
    let r = run(&["update", "-installed-by", "docker"]);
    want("-installed-by docker", &r, 0, "", "");
    let r = run(&["update", "-auto", "on"]);
    want(
        "-auto on from docker",
        &r,
        1,
        "",
        "this copy is updated by Docker: docker compose pull && docker compose up -d",
    );
    let r = run(&["update", "-installed-by", "brew"]);
    want("-installed-by brew again", &r, 0, "", "");
    let saved = std::fs::read_to_string(state.join("cbb-update/update.json")).unwrap();
    assert!(saved.contains("\"brew\""), "{saved}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// cbb update in a rootless install from a mirror that does not answer
/// (docs/reference/cli.md, `cbb update`): -check and an update say that
/// checking failed; -timer does nothing until a daily check is due, and
/// once it is, writes what it did to update.log, stamped.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "rootless installs are Linux only (D-79)")]
fn update_from_a_mirror_that_does_not_answer() {
    let dir = tempdir("update-unanswered");
    let state = dir.join("xdg-state");
    let env = [("CBB_ROOTLESS", "1"), ("XDG_STATE_HOME", state.to_str().unwrap())];
    let run = |args: &[&str]| run_with(&dir, args, "", always(json!({}), b""), &env);
    // Port 1 on the loopback: nothing listens there.
    let r = run(&["update", "-mirror", "https://127.0.0.1:1"]);
    want("-mirror", &r, 0, "", "");
    let r = run(&["update", "-check"]);
    want("-check", &r, 1, "", "checking for an update");
    let r = run(&["update"]);
    want("update", &r, 1, "", "checking for an update");
    // Automatic updates are off: the timer has nothing to do.
    let log = state.join("cbb-update/update.log");
    let r = run(&["update", "-timer"]);
    want("-timer, not due", &r, 0, "", "");
    let logged = std::fs::read_to_string(&log).unwrap_or_default();
    assert!(logged.is_empty(), "the timer logged with automatic updates off: {logged}");
    // On, and never checked: due now.
    let file = state.join("cbb-update/update.json");
    let mut st: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    st["auto"] = json!(true);
    std::fs::write(&file, st.to_string()).unwrap();
    let r = run(&["update", "-timer"]);
    want("-timer, due", &r, 1, "", "checking for an update");
    let logged = std::fs::read_to_string(&log).unwrap();
    assert!(logged.contains("cbb update: ") && logged.contains("checking for an update"), "{logged}");
    // Each line starts with its time stamp, before the text.
    assert!(!logged.starts_with("cbb update"), "{logged}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// cbb leave (docs/reference/cli.md, `cbb leave`): in no group there is
/// nothing to leave; without -yes it asks first, and anything but yes
/// changes nothing; the main device leaves alone only with -force, which
/// removes every other device first and says which learned it now and
/// which keep the group until they leave it; without the service it
/// deletes the group's files itself.
#[test]
fn leave() {
    let dir = tempdir("leave");
    let state = dir.join("state");
    std::fs::create_dir_all(&state).unwrap();
    let r = run_in(&dir, &["leave", "-yes"], "", json!({}), b"");
    want("in no group", &r, 1, "", "");
    assert!(ops(&r).is_empty(), "{:?}", ops(&r));
    std::fs::write(state.join("identity.json"), "{}").unwrap();
    let r = run_in(&dir, &["leave", "-now"], "", json!({}), b"");
    want("usage", &r, 2, "", "usage: cbb leave [-force] [-yes]");

    // A member: the question, and a no.
    let member = json!({ "devices": [{ "id": "01010101010101010101010101010101", "name": "Desk", "self": true }, { "id": "02020202020202020202020202020202", "name": "Mac", "root": true, "listed": true }] });
    let r = run_in(&dir, &["leave"], "n\n", member.clone(), b"");
    want("no", &r, 1, "Leave the group? [y/N] Nothing changed.", "");
    assert!(!ops(&r).contains(&"leave"), "{:?}", ops(&r));
    let r = run_in(&dir, &["leave"], "y\n", member, b"");
    want("yes", &r, 0, "Left the group. The service restarts in no group", "");
    assert!(r.sent.iter().any(|s| s.op() == "leave" && !s.b("force")));

    // The main device: refused without -force, asked with the devices
    // it removes, and told who learned it.
    let root = |extra: Value| {
        let mut a = json!({ "devices": [
            { "id": "02020202020202020202020202020202", "name": "Mac", "self": true, "root": true, "listed": true },
            { "id": "01010101010101010101010101010101", "name": "Desk", "listed": true },
            { "id": "03030303030303030303030303030303", "name": "Pi", "listed": true },
        ] });
        a.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        a
    };
    let r = run_in(&dir, &["leave", "-yes"], "", root(json!({})), b"");
    want("root alone", &r, 1, "", "Desk, Pi");
    let r = run_in(&dir, &["leave", "-force"], "no\n", root(json!({})), b"");
    want("root, no", &r, 1, "Desk, Pi", "");
    assert!(r.stdout.contains("Nothing changed."), "{}", r.stdout);
    let r =
        run_in(&dir, &["leave", "-force"], "yes\n", root(json!({ "leave": ["Desk", "Pi"], "reached": ["Desk"] })), b"");
    want("root, yes", &r, 0, "Removed, and they learned it now: Desk.", "");
    assert!(r.stdout.contains("they keep the group until each one leaves it: Pi."), "{}", r.stdout);
    assert!(r.sent.iter().any(|s| s.op() == "leave" && s.b("force")));

    // Without the service: the group's files go, here.
    let alone = dir.join("alone");
    let alone_state = alone.join("state");
    std::fs::create_dir_all(&alone_state).unwrap();
    std::fs::write(alone_state.join("identity.json"), "{}").unwrap();
    let out = Command::new(bin::cbb())
        .args(["leave", "-yes"])
        .env("CBB_LANG", "en")
        .env("CBB_SOCKET", alone.join("control.sock"))
        .env("CBB_STATE", &alone_state)
        .env("HOME", &alone)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout} {}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("Left the group: cbb pair joins one."), "{stdout}");
    assert!(!alone_state.join("identity.json").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// What cbb service refuses before it starts (docs/reference/cli.md,
/// `cbb service`): a flag it does not know, a flag without its value, a
/// port that is not a number, a name the group takes no device by, and
/// capabilities other than admin, dials and hub.
#[test]
fn service_refuses_its_arguments() {
    run_cases(
        "service-args",
        vec![
            Case {
                name: "unknown",
                args: &["service", "-colour"],
                code: 1,
                stderr: "unknown argument",
                ..Case::default()
            },
            Case { name: "no value", args: &["service", "-port"], code: 1, stderr: "needs a value", ..Case::default() },
            Case {
                name: "port",
                args: &["service", "-port", "eighty"],
                code: 1,
                stderr: "the port is a number",
                ..Case::default()
            },
            Case {
                name: "name",
                args: &["service", "-name", "", "-no-mdns", "-no-listen"],
                code: 1,
                stderr: "the device name must be 1 to 64 bytes",
                ..Case::default()
            },
            Case { name: "caps", args: &["service", "-caps", "wings"], code: 1, ..Case::default() },
            Case { name: "peer", args: &["service", "-peer", "no port"], code: 1, ..Case::default() },
        ],
    );
}

/// cbb update -auto in a rootless install (docs/reference/cli.md, `cbb
/// update`): on writes the user's own systemd units, a oneshot service that
/// runs cbb update -timer and a daily timer, and enables the timer with
/// systemctl --user; off disables it and removes both units.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "rootless installs are Linux only (D-79)")]
fn update_auto_in_a_rootless_install() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempdir("update-auto-rootless");
    let (state, config, bin) = (dir.join("xdg-state"), dir.join("xdg-config"), dir.join("bin"));
    std::fs::create_dir_all(&bin).unwrap();
    // systemctl stands in, writing what it was asked.
    let calls = dir.join("systemctl.log");
    let fake = bin.join("systemctl");
    std::fs::write(&fake, format!("#!/bin/sh\necho \"$*\" >>'{}'\n", calls.display())).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:/usr/bin:/bin", bin.display());
    let env = [
        ("CBB_ROOTLESS", "1"),
        ("XDG_STATE_HOME", state.to_str().unwrap()),
        ("XDG_CONFIG_HOME", config.to_str().unwrap()),
        ("PATH", path.as_str()),
    ];
    let run = |args: &[&str]| run_with(&dir, args, "", always(json!({}), b""), &env);
    let r = run(&["update", "-auto", "on"]);
    want("-auto on", &r, 0, "Automatic updates are on", "");
    let units = config.join("systemd/user");
    let service = std::fs::read_to_string(units.join("cbb-update.service")).unwrap();
    assert!(service.contains("Type=oneshot") && service.contains(" update -timer\n"), "{service}");
    let timer = std::fs::read_to_string(units.join("cbb-update.timer")).unwrap();
    assert!(timer.contains("OnCalendar=daily") && timer.contains("WantedBy=timers.target"), "{timer}");
    let log = std::fs::read_to_string(&calls).unwrap();
    assert!(log.contains("--user daemon-reload") && log.contains("--user enable --now cbb-update.timer"), "{log}");
    let r = run(&["update", "-auto"]);
    want("-auto shows on", &r, 0, "on", "");

    let r = run(&["update", "-auto", "off"]);
    want("-auto off", &r, 0, "Automatic updates are off", "");
    assert!(!units.join("cbb-update.service").exists() && !units.join("cbb-update.timer").exists());
    let log = std::fs::read_to_string(&calls).unwrap();
    assert!(log.contains("--user disable --now cbb-update.timer"), "{log}");
    let r = run(&["update", "-auto"]);
    want("-auto shows off", &r, 0, "off", "");

    // systemctl fails: so does -auto on, saying why.
    std::fs::write(&fake, "#!/bin/sh\necho 'Failed to connect to bus' >&2\nexit 1\n").unwrap();
    let r = run(&["update", "-auto", "on"]);
    want("-auto on, systemctl fails", &r, 1, "", "Failed to connect to bus");
    let _ = std::fs::remove_dir_all(&dir);
}

/// cbb recovery (docs/reference/cli.md, `cbb recovery`): the recovery key,
/// or with -yubikey the PIN, comes from standard input as a secret, with
/// the devices -leave names; none typed is a usage error; the service's
/// done makes this device the root, and an answer without it says so.
#[test]
fn recovery_takes_the_key_from_standard_input() {
    run_cases(
        "recovery",
        vec![
            Case {
                name: "the sheet's key",
                args: &["recovery", "-leave", "Old Mac"],
                stdin: "ABCD EFGH IJKL\n",
                sent: Some((
                    "recover",
                    Some(|s| {
                        s.s("kind") == "secret"
                            && s.s("name").is_empty()
                            && s.h["leave"] == json!(["Old Mac"])
                            && s.payload == b"ABCD EFGH IJKL"
                    }),
                )),
                stdout: "This device is the group's root now",
                ..Case::default()
            },
            Case {
                name: "a YubiKey's PIN",
                args: &["recovery", "-yubikey"],
                stdin: "123456\n",
                sent: Some(("recover", Some(|s| s.s("name") == "yubikey" && s.payload == b"123456"))),
                stdout: "This device is the group's root now",
                ..Case::default()
            },
            Case {
                name: "no key",
                args: &["recovery"],
                stdin: "\n",
                code: 2,
                stderr: "no recovery key was typed",
                ..Case::default()
            },
            Case {
                name: "no PIN",
                args: &["recovery", "-yubikey"],
                stdin: "",
                code: 2,
                stderr: "no PIN was typed",
                ..Case::default()
            },
            Case {
                name: "a PIN too long",
                args: &["recovery", "-yubikey"],
                stdin: leak("1".repeat(65)),
                code: 1,
                stderr: "longer than 64 characters",
                ..Case::default()
            },
            Case {
                name: "refused",
                args: &["recovery"],
                stdin: "ABCD\n",
                answer: err("that is not the group's recovery key"),
                sent: Some(("recover", None)),
                code: 1,
                stderr: "not the group's recovery key",
                ..Case::default()
            },
        ],
    );
    // An answer that is not done: the device is not the root.
    let dir = tempdir("recovery-not-done");
    let handler: Handler = Arc::new(|_: &Sent| vec![(json!({}), Vec::new())]);
    let r = run_with(&dir, &["recovery"], "ABCD\n", handler, &[]);
    want("not done", &r, 1, "", "the service did not make this device the group's root");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The commands' usage and the refusals they make before or after asking
/// the service, each as its usage line or message says.
#[test]
fn usage_and_refusals() {
    let refused = || json!({"error": "remote paste is off", "why": "paste_off", "details": "settings: paste.on false"});
    run_cases(
        "usage",
        vec![
            Case {
                name: "agent with an argument",
                args: &["agent", "now"],
                code: 1,
                stderr: "cbb agent takes no arguments",
                ..Case::default()
            },
            Case {
                name: "install is for Windows",
                args: &["install"],
                code: 2,
                stderr: "cbb install is for Windows",
                ..Case::default()
            },
            Case {
                name: "a server program that is not beside cbb",
                args: &["forward", "-listen", "[::]:443"],
                code: 1,
                stderr: "cbb forward runs cbb-forward, which is not beside this cbb",
                ..Case::default()
            },
            Case {
                name: "copy, an unknown flag",
                args: &["copy", "-bogus"],
                code: 2,
                stderr: "cbb copy [-secret]",
                ..Case::default()
            },
            Case {
                name: "copy, -type without its value",
                args: &["copy", "-type"],
                code: 2,
                stderr: "cbb copy [-secret]",
                ..Case::default()
            },
            Case {
                name: "paste, an unknown flag",
                args: &["paste", "-bogus"],
                code: 2,
                stderr: "cbb paste [-terminal [-lines] [-secret]]",
                ..Case::default()
            },
            Case {
                name: "paste, -o without its folder",
                args: &["paste", "-o"],
                code: 2,
                stderr: "-o takes a folder",
                ..Case::default()
            },
            Case {
                name: "paste, -o with a text's flags",
                args: &["paste", "-o", "out", "-terminal"],
                code: 2,
                stderr: "-o saves images or files",
                ..Case::default()
            },
            Case {
                name: "status, an extra word",
                args: &["status", "now"],
                code: 2,
                stderr: "cbb status [-relay]",
                ..Case::default()
            },
            Case {
                name: "status -relay in no group",
                args: &["status", "-relay"],
                answer: status(json!({})),
                code: 1,
                stderr: "this device is in no group",
                ..Case::default()
            },
            Case {
                name: "leave, an unknown flag",
                args: &["leave", "-now"],
                code: 2,
                stderr: "cbb leave [-force] [-yes]",
                ..Case::default()
            },
            Case {
                name: "leave in no group",
                args: &["leave", "-yes"],
                code: 1,
                stderr: "no group",
                ..Case::default()
            },
            Case {
                name: "paste-receive on without the lock check",
                args: &["paste-receive", "on", "-no-lock-check"],
                answer: json!({"status": {"device": "d1", "role": "full", "version": "0.6.0", "port": 0, "paste": {"on": true}}}),
                sent: Some(("paste_receive", Some(|s| s.s("name") == "on" && s.b("no_lock_check")))),
                ..Case::default()
            },
            // A refusal of the catalogue says what to turn on; -debug
            // shows the device's own words under it.
            Case {
                name: "a refusal of the catalogue, in debug mode",
                args: &["-debug", "status"],
                answer: refused(),
                code: 1,
                stderr: "Remote paste is off on that device. Turn it on there",
                ..Case::default()
            },
        ],
    );
    let dir = tempdir("refusal");
    let r = run_in(&dir, &["-debug", "status"], "", refused(), b"");
    assert!(r.stderr.contains("remote paste is off") && r.stderr.contains("settings: paste.on false"), "{}", r.stderr);
    let r = run_with(&dir, &["status"], "", always(refused(), b""), &[("CBB_DEBUG", "0")]);
    assert!(r.stderr.contains("Remote paste is off on that device"), "release mode: {}", r.stderr);
    assert!(!r.stderr.contains("settings: paste.on false"), "release mode: {}", r.stderr);
    let _ = std::fs::remove_dir_all(&dir);
}

/// What cbb asks only a person at a terminal (docs/reference/cli.md): cbb
/// recovery names who stays and who leaves and asks before the key is
/// typed, with a prompt for the key or the YubiKey's PIN; cbb keyboard
/// pair waits for a device to ask and lets it on a yes; cbb remote code
/// asks for the TV's code.
#[test]
fn at_a_terminal() {
    let dir = tempdir("tty");
    let group = || {
        handler(|s| match s.op() {
            "devices" => vec![done(json!({"devices": [
                {"name": "desk", "id": "d1", "self": true},
                {"name": "Old Mac", "id": "d2"},
            ]}))],
            _ => vec![done(json!({}))],
        })
    };
    let r = run_tty(&dir, &["recovery", "-leave", "old mac"], "y\nABCD EFGH IJKL\n", group());
    want("recovery", &r, 0, "This device is the group's root now", "Type the recovery key from the sheet");
    for part in ["Stays in the group: desk", "Leaves the group: Old Mac", "with these devices? [y/N]"] {
        assert!(r.stdout.contains(part), "{part}: {:?}", r.stdout);
    }
    let sent = r.sent.iter().find(|s| s.op() == "recover").expect("a recover");
    assert_eq!(sent.payload, b"ABCD EFGH IJKL");
    let r = run_tty(&dir, &["recovery"], "n\n", group());
    want("recovery declined", &r, 1, "Nothing changed.", "");
    assert!(!r.sent.iter().any(|s| s.op() == "recover"), "{:?}", ops(&r));
    let r = run_tty(&dir, &["recovery", "-yubikey"], "yes\n123456\n", group());
    want("recovery with a YubiKey", &r, 0, "This device is the group's root now", "Plug in the YubiKey");
    assert!(r.stderr.contains("Touch the YubiKey when it blinks."), "{:?}", r.stderr);

    let until = || {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
        now + 120_000
    };
    let asking = move |s: &Sent| {
        let mut k = json!({"on": true, "visible_until_ms": until()});
        if s.s("name").is_empty() {
            k["asking"] = json!({"name": "Phone", "address": "AA:BB:CC:DD:EE:FF"});
        }
        vec![done(json!({"status": {"device": "d1", "role": "full", "version": "0.6.0", "port": 0, "keyboard": k}}))]
    };
    let r = run_tty(&dir, &["keyboard", "pair"], "y\n", handler(asking));
    want("keyboard pair", &r, 0, "Phone (AA:BB:CC:DD:EE:FF) asks to pair with this keyboard. Let it? [y/N]", "");
    assert!(r.stdout.contains("It pairs now"), "{:?}", r.stdout);
    let accepted = r.sent.iter().find(|s| s.s("name") == "accept").expect("an accept");
    assert_eq!(accepted.s("device"), "AA:BB:CC:DD:EE:FF");
    let r = run_tty(&dir, &["keyboard", "pair"], "n\n", handler(asking));
    want("keyboard pair refused", &r, 0, "Refused.", "");
    assert!(r.sent.iter().any(|s| s.s("name") == "refuse"), "{:?}", ops(&r));
    let gone = |_: &Sent| {
        vec![done(json!({"status": {"device": "d1", "role": "full", "version": "0.6.0", "port": 0,
            "keyboard": {"on": true, "visible_until_ms": 1}}}))]
    };
    let r = run_tty(&dir, &["keyboard", "pair"], "", handler(gone));
    want("no device asked", &r, 0, "No device asked to pair.", "");

    // cbb pair: the window's digits and an invitation pasted get a
    // prompt; an invitation asks before it turns sync over the internet on,
    // and one with no way in through a hub is refused before that.
    let none = || handler(|_| vec![done(json!({}))]);
    let r = run_tty(&dir, &["pair", "-code"], "12345\n", none());
    want("pair -code", &r, 1, "The six digits the pairing window shows", "type the six digits");
    let r = run_tty(&dir, &["pair", "-invite", "-"], "not one\n", none());
    want("pair -invite -", &r, 1, "Paste the invitation: ", "this is not an invitation");
    use cbb_core::join::invitation::{Invitation, Path as Way, PathKind, Profile};
    let member = Profile { rights: 3, home_only: false, guarded: false };
    let guest = Way {
        kind: PathKind::Guest,
        endpoints: vec!["203.0.113.7:51820".into()],
        hub_key: Some([1; 32]),
        guest: Some(([2; 32], [3; 32])),
        obfuscation: None,
        vless: None,
    };
    let home =
        Way { kind: PathKind::Home, endpoints: Vec::new(), hub_key: None, guest: None, obfuscation: None, vless: None };
    let file = dir.join("guest.cbb");
    std::fs::write(&file, Invitation::new(vec![home.clone()], member).text()).unwrap();
    let r = run_tty(&dir, &["pair", "-invite", file.to_str().unwrap()], "yes\n", none());
    want("an invitation without a hub", &r, 1, "", "no way in through a hub");
    std::fs::write(&file, Invitation::new(vec![home, guest], member).text()).unwrap();
    let r = run_tty(&dir, &["pair", "-invite", file.to_str().unwrap()], "no\n", none());
    want("an invitation declined", &r, 1, "Type yes to join", "nothing changed");
    assert!(file.exists(), "a declined invitation stays");
    // cbb pair -app writes only into a regular file the app made.
    #[cfg(unix)]
    {
        let link = dir.join("window-link.json");
        std::os::unix::fs::symlink(&file, &link).unwrap();
        let r = run_with(&dir, &["pair", "-app", link.to_str().unwrap()], "", group_then("g1", |_| Vec::new()), &[]);
        want("pair -app through a link", &r, 1, "", "is not a regular file");
    }

    // cbb next copy on the Pi's serial line, a terminal it reads raw: the
    // bytes as the Next sends them, without the line's own editing.
    let r = run_tty(&dir, &["next", "copy", "5", "3610a686"], "hello", none());
    want("next copy at a terminal", &r, 0, "CBBGO\rCBBOK\r", "");
    assert!(r.sent.iter().any(|s| s.op() == "copy" && s.payload == b"hello"), "{:?}", ops(&r));

    let r = run_tty(&dir, &["remote", "code"], "A1B2C3\n", handler(|_| vec![done(json!({}))]));
    want("remote code", &r, 0, "Code the TV shows: ", "");
    assert!(r.sent.iter().any(|s| s.s("code") == "A1B2C3"), "{:?}", ops(&r));
    let _ = std::fs::remove_dir_all(&dir);
}

/// cbb paste-helper tmux, as cbb's tmux.conf starts it inside a tmux
/// server: one helper for each server, which watches the service for the
/// tmux target, answers each inject, logs into the user's state folder,
/// and ends once its server is gone.
#[cfg(unix)]
#[test]
fn paste_helper_for_tmux() {
    if Command::new("tmux").arg("-V").output().is_err() {
        eprintln!("no tmux here");
        return;
    }
    let dir = tempdir("ph");
    let sock = dir.join("t.sock").display().to_string();
    let tmux = |args: &[&str]| Command::new("tmux").args(["-S", &sock, "-f", "/dev/null"]).args(args).status().unwrap();
    assert!(tmux(&["new-session", "-d", "-x", "80", "-y", "24", "cat > /dev/null"]).success());
    let env_tmux = format!("{sock},1,0");
    // Under root, tmux's target is the text console's (cbb-console runs tmux).
    // SAFETY: geteuid only reads.
    let target = if unsafe { libc::geteuid() } == 0 { "console" } else { "tmux" };
    let state = dir.join("xdg-state");
    let env: Vec<(String, String)> = vec![
        ("TMUX".into(), env_tmux),
        ("XDG_RUNTIME_DIR".into(), dir.display().to_string()),
        ("XDG_STATE_HOME".into(), state.display().to_string()),
    ];
    let first = {
        let (dir, sock, env) = (dir.clone(), sock.clone(), env.clone());
        std::thread::spawn(move || {
            let sock = sock.clone();
            let h: Handler = Arc::new(move |s: &Sent| match s.op() {
                "watch" => vec![
                    (json!({}), Vec::new()),
                    (json!({"pushed": true, "op": "inject", "seq": 7, "method": "paste"}), b"hello".to_vec()),
                ],
                "injected" => {
                    // The answer came: the server goes, and the helper with it.
                    let _ = Command::new("tmux").args(["-S", &sock, "kill-server"]).status();
                    vec![]
                }
                _ => vec![],
            });
            let env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
            run_with(&dir, &["paste-helper", "tmux"], "", h, &env)
        })
    };
    // A second helper of the same server leaves it to the first.
    let log = state.join("cbb").join("paste-helper.log");
    let started = (0..200).any(|_| {
        std::thread::sleep(Duration::from_millis(50));
        std::fs::read_to_string(&log).is_ok_and(|l| l.contains("cbb: pasting as the "))
    });
    assert!(started, "the helper did not start");
    let second = dir.join("2");
    std::fs::create_dir_all(&second).unwrap();
    let env2: Vec<(&str, &str)> = env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let r = run_with(&second, &["paste-helper", "tmux"], "", handler(|_| vec![]), &env2);
    want("a second helper", &r, 0, "", "");
    assert!(r.sent.is_empty(), "{:?}", r.sent.len());
    let r = first.join().unwrap();
    want("the helper", &r, 0, "", "");
    let answer = r.sent.iter().find(|s| s.op() == "injected").expect("an injected answer");
    assert_eq!(answer.h["seq"], 7);
    // No one is attached to the server, so the paste is refused.
    assert_eq!(answer.h["error"], "no one is attached to tmux here", "{}", answer.h);
    let logged = std::fs::read_to_string(&log).unwrap();
    assert!(logged.contains(&format!("pasting into tmux at {sock} as the {target} target")), "{logged}");
    assert!(r.sent.iter().any(|s| s.op() == "watch" && s.h["inject"] == target), "{:?}", ops(&r));
    // Outside tmux there is no server to paste into.
    let r = run_with(&second, &["paste-helper", "tmux"], "", handler(|_| vec![]), &[("TMUX", "")]);
    want("outside tmux", &r, 1, "", "not inside tmux: start it from tmux, as cbb's tmux.conf does");
    // The text console's helper runs only as root, from its unit.
    if target == "tmux" {
        let r = run_with(&second, &["paste-helper", "console"], "", handler(|_| vec![]), &[]);
        want("console as a user", &r, 1, "", "the console helper runs as root, from the cbb-console unit");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
