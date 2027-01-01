// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The quick actions of a Mac (docs/design.md, "Quick actions"), as the user
//! signed in: pmset for the display and sleep, and Apple events to
//! loginwindow for restart and shutdown, which ask the open apps to quit as
//! the Apple menu does. The minute before a restart or shutdown is the
//! agent's own.

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use crate::actions::{CANCEL, LOCK, REBOOT, SHUTDOWN, SLEEP};
use crate::agent::Log;
use crate::agent::stop::Stop;
use crate::error::{Context, Error};
use crate::fail::{Fail, refuse};

/// Runs a tool of the system by its name, with its arguments.
type Tool = dyn Fn(&str, &[&str]) -> Result<(), Fail> + Send + Sync;

pub struct Presets {
    /// Before a restart or shutdown.
    delay: Duration,
    tool: Arc<Tool>,
    /// The wait of the restart or shutdown that is due.
    pending: Arc<Mutex<Option<Stop>>>,
}

fn lock(pending: &Mutex<Option<Stop>>) -> MutexGuard<'_, Option<Stop>> {
    pending.lock().unwrap_or_else(|e| e.into_inner())
}

impl Presets {
    pub fn new(delay: Duration, tool: Arc<Tool>) -> Presets {
        Presets { delay, tool, pending: Arc::default() }
    }

    pub fn run(&self, name: &str, log: &Log) -> Result<(), Fail> {
        match name {
            // The display sleeps; the Mac locks when it asks for the password
            // right after that (System Settings, Lock Screen).
            LOCK => (self.tool)("pmset", &["displaysleepnow"]),
            SLEEP => (self.tool)("pmset", &["sleepnow"]),
            REBOOT => self.schedule("aevtrrst", log),
            SHUTDOWN => self.schedule("aevtrsdn", log),
            CANCEL => match lock(&self.pending).take() {
                Some(wait) => {
                    wait.stop();
                    Ok(())
                }
                None => refuse("no reboot or shutdown is pending here"),
            },
            _ => refuse(format!("this device has no action {name:?}")),
        }
    }

    /// Sends loginwindow the event after the delay, unless it is cancelled.
    fn schedule(&self, event: &str, log: &Log) -> Result<(), Fail> {
        let mut pending = lock(&self.pending);
        if pending.is_some() {
            return refuse("a reboot or shutdown is pending here already; cancel-shutdown stops it");
        }
        let wait = Stop::new();
        *pending = Some(wait.clone());
        drop(pending);
        let script = format!("tell application \"loginwindow\" to «event {event}»");
        let (delay, tool, pending, log) = (self.delay, self.tool.clone(), self.pending.clone(), log.clone());
        std::thread::spawn(move || {
            if wait.wait(delay) {
                return;
            }
            // A cancel at this moment takes it, or this does: one of the two.
            if lock(&pending).take_if(|w| w.same(&wait)).is_none() {
                return;
            }
            let why = match tool("osascript", &["-e", &script]) {
                Ok(()) => return,
                Err(Fail::Refused { reason, .. }) => reason,
                Err(Fail::Failed(e)) => e.for_log(),
            };
            log(&cbb_core::said!("cbb: the reboot or shutdown did not happen: {}", why));
        });
        Ok(())
    }
}

/// Runs a tool of macOS. That the user does not let the agent send Apple
/// events is the user's to change.
pub fn run_tool(name: &str, args: &[&str]) -> Result<(), Fail> {
    let dir = crate::testbuild::env_os("CBB_TEST_TOOLS").map_or_else(|| "/usr/bin".into(), PathBuf::from);
    let path = dir.join(name);
    let out = Command::new(&path)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .context(cbb_core::en!("cannot run {}", path.display()))?;
    if out.status.success() {
        return Ok(());
    }
    let said = [out.stderr, out.stdout].concat();
    let said = String::from_utf8_lossy(&said).trim().to_string();
    if said.contains("-1743") {
        return refuse(
            "macOS did not let CBB's agent control the Mac; its user allows it in System Settings, Privacy & Security, Automation",
        );
    }
    Err(Error::msg(format!("{name}: {}: {said}", out.status)).into())
}
