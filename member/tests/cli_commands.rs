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
    run_on(dir, args, types(stdin), handle, env, false)
}

/// Runs cbb as run_with does with a terminal for its standard input, as a
/// person at a terminal runs it: stdin is typed into the terminal.
fn run_tty(dir: &Path, args: &[&str], stdin: &str, handle: Handler) -> Run {
    run_on(dir, args, types(stdin), handle, &[], true)
}

/// Types what a command reads, and may wait for something first.
type Types = Box<dyn FnOnce(&mut dyn Write) + Send>;

/// Types all of `stdin` at once.
fn types(stdin: &str) -> Types {
    let input = stdin.as_bytes().to_vec();
    // A command may end before it read everything.
    Box::new(move |to| drop(to.write_all(&input)))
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

/// How long a process has worked, in hundredths of a second of the processor;
/// None once it is over. A machine with much to do gives a command little of its
/// time, and that is no hang: one works and gets nowhere, or does nothing.
fn worked(pid: u32) -> Option<u64> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // The name of the program, in brackets, may have spaces in it.
    let mut fields = stat.rsplit_once(')')?.1.split_whitespace().skip(11);
    Some(fields.next()?.parse::<u64>().ok()? + fields.next()?.parse::<u64>().ok()?)
}

fn run_on(dir: &Path, args: &[&str], stdin: Types, handle: Handler, env: &[(&str, &str)], tty: bool) -> Run {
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
    match &typing {
        Some(t) => {
            let mut t = t.try_clone().unwrap();
            std::thread::spawn(move || stdin(&mut t));
        }
        None => {
            let mut pipe = child.stdin.take().unwrap();
            std::thread::spawn(move || stdin(&mut pipe));
        }
    }
    // A command that hangs fails its case rather than the whole run.
    let pid = child.id();
    let watchdog = std::thread::spawn(move || {
        let (mut last, mut quiet) = (0, 0);
        while let Some(worked) = worked(pid) {
            quiet = if worked >= last + 10 { 0 } else { quiet + 1 };
            last = if quiet == 0 { worked } else { last };
            if quiet > 300 || worked > 3_000 {
                let _ = Command::new("kill").arg(pid.to_string()).status();
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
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

/// The status of a group with the admin desk, on its main device or on another.
fn admins(main: bool) -> Value {
    let mut answer = status(json!({"group": "g"}));
    answer["devices"] = json!([
        {"id": "a", "name": "pi", "self": main, "root": true},
        {"id": "b", "name": "desk", "self": !main, "admin": true},
    ]);
    answer
}

#[test]
fn device_commands() {
    let refused = err("only the group's main device makes admins");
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
                answer: err("this computer knows no device laptop"),
                sent: Some(("remove", None)),
                code: 1,
                stderr: "this computer knows no device laptop",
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
                stdout: "A copy lives 1m30s in the group and a hidden text 1m",
                ..Case::default()
            },
            Case {
                name: "ttl shown",
                args: &["ttl"],
                answer: status(json!({"group": "g", "ttl_ms": 3_600_000, "secret_ttl_ms": 5_000})),
                sent: Some(("status", None)),
                stdout: "A copy lives 1h in the group and a hidden text 5s",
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
                name: "ttl of a hidden text past two minutes",
                args: &["ttl", "5m", "3m"],
                code: 2,
                stderr: "a hidden text lives from 5s to 2m",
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
                stderr: "only the group's main device",
                ..Case::default()
            },
            Case {
                name: "the admins",
                args: &["admin"],
                answer: admins(true),
                sent: Some(("status", None)),
                stdout: "Admins: desk.\nThis device asks you about each device that an admin adds",
                ..Case::default()
            },
            Case {
                name: "the admins away from the main device",
                args: &["admin"],
                answer: admins(false),
                sent: Some(("status", None)),
                code: 1,
                stderr: "Only the main device of the group decides about its admins.",
                ..Case::default()
            },
            Case {
                name: "an admin less without its name",
                args: &["admin", "-revoke"],
                code: 2,
                stderr: "usage: cbb admin",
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
        {"name": "reboot", "on": true},
        {"name": "shutdown", "on": true},
        {"name": "sleep"},
        {"name": "backup", "on": true, "command": ["/usr/bin/backup", "--now"]},
    ]}));
    run_cases(
        "action",
        vec![
            Case {
                name: "list",
                args: &["action"],
                answer: list,
                sent: Some(("status", None)),
                stdout: "lock             on, for every device of the group\n",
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
                args: &["action", "enable", "reboot"],
                stdin: "no\n",
                code: 1,
                stdout: "Turning reboot on lets the group's devices reboot this device, a minute after they ask",
                ..Case::default()
            },
            Case {
                name: "enable for a kind of device",
                args: &["action", "enable", "lock", "-by", "phone", "-yes"],
                code: 2,
                stderr: "usage: cbb action",
                ..Case::default()
            },
            Case {
                name: "enable for any key",
                args: &["action", "enable", "reboot", "-any-key", "-yes"],
                code: 2,
                stderr: "usage: cbb action",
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
                args: &["action", "add", "backup", "-yes", "--", "/usr/bin/backup", "--now"],
                sent: Some((
                    "action_set",
                    Some(|s| {
                        let a = &s.h["actions"];
                        a.as_array().map(|a| a.len()) == Some(1)
                            && a[0]["name"] == "backup"
                            && a[0]["on"] == true
                            && a[0]["command"] == json!(["/usr/bin/backup", "--now"])
                            && a[0].as_object().map(|a| a.len()) == Some(3)
                    }),
                )),
                stdout: "backup: on, for every device of the group: /usr/bin/backup --now.",
                ..Case::default()
            },
            Case {
                name: "add with yes typed",
                args: &["action", "add", "backup", "--", "/usr/bin/backup"],
                stdin: "YES\n",
                sent: Some(("action_set", None)),
                stdout: "backup: on, for every device of the group",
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

/// Each action's line in cbb action: off or on, and its command.
#[test]
fn action_lines() {
    let list = in_group(json!({"actions": [
        {"name": "lock"},
        {"name": "backup", "command": ["b", "-x"]},
        {"name": "sleep", "on": true},
        {"name": "reboot", "on": true},
        {"name": "shutdown", "on": true},
    ]}));
    let dir = tempdir("action-lines");
    let r = run_in(&dir, &["action"], "", list, b"");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(r.code, 0, "{}", r.stderr);
    for want in [
        "lock             off\n",
        "backup           off: b -x\n",
        "sleep            on, for every device of the group\n",
        "reboot           on, for every device of the group\n",
        "shutdown         on, for every device of the group\n",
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

/// The answer to a copy: whether the exchange is off, or this device muted.
fn standing(sync_off: bool, muted: bool) -> Value {
    json!({"sync_off": sync_off, "sync_off_ms": 0, "muted": muted, "muted_ms": 0})
}

#[test]
fn copy() {
    run_cases(
        "copy",
        vec![
            Case {
                name: "copy -hidden",
                args: &["copy", "-hidden"],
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
            Case {
                name: "copy with the exchange off",
                args: &["copy"],
                stdin: "plain",
                answer: standing(true, false),
                sent: Some(("copy", None)),
                stdout: "Sync is off: the copy stayed on this device.",
                ..Case::default()
            },
            Case {
                name: "copy on a muted device",
                args: &["copy"],
                stdin: "plain",
                answer: standing(false, true),
                sent: Some(("copy", None)),
                stdout: "This device is muted: the copy stayed on it.",
                ..Case::default()
            },
            // An argument is a file, which goes to one device alone.
            Case {
                name: "copy FILE",
                args: &["copy", "-hidden", "hello", "world"],
                code: 1,
                stderr: "send files to one device: cbb send -on DEVICE hello world",
                ..Case::default()
            },
            Case {
                name: "copy -image FILE",
                args: &["copy", "-image", "shot.png"],
                code: 1,
                stderr: "cbb send -on DEVICE shot.png",
                ..Case::default()
            },
            Case {
                name: "copy -type of an image",
                args: &["copy", "-type", "png", "-text", "a cat", "shot.png"],
                code: 2,
                stderr: "cbb copy -type html -text TEXT FILE",
                ..Case::default()
            },
        ],
    );
}

/// The service while a group is made: `new` gives the recovery key and the
/// code of the group, and what the person does with the key ends it. Its
/// computer has hardware for the keys, or the person agrees to a file.
fn making(hardware: bool) -> Handler {
    group_then("", move |s| {
        let made = |h: Value| {
            let (mut h, _) = done(h);
            h["name"] = json!("sheet");
            vec![(h, json!({"sheet": SHEET, "qr": "CBBR1XYZ"}).to_string().into_bytes())]
        };
        match (s.op(), s.h["name"].as_str()) {
            ("new", _) if !hardware && s.h["consent"] != true => {
                let e = json!({"error": "no hardware for the keys", "details": "group/keys_in_file"});
                vec![(e, Vec::new())]
            }
            ("new", _) | (_, Some("show")) => made(json!({"code": "c0de"})),
            (_, Some("close")) => vec![done(json!({}))],
            (_, Some("yubikey")) if s.payload != b"123456" => vec![(json!({"error": "wrong PIN"}), Vec::new())],
            _ => vec![done(status(json!({"group": "g1"})))],
        }
    })
}

/// The service while this computer takes a group over: each answer of the
/// person brings the next step. The computer has hardware for the keys, or
/// the person agrees to a file.
fn taking(hardware: bool) -> Handler {
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    let agreed = AtomicBool::new(false);
    group_then("", move |s| {
        let asks = |name: &str, payload: Value| {
            let payload = if payload.is_null() { Vec::new() } else { payload.to_string().into_bytes() };
            vec![(done(json!({"code": "c0de", "name": name})).0, payload)]
        };
        let refuses = |why: &str| vec![(json!({"error": why}), Vec::new())];
        let list = |version: u64, out: bool| {
            let devices =
                json!([{"id": "d1", "name": "desk"}, {"id": "d2", "name": "Old Mac", "out": out, "main": true}]);
            asks("list", json!({"version": version, "devices": devices, "from": "Old Mac", "older": !out}))
        };
        match (s.op(), s.s("name")) {
            ("recover", _) if !hardware && s.h["consent"] != true => {
                vec![(json!({"error": "no hardware for the keys", "details": "group/keys_in_file"}), Vec::new())]
            }
            ("recover", _) => asks("key", Value::Null),
            (_, "key") if s.payload != b"ABCD EFGH IJKL" => refuses("that is not the group's recovery key"),
            (_, "yubikey") if s.payload != b"123456" => refuses("wrong PIN"),
            (_, "leave") => list(2, true),
            (_, "key" | "yubikey" | "show") if !agreed.load(Relaxed) => list(1, false),
            (_, "yes" | "show") => {
                agreed.store(true, Relaxed);
                asks("sheet", json!({"sheet": SHEET, "qr": "CBBR1XYZ"}))
            }
            (_, "close") => vec![done(json!({}))],
            _ => vec![done(status(json!({"group": "g1", "keys_in": "file"})))],
        }
    })
}

const SHEET: &str = "AAAA BBBB CCCC DDDD\nEEEE FFFF GGGG HHHH";

/// What was done with the recovery key, and that it was about that group.
fn answers(r: &Run) -> Vec<&str> {
    let of = r.sent.iter().filter(|s| s.op() == "recovery_key");
    of.inspect(|s| assert_eq!(s.h["code"], "c0de")).map(|s| s.h["name"].as_str().unwrap()).collect()
}

#[test]
fn new_group() {
    let dir = tempdir("new");
    // The group is there once the person kept the key, or does without it.
    for (args, typed, code, out, did) in [
        (&["new"][..], "y\n", 0, "group g1", &["saved"][..]),
        (&["new"], "n\nyes\n", 0, "group g1", &["skip"]),
        (&["new"], "n\nn\n", 1, "No group was made", &["close"]),
        (&["new"], "", 1, "No group was made", &["close"]),
        (&["new", "-yes"], "", 0, "group g1", &["saved"]),
        (&["new", "-yubikey"], "123456\n", 0, "on the YubiKey", &["yubikey"]),
        // The card did not take it: the sheet is there still.
        (&["new", "-yubikey"], "000000\ny\n", 0, "group g1", &["yubikey", "show", "saved"]),
    ] {
        let r = run_with(&dir, args, typed, making(true), &[]);
        want(&format!("{args:?} {typed:?}"), &r, code, out, "");
        assert_eq!(answers(&r), did, "{args:?} {typed:?}");
        let shown = r.stdout.contains("EEEE FFFF GGGG HHHH") && r.stdout.contains("recovery key");
        assert_eq!(shown, did != ["yubikey"], "{:?}", r.stdout);
        assert!(!r.stdout.contains("keys are in a file here"), "{:?}", r.stdout);
    }
    // Without hardware the person is asked first, or agreed by a flag; a
    // window asks by itself when it hears of it.
    let file = dir.join("asks");
    std::fs::write(&file, "").unwrap();
    let window = ["new", "-app", file.to_str().unwrap()];
    for (args, typed, code, out, err, news) in [
        (&["new"][..], "y\ny\n", 0, "keys in a file here? [y/N]", "", 2),
        (&["new"], "n\n", 1, "No group was made", "", 1),
        (&["new"], "", 1, "No group was made", "", 1),
        (&["new", "-keys-in-file"], "y\n", 0, "group g1", "", 1),
        (&["new", "-yes"], "", 79, "", "-keys-in-file", 1),
        (&["new", "-yes", "-keys-in-file"], "", 0, "group g1", "", 1),
        (&window, "", 79, "", "-keys-in-file", 1),
        (&[window[0], "-keys-in-file", window[1], window[2]], "", 0, "", "", 1),
    ] {
        let r = run_with(&dir, args, typed, making(false), &[]);
        want(&format!("{args:?} {typed:?}"), &r, code, out, err);
        assert_eq!(r.sent.iter().filter(|s| s.op() == "new").count(), news, "{args:?} {typed:?}");
        assert_eq!(answers(&r).is_empty(), code != 0 || args.contains(&"-app"), "{args:?} {typed:?}");
    }
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "c0de");
    // A window shows the key itself.
    let file = dir.join("code");
    std::fs::write(&file, "what was in it before").unwrap();
    let r = run_with(&dir, &["new", "-app", file.to_str().unwrap()], "", making(true), &[]);
    want("new for a window", &r, 0, "", "");
    assert_eq!((std::fs::read_to_string(&file).unwrap().as_str(), answers(&r).len()), ("c0de", 0));
    assert!(!r.stdout.contains("AAAA"), "{:?}", r.stdout);
    // The window makes the file. cbb makes none, and follows no link: it runs
    // as the administrator in a folder of everybody.
    let (missing, link, aim) = (dir.join("missing"), dir.join("link"), dir.join("aim"));
    std::os::unix::fs::symlink(&aim, &link).unwrap();
    let there = dir.join("link to a file");
    std::fs::write(dir.join("a file"), "mine").unwrap();
    std::os::unix::fs::symlink(dir.join("a file"), &there).unwrap();
    for (at, why) in [(&missing, "missing"), (&link, "regular file"), (&there, "regular file"), (&dir, "regular file")]
    {
        let r = run_with(&dir, &["new", "-app", at.to_str().unwrap()], "", making(true), &[]);
        want(&format!("new for a window at {at:?}"), &r, 1, "", why);
        assert!(r.sent.is_empty(), "no group is begun: {:?}", r.sent);
    }
    assert!(!missing.exists() && !aim.exists());
    assert_eq!(std::fs::read_to_string(dir.join("a file")).unwrap(), "mine");
    // The disk takes nothing: the group that was begun goes.
    let (full, got) = (dir.join("full"), Arc::new(Mutex::new(Vec::new())));
    std::fs::create_dir(&full).unwrap();
    let sock = full.join("control.sock");
    for at in [&sock, &full.join("admin.sock")] {
        serve(UnixListener::bind(at).unwrap(), making(true), got.clone());
    }
    let mut full = Command::new("sh");
    full.args(["-c", "trap '' XFSZ; ulimit -f 0; exec \"$0\" new -app \"$1\""]).arg(bin::cbb()).arg(&file);
    let out = full.env("CBB_LANG", "en").env("CBB_SOCKET", &sock).env("CBB_STATE", dir.join("state")).output().unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.code() == Some(1) && said.contains("cannot write"), "{said}");
    let answers: Vec<String> =
        got.lock().unwrap().iter().map(|s: &Sent| s.s("name").into()).filter(|n: &String| !n.is_empty()).collect();
    assert_eq!(answers, ["close"]);
    for args in [&["new", "x"][..], &["new", "-app"], &["new", "-yes", "-yubikey"], &["new", "-yes", "-app", "x"]] {
        let r = run_in(&dir, args, "", json!({}), b"");
        want(&format!("{args:?}"), &r, 2, "", "cbb new [-yes | -yubikey] [-keys-in-file]");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Whoever ends cbb pair closes the door that it opened, and no other device is
/// tried with the digits after it.
#[test]
fn a_joining_ends_with_its_command() {
    let dir = tempdir("pair-ends");
    let (sock, got) = (dir.join("control.sock"), Arc::new(Mutex::new(Vec::new())));
    let says = handler(move |s| match (s.op(), s.s("name")) {
        ("status", _) => vec![(in_group(json!({})), Vec::new())],
        (_, "close") => vec![done(json!({}))],
        _ => vec![(json!({"done": true, "code": "c0de"}), br#"{"state":"connecting","version":1}"#.to_vec())],
    });
    for at in [&sock, &dir.join("admin.sock")] {
        serve(UnixListener::bind(at).unwrap(), says.clone(), got.clone());
    }
    let mut cmd = Command::new(bin::cbb());
    cmd.args(["pair", "-code"]).current_dir(&dir).stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut cbb =
        cmd.env("CBB_LANG", "en").env("CBB_SOCKET", &sock).env("CBB_STATE", dir.join("state")).spawn().unwrap();
    std::io::Write::write_all(cbb.stdin.as_mut().unwrap(), b"5566 7788\n").unwrap();
    let mut out = std::io::BufReader::new(cbb.stdout.take().unwrap());
    let mut said = String::new();
    while !said.contains("Looking for") {
        assert_ne!(std::io::BufRead::read_line(&mut out, &mut said).unwrap(), 0, "{said}");
    }
    assert!(Command::new("kill").args(["-INT", &cbb.id().to_string()]).status().unwrap().success());
    assert_eq!(cbb.wait().unwrap().code(), Some(130));
    assert_eq!(got.lock().unwrap().last().map(|s: &Sent| s.s("name").to_owned()).as_deref(), Some("close"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Ctrl+C ends the invitation at the service, and its file goes with it. The text
/// is in the file alone: not in what cbb prints, and not in its arguments.
#[test]
fn an_invitation_ends_with_its_command() {
    let dir = tempdir("invite");
    let (sock, got) = (dir.join("control.sock"), Arc::new(Mutex::new(Vec::new())));
    let shows = br#"{"state":"show","version":1,"invite":"cbb://join#dGhlIHRleHQ","expires_ms":1700000000000}"#;
    let says = handler(move |s| match s.s("name") {
        "close" => vec![done(json!({}))],
        _ => vec![(json!({"done": true, "code": "c0de"}), shows.to_vec())],
    });
    for at in [&sock, &dir.join("admin.sock")] {
        serve(UnixListener::bind(at).unwrap(), says.clone(), got.clone());
    }
    let mut cmd = Command::new(bin::cbb());
    cmd.args(["invite", "-for", "2h"]).current_dir(&dir).stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut cbb =
        cmd.env("CBB_LANG", "en").env("CBB_SOCKET", &sock).env("CBB_STATE", dir.join("state")).spawn().unwrap();
    let mut out = std::io::BufReader::new(cbb.stdout.take().unwrap());
    let mut said = String::new();
    while !said.contains("Ctrl+C") {
        assert_ne!(std::io::BufRead::read_line(&mut out, &mut said).unwrap(), 0, "{said}");
    }
    let file = dir.join("cbb.cbbinvite");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "cbb://join#dGhlIHRleHQ\n");
    let listed = std::fs::read(format!("/proc/{}/cmdline", cbb.id())).unwrap();
    assert!(!String::from_utf8_lossy(&listed).contains("join#"));
    assert!(Command::new("kill").args(["-INT", &cbb.id().to_string()]).status().unwrap().success());
    assert_eq!(cbb.wait().unwrap().code(), Some(130));
    out.read_to_string(&mut said).unwrap();
    assert!(said.contains("is cancelled") && !said.contains("dGhlIHRleHQ"), "{said}");
    assert!(!file.exists());
    let got = got.lock().unwrap();
    let first = got.iter().find(|s: &&Sent| s.op() == "invite").unwrap();
    assert_eq!(first.i("expires"), 7200);
    assert_eq!(got.last().unwrap().s("name"), "close");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn status_lines() {
    let dir = tempdir("status");
    for (st, want_line) in [
        (json!({"os": "linux"}), "Run cbb new here to start one"),
        (json!({"os": "macos"}), "Run cbb new here to start one"),
        (json!({"os": "windows", "device": "d1", "group": "g1"}), "Device d1 (Windows, full), group g1"),
        (
            json!({"os": "macos", "why": [{"code": "removed", "level": "stop"}]}),
            "This device was removed from the group.\nNot in a group.",
        ),
        (json!({"os": "linux", "group": "g1", "mode": "shared"}), "the group's copies come here."),
        (json!({"os": "linux", "group": "g1", "mode": "own"}), "Sync is off until cbb sync on"),
        (
            json!({"os": "linux", "group": "g1", "mode": "own", "sync_until_ms": 1_800_000_000_000i64}),
            "Sync is off until 20",
        ),
    ] {
        let r = run_in(&dir, &["status"], "", status(st.clone()), b"");
        want(&format!("status of {st}"), &r, 0, want_line, "");
    }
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
    assert!(
        r.code == 1 && r.stdout.is_empty(),
        "a hidden text without -hidden: {} {:?} {:?}",
        r.code,
        r.stdout,
        r.stderr
    );
    let r = run_with(&dir, &["paste", "-terminal", "-hidden"], "", secret(), &[]);
    assert!(r.code == 0 && r.stdout == "hunter2", "a hidden text with -hidden: {} {:?}", r.code, r.stdout);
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
                name: "a hidden text typed, with Enter",
                args: &["paste", "-on", "desk", "-type", "-enter", "-hidden"],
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
                name: "-hidden and files",
                args: &["paste", "-on", "desk", "-hidden", "a.txt"],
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

/// cbb global: what it says of sync over the internet, the question before
/// it turns on, and the request each verb of its usage sends.
#[test]
fn global_commands() {
    let away = |name: &'static str| json!({"away": {"name": name}});
    run_cases(
        "global",
        vec![
            Case {
                name: "status",
                args: &["global"],
                answer: in_group(json!({"away": {"on": false}})),
                sent: Some(("status", None)),
                stdout: "Sync over the internet: off",
                ..Case::default()
            },
            Case {
                name: "status through a server of its own",
                args: &["global"],
                answer: in_group(json!({"away": {
                    "on": true, "address": "203.0.113.7:8765", "secret_path": true, "connected": true
                }})),
                sent: Some(("status", None)),
                stdout: "Sync over the internet: on, through 203.0.113.7:8765, the group's own server, with a secret path.",
                ..Case::default()
            },
            Case {
                name: "the server of the group",
                args: &["global", "server"],
                answer: in_group(json!({"away": {"on": false, "address": "cbb.tools:443", "project": true}})),
                sent: Some(("status", None)),
                stdout: "The server of the group: cbb.tools:443, the server of the CBB project.",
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
                name: "on, no answer on standard input",
                args: &["global", "on"],
                code: 1,
                stderr: "no answer on standard input",
                ..Case::default()
            },
            Case {
                name: "on",
                args: &["global", "on"],
                stdin: "yes\n",
                answer: away("on"),
                sent: Some(("away", Some(|s| s.s("name") == "on" && s.b("consent")))),
                stdout: "Turn it on? [y/N]",
                ..Case::default()
            },
            Case {
                name: "on, refused",
                args: &["global", "on", "-yes"],
                answer: err("CBB cannot do this yet"),
                sent: Some(("away", Some(|s| s.s("name") == "on" && s.b("consent")))),
                code: 1,
                stderr: "CBB cannot do this yet",
                ..Case::default()
            },
            Case {
                name: "off elsewhere",
                args: &["global", "off", "-on", "desk"],
                answer: away("off"),
                sent: Some(("away", Some(|s| s.s("name") == "off" && s.s("device") == "desk"))),
                ..Case::default()
            },
            Case {
                name: "server, its link on standard input",
                args: &["global", "server", "-"],
                stdin: "cbb://server?addr=203.0.113.7:9000&path=0123456789\ny\n",
                answer: away("server"),
                sent: Some((
                    "away",
                    Some(|s| {
                        s.s("name") == "server"
                            && s.s("link") == "cbb://server?addr=203.0.113.7:9000&path=0123456789"
                            && s.b("consent")
                    }),
                )),
                stdout: "The group's devices will meet over the internet at 203.0.113.7:9000.",
                ..Case::default()
            },
            Case {
                name: "server, declined",
                args: &["global", "server", "default"],
                stdin: "no\n",
                code: 1,
                stdout: "at cbb.tools:443.",
                ..Case::default()
            },
            Case {
                name: "server, no link on standard input",
                args: &["global", "server", "-yes", "-"],
                code: 1,
                stderr: "there is no link on standard input",
                ..Case::default()
            },
            Case {
                name: "server, no link at all",
                args: &["global", "server", "-yes", "203.0.113.7:9000"],
                code: 1,
                stderr: "This is no link to a server.",
                ..Case::default()
            },
            Case {
                name: "server, back to the one of the project",
                args: &["global", "server", "-yes", "default"],
                answer: away("server"),
                sent: Some(("away", Some(|s| s.s("name") == "server" && s.s("link").is_empty()))),
                ..Case::default()
            },
            Case {
                name: "what the service may reach, with nothing that limits it",
                args: &["global", "allow"],
                answer: in_group(json!({"away": {"on": false}})),
                sent: Some(("status", None)),
                stdout: "This computer's service already has what it needs: the local network only.",
                ..Case::default()
            },
            Case {
                name: "an unknown verb",
                args: &["global", "sideways"],
                code: 2,
                stderr: "usage: cbb global",
                ..Case::default()
            },
            Case {
                name: "global -h",
                args: &["global", "-h"],
                stdout: "cbb global server [-yes] -|LINK|default",
                ..Case::default()
            },
        ],
    );
}

#[test]
fn invite_refusals() {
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
        ],
    );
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

/// The service's side of cbb copy FILE: it takes the copy-media request, its
/// parts and their bytes, and answers once the last part came (with refused
/// as the error, if any).
fn media_service(refused: &'static str) -> Handler {
    handler(move |s| match (s.op(), s.b("done")) {
        ("part", true) if refused.is_empty() => vec![done(json!({"name": "Desk"}))],
        ("part", true) => vec![done(err(refused))],
        _ => vec![],
    })
}

/// What cbb sent: the request, and each part with its bytes.
fn uploaded(r: &Run) -> (&Sent, Vec<(Value, Vec<u8>)>) {
    let mut parts: Vec<(Value, Vec<u8>)> = Vec::new();
    for s in &r.sent {
        match s.op() {
            "part" if !s.b("done") => parts.push((s.h["part"].clone(), Vec::new())),
            "data" => parts.last_mut().expect("bytes before a part").1.extend_from_slice(&s.payload),
            _ => {}
        }
    }
    (r.sent.iter().find(|s| s.op().ends_with("_media")).expect("a request with parts"), parts)
}

/// cbb send -on DEVICE FILE..., the files of cbb paste -on, and the formatting
/// of cbb copy -type html.
#[test]
fn files_go_to_a_device() {
    let dir = tempdir("send-files");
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

    let r = run_with(&dir, &["send", "-on", "desk", &notes], "", media_service(""), &[]);
    want("send FILE", &r, 0, "Delivered to Desk.", "");
    let (asked, parts) = uploaded(&r);
    assert_eq!((asked.op(), asked.s("device"), asked.s("method")), ("send_media", "desk", ""));
    assert!(parts.len() == 1 && parts[0].0["path"] == "notes.txt" && parts[0].1 == b"hello", "{parts:?}");

    let r = run_with(&dir, &["send", &photos, &notes, "-on", "desk"], "", media_service(""), &[]);
    want("send DIR FILE", &r, 0, "Delivered to Desk.", "");
    let (_, parts) = uploaded(&r);
    let body = |p: &str| parts.iter().find(|(h, _)| h["path"] == p).map(|(_, b)| b.clone()).unwrap_or_default();
    assert!(body("photos/deep/b.jpg") == b"more bytes" && body("photos/a.jpg") == b"jpeg bytes", "{parts:?}");

    let r = run_with(&dir, &["send", "-on", "desk", &notes], "", media_service("Desk has no room"), &[]);
    want("files that do not arrive", &r, 1, "", "Desk has no room");
    assert!(!r.stdout.contains("Delivered"), "{:?}", r.stdout);

    for (what, args, code, stderr) in [
        ("no device", vec!["send", &notes], 2, "cbb send -on DEVICE FILE..."),
        ("no file", vec!["send", "-on", "desk"], 2, "cbb send -on DEVICE FILE..."),
        ("-on of nothing", vec!["send", "-on"], 2, "cbb send -on DEVICE FILE..."),
        ("an unknown flag", vec!["send", "-hidden", "-on", "desk", &notes], 2, "cbb send -on DEVICE FILE..."),
        ("a missing file", vec!["send", "-on", "desk", "none"], 1, "none"),
        ("a special file", vec!["send", "-on", "desk", "/dev/null"], 1, "/dev/null is not a file or a folder"),
        ("-type of a folder", vec!["copy", "-type", "html", "-text", "x", &photos], 1, "is not a file"),
    ] {
        let r = run_with(&dir, &args, "", media_service(""), &[]);
        want(what, &r, code, "", stderr);
        assert!(r.sent.is_empty(), "{what}: sent {:?}", ops(&r));
    }

    // A link in a folder is neither followed nor sent, and cbb says so.
    std::os::unix::fs::symlink(&notes, dir.join("photos/link.txt")).unwrap();
    let r = run_with(&dir, &["send", "-on", "desk", &photos], "", media_service(""), &[]);
    want("a folder with a link", &r, 0, "Delivered", "left out 1 links and special files");
    let (_, parts) = uploaded(&r);
    assert!(!parts.iter().any(|(h, _)| h["path"] == "photos/link.txt"), "{parts:?}");

    // The formatting of a text goes with the text to the whole group.
    let r = run_with(&dir, &["copy", "-type", "HTML", "-text", "alt", &notes], "", media_service(""), &[]);
    want("copy -type html", &r, 0, "", "");
    let (asked, parts) = uploaded(&r);
    assert_eq!((asked.op(), text(asked)), ("copy_media", "alt".to_string()));
    assert!(parts.len() == 1 && parts[0].0["type"] == "text/html" && parts[0].1 == b"hello", "{parts:?}");

    // cbb paste -on DEVICE FILE... pastes them there, and -image an image as
    // what it is; -image takes a .png or .jpg file alone.
    let r = run_with(&dir, &["paste", "-on", "desk", "-enter", &notes], "", media_service(""), &[]);
    want("paste -on FILE", &r, 0, "Pasted on desk.", "");
    let (asked, parts) = uploaded(&r);
    assert_eq!((asked.op(), asked.s("device"), asked.s("method")), ("send_media", "desk", "paste"));
    assert!(asked.b("enter") && parts[0].0["path"] == "notes.txt", "{:?} {parts:?}", asked.h);
    let shot = write("shot.PNG", "png bytes");
    let r = run_with(&dir, &["paste", "-on", "desk", "-image", &shot], "", media_service(""), &[]);
    want("paste -on -image", &r, 0, "Pasted on desk.", "");
    let (_, parts) = uploaded(&r);
    assert!(parts.len() == 1 && parts[0].0["type"] == "image/png" && parts[0].1 == b"png bytes", "{parts:?}");
    let r = run_with(&dir, &["paste", "-on", "desk", "-image", &notes], "", media_service(""), &[]);
    want("paste -on -image of a text", &r, 1, "", "-image takes a .png or .jpg file");
    assert!(r.sent.is_empty(), "sent {:?}", ops(&r));
    // At a terminal cbb pastes this device's clipboard there, a hidden text as
    // one.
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
            if s.op() == "files" {
                return vec![done(json!({}))];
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

    // Again: image.png is there now, so the second one gets a number.
    let image = |b| serve(vec![part(json!({"type": "image/png", "size": 2})), data(b)]);
    let r = run_with(&dir, &["paste", "-o", &o], "", image(b"xx"), &[]);
    want("paste -o beside a file", &r, 0, "image (2).png", "");
    assert_eq!(std::fs::read(out.join("image.png")).unwrap(), b"pn");
    assert_eq!(std::fs::read(out.join("image (2).png")).unwrap(), b"xx");

    // What a paste made is taken away when it fails.
    let breaks =
        vec![part(json!({"path": "b.txt", "size": 1})), data(b"b"), part(json!({"path": "none/c.txt", "size": 1}))];
    let r = run_with(&dir, &["paste", "-o", &o], "", serve(breaks), &[]);
    want("paste -o of a copy that breaks", &r, 1, "", "in a folder it does not hold");
    assert!(!out.join("b.txt").exists(), "the failed paste left b.txt");

    // Files that other devices sent come first, one lot after the other, and
    // the service hears that they are saved.
    let left = std::sync::Mutex::new(vec!["02", "01"]);
    let lots = handler(move |s| {
        let mut left = left.lock().unwrap();
        match s.op() {
            "files" => vec![done(json!({"value": left.last().copied().unwrap_or("")}))],
            "files_took" => {
                assert_eq!(left.pop(), Some(s.s("value")));
                vec![done(json!({}))]
            }
            _ => {
                let name = format!("lot {}.txt", s.s("value"));
                vec![(json!({}), vec![]), (json!({"part": {"path": name, "size": 0}}), vec![]), done(json!({}))]
            }
        }
    });
    let r = run_with(&dir, &["paste", "-o", &o], "", lots, &[]);
    want("paste -o of files that wait", &r, 0, "lot 02.txt", "");
    assert_eq!(ops(&r), ["files", "paste_media", "files_took", "files", "paste_media", "files_took", "files"]);
    assert!(out.join("lot 01.txt").exists() && out.join("lot 02.txt").exists());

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
                stdout: "Admins and settings of the group (on its main device",
                ..Case::default()
            },
            Case { name: "help all", args: &["help", "all"], stdout: "Rarely needed\n  network", ..Case::default() },
            Case {
                name: "help one command",
                args: &["help", "global"],
                stdout: "  global server [-|LINK|default]",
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
            Case { name: "remove -h", args: &["remove", "-h"], stdout: "  remove <name or ID>", ..Case::default() },
        ],
    );
}

/// Every command says how it is called when -h follows it: on standard
/// output, with 0, and it does nothing else.
#[test]
fn every_command_has_help() {
    // The commands that main() of member/src/lib.rs knows.
    let main = include_str!("../src/lib.rs");
    let (_, list) = main.split_once("let res = match cmd {").unwrap();
    let (list, _) = list.split_once("                \"cbb\" if !rest.is_empty()").unwrap();
    let mut commands: Vec<&str> = Vec::new();
    for arm in list.lines().filter(|l| l.starts_with("                \"")) {
        let (names, _) = arm.split_once(" => ").unwrap();
        commands.extend(names.split('"').skip(1).step_by(2).filter(|n| !n.starts_with('-')));
    }
    assert!(commands.len() > 35 && commands.contains(&"service") && commands.contains(&"unmute"), "{commands:?}");
    let dir = tempdir("help");
    let mut failed = Vec::new();
    for cmd in commands {
        for flag in ["-h", "--help"] {
            let r = run_in(&dir, &[cmd, flag], "", json!({}), b"");
            let named = r.stdout.lines().any(|l| l.split_whitespace().any(|w| w == cmd));
            if r.code != 0 || !named || !r.stderr.is_empty() || !r.sent.is_empty() {
                failed.push(format!("cbb {cmd} {flag}: {}, {:?}, {:?}, sent {:?}", r.code, r.stdout, r.stderr, r.sent));
            }
        }
    }
    let r = run_in(&dir, &["global", "server", "-h"], "", json!({}), b"");
    assert!(r.code == 0 && r.stdout.contains("cbb global server [-yes]") && r.sent.is_empty(), "{:?}", r.stdout);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// A reader that has gone, as after cbb help all | head, ends the command
/// quietly; a standard output that takes nothing is an error that says so.
#[test]
fn a_reader_that_has_gone_ends_the_command() {
    for args in [&["help", "all"][..], &["version"], &["service", "-h"]] {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let out = Command::new(bin::cbb()).args(args).env("CBB_LANG", "en").stdout(writer).output().unwrap();
        assert_eq!((out.status.code(), String::from_utf8_lossy(&out.stderr).as_ref()), (Some(141), ""), "{args:?}");
    }
    // No group is made whose recovery key nobody read.
    let dir = tempdir("gone");
    let (sock, got) = (dir.join("admin.sock"), Arc::new(Mutex::new(Vec::new())));
    serve(UnixListener::bind(&sock).unwrap(), making(true), got.clone());
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let mut new = Command::new(bin::cbb());
    new.args(["new", "-yes"]).env("CBB_LANG", "en").env("CBB_SOCKET", dir.join("control.sock"));
    let out = new.stdout(writer).output().unwrap();
    assert_eq!((out.status.code(), String::from_utf8_lossy(&out.stderr).as_ref()), (Some(141), ""));
    let ops: Vec<String> = got.lock().unwrap().iter().map(|s: &Sent| s.op().to_string()).collect();
    let asked = |op: &str| ops.iter().any(|o| o == op);
    assert!(asked("new") && !asked("recovery_key"), "{ops:?}");
    let _ = std::fs::remove_dir_all(&dir);
    #[cfg(target_os = "linux")]
    {
        let full = std::fs::OpenOptions::new().write(true).open("/dev/full").unwrap();
        let out = Command::new(bin::cbb()).arg("version").env("CBB_LANG", "en").stdout(full).output().unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{said}");
        assert!(said.starts_with("cbb: cannot write the text: No space left on device"), "{said}");
    }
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
                name: "next copy -hidden",
                args: &["next", "copy", "-hidden", "5", "3610a686"],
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
        // The Next stops a tape whose sound takes nothing and never ends.
        std::fs::write(&aplay, format!("#!/bin/sh\n: > '{}'\nexec /bin/sleep 1000\n", heard.display())).unwrap();
        let (sounds, env) = (heard.clone(), [("PATH", path.as_str())]);
        let stops: Types = Box::new(move |next| {
            next.write_all(b"g").unwrap();
            while !sounds.exists() {
                std::thread::sleep(Duration::from_millis(5));
            }
            // By now the pipe is full, or will be: nothing reads it.
            std::thread::sleep(Duration::from_millis(300));
            next.write_all(&[3]).unwrap();
        });
        let r = run_on(&dir, &["next", "image", "-tape"], stops, png_part(), &env, false);
        want("next image -tape stopped without a sound", &r, 0, "CBBI ", "");
        let empty = dir.join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        let r = run_with(&dir, &["next", "image", "-tape"], "g", png_part(), &[("PATH", empty.to_str().unwrap())]);
        want("next image -tape without aplay", &r, 1, "CBBERR the Pi cannot play sound (aplay)", "");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// cbb update's settings in a rootless install, whose user owns the
/// updater's folder: where updates come from, and what installed this copy.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "rootless installs are Linux only")]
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
#[cfg_attr(not(target_os = "linux"), ignore = "rootless installs are Linux only")]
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

/// cbb leave asks first and says what it deletes; a no, or no answer,
/// changes nothing. On the main device it asks whether to close the group for
/// the others, and then the group is closed and the device still in it.
#[test]
fn leave() {
    let dir = tempdir("leave");
    let r = run_in(&dir, &["leave", "-yes"], "", status(json!({})), b"");
    want("in no group", &r, 1, "", "this device is in no group");
    assert!(!ops(&r).contains(&"leave"), "{:?}", ops(&r));
    let r = run_in(&dir, &["leave", "-now"], "", json!({}), b"");
    want("usage", &r, 2, "", "usage: cbb leave [-close | -without-closing] [-yes]");
    let member = || in_group(json!({}));
    let r = run_in(&dir, &["leave"], "n\n", member(), b"");
    want("no", &r, 1, "Leave the group? [y/N] Nothing changed.", "");
    assert!(!ops(&r).contains(&"leave"), "{:?}", ops(&r));
    let r = run_in(&dir, &["leave"], "", member(), b"");
    want("no answer", &r, 1, "Leave the group? [y/N]", "no answer on standard input");
    assert!(!ops(&r).contains(&"leave"), "{:?}", ops(&r));
    let r = run_in(&dir, &["leave"], "y\n", member(), b"");
    want("yes", &r, 0, "Left the group: cbb pair joins one.", "");
    assert!(r.sent.iter().any(|s| s.op() == "leave" && !s.b("close")));

    // The main device: the devices it names, and the answer that the group
    // is closed. One flag closes it without the question.
    let main = |closed: bool| {
        let mut h = in_group(json!({}));
        h["devices"] = json!([{"id": "a", "name": "desk", "self": true, "root": true}, {"id": "b", "name": "nas"}]);
        if closed {
            h["close"] = json!(true);
        }
        h
    };
    let r = run_in(&dir, &["leave"], "n\n", main(false), b"");
    want("the main device, no", &r, 1, "ends for every device: nas.", "");
    want("the main device, no", &r, 1, "Close the group? [y/N] Nothing changed.", "");
    assert!(!ops(&r).contains(&"leave"), "{:?}", ops(&r));
    for (args, input) in [(&["leave"][..], "y\n"), (&["leave", "-close"], "y\n"), (&["leave", "-close", "-yes"], "")] {
        let r = run_in(&dir, args, input, main(true), b"");
        want("closed", &r, 0, "The group is closed. Keep this device on", "");
        assert!(r.sent.iter().any(|s| s.op() == "leave" && s.b("close")), "{args:?}");
    }
    let r = run_in(&dir, &["leave", "-yes"], "", main(false), b"");
    assert!(r.sent.iter().any(|s| s.op() == "leave" && !s.b("close")), "-yes alone never closes the group");

    // In the closed group: who learns nothing more once it leaves.
    let over = in_group(json!({"why": [{"code": "group_closed", "level": "stop"}]}));
    let r = run_in(&dir, &["leave"], "y\n", over, b"");
    want("a closed group", &r, 0, "learn it only from this device", "");
    want("a closed group", &r, 0, "Left the group: cbb pair joins one.", "");
    assert!(r.sent.iter().any(|s| s.op() == "leave" && !s.b("close")));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A main device whose key for closing the group is gone: cbb leave says so,
/// names the recovery key where somebody may have kept one, and asks whether
/// to leave the group to the others.
#[test]
fn leave_without_closing() {
    let dir = tempdir("leave-behind");
    let service = |kept: bool| -> Handler {
        let unsaved = json!([{"id": "n", "kind": "recovery_not_saved", "dismissable": true}]);
        let mut h = in_group(json!({ "notices": if kept { json!([]) } else { unsaved } }));
        h["devices"] = json!([{"id": "a", "name": "desk", "self": true, "root": true}, {"id": "b", "name": "nas"}]);
        Arc::new(move |s: &Sent| {
            let gone = json!({"error": "no key", "details": "records/key_lost: the chip has none (EngineError)"});
            vec![(if s.op() == "leave" && s.b("close") { gone } else { h.clone() }, Vec::new())]
        })
    };
    let leaves = |r: &Run| -> Vec<(bool, bool)> {
        r.sent.iter().filter(|s| s.op() == "leave").map(|s| (s.b("close"), s.b("without_closing"))).collect()
    };
    let run = |args: &[&str], input, kept| run_with(&dir, args, input, service(kept), &[]);

    let r = run(&["leave"], "y\ny\n", true);
    want("both answers yes", &r, 0, "gone from this device for good.", "");
    want("both answers yes", &r, 0, "(cbb recovery), and the group goes on.", "");
    want("both answers yes", &r, 0, "until you leave it on each of them: nas.", "");
    want("both answers yes", &r, 0, "Left the group: cbb pair joins one.", "");
    assert_eq!(leaves(&r), [(true, false), (false, true)]);
    let r = run(&["leave"], "y\nn\n", false);
    want("no at the second", &r, 1, "without closing it? [y/N] Nothing changed.", "");
    assert!(!r.stdout.contains("recovery key"), "nobody kept one: {}", r.stdout);
    assert_eq!(leaves(&r), [(true, false)]);

    // The window: exit code 78 has it ask, then it leaves with the flag.
    let r = run(&["leave", "-close", "-yes"], "", true);
    want("the window closes", &r, 78, "", "cbb leave -without-closing");
    assert_eq!(leaves(&r), [(true, false)]);
    let r = run(&["leave", "-without-closing", "-yes"], "", true);
    want("the window leaves", &r, 0, "Left the group", "");
    assert_eq!(leaves(&r), [(false, true)]);
    let r = run(&["leave", "-without-closing"], "n\n", true);
    want("the flag alone asks", &r, 1, "without closing it? [y/N] Nothing changed.", "");
    assert_eq!(leaves(&r), []);
    want("one of the two", &run(&["leave", "-close", "-without-closing"], "", true), 2, "", "usage: cbb leave");
    let _ = std::fs::remove_dir_all(&dir);
}

/// What cbb service refuses before it starts (docs/reference/cli.md,
/// `cbb service`): a flag it does not know, a flag without its value, and a
/// name the group takes no device by.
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
            Case { name: "no value", args: &["service", "-name"], code: 1, stderr: "needs a value", ..Case::default() },
            Case {
                name: "name",
                args: &["service", "-name", ""],
                code: 1,
                stderr: "the device name must be 1 to 64 bytes",
                ..Case::default()
            },
        ],
    );
}

/// cbb update -auto in a rootless install (docs/reference/cli.md, `cbb
/// update`): on writes the user's own systemd units, a oneshot service that
/// runs cbb update -timer and a daily timer, and enables the timer with
/// systemctl --user; off disables it and removes both units.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "rootless installs are Linux only")]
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
/// or with -yubikey the PIN, comes from standard input as a secret. The
/// person's yes names the list they saw, and the group is here once they
/// kept the new recovery key.
#[test]
fn recovery_takes_the_key_from_standard_input() {
    let dir = tempdir("recovery");
    let root = "This computer is the group's main device now";
    const KEY: &str = "ABCD EFGH IJKL\n";
    let list = "The copy of the group: Old Mac\nThe group has changed since this copy was made";
    for (args, typed, code, out, err, did) in [
        (&["-leave", "Old Mac"][..], "n\ny\ny\n", 0, root, "", &["key", "leave", "yes", "saved"][..]),
        (&["-yes"], "", 0, root, "", &["key", "yes", "saved"]),
        (&[], "n\ny\nn\ny\n", 0, root, "", &["key", "yes", "skip"]),
        (&[], "n\ny\nn\nn\n", 1, "Nothing changed.", "", &["key", "yes", "close"]),
        (&[], "n\nn\n", 1, "Nothing changed.", "", &["key", "close"]),
        (&[], "", 1, list, "", &["key", "close"]),
    ] {
        let args = [&["recovery"], args].concat();
        let r = run_with(&dir, &args, &format!("{KEY}{typed}"), taking(true), &[]);
        want(&format!("{args:?} {typed:?}"), &r, code, out, err);
        assert_eq!(answers(&r), did, "{args:?} {typed:?}");
        assert_eq!(r.stdout.contains("EEEE FFFF GGGG HHHH"), did.contains(&"yes"), "{:?}", r.stdout);
        assert!(r.stdout.contains("Old Mac (the main device)"), "{:?}", r.stdout);
        assert_eq!(r.stdout.contains("keys are in a file here"), code == 0, "{:?}", r.stdout);
        for (name, seq) in [("yes", if args.contains(&"-leave") { 2 } else { 1 }), ("key", 0)] {
            assert!(r.sent.iter().filter(|s| s.s("name") == name).all(|s| s.i("seq") == seq), "{:?}", r.sent);
        }
        let leave: Vec<_> = r.sent.iter().flat_map(|s| s.list("leave")).collect();
        assert_eq!(leave.is_empty(), !args.contains(&"-leave"), "{leave:?}");
    }
    for (args, typed, code, out, err, did) in [
        (&["-yubikey"][..], "123456\nn\ny\n123456\n", 0, root, "", &["yubikey", "yes", "yubikey"][..]),
        // The card did not take the new key: the sheet is there still.
        (
            &["-yubikey"],
            "123456\nn\ny\n000000\ny\n",
            0,
            root,
            "The recovery key is not on the YubiKey: wrong PIN",
            &["yubikey", "yes", "yubikey", "show", "saved"],
        ),
        (&["-yubikey"], "000000\n", 1, "", "wrong PIN", &["yubikey", "close"]),
        (&[], "ABCD\n", 1, "", "not the group's recovery key", &["key", "close"]),
        (&[], "\n", 2, "", "no recovery key was typed", &["close"]),
        (&["-yubikey"], "", 2, "", "no PIN was typed", &["close"]),
        (&["-yubikey"], leak("1".repeat(65)), 1, "", "longer than 64 characters", &["close"]),
    ] {
        let args = [&["recovery"], args].concat();
        let r = run_with(&dir, &args, typed, taking(true), &[]);
        want(&format!("{args:?} {typed:?}"), &r, code, out, err);
        assert_eq!(answers(&r), did, "{args:?} {typed:?}");
    }
    // Without hardware the person agrees to a file first, as with cbb new.
    let file = dir.join("code");
    std::fs::write(&file, "").unwrap();
    let window = ["-app", file.to_str().unwrap()];
    for (args, typed, code, out, err, did) in [
        (&[][..], "y\nABCD EFGH IJKL\nn\ny\ny\n", 0, "keys in a file here? [y/N]", "", &["key", "yes", "saved"][..]),
        (&[], "n\n", 1, "Nothing changed.", "", &[]),
        (&["-yes"], KEY, 79, "", "-keys-in-file", &[]),
        (&["-yes", "-keys-in-file"], KEY, 0, root, "", &["key", "yes", "saved"]),
        (&window, "", 79, "", "-keys-in-file", &[]),
        // The window leads the person through the rest itself.
        (&["-keys-in-file", window[0], window[1]], "", 0, "", "", &[]),
    ] {
        let args = [&["recovery"], args].concat();
        let r = run_with(&dir, &args, typed, taking(false), &[]);
        want(&format!("{args:?} {typed:?}"), &r, code, out, err);
        assert_eq!(answers(&r), did, "{args:?} {typed:?}");
    }
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "c0de");
    for args in [
        &["-slot"][..],
        &["-destroy", "-yes"],
        &["-app", "x", "-again"],
        &["-app"],
        &["-app", "x", "-yes"],
        &["-app", "x", "-yubikey"],
        &["-app", "x", "-leave", "Mac"],
    ] {
        let r = run_in(&dir, &[&["recovery"], args].concat(), "", json!({}), b"");
        want(&format!("{args:?}"), &r, 2, "", "cbb recovery [-yes | -yubikey] [-keys-in-file]");
    }
    // An answer without a group: this computer is not the main device.
    let unsure = group_then("", |s| match (s.op(), s.s("name")) {
        ("recover", _) => vec![(json!({"code": "c0de", "name": "key"}), Vec::new())],
        (_, "key") => {
            let list = json!({"version": 1, "devices": [{"id": "d1", "name": "desk"}]});
            vec![(json!({"code": "c0de", "name": "list"}), list.to_string().into_bytes())]
        }
        _ => vec![(json!({}), Vec::new())],
    });
    let r = run_with(&dir, &["recovery", "-yes"], KEY, unsure, &[]);
    want("not done", &r, 1, "", "the service did not make this device the group's main device");
    assert!(!r.stdout.contains("main device now"), "{:?}", r.stdout);
    // CBB cannot do it: nobody is asked for a key.
    let refused = group_then("", |_| vec![(json!({"error": "CBB cannot do this yet."}), Vec::new())]);
    let r = run_with(&dir, &["recovery"], KEY, refused, &[]);
    want("refused at once", &r, 1, "", "CBB cannot do this yet.");
    assert_eq!(ops(&r).iter().filter(|o| **o != "status").count(), 1, "{:?}", ops(&r));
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
                name: "copy, an unknown flag",
                args: &["copy", "-bogus"],
                code: 2,
                stderr: "cbb copy [-hidden]",
                ..Case::default()
            },
            Case {
                name: "copy, -type without its value",
                args: &["copy", "-type"],
                code: 2,
                stderr: "cbb copy [-hidden]",
                ..Case::default()
            },
            Case {
                name: "paste, an unknown flag",
                args: &["paste", "-bogus"],
                code: 2,
                stderr: "cbb paste [-terminal [-lines] [-hidden]]",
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
                stderr: "usage: cbb status",
                ..Case::default()
            },
            Case {
                name: "leave, an unknown flag",
                args: &["leave", "-now"],
                code: 2,
                stderr: "cbb leave [-close | -without-closing] [-yes]",
                ..Case::default()
            },
            Case {
                name: "leave in no group",
                args: &["leave", "-yes"],
                answer: status(json!({})),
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

/// The key of a move to a device that is lost now goes with the one the person
/// has: cbb asks for it, or -again says so (docs/reference/cli.md, `cbb
/// recovery`).
#[test]
fn recovery_takes_the_key_of_a_move_before() {
    let dir = tempdir("recovery-again");
    const SECOND: &str = "MNOP QRST UVWX";
    const THIRD: &str = "YZAB CDEF GHIJ";
    let service = || {
        let given = std::sync::atomic::AtomicUsize::new(0);
        group_then("", move |s| {
            let key = matches!(s.s("name"), "key" | "yubikey");
            let given = given.fetch_add(usize::from(key), std::sync::atomic::Ordering::Relaxed);
            let list = |again: bool| {
                let list = json!({"version": 1, "devices": [{"id": "d1", "name": "desk"}], "again": again});
                vec![(done(json!({"code": "c0de", "name": "list"})).0, list.to_string().into_bytes())]
            };
            match (s.op(), s.s("name")) {
                ("recover", _) => vec![done(json!({"code": "c0de", "name": "key"}))],
                (_, "key") if s.payload == THIRD.as_bytes() => list(true),
                (_, "key" | "yubikey") if given < 2 => list(given == 1),
                (_, "yes") => {
                    let sheet = json!({"sheet": SHEET, "qr": "CBBR1XYZ"}).to_string().into_bytes();
                    vec![(done(json!({"code": "c0de", "name": "sheet"})).0, sheet)]
                }
                (_, "close") => vec![done(json!({}))],
                _ => vec![done(status(json!({"group": "g1"})))],
            }
        })
    };
    let root = "This computer is the group's main device now";
    let missing = "Devices that the lost device added are not in this list.";
    for (args, typed, did, slots) in [
        // Yes; on paper; no other move; the devices; the new key.
        (&[][..], format!("FIRST\ny\nn\n{SECOND}\nn\ny\ny\n"), &["key", "key", "yes", "saved"][..], ["", ""]),
        (&[], "FIRST\ny\ny\n123456\nn\ny\ny\n".into(), &["key", "yubikey", "yes", "saved"], ["", ""]),
        (&["-again"], format!("FIRST\nn\n{SECOND}\ny\ny\n"), &["key", "key", "yes", "saved"], ["", ""]),
        (&["-again", "-yes"], format!("FIRST\n{SECOND}\n"), &["key", "key", "yes", "saved"], ["", ""]),
        // Two lost ones in a row.
        (
            &[],
            format!("FIRST\ny\nn\n{SECOND}\ny\nn\n{THIRD}\nn\ny\ny\n"),
            &["key", "key", "key", "yes", "saved"],
            ["", ""],
        ),
        (
            &["-again", "-again", "-yes"],
            format!("FIRST\n{SECOND}\n{THIRD}\n"),
            &["key", "key", "key", "yes", "saved"],
            ["", ""],
        ),
        (
            &["-yubikey", "-slot", "95", "-slot", "94"],
            "123456\ny\ny\n123456\nn\ny\n123456\n".into(),
            &["yubikey", "yubikey", "yes", "yubikey"],
            ["95", "94"],
        ),
    ] {
        let args = [&["recovery"], args].concat();
        let r = run_with(&dir, &args, &typed, service(), &[]);
        want(&format!("{args:?} {typed:?}"), &r, 0, root, "");
        assert_eq!(answers(&r), did, "{args:?} {typed:?}");
        assert!(r.stdout.contains(missing), "{:?}", r.stdout);
        let asks = !args.contains(&"-again");
        assert_eq!(r.stdout.contains("already move the group"), asks, "{:?}", r.stdout);
        let keys: Vec<_> = r.sent.iter().filter(|s| matches!(s.s("name"), "key" | "yubikey")).collect();
        assert_eq!([keys[0].s("value"), keys[1].s("value")], slots, "{args:?}");
        if keys[1].s("name") == "key" {
            assert_eq!(keys[1].payload, SECOND.as_bytes());
        }
    }
    let r = run_with(&dir, &["recovery", "-again", "-yes"], "FIRST\n", service(), &[]);
    want("without the second key", &r, 2, "", "no recovery key was typed");
    assert_eq!(answers(&r), ["key", "close"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// cbb recovery -destroy erases what is on a YubiKey after a yes, and takes the
/// person's word for a sheet and for a YubiKey that they no longer have.
#[test]
fn recovery_destroys_used_keys() {
    let dir = tempdir("recovery-destroy");
    let paper = || json!({"id": "former_recovery_key/aa", "kind": "former_recovery_key", "args": {"name": "Phone"}});
    let card = || {
        let args = json!({"name": "Phone", "yubikey": "11223344", "slot": "95"});
        json!({"id": "former_recovery_key/bb", "kind": "former_recovery_key", "args": args})
    };
    let last = || json!({"id": "last_recovery_key/cc", "kind": "last_recovery_key"});
    let place = "is on the YubiKey 11223344, in slot 95.";
    let is_left = "A used recovery key is left";
    let (erased, said) = (("recovery_erase", "former_recovery_key/bb"), ("dismiss", "former_recovery_key/aa"));
    let lost = ("dismiss", "former_recovery_key/bb");
    for (notices, typed, code, out, err, did) in [
        (vec![card()], "y\n123456\n", 0, "The recovery key is gone from the YubiKey.", "", vec![erased]),
        (vec![card()], "y\n000000\n", 1, place, "wrong PIN", vec![erased]),
        (vec![card()], "y\n\n", 2, place, "no PIN was typed", vec![]),
        (vec![card()], "n\nn\n", 1, is_left, "", vec![]),
        (vec![card()], "", 1, is_left, "", vec![]),
        (vec![card()], "n\ny\n", 0, "no longer have this YubiKey", "", vec![lost]),
        (vec![paper()], "y\n", 0, "Did you destroy them all?", "", vec![said]),
        (vec![paper()], "n\n", 1, is_left, "", vec![]),
        (vec![paper(), card()], "y\ny\n123456\n", 0, place, "", vec![said, erased]),
        (vec![last()], "", 1, "", "the recovery key is still needed", vec![]),
        (vec![], "", 0, "There is no used recovery key to destroy.", "", vec![]),
    ] {
        let given = json!(notices);
        let service = handler(move |s| match s.op() {
            "status" => vec![done(in_group(json!({ "notices": given })))],
            "recovery_erase" if s.payload != b"123456" => vec![(json!({"error": "wrong PIN"}), Vec::new())],
            _ => vec![done(json!({}))],
        });
        let r = run_with(&dir, &["recovery", "-destroy"], typed, service, &[]);
        want(&format!("{notices:?} {typed:?}"), &r, code, out, err);
        let of = r.sent.iter().filter(|s| s.op() != "status").map(|s| (s.op(), s.s("value")));
        assert_eq!(of.collect::<Vec<_>>(), did, "{notices:?} {typed:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// What cbb asks only a person at a terminal (docs/reference/cli.md): cbb
/// recovery prompts for the key or the YubiKey's PIN, and once more after a
/// typing error, and names who stays and who leaves; cbb keyboard
/// pair waits for a device to ask and lets it on a yes; cbb remote code
/// asks for the TV's code.
#[test]
fn at_a_terminal() {
    let dir = tempdir("tty");
    let r = run_tty(&dir, &["recovery", "-leave", "old mac"], "ABCD\nABCD EFGH IJKL\nn\ny\ny\n", taking(true));
    want("recovery", &r, 0, "This computer is the group's main device now", "Type the recovery key from the sheet");
    for part in ["Stays in the group: desk", "Leaves the group: Old Mac", "with these devices? [y/N]"] {
        assert!(r.stdout.contains(part), "{part}: {:?}", r.stdout);
    }
    assert!(r.stderr.contains("not the group's recovery key"), "a typing error: {:?}", r.stderr);
    assert_eq!(answers(&r), ["key", "key", "leave", "yes", "saved"]);
    let r = run_tty(&dir, &["recovery", "-yubikey"], "123456\nn\nyes\n123456\n", taking(true));
    want("recovery with a YubiKey", &r, 0, "This computer is the group's main device now", "Plug in the YubiKey");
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

    let none = || handler(|_| vec![done(json!({}))]);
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

/// The keys helper runs only as root, with the kernel's uinput and the
/// service's control socket there: without them it says what is missing, and
/// presses nothing.
#[cfg(target_os = "linux")]
#[test]
fn the_keys_helper_says_what_is_missing() {
    let dir = tempdir("keys-helper");
    let r = run_with(&dir, &["paste-helper", "uinput"], "", handler(|_| vec![]), &[]);
    assert_eq!((r.code, r.stdout.as_str()), (1, ""), "{}", r.stderr);
    assert!(["as root", "uinput module", "control socket"].iter().any(|w| r.stderr.contains(w)), "{}", r.stderr);
    assert!(r.sent.is_empty(), "{:?}", ops(&r));
    let _ = std::fs::remove_dir_all(&dir);
}
