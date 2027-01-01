// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Real `cbb service` processes for the tests: each runs in a folder of its
//! own, in no group, and the tests talk to it over its control and admin
//! sockets as the command line does (docs/protocol.md, section 8), with the
//! headers as plain JSON, so that they check the wire contract rather than
//! the crate's own types. What a service does in a group is tested on the
//! ready-made group (src/service/world.rs).

#![cfg(unix)]
#![allow(dead_code, reason = "each test file uses its own part of the harness")]

mod bin;
mod wire;
pub use bin::cbb;
pub use wire::{Msg, UnixStream, read, send};

use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// How long one answer may take: the slowest operations wait for a
/// helper that does not answer, up to 30 s for each of two requests.
pub const ANSWER: Duration = Duration::from_secs(90);

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A `cbb service` in a temporary folder, stopped and deleted when dropped.
pub struct Svc {
    pub dir: PathBuf,
    pub name: String,
    child: Option<Child>,
}

impl Svc {
    /// Starts a member called name with the extra arguments of cbb service
    /// and the environment, without a helper unless env names one.
    pub fn start(name: &str, extra: &[&str], env: &[(&str, &str)]) -> Svc {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        // Short: a Unix socket's path has at most 108 bytes.
        let dir = std::env::temp_dir().join(format!("cbbt-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self::start_in(dir, name, extra, env)
    }

    /// Starts a member in a folder made before, as a restart does.
    pub fn start_in(dir: PathBuf, name: &str, extra: &[&str], env: &[(&str, &str)]) -> Svc {
        let mut svc = Svc { dir, name: name.into(), child: None };
        svc.spawn(extra, env);
        svc
    }

    fn spawn(&mut self, extra: &[&str], env: &[(&str, &str)]) {
        let log = std::fs::OpenOptions::new().create(true).append(true).open(self.dir.join("log")).unwrap();
        let mut cmd = Command::new(cbb());
        // The tests read cbb's English texts, whatever the language here.
        cmd.env("CBB_LANG", "en");
        cmd.arg("-state")
            .arg(self.dir.join("s"))
            .arg("-socket")
            .arg(self.socket(false))
            .args(["service", "-name", &self.name])
            .args(extra)
            .env("CBB_HELPER", "")
            .env("CBB_DEBUG", "1")
            .env_remove("CBB_CONTAINER")
            .env_remove("CBB_ROOTLESS")
            .env_remove("CBB_STATE")
            .env_remove("CBB_SOCKET")
            .stdin(Stdio::null())
            .stdout(log.try_clone().unwrap())
            .stderr(log);
        for (k, v) in env {
            cmd.env(k, v);
        }
        self.child = Some(cmd.spawn().expect("cbb service starts"));
        let until = Instant::now() + Duration::from_secs(30);
        while UnixStream::connect(self.socket(true)).is_err() {
            if let Some(st) = self.child.as_mut().unwrap().try_wait().unwrap() {
                panic!("cbb service stopped at its start ({st}):\n{}", self.log());
            }
            assert!(Instant::now() < until, "cbb service did not listen:\n{}", self.log());
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// The control socket, or the admin socket beside it.
    pub fn socket(&self, admin: bool) -> PathBuf {
        self.dir.join("r").join(if admin { "admin.sock" } else { "control.sock" })
    }

    pub fn state(&self) -> PathBuf {
        self.dir.join("s")
    }

    pub fn log(&self) -> String {
        std::fs::read_to_string(self.dir.join("log")).unwrap_or_default()
    }

    /// Opens a connection, sends the request and returns the connection
    /// and its reader for what follows.
    pub fn open(&self, admin: bool, h: &Value, payload: &[u8]) -> (UnixStream, BufReader<UnixStream>) {
        let mut conn = UnixStream::connect(self.socket(admin))
            .unwrap_or_else(|e| panic!("cannot connect to {}: {e}\n{}", self.socket(admin).display(), self.log()));
        conn.set_read_timeout(Some(ANSWER)).unwrap();
        send(&mut conn, h, payload);
        let r = BufReader::new(conn.try_clone().unwrap());
        (conn, r)
    }

    /// Every message the service answers to one request, until one that is
    /// done or the end of the connection.
    pub fn ask_all(&self, admin: bool, h: Value, payload: &[u8]) -> Vec<Msg> {
        let (_conn, mut r) = self.open(admin, &h, payload);
        let mut got = Vec::new();
        while let Some(m) = read(&mut r) {
            let done = m.done() || !m.error().is_empty();
            got.push(m);
            if done {
                break;
            }
        }
        got
    }

    /// The last answer to a request, which must come.
    pub fn ask(&self, admin: bool, h: Value, payload: &[u8]) -> Msg {
        let op = h["op"].clone();
        let mut all = self.ask_all(admin, h, payload);
        all.pop().unwrap_or_else(|| panic!("no answer to {op}:\n{}", self.log()))
    }

    /// The answer to a request that must succeed.
    pub fn ok(&self, admin: bool, h: Value) -> Msg {
        self.ok_with(admin, h, b"")
    }

    pub fn ok_with(&self, admin: bool, h: Value, payload: &[u8]) -> Msg {
        let req = h.to_string();
        let m = self.ask(admin, h, payload);
        assert!(
            m.error().is_empty(),
            "{req} failed: {} ({})\n{}",
            m.error(),
            m.h["detail"].as_str().or(m.h["details"].as_str()).unwrap_or(""),
            self.log()
        );
        assert_eq!(m.s("op"), "reply", "{req}: {:?}", m.h);
        m
    }

    /// The error of a request that must fail.
    pub fn err(&self, admin: bool, h: Value) -> String {
        self.err_with(admin, h, b"")
    }

    pub fn err_with(&self, admin: bool, h: Value, payload: &[u8]) -> String {
        let req = h.to_string();
        let m = self.ask(admin, h, payload);
        assert!(!m.error().is_empty(), "{req} did not fail: {:?}", m.h);
        assert_eq!(m.s("op"), "reply", "{req}: {:?}", m.h);
        m.error().to_string()
    }

    pub fn status(&self) -> Value {
        self.ok(false, json!({"op": "status"})).h["status"].clone()
    }

    /// Whether the process still runs.
    pub fn running(&mut self) -> bool {
        self.child.as_mut().is_some_and(|c| matches!(c.try_wait(), Ok(None)))
    }

    /// Stops the process with SIGTERM, as systemd does, and waits.
    pub fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            // SAFETY: kill has no memory preconditions.
            unsafe { libc_kill(c.id() as i32, 15) };
            let until = Instant::now() + Duration::from_secs(20);
            while matches!(c.try_wait(), Ok(None)) && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(20));
            }
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    /// Starts the stopped process again in the same folder.
    pub fn restart(&mut self, extra: &[&str], env: &[(&str, &str)]) {
        self.stop();
        self.spawn(extra, env);
    }
}

unsafe extern "C" {
    #[link_name = "kill"]
    fn libc_kill(pid: i32, sig: i32) -> i32;
}

impl Drop for Svc {
    fn drop(&mut self) {
        self.stop();
        if std::thread::panicking() {
            eprintln!("--- {} ({}) ---\n{}", self.name, self.dir.display(), self.log());
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Polls get until it gives a value, for up to 90 seconds.
pub fn wait_for<T>(what: &str, get: impl Fn() -> Option<T>, log: impl Fn() -> String) -> T {
    let until = Instant::now() + Duration::from_secs(90);
    loop {
        if let Some(v) = get() {
            return v;
        }
        assert!(Instant::now() < until, "timed out: {what}\n{}", log());
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Writes text to path, made for this test.
pub fn write(path: &Path, text: &str) {
    std::fs::write(path, text).unwrap();
}
