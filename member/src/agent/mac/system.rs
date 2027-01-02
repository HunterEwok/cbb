// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The Mac's session, as session.rs asks for it.

use std::path::PathBuf;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use super::pasteboard::Board as Pasteboard;
use super::presets::{Presets, run_tool};
use crate::actions::SCHEDULE_DELAY;
use crate::agent::Log;
use crate::agent::connector::Board;
use crate::agent::watch::Watch;
use crate::error::Result;
use crate::fail::Fail;

/// Opens the session's pasteboard.
pub fn open(log: &Log) -> Result<(Arc<dyn Board>, &'static str)> {
    Ok((Arc::new(Watch::new(Pasteboard::open(), log)), "the pasteboard"))
}

/// launchd starts one agent in each session
/// (packaging/macos/tools.cbb.agent.plist).
pub fn only() -> Option<impl Sized> {
    Some(())
}

fn in_home(folder: &str) -> Option<PathBuf> {
    std::env::var_os("HOME").filter(|h| !h.is_empty()).map(|h| PathBuf::from(h).join(folder))
}

/// The folder of what programs can make again.
pub fn cache_dir() -> Option<PathBuf> {
    in_home("Library/Caches")
}

pub fn downloads() -> Option<PathBuf> {
    in_home("Downloads")
}

/// Runs a quick action of the system.
pub fn preset(name: &str) -> Result<(), Fail> {
    static PRESETS: LazyLock<Presets> = LazyLock::new(|| {
        let of_test = crate::testbuild::env_os("CBB_TEST_ACTION_DELAY_MS").and_then(|ms| ms.to_str()?.parse().ok());
        Presets::new(of_test.map_or(SCHEDULE_DELAY, Duration::from_millis), Arc::new(run_tool))
    });
    let log: Log = Arc::new(crate::service::log_line);
    PRESETS.run(name, &log)
}
