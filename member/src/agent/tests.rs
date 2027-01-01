// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The tests of the session's agent on Linux and FreeBSD.

use std::path::{Path, PathBuf};

mod board;
#[cfg(target_os = "linux")] // the portals are
mod ei;
mod vectors;
mod wl;

/// What tells a test that it runs on its own.
const ALONE: &str = "A_TEST_ALONE";

/// Whether the test runs in a process of its own with these variables. If
/// not, it runs the test so, by its full name: the environment is the whole
/// process's, and the other tests read it.
#[track_caller]
pub(crate) fn alone(test: &str, vars: &[(&str, &str)]) -> bool {
    if std::env::var_os(ALONE).is_some() {
        return true;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args([test, "--exact", "--nocapture"])
        .env(ALONE, "1")
        .envs(vars.iter().copied())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    let failed = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && said.contains("1 passed"), "{said}{failed}");
    false
}

/// A folder of a test's own, removed after it.
pub(crate) struct Scratch(PathBuf);

impl Scratch {
    pub(crate) fn new() -> Scratch {
        Scratch(super::media::temp_dir(&std::env::temp_dir(), "cbb-agent-test-").unwrap())
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
