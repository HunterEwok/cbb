// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb agent: links the user session's clipboard with the service, as a
//! small program of its own that works with the app's window closed. It is the
//! same on every system (session.rs, connector.rs); what differs is the
//! session: its clipboard, the way of a remote paste and the quick actions
//! (desktop.rs for Linux and FreeBSD, mac, windows). On a Mac it also reaches
//! the owner key in the security chip for the service (ownerkey.rs).

use std::path::Path;
use std::sync::Arc;

use crate::error::{Error, Result};
use crate::ops::{self, By};

pub(crate) mod client;
mod connector;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod desktop;
mod downloads;
#[cfg_attr(
    any(target_os = "linux", target_os = "freebsd"),
    allow(
        dead_code,
        reason = "the programs there take images as files, and only a GIF's first frame is made for them"
    )
)]
pub(crate) mod images;
#[cfg(any(target_os = "macos", test))]
mod mac;
mod media;
mod own;
// On a Mac the app pastes, not the agent.
#[cfg(any(not(target_os = "macos"), test))]
mod put_in;
#[cfg(any(not(target_os = "macos"), test))]
mod remote_apps;
mod session;
pub(crate) mod stop;
#[cfg(any(target_os = "macos", windows, test))]
mod watch;
#[cfg(any(windows, test, feature = "fuzzing"))]
pub(crate) mod windows;

// The session's own part, on each system.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
use desktop as system;
#[cfg(target_os = "macos")]
use mac as system;
#[cfg(windows)]
use windows as system;

#[cfg(all(test, any(target_os = "linux", target_os = "freebsd")))]
pub(crate) mod tests;

/// Where the agent's lines go.
pub type Log = Arc<dyn Fn(&str) + Send + Sync>;

/// Runs the agent for the service at socket until the session ends.
pub fn run(socket: &Path) -> Result<()> {
    if let Some(log) = log_file() {
        // Without its log the agent still links the clipboard; it says so
        // where standard error goes.
        if let Err(e) = crate::logfile::set(&log) {
            eprintln!("cbb: the log: {}", e.for_user());
        }
    }
    #[cfg(unix)]
    if cfg!(target_os = "macos") {
        let socket = socket.to_path_buf();
        let log: Log = Arc::new(crate::service::log_line);
        std::thread::spawn(move || crate::ownerkey::serve(&socket, &log));
    }
    match ops::who(ops::AGENT) {
        Some(By::Cbb) => session::run(socket),
        _ => Err(Error::msg(cbb_core::en!("the agent has no clipboard to link on {}", std::env::consts::OS))),
    }
}

/// Where the agent logs when nothing keeps its standard error: on a Mac
/// started by launchd (packaging/macos/tools.cbb.agent.plist),
/// ~/Library/Logs/cbb/agent.log; on Windows started at sign-in without a
/// console, LocalAppData\cbb\agent.log.
fn log_file() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "macos")]
    if std::env::var("XPC_SERVICE_NAME").as_deref() == Ok("tools.cbb.agent") {
        let home = std::env::var_os("HOME")?;
        return Some(Path::new(&home).join("Library/Logs/cbb/agent.log"));
    }
    #[cfg(windows)]
    if !crate::sys::has_stderr() {
        let dir = std::env::var_os("LOCALAPPDATA")?;
        return Some(Path::new(&dir).join("cbb").join("agent.log"));
    }
    None
}
