// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The session of a Windows PC or a Mac for the agent: the one of the user
//! who runs the tests, with folders of the test's own for the settings and
//! the files. On Windows the clipboard is that user's, which a test
//! overwrites only when CBB_TEST_CLIPBOARD=1 allows it; on a Mac it is a
//! pasteboard of the test's own.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::common::cbb;
#[cfg(target_os = "macos")]
use crate::mac::Clipboard;
pub use crate::program::{Agent, names, until};
use crate::service::{Conn, Service};
#[cfg(windows)]
use crate::windows::Clipboard;

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// The session, whose folders go when it is dropped.
pub struct Session {
    /// What the other programs of the session copy to and paste from.
    pub clipboard: Clipboard,
    pub dir: PathBuf,
    pub service: Service,
    env: Vec<(String, String)>,
    /// Between the processes of the tests, until the file closes: some
    /// runners give each test its own.
    _turn: Option<std::fs::File>,
}

impl Session {
    /// The session, or None where the clipboard is the user's own and the
    /// test may not have it.
    pub fn new() -> Option<Session> {
        if cfg!(windows) && std::env::var("CBB_TEST_CLIPBOARD").as_deref() != Ok("1") {
            eprintln!("set CBB_TEST_CLIPBOARD=1 to let the test overwrite the clipboard");
            return None;
        }
        let turn = cfg!(windows).then(|| {
            let f = std::fs::File::create(std::env::temp_dir().join("cbba-clipboard")).unwrap();
            f.lock().unwrap();
            f
        });
        // Short: a Unix socket's path has at most 104 bytes on a Mac, whose
        // folder for temporary files has a long name.
        let base = if cfg!(windows) { std::env::temp_dir() } else { "/tmp".into() };
        let base = std::fs::canonicalize(&base).unwrap();
        // Without the \\?\ that canonicalize puts in front on Windows.
        let base = PathBuf::from(base.to_str().unwrap().trim_start_matches(r"\\?\"));
        let name = format!("cbba-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst));
        let dir = base.join(&name);
        let _ = std::fs::remove_dir_all(&dir);
        for d in ["home", "conf", "local", "tools"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        let at = |d: &str| dir.join(d).to_str().unwrap().to_string();
        let env = if cfg!(windows) {
            // An agent of CBB that the user runs has the usual name.
            vec![
                ("APPDATA", at("conf")),
                ("LOCALAPPDATA", at("local")),
                ("CBB_TEST_AGENT_MUTEX", format!(r"Local\{name}")),
            ]
        } else {
            vec![("HOME", at("home")), ("CBB_TEST_PASTEBOARD", name.clone()), ("CBB_TEST_TOOLS", at("tools"))]
        };
        Some(Session {
            clipboard: Clipboard::new(&name, &dir),
            service: Service::listen(&dir.join("s")),
            dir,
            env: env.into_iter().map(|(n, v)| (n.into(), v)).collect(),
            _turn: turn,
        })
    }

    /// Sets the variable name for the agents that start from now on.
    #[cfg(target_os = "macos")]
    pub fn set(&mut self, name: &str, value: &str) {
        self.env.push((name.into(), value.into()));
    }

    /// Starts cbb agent.
    pub fn agent(&self) -> Agent {
        let mut c = Command::new(cbb());
        c.envs(self.env.iter().cloned()).current_dir(&self.dir);
        Agent::start(c, &self.service)
    }

    /// Starts cbb agent and answers its watch request.
    pub fn link(&self) -> (Agent, Conn) {
        let a = self.agent();
        let w = self.service.watch(0);
        (a, w)
    }

    /// Writes a file of the user's cbb settings.
    pub fn setting(&self, name: &str, text: &str) {
        let base = if cfg!(windows) { "conf" } else { "home/Library/Application Support" };
        let dir = self.dir.join(base).join("cbb");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(name), text).unwrap();
    }

    /// Where the files of the group wait to be pasted.
    pub fn received(&self) -> PathBuf {
        self.dir.join(if cfg!(windows) { "local" } else { "home/Library/Caches" }).join("cbb/received")
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }
}
