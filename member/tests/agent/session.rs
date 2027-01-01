// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A user's session for the agent: folders of its own, the environment of
//! a desktop and nothing of the one that runs the tests, a loginctl that
//! says what the test sets, and the service that the test plays.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use crate::common::cbb;
use crate::service::{LIMIT, Service};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// The session, deleted when dropped, with the agents that still run.
pub struct Session {
    _screen: std::fs::File,
    pub dir: PathBuf,
    env: Vec<(String, String)>,
    pub service: Service,
}

impl Session {
    /// A session without a display, whose logind says that it is not locked.
    pub fn new() -> Session {
        Session::with(screen(false))
    }

    /// A session beside which no other runs: one that runs a screen locker,
    /// which every agent of the same user sees.
    pub fn alone() -> Session {
        Session::with(screen(true))
    }

    fn with(screen: std::fs::File) -> Session {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        // Short: a Unix socket's path has at most 108 bytes.
        let dir = std::env::temp_dir().join(format!("cbba-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        for d in ["run", "home", "conf", "cache", "state", "bin"] {
            std::fs::DirBuilder::new().mode(0o700).create(dir.join(d)).unwrap();
        }
        let service = Service::listen(&dir.join("s"));
        let mut s = Session { _screen: screen, dir, env: Vec::new(), service };
        for (name, at) in [
            ("XDG_RUNTIME_DIR", "run"),
            ("HOME", "home"),
            ("XDG_CONFIG_HOME", "conf"),
            ("XDG_CACHE_HOME", "cache"),
            ("XDG_STATE_HOME", "state"),
        ] {
            let at = s.dir.join(at).display().to_string();
            s.set(name, &at);
        }
        let path = format!("{}:{}", s.dir.join("bin").display(), std::env::var("PATH").unwrap_or_default());
        s.set("PATH", &path);
        s.set("LC_ALL", "C.UTF-8");
        // What the build under test needs: the helper it starts, and where a
        // coverage build writes its profiles.
        for name in ["CBB_HELPER", "LLVM_PROFILE_FILE"] {
            if let Ok(v) = std::env::var(name) {
                s.set(name, &v);
            }
        }
        let loginctl = s.dir.join("bin/loginctl");
        let hint = s.dir.join("locked");
        std::fs::write(
            &loginctl,
            format!("#!/bin/sh\necho \"$@\" >>'{0}.asked'\n[ -e '{0}' ] && cat '{0}'\n", hint.display()),
        )
        .unwrap();
        std::fs::set_permissions(&loginctl, std::fs::Permissions::from_mode(0o755)).unwrap();
        s.locked(Some("no"));
        s
    }

    /// Sets the variable name for the programs that start from now on.
    pub fn set(&mut self, name: &str, value: &str) {
        self.unset(name);
        self.env.push((name.into(), value.into()));
    }

    pub fn unset(&mut self, name: &str) {
        self.env.retain(|(n, _)| n != name);
    }

    /// The session's X display.
    pub fn display(&self) -> String {
        self.env.iter().find(|(n, _)| n == "DISPLAY").expect("a session with an X server").1.clone()
    }

    /// What logind says of the session's lock: yes, no or anything else; None
    /// when it does not know the session.
    pub fn locked(&self, hint: Option<&str>) {
        let at = self.dir.join("locked");
        match hint {
            Some(h) => std::fs::write(at, format!("LockedHint={h}\n")).unwrap(),
            None => std::fs::remove_file(at).unwrap(),
        }
    }

    /// What loginctl was asked, a line for each time.
    pub fn logind_asked(&self) -> String {
        std::fs::read_to_string(self.dir.join("locked.asked")).unwrap_or_default()
    }

    /// Writes a file of the user's cbb settings.
    pub fn setting(&self, name: &str, text: &str) {
        let dir = self.dir.join("conf/cbb");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(name), text).unwrap();
    }

    /// The user's own consent to what a remote paste may do here.
    pub fn consent(&self, enter: bool, no_lock_check: bool) {
        self.setting("paste-consent.json", &format!(r#"{{"enter":{enter},"no_lock_check":{no_lock_check}}}"#));
    }

    /// Where the files that other devices send here are saved.
    pub fn downloads(&self) -> PathBuf {
        self.dir.join("home/Downloads/CBB")
    }

    /// A program with this session's environment alone.
    pub fn command(&self, program: impl AsRef<std::ffi::OsStr>) -> Command {
        let mut c = Command::new(program);
        c.env_clear().envs(self.env.iter().cloned()).current_dir(&self.dir);
        c
    }

    /// Runs a tool of the session, which must do what it is asked.
    pub fn run(&self, program: &str, args: &[&str], stdin: &[u8]) -> Vec<u8> {
        let (status, out) = self.try_run(program, args, stdin);
        assert!(status.success(), "{program} {args:?}: {status}");
        out
    }

    /// Runs a tool of the session and returns how it ended and what it wrote.
    pub fn try_run(&self, program: &str, args: &[&str], stdin: &[u8]) -> (ExitStatus, Vec<u8>) {
        let out = self.dir.join(format!("out-{}", NEXT.fetch_add(1, Ordering::SeqCst)));
        // Into a file, not a pipe: xclip and wl-copy stay in the background and
        // keep what they were given open.
        let mut child = self
            .command(program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(std::fs::File::create(&out).unwrap())
            .stderr(Stdio::null())
            .spawn()
            .unwrap_or_else(|e| panic!("{program}: {e}"));
        let _ = child.stdin.take().unwrap().write_all(stdin);
        let status = child.wait().unwrap();
        (status, std::fs::read(out).unwrap())
    }

    /// Starts cbb agent.
    pub fn agent(&self) -> Agent {
        let mut child = self
            .command(cbb())
            .arg("-socket")
            .arg(&self.service.socket)
            .arg("agent")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let log = Arc::new(Log::default());
        let (to, from) = (log.clone(), child.stderr.take().unwrap());
        std::thread::spawn(move || {
            for line in BufReader::new(from).lines() {
                let Ok(line) = line else { break };
                to.text.lock().unwrap().push_str(&(line + "\n"));
                to.grew.notify_all();
            }
        });
        Agent { child, log }
    }
}

/// The user's screen, which the sessions of the tests share, or which one has
/// alone; until the file closes. It is a lock between processes: some runners
/// give each test its own.
fn screen(alone: bool) -> std::fs::File {
    let f = std::fs::File::create(std::env::temp_dir().join("cbba-screen")).unwrap();
    if alone {
        f.lock().unwrap()
    } else {
        f.lock_shared().unwrap()
    }
    f
}

impl Drop for Session {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }
}

#[derive(Default)]
struct Log {
    text: Mutex<String>,
    grew: Condvar,
}

/// A running cbb agent, killed when dropped.
pub struct Agent {
    child: Child,
    log: Arc<Log>,
}

impl Agent {
    pub fn log(&self) -> String {
        self.log.text.lock().unwrap().clone()
    }

    /// Waits until the agent's log says text.
    pub fn says(&self, text: &str) {
        let until = Instant::now() + LIMIT;
        let mut log = self.log.text.lock().unwrap();
        while !log.contains(text) {
            let Some(left) = until.checked_duration_since(Instant::now()) else {
                drop(log); // the log is shown as the agent goes
                panic!("the agent's log lacks {text:?}");
            };
            log = self.log.grew.wait_timeout(log, left).unwrap().0;
        }
    }

    /// Waits until the agent ends, and returns how it did.
    pub fn end(&mut self) -> ExitStatus {
        self.end_within(LIMIT).unwrap_or_else(|| panic!("the agent goes on:\n{}", self.log()))
    }

    pub fn end_within(&mut self, limit: Duration) -> Option<ExitStatus> {
        let until = Instant::now() + limit;
        loop {
            if let Some(s) = self.child.try_wait().unwrap() {
                return Some(s);
            }
            if Instant::now() > until {
                return None;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Asks the agent to stop, as systemd does at the end of a session.
    pub fn terminate(&self) {
        assert!(terminate(&self.child));
    }
}

/// Asks a program to end; false if it cannot be asked.
fn terminate(child: &Child) -> bool {
    Command::new("kill").args(["-TERM", &child.id().to_string()]).status().is_ok_and(|s| s.success())
}

impl Drop for Agent {
    fn drop(&mut self) {
        // A coverage build writes its profile only when it ends by itself.
        if self.end_within(Duration::ZERO).is_none() {
            self.terminate();
        }
        if self.end_within(Duration::from_secs(5)).is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        if std::thread::panicking() {
            eprintln!("the agent's log:\n{}", self.log());
        }
    }
}

/// A server of the session that runs as long as this does.
pub struct Server {
    child: Child,
}

impl Server {
    /// Starts command, which writes a line to its standard output when it
    /// is ready, and returns that line too.
    pub fn start(command: &mut Command) -> (Server, String) {
        let mut child =
            command.stdin(Stdio::null()).stdout(Stdio::piped()).spawn().unwrap_or_else(|e| panic!("{command:?}: {e}"));
        let mut line = String::new();
        BufReader::new(child.stdout.take().unwrap()).read_line(&mut line).unwrap();
        assert!(line.ends_with('\n'), "{command:?} ended before it was ready");
        (Server { child }, line.trim_end().into())
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        // Asked to end, an X server takes its socket along: one that is left
        // keeps the next server of the same number from starting on FreeBSD.
        terminate(&self.child);
        let until = Instant::now() + Duration::from_secs(5);
        while matches!(self.child.try_wait(), Ok(None)) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The names of what is in dir, sorted; none when it is not there.
pub fn names(dir: &Path) -> Vec<String> {
    let mut all: Vec<String> = std::fs::read_dir(dir)
        .map(|d| d.map(|e| e.unwrap().file_name().into_string().unwrap()).collect())
        .unwrap_or_default();
    all.sort();
    all
}

/// Waits until get gives something: for what the agent leaves in files,
/// which says nothing when it is there.
pub fn until<T>(what: &str, mut get: impl FnMut() -> Option<T>) -> T {
    let end = Instant::now() + LIMIT;
    loop {
        if let Some(v) = get() {
            return v;
        }
        assert!(Instant::now() < end, "timed out: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}
