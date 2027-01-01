// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The quick actions of a Windows session (docs/design.md, "Quick actions").
//! The agent carries them out as the user signed in, who holds the right to
//! shut the PC down; the service's account does not. Windows itself keeps the
//! minute before a reboot or shutdown, and warns the users signed in.

use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_NO_SHUTDOWN_IN_PROGRESS, ERROR_NOT_ALL_ASSIGNED, GetLastError, HANDLE,
};
use windows_sys::Win32::Security::{
    AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES,
    TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows_sys::Win32::System::Power::SetSuspendState;
use windows_sys::Win32::System::Shutdown::{
    AbortSystemShutdownW, InitiateSystemShutdownExW, LockWorkStation, SHTDN_REASON_FLAG_PLANNED,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows_sys::w;

use crate::actions::{CANCEL, LOCK, REBOOT, SCHEDULE_DELAY, SHUTDOWN, SLEEP};
use crate::error::Error;
use crate::fail::{Fail, refuse};

pub fn run(name: &str) -> Result<(), Fail> {
    match name {
        // SAFETY: it has no preconditions.
        LOCK => done(unsafe { LockWorkStation() } != 0, "cannot lock the screen"),
        SLEEP => {
            shutdown_right()?;
            // SAFETY: no pointers are passed.
            done(unsafe { SetSuspendState(0, 0, 0) } != 0, "the PC does not sleep")
        }
        REBOOT | SHUTDOWN => {
            shutdown_right()?;
            let wait = SCHEDULE_DELAY.as_secs() as u32;
            let said = w!("CBB: an admin of your group asked for this.");
            let again = (name == REBOOT).into();
            // SAFETY: this PC is null, the message a literal.
            let ok = unsafe { InitiateSystemShutdownExW(null_mut(), said, wait, 0, again, SHTDN_REASON_FLAG_PLANNED) };
            done(ok != 0, "the PC does not shut down")
        }
        CANCEL => {
            shutdown_right()?;
            // SAFETY: this PC is null.
            let ok = unsafe { AbortSystemShutdownW(null_mut()) } != 0;
            // SAFETY: it has no preconditions.
            if !ok && unsafe { GetLastError() } == ERROR_NO_SHUTDOWN_IN_PROGRESS {
                return refuse("no reboot or shutdown is pending here");
            }
            done(ok, "the shutdown does not stop")
        }
        _ => refuse(format!("this device has no action {name:?}")),
    }
}

fn done(ok: bool, failed: &str) -> Result<(), Fail> {
    if ok { Ok(()) } else { Err(Error::with(failed.to_string(), std::io::Error::last_os_error()).into()) }
}

/// Turns on the right to shut down in this process's token: the user holds
/// it, off until a program asks for it.
fn shutdown_right() -> Result<(), Fail> {
    let what = "the right to shut down";
    let mut token: HANDLE = null_mut();
    // SAFETY: the token is closed after use; the structures are valid for the
    // calls. AdjustTokenPrivileges says with the last error, also when it
    // succeeds, whether the user holds the right.
    let (ok, last) = unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token) == 0 {
            return done(false, what);
        }
        let mut right = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            Privileges: [LUID_AND_ATTRIBUTES { Attributes: SE_PRIVILEGE_ENABLED, ..Default::default() }],
        };
        let ok = LookupPrivilegeValueW(null_mut(), w!("SeShutdownPrivilege"), &mut right.Privileges[0].Luid) != 0
            && AdjustTokenPrivileges(token, 0, &right, 0, null_mut(), null_mut()) != 0;
        let last = GetLastError();
        CloseHandle(token);
        (ok, last)
    };
    match (ok, last) {
        (true, ERROR_NOT_ALL_ASSIGNED) => refuse("the user signed in here may not shut this PC down"),
        (true, _) => Ok(()),
        (false, e) => Err(Error::with(what, std::io::Error::from_raw_os_error(e.cast_signed())).into()),
    }
}
