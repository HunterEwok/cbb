// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the service may ask Windows about the agent. The service runs as its
//! own account, NT SERVICE\cbb, which may not open another user's process;
//! without this it cannot tell whose session the agent is of, and gives it no
//! remote pastes and no quick actions.

use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, HANDLE, LocalFree, WIN32_ERROR};
use windows_sys::Win32::Security::Authorization::{
    EXPLICIT_ACCESS_W, GRANT_ACCESS, GetSecurityInfo, SE_KERNEL_OBJECT, SetEntriesInAclW, SetSecurityInfo,
    TRUSTEE_IS_SID, TRUSTEE_IS_WELL_KNOWN_GROUP, TRUSTEE_W,
};
use windows_sys::Win32::Security::{DACL_SECURITY_INFORMATION, LookupAccountNameW, NO_INHERITANCE, PSID, TOKEN_QUERY};
use windows_sys::Win32::Storage::FileSystem::{READ_CONTROL, WRITE_DAC};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION};
use windows_sys::w;

use crate::error::{Context, Error, Result};

/// Lets the service's account look this agent's session and user up: query
/// the process, and the process's token, whose access list is its own.
pub fn let_service_query() -> Result<()> {
    let mut sid = service_account().context("the service's account")?;
    let sid = sid.as_mut_ptr().cast();
    // SAFETY: the SID lives through both calls; the token is closed.
    unsafe {
        grant(GetCurrentProcess(), sid, PROCESS_QUERY_LIMITED_INFORMATION).context("this process's access list")?;
        let mut token: HANDLE = null_mut();
        if OpenProcessToken(GetCurrentProcess(), READ_CONTROL | WRITE_DAC, &mut token) == 0 {
            return Err(Error::with("this process's token", std::io::Error::last_os_error()));
        }
        let granted = grant(token, sid, TOKEN_QUERY).context("the token's access list");
        CloseHandle(token);
        granted
    }
}

/// The SID of the service's account, which is there once the service is
/// installed.
fn service_account() -> std::io::Result<Vec<u64>> {
    let mut sid = vec![0u64; 9]; // the largest SID has 68 bytes
    let mut domain = [0u16; 256];
    let (mut n, mut dn, mut kind) = (72, domain.len() as u32, 0);
    // SAFETY: the buffers are as long as the counts say.
    let ok = unsafe {
        LookupAccountNameW(
            null(),
            w!("NT SERVICE\\cbb"),
            sid.as_mut_ptr().cast(),
            &mut n,
            domain.as_mut_ptr(),
            &mut dn,
            &mut kind,
        )
    };
    if ok == 0 { Err(std::io::Error::last_os_error()) } else { Ok(sid) }
}

/// Adds an entry to the access list of the kernel object h that lets sid
/// have access.
///
/// # Safety
/// h must be an open handle that may read and change its list, and sid must
/// point to a valid SID.
pub(in crate::agent) unsafe fn grant(h: HANDLE, sid: PSID, access: u32) -> std::io::Result<()> {
    let ok = |r: WIN32_ERROR| {
        if r == ERROR_SUCCESS { Ok(()) } else { Err(std::io::Error::from_raw_os_error(r.cast_signed())) }
    };
    let entry = EXPLICIT_ACCESS_W {
        grfAccessPermissions: access,
        grfAccessMode: GRANT_ACCESS,
        grfInheritance: NO_INHERITANCE,
        Trustee: TRUSTEE_W {
            TrusteeForm: TRUSTEE_IS_SID,
            TrusteeType: TRUSTEE_IS_WELL_KNOWN_GROUP,
            ptstrName: sid.cast(),
            ..Default::default()
        },
    };
    let (mut old, mut new, mut descriptor) = (null_mut(), null_mut(), null_mut());
    // SAFETY: the caller's handle and SID are valid; the old list lies in the
    // descriptor, which is freed after the new one is made of it, and the new
    // one after it is set.
    unsafe {
        ok(GetSecurityInfo(
            h,
            SE_KERNEL_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut old,
            null_mut(),
            &mut descriptor,
        ))?;
        let made = ok(SetEntriesInAclW(1, &entry, old, &mut new));
        let set = made.and_then(|()| {
            ok(SetSecurityInfo(h, SE_KERNEL_OBJECT, DACL_SECURITY_INFORMATION, null_mut(), null_mut(), new, null()))
        });
        LocalFree(new.cast());
        LocalFree(descriptor);
        set
    }
}
