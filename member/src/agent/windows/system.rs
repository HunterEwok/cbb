// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The Windows session, as session.rs asks for it.

use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::Arc;

use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError};
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Shell::{FOLDERID_Downloads, SHGetKnownFolderPath};
use windows_sys::w;

use super::clipboard::Clipboard;
use super::{presets, rights};
use crate::agent::Log;
use crate::agent::connector::Board;
use crate::agent::watch::Watch;
use crate::error::Result;
use crate::fail::Fail;

/// Opens the session's clipboard.
pub fn open(log: &Log) -> Result<(Arc<dyn Board>, &'static str)> {
    if let Err(e) = rights::let_service_query() {
        log(&cbb_core::said!(
            "cbb: the service may not see who runs this agent, so it gets no remote pastes or quick actions: {}",
            e.for_log()
        ));
    }
    Ok((Arc::new(Watch::new(Clipboard::open()?, log)), "the clipboard of Windows"))
}

/// Makes this the session's only agent; None when there is one. The mutex is
/// the process's until it ends; without one, running twice beats not running.
pub fn only() -> Option<impl Sized> {
    // A test's agent runs beside the session's own.
    let of_test = crate::testbuild::env_os("CBB_TEST_AGENT_MUTEX");
    let of_test = of_test.map(|name| name.encode_wide().chain([0]).collect::<Vec<u16>>());
    let name = of_test.as_ref().map_or(w!("Local\\cbb-agent"), |name| name.as_ptr());
    // SAFETY: the name ends with a NUL; the handle is closed only where it is
    // not kept.
    unsafe {
        let h = CreateMutexW(null(), 0, name);
        if !h.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(h);
            return None;
        }
    }
    Some(())
}

/// The folder of what programs can make again: LocalAppData.
pub fn cache_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").filter(|d| !d.is_empty()).map(PathBuf::from)
}

/// The user's folder of downloads, wherever the user moved it.
pub fn downloads() -> Option<PathBuf> {
    let mut p = null_mut();
    // SAFETY: the path ends with a NUL, and is freed whatever the call says,
    // as it asks.
    unsafe {
        let r = SHGetKnownFolderPath(&FOLDERID_Downloads, 0, null_mut(), &mut p);
        let path = (r == 0 && !p.is_null()).then(|| {
            let n = (0..).take_while(|i| *p.add(*i) != 0).count();
            PathBuf::from(OsString::from_wide(std::slice::from_raw_parts(p, n)))
        });
        CoTaskMemFree(p.cast());
        path
    }
}

/// Runs a quick action of the system.
pub fn preset(name: &str) -> Result<(), Fail> {
    presets::run(name)
}
