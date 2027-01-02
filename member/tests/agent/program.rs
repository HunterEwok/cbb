// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The agent as a program: what it writes to its log, and how it ends.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use crate::service::{LIMIT, Service};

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
    /// Starts cbb agent, command, for the service that the test plays.
    pub fn start(mut command: Command, service: &Service) -> Agent {
        let mut child = command
            .arg("-socket")
            .arg(&service.socket)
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
    #[cfg(unix)]
    pub fn terminate(&self) {
        assert!(terminate(&self.child));
    }
}

/// Asks a program to end; false if it cannot be asked.
#[cfg(unix)]
pub fn terminate(child: &Child) -> bool {
    Command::new("kill").args(["-TERM", &child.id().to_string()]).status().is_ok_and(|s| s.success())
}

impl Drop for Agent {
    fn drop(&mut self) {
        // A coverage build writes its profile only when it ends by itself.
        #[cfg(unix)]
        if self.end_within(Duration::ZERO).is_none() {
            self.terminate();
        }
        // Windows has nothing that asks a program without a window.
        if cfg!(windows) || self.end_within(Duration::from_secs(5)).is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        if std::thread::panicking() {
            eprintln!("the agent's log:\n{}", self.log());
        }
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
