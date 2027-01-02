// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The agent's connections to the service's control socket: one for the
//! watch, and one for each copy with bytes, so that these do not hold the
//! watch up.

use std::path::Path;

use super::stop::{Hooked, Stop};
use crate::control::{self, Header, Message, Reader};
use crate::error::{Context, Error, Result};
use crate::sys::UnixStream;

/// Why there is no answer.
pub enum Said {
    /// The service answered with an error.
    Refused(Error),
    /// The connection ended or its messages are not understood.
    Broke(Error),
}

impl From<Said> for Error {
    fn from(s: Said) -> Error {
        match s {
            Said::Refused(e) | Said::Broke(e) => e,
        }
    }
}

/// The underlying error that the service sent with a refusal.
#[derive(Debug)]
struct Detail(String);

impl std::fmt::Display for Detail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Detail {}

/// Why the service does not answer, and how this system starts it.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn not_running() -> String {
    let sudo = if crate::rootless::is() { "" } else { "sudo " };
    let start = format!("{sudo}{} start cbb", crate::rootless::systemctl());
    cbb_core::en!("the CBB service is not running; start it with: {}", start)
}

#[cfg(target_os = "macos")]
fn not_running() -> String {
    cbb_core::en!("the CBB service is not running; start it with: {}", "sudo launchctl kickstart system/tools.cbb")
}

#[cfg(windows)]
fn not_running() -> String {
    cbb_core::en!(
        "the CBB service is not running; start it in a terminal opened as administrator: {}",
        "Start-Service cbb"
    )
}

/// A connection to the service.
pub struct Client {
    w: UnixStream,
    r: Reader<UnixStream>,
}

impl Client {
    /// Connects to the service at socket; the connection ends at stop, while
    /// what comes beside it is kept.
    pub fn dial(socket: &Path, stop: &Stop) -> Result<(Client, Hooked)> {
        let w = UnixStream::connect(socket).map_err(|e| {
            if e.kind() == std::io::ErrorKind::PermissionDenied {
                let hint = "no permission to use the CBB service; add your user to the cbb group and log in again";
                return Error::with(hint, e);
            }
            Error::with(not_running(), e)
        })?;
        let broke = || cbb_core::en!("cannot reach the service");
        let r = Reader::new(w.try_clone().context(broke())?);
        let closes = stop.closes(&w).context(broke())?;
        Ok((Client { w, r }, closes))
    }

    /// Lets the service take no longer than d for each message.
    #[cfg(target_os = "linux")]
    pub fn wait_at_most(&self, d: std::time::Duration) {
        let _ = self.w.set_read_timeout(Some(d));
        let _ = self.w.set_write_timeout(Some(d));
    }

    /// Another handle to write on, for what sends beside the reading.
    pub fn writer(&self) -> Result<UnixStream> {
        self.w.try_clone().context(cbb_core::en!("cannot reach the service"))
    }

    pub fn send(&mut self, m: &Message) -> Result<()> {
        control::write(&mut self.w, m)
    }

    /// The next message; one with an error is that error.
    pub fn receive(&mut self) -> std::result::Result<Message, Said> {
        let m = match self.r.read() {
            Ok(Some(m)) => m,
            Ok(None) => return Err(Said::Broke(Error::msg(cbb_core::en!("the service closed the connection")))),
            Err(e) => return Err(Said::Broke(e)),
        };
        let h = &m.header;
        if h.error.is_empty() {
            return Ok(m);
        }
        let under = if h.details.is_empty() { &h.detail } else { &h.details };
        Err(Said::Refused(if under.is_empty() {
            Error::msg(h.error.clone())
        } else {
            Error::with(h.error.clone(), Detail(under.clone()))
        }))
    }

    /// Sends m and returns its one answer.
    pub fn request(&mut self, m: &Message) -> std::result::Result<Message, Said> {
        self.send(m).map_err(Said::Broke)?;
        self.receive()
    }

    /// Asks h on a connection of its own.
    pub fn ask(socket: &Path, h: Header, stop: &Stop) -> Result<Message> {
        let (mut c, _closes) = Client::dial(socket, stop)?;
        Ok(c.request(&Message::new(h, Vec::new()))?)
    }
}
