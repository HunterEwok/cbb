// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The hub on Windows, which cannot be one: the server with the mailboxes
//! runs on Linux, macOS and FreeBSD (docs/mailbox-hub.md). It refuses what
//! would make this computer a hub, and removes what one left here.

use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cbb_api::v1 as api;
use cbb_core::mailbox::address::Address;
use cbb_engine::error;

use crate::error::{Error, Result};

/// Why, on the command line.
pub const NO_HUB: &str = cbb_core::en!("a Windows computer cannot be a hub: a hub runs on Linux, macOS and FreeBSD");

/// No server runs.
pub struct Runs;

/// What a hub tells the service: nothing here.
#[expect(dead_code, reason = "a computer that serves tells it")]
pub enum News {
    Serving(Address, Box<Address>, [u8; 32]),
    Error,
}

/// This computer, which is no hub.
pub struct Hub(());

pub fn server(_: Option<PathBuf>) -> Runs {
    Runs
}

pub fn own_address() -> Option<Ipv4Addr> {
    None
}

impl Hub {
    /// Whether this system runs a hub's server.
    pub const RUNS: bool = false;

    pub fn new(
        state_dir: &Path,
        _: Runs,
        log: Arc<dyn Fn(&str) + Send + Sync>,
        _: Box<dyn Fn(News) + Send + Sync>,
    ) -> Hub {
        let (setting, folder) = (state_dir.join("hub.json"), state_dir.join("hub"));
        if setting.exists() || folder.exists() {
            log("cbb: this computer is no hub any more: a hub runs on Linux, macOS and FreeBSD");
        }
        for gone in [std::fs::remove_file(&setting), std::fs::remove_dir_all(&folder)] {
            if let Err(e) = gone
                && e.kind() != std::io::ErrorKind::NotFound
            {
                log(&cbb_core::said!("cbb: what this computer kept as a hub stays: {}", e));
            }
        }
        Hub(())
    }

    pub fn allowed(&self) -> bool {
        false
    }

    pub fn apart(&self) -> bool {
        false
    }

    pub fn closed(&self) -> bool {
        false
    }

    pub fn serves(&self) -> bool {
        false
    }

    pub fn port(&self) -> Option<u16> {
        None
    }

    pub fn error(&self) -> Option<api::Error> {
        None
    }

    pub fn allow(&self, on: bool) -> Result<()> {
        if on { Err(Error::msg(NO_HUB)) } else { Ok(()) }
    }

    pub fn serve(&self, a: &api::AwayServe) -> Result<(), api::Error> {
        if !a.on {
            return Ok(());
        }
        Err(error::refused("hub/system", "This computer cannot be a hub: a hub runs on Linux, macOS and FreeBSD."))
    }

    pub fn look(&self, _: Option<Ipv4Addr>) -> bool {
        false
    }

    pub fn entry(&self, _: Option<[u8; 32]>) {}

    pub fn erase(&self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    #[test]
    fn a_former_hub_ends_and_no_new_one_starts() {
        let dir = std::env::temp_dir().join(format!("cbb-no-hub-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("hub").join("boxes")).unwrap();
        std::fs::write(dir.join("hub.json"), r#"{"on":true,"address":"203.0.113.9:8765"}"#).unwrap();
        std::fs::write(dir.join("kept"), "x").unwrap();
        let lines = Arc::new(Mutex::new(Vec::<String>::new()));
        let start = || {
            let lines = lines.clone();
            let log = Arc::new(move |l: &str| lines.lock().unwrap().push(l.into()));
            Hub::new(&dir, server(Some("unused".into())), log, Box::new(|_| ()))
        };
        let hub = start();
        assert!(!dir.join("hub.json").exists() && !dir.join("hub").exists());
        assert!(dir.join("kept").exists(), "only what the hub kept goes");
        assert_eq!(lines.lock().unwrap().len(), 1, "{lines:?}");
        assert!(!hub.serves() && !hub.allowed() && hub.port().is_none() && hub.error().is_none());
        assert!(!hub.look(own_address()) && !hub.apart() && !hub.closed());
        const { assert!(!Hub::RUNS) };
        hub.entry(Some([1; 32]));
        let serve = |on| hub.serve(&api::AwayServe { on, ..Default::default() });
        assert_eq!(serve(true).unwrap_err().code, "hub/system");
        serve(false).unwrap();
        assert!(hub.allow(true).is_err());
        hub.allow(false).unwrap();
        hub.erase().unwrap();
        // The next start has nothing left to say.
        start();
        assert_eq!(lines.lock().unwrap().len(), 1, "{lines:?}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
