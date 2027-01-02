// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The FileTransfer portal, which hands written files to Flatpak apps
//! (files.rs). FreeBSD has no Flatpak, so a written list of files carries no
//! portal key there.

use std::path::PathBuf;

use crate::agent::Log;

#[cfg(target_os = "linux")]
pub(super) use linux::Transfers;

#[cfg(not(target_os = "linux"))]
pub(super) struct Transfers;

#[cfg(not(target_os = "linux"))]
impl Transfers {
    pub fn new(_: &Log) -> Transfers {
        Transfers
    }

    pub fn start(&self, _: &[PathBuf]) -> String {
        String::new()
    }

    pub fn stop(&self) {}
}

#[cfg(target_os = "linux")]
mod linux {
    use std::os::fd::OwnedFd;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use rustix::fs::{Mode, OFlags};

    use super::{Log, PathBuf};
    use crate::dbus::{Bus, Object, Refused, Value};
    use crate::error::{Context, Error, Result};

    const PORTAL: Object = Object {
        bus: "org.freedesktop.portal.Documents",
        path: "/org/freedesktop/portal/documents",
        interface: "org.freedesktop.portal.FileTransfer",
    };

    /// Bounds a call to the portal, which should answer at once.
    const CALL: Duration = Duration::from_secs(2);

    /// One transfer, of the clipboard's files, which stops when the clipboard
    /// changes.
    pub struct Transfers {
        log: Log,
        state: Mutex<State>,
    }

    #[derive(Default)]
    struct State {
        /// The session's bus, from the first write of files.
        bus: Option<Arc<Bus>>,
        /// The session has no portal: do not ask again.
        none: bool,
        /// The transfer of the clipboard's files.
        key: String,
    }

    impl Transfers {
        pub fn new(log: &Log) -> Transfers {
            Transfers { log: Arc::clone(log), state: Mutex::default() }
        }

        /// Stops the transfer of the clipboard's last files, if any, and
        /// starts one for paths, if any; it returns its key, empty when the
        /// session has no FileTransfer portal.
        pub fn start(&self, paths: &[PathBuf]) -> String {
            let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner());
            s.stop();
            if s.none || paths.is_empty() {
                return String::new();
            }
            if s.bus.is_none() {
                s.bus = Bus::session().ok();
            }
            let Some(bus) = &s.bus else {
                s.none = true;
                return String::new();
            };
            match transfer(bus, paths) {
                Ok(key) => s.key = key,
                Err(e) => {
                    (self.log)(&cbb_core::said!(
                        "cbb: the FileTransfer portal: {}; Flatpak apps cannot paste the files",
                        e.for_log()
                    ));
                    // One that only took too long, or did not take these files,
                    // may take the next.
                    s.none = e.find::<Refused>().is_some_and(Refused::none);
                }
            }
            s.key.clone()
        }

        /// Stops the transfer of the clipboard's files, if any.
        pub fn stop(&self) {
            self.state.lock().unwrap_or_else(|e| e.into_inner()).stop();
        }
    }

    impl State {
        fn stop(&mut self) {
            let key = std::mem::take(&mut self.key);
            if let Some(bus) = self.bus.as_ref().filter(|_| !key.is_empty()) {
                let _ = bus.call(&PORTAL, "StopTransfer", &[Value::from(key)], CALL);
            }
        }
    }

    /// Registers paths with the portal for every paste, read only, and returns
    /// the transfer's key.
    fn transfer(bus: &Bus, paths: &[PathBuf]) -> Result<String> {
        let no = |k: &str| (k.to_string(), Value::Bool(false));
        let got = bus
            .call(&PORTAL, "StartTransfer", &[Value::options([no("writable"), no("autostop")])], CALL)
            .map_err(|e| e.context("StartTransfer"))?;
        let Some(Value::Str(key)) = got.first() else {
            return Err(Error::msg("StartTransfer returned no key"));
        };
        let add = || {
            let mut files = Vec::with_capacity(paths.len());
            for p in paths {
                let fd: OwnedFd = rustix::fs::open(p, OFlags::PATH | OFlags::CLOEXEC, Mode::empty())
                    .map_err(std::io::Error::from)
                    .context(cbb_core::en!("cannot open {}", p.display()))?;
                files.push(Value::Fd(Arc::new(fd)));
            }
            let args = [Value::from(key.clone()), Value::Array("h".into(), files), Value::options([])];
            bus.call(&PORTAL, "AddFiles", &args, CALL).map_err(|e| e.context("AddFiles"))
        };
        if let Err(e) = add() {
            let _ = bus.call(&PORTAL, "StopTransfer", &[Value::from(key.clone())], CALL);
            return Err(e);
        }
        Ok(key.clone())
    }
}
