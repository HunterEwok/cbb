// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb agent: links the user session's clipboard with the service, as a
//! small program of its own that works with the app's window closed. On Linux
//! and FreeBSD the work is done here (session.rs: Wayland and X11, remote
//! paste, the session's quick actions). On a Mac and on Windows it is the
//! helper's: the agent starts cbb-helper as its child, with the session's
//! whole environment, and hands it the service's socket; it lasts as long as
//! that request, and the helper ends when the agent does, with the channel.
//! On a Mac it also reaches the owner key in the security chip for the service
//! (ownerkey.rs).

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use crate::control::Header;
use crate::error::{Context, Error, Result};
use crate::helper::{self, Helper};
use crate::ops::{self, By};

// The session's own agent, on the systems where cbb is it (ops.rs).
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub(crate) mod client;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod connector;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod desktop;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod downloads;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod media;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod own;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod put_in;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod remote_apps;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod session;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub(crate) mod stop;
#[cfg(all(test, any(target_os = "linux", target_os = "freebsd")))]
pub(crate) mod tests;

/// Where the agent's lines go.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub type Log = Arc<dyn Fn(&str) + Send + Sync>;

/// How long the agent's request may run: as long as the session.
const FOREVER: Duration = Duration::from_secs(10 * 365 * 24 * 3600);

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
        let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(crate::service::log_line);
        std::thread::spawn(move || crate::ownerkey::serve(&socket, &log));
    }
    match ops::who(ops::AGENT) {
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        Some(By::Cbb) => session::run(socket),
        Some(By::Helper) => helpers(socket),
        _ => Err(Error::msg(cbb_core::en!("the agent has no clipboard to link on {}", std::env::consts::OS))),
    }
}

/// Runs the helper's agent until it ends.
fn helpers(socket: &Path) -> Result<()> {
    let path = helper::locate().ok_or_else(|| {
        Error::msg(cbb_core::en!("cbb agent needs {} beside cbb; install cbb again", helper::PROGRAM))
    })?;
    let h = Helper::for_agent(&path, Arc::new(crate::service::log_line));
    let body = serde_json::to_vec(&serde_json::json!({ "socket": socket.to_string_lossy() }))
        .context(cbb_core::en!("cannot write the agent's request"))?;
    h.call(Header { op: ops::AGENT.into(), ..Default::default() }, body, FOREVER)?;
    Ok(())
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
