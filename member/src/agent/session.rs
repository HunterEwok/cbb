// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The agent of a session: it opens the session's clipboard, as its system
//! has it, and opens it again when the display connection drops.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use super::connector::{self, Config, Gone};
use super::stop::{self, Stop};
use super::{Log, downloads, system};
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
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    if system::login_screen() {
        log(&cbb_core::said!("cbb: this is the login screen: no clipboard to link"));
        return Ok(());
    }
    let Some(_only) = system::only() else {
        log(&cbb_core::said!("cbb: another agent links this session's clipboard already"));
        return Ok(());
    };
    linked(socket, &log, &stop)
}

fn linked(socket: &Path, log: &Log, stop: &Stop) -> Result<()> {
    let (mut wait, mut failures) = (FIRST_WAIT, 0);
    while !stop.stopped() {
        match system::open(log) {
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
    Some(system::cache_dir()?.join("cbb").join("received"))
}
