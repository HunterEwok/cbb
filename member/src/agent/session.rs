// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The agent of a Linux or FreeBSD session: it opens the session's clipboard
//! through Wayland or X11, and opens it again when the display connection
//! drops.

use std::fs::{File, TryLockError};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use super::connector::{self, Config, Gone};
use super::stop::{self, Stop};
use super::{Log, desktop, downloads};
use crate::error::Result;

/// The first wait before the display is opened again; each failure doubles
/// it, up to LAST_WAIT.
const FIRST_WAIT: Duration = Duration::from_millis(if crate::testbuild::HOOKS { 50 } else { 1000 });
const LAST_WAIT: Duration = Duration::from_secs(30);

/// How often in a row the display may not open: the session may not be there
/// yet, or be gone, and a connector does not outlive its session.
const MOST_FAILURES: u32 = 10;

/// Links the session's clipboard to the service at socket, until the process
/// is told to end or the session is gone.
pub fn run(socket: &Path) -> Result<()> {
    let log: Log = Arc::new(crate::service::log_line);
    let stop = stop::at_signals()?;
    let Some(_only) = lock() else {
        log(&cbb_core::said!("cbb: another agent links this session's clipboard already"));
        return Ok(());
    };
    linked(socket, &log, &stop)
}

fn linked(socket: &Path, log: &Log, stop: &Stop) -> Result<()> {
    let (mut wait, mut failures) = (FIRST_WAIT, 0);
    while !stop.stopped() {
        match desktop::open(log) {
            Ok((board, how)) => {
                (wait, failures) = (FIRST_WAIT, 0);
                log(&cbb_core::said!("cbb: linked the clipboard through {}", how));
                let cfg = Config {
                    socket: socket.to_path_buf(),
                    board: Arc::clone(&board),
                    files: received_files(),
                    downloads: downloads::folder(),
                    log: Arc::clone(log),
                };
                let end = connector::run(cfg, stop);
                board.close();
                match end {
                    Ok(()) => return Ok(()),
                    Err(e) => match e.find::<Gone>() {
                        Some(why) => log(&cbb_core::said!(
                            "cbb: the display connection is gone: {}; opening the display again",
                            why
                        )),
                        None => return Err(e),
                    },
                }
            }
            Err(e) => {
                failures += 1;
                if failures > MOST_FAILURES {
                    return Err(e);
                }
                log(&cbb_core::said!("cbb: cannot open the display: {}; trying again in {:?}", e.for_log(), wait));
            }
        }
        stop.wait(wait);
        wait = (2 * wait).min(LAST_WAIT);
    }
    Ok(())
}

/// The folder where the agent keeps the files that another device pastes
/// here, a folder for each paste, in the user's cache; None takes no files.
fn received_files() -> Option<PathBuf> {
    let set = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let cache = match set("XDG_CACHE_HOME") {
        Some(dir) => Some(dir).filter(|d| d.is_absolute()),
        None => set("HOME").map(|h| h.join(".cache")),
    };
    Some(cache?.join("cbb").join("received"))
}

/// What makes this the user's only agent: the user unit and the autostart
/// entry may both start one. It lasts as long as the process; without a
/// runtime directory, running twice beats not running.
struct Only {
    _file: Option<File>,
}

fn lock() -> Option<Only> {
    let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR").filter(|d| !d.is_empty()) else {
        return Some(Only { _file: None });
    };
    let at = Path::new(&dir).join("cbb-agent.lock");
    let file = File::options().read(true).write(true).create(true).truncate(false).mode(0o600).open(at).ok();
    match file.as_ref().map(File::try_lock) {
        Some(Err(TryLockError::WouldBlock)) => None,
        _ => Some(Only { _file: file }),
    }
}
