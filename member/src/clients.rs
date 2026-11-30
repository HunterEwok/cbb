// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Only CBB's own programs speak the app API on the service's sockets
//! (docs/api.md, "The engine in the service"; docs/design.md, "Who talks to
//! the service"). The service asks the system which program is at the other
//! end of a connection and takes it when:
//!
//! - it runs as root or as the service's own user, who could reach every
//!   file of the service anyway;
//! - on a Mac whose service is signed with a developer team, its code is
//!   valid and signed by the same team (Code Signing Services, from the
//!   connection's audit token);
//! - on Windows whose service is signed (Authenticode), its program file is
//!   signed, validly, by the same certificate;
//! - otherwise (Linux, and unsigned builds) its program file lies in the
//!   service's own folder, and on Unix that file and every folder above it
//!   belong to root and nobody else may write them, so only the
//!   administrator could have put it there.
//!
//! The JSON requests of 0.6 keep the socket's own access rules
//! (docs/protocol.md, section 8), except a watcher that offers remote
//! pastes or quick actions: it gets them only when it is such a program.

use std::path::{Path, PathBuf};

use crate::sys::UnixStream;

/// Whether the program at the other end of conn may speak the app API;
/// if not, why not, for the error's details.
pub fn check(conn: &UnixStream) -> Result<(), String> {
    if crate::peer::uid(conn).is_some_and(crate::peer::privileged) {
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    if let Some(team) = mac::own_team() {
        return mac::signed_by(conn, &team);
    }
    #[cfg(windows)]
    if let Some(signer) = win::signer(&own_program()?) {
        let program = program(conn).ok_or_else(|| "the system does not say which program connected".to_string())?;
        return match win::signer(&program) {
            Some(s) if s == signer => Ok(()),
            Some(_) => Err(format!("{} is signed by another certificate", program.display())),
            None => Err(format!("{} carries no valid signature", program.display())),
        };
    }
    let program = program(conn).ok_or_else(|| "the system does not say which program connected".to_string())?;
    in_place(&program, &own_program()?)
}

/// The service's own program file.
fn own_program() -> std::result::Result<PathBuf, String> {
    std::env::current_exe()
        .and_then(|p| p.canonicalize())
        .map_err(|e| format!("cannot read where the service's program lies: {e}"))
}

/// Whether program lies in the folder of the service's program `own`, and
/// on Unix only the administrator could have put it there.
fn in_place(program: &Path, own: &Path) -> std::result::Result<(), String> {
    let program = program.canonicalize().map_err(|e| format!("{}: {e}", program.display()))?;
    if program.parent() != own.parent() {
        return Err(format!("{} lies outside the service's folder", program.display()));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        for p in program.ancestors() {
            let m = std::fs::metadata(p).map_err(|e| format!("{}: {e}", p.display()))?;
            if m.uid() != 0 || m.mode() & 0o022 != 0 {
                return Err(format!("{} may be changed by someone other than root", p.display()));
            }
        }
    }
    Ok(())
}

/// The program file of the process at the other end of conn.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn program(conn: &UnixStream) -> Option<PathBuf> {
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    let fd = conn.as_raw_fd();
    let mut cred = libc::ucred { pid: 0, uid: 0, gid: 0 };
    let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: cred and len are valid for the kernel to write a ucred, and
    // the descriptor stays open while conn lives.
    let ok = unsafe { libc::getsockopt(fd, libc::SOL_SOCKET, libc::SO_PEERCRED, (&raw mut cred).cast(), &mut len) };
    if ok != 0 || cred.pid <= 0 {
        return None;
    }
    // The process's own descriptor (Linux 6.5): if the process ended and
    // another took its number while its program was read, the descriptor
    // tells.
    const SO_PEERPIDFD: libc::c_int = 77;
    let mut pidfd: libc::c_int = -1;
    let mut len = std::mem::size_of::<libc::c_int>() as libc::socklen_t;
    // SAFETY: as above, for an int.
    let has_fd = unsafe { libc::getsockopt(fd, libc::SOL_SOCKET, SO_PEERPIDFD, (&raw mut pidfd).cast(), &mut len) }
        == 0
        && pidfd >= 0;
    // SAFETY: the kernel gave pidfd to this process, which owns it now.
    let pidfd = has_fd.then(|| unsafe { OwnedFd::from_raw_fd(pidfd) });
    let path = std::fs::read_link(format!("/proc/{}/exe", cred.pid)).ok()?;
    if let Some(pidfd) = &pidfd {
        // SAFETY: pidfd_send_signal with signal 0 only checks that the
        // process lives; the descriptor is open.
        let alive =
            unsafe { libc::syscall(libc::SYS_pidfd_send_signal, pidfd.as_raw_fd(), 0, std::ptr::null::<u8>(), 0) } == 0;
        if !alive {
            return None;
        }
    }
    Some(path)
}

/// The program file of the process at the other end of conn.
#[cfg(target_os = "macos")]
fn program(conn: &UnixStream) -> Option<PathBuf> {
    mac::program(conn)
}

/// The program file of the process at the other end of conn.
#[cfg(windows)]
fn program(conn: &UnixStream) -> Option<PathBuf> {
    win::program(conn.peer_pid()?)
}

/// The program file of the process at the other end of conn: unknown on
/// the other systems, where only root and the service's user are taken.
#[cfg(not(any(target_os = "linux", target_os = "android", target_os = "macos", windows)))]
fn program(_: &UnixStream) -> Option<PathBuf> {
    None
}

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{c_char, c_void};
    use std::os::fd::AsRawFd;
    use std::path::PathBuf;

    use crate::sys::UnixStream;

    type CFTypeRef = *const c_void;
    type CFIndex = std::ffi::c_long;
    type OSStatus = i32;

    const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
    const SOL_LOCAL: libc::c_int = 0;
    const LOCAL_PEERPID: libc::c_int = 2;
    const LOCAL_PEERTOKEN: libc::c_int = 6;
    const K_SEC_CS_SIGNING_INFORMATION: u32 = 1 << 1;

    #[repr(C)]
    struct CFDictionaryCallBacks {
        _private: [usize; 6],
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFTypeDictionaryKeyCallBacks: CFDictionaryCallBacks;
        static kCFTypeDictionaryValueCallBacks: CFDictionaryCallBacks;
        fn CFRelease(cf: CFTypeRef);
        fn CFDataCreate(a: CFTypeRef, bytes: *const u8, len: CFIndex) -> CFTypeRef;
        fn CFDictionaryCreate(
            a: CFTypeRef,
            keys: *const CFTypeRef,
            values: *const CFTypeRef,
            n: CFIndex,
            kcb: *const CFDictionaryCallBacks,
            vcb: *const CFDictionaryCallBacks,
        ) -> CFTypeRef;
        fn CFDictionaryGetValue(d: CFTypeRef, key: CFTypeRef) -> CFTypeRef;
        fn CFStringCreateWithCString(a: CFTypeRef, s: *const c_char, enc: u32) -> CFTypeRef;
        fn CFStringGetCString(s: CFTypeRef, buf: *mut c_char, n: CFIndex, enc: u32) -> u8;
    }

    #[link(name = "Security", kind = "framework")]
    unsafe extern "C" {
        static kSecGuestAttributeAudit: CFTypeRef;
        static kSecCodeInfoTeamIdentifier: CFTypeRef;
        fn SecCodeCopySelf(flags: u32, code: *mut CFTypeRef) -> OSStatus;
        fn SecCodeCopyStaticCode(code: CFTypeRef, flags: u32, out: *mut CFTypeRef) -> OSStatus;
        fn SecCodeCopySigningInformation(code: CFTypeRef, flags: u32, info: *mut CFTypeRef) -> OSStatus;
        fn SecCodeCopyGuestWithAttributes(
            host: CFTypeRef,
            attributes: CFTypeRef,
            flags: u32,
            guest: *mut CFTypeRef,
        ) -> OSStatus;
        fn SecRequirementCreateWithString(text: CFTypeRef, flags: u32, req: *mut CFTypeRef) -> OSStatus;
        fn SecCodeCheckValidity(code: CFTypeRef, flags: u32, req: CFTypeRef) -> OSStatus;
    }

    #[link(name = "proc")]
    unsafe extern "C" {
        fn proc_pidpath(pid: libc::c_int, buf: *mut c_void, size: u32) -> libc::c_int;
    }

    /// Releases Core Foundation objects when dropped.
    struct Owned(Vec<CFTypeRef>);

    impl Owned {
        fn keep(&mut self, r: CFTypeRef) -> Option<CFTypeRef> {
            if r.is_null() {
                return None;
            }
            self.0.push(r);
            Some(r)
        }
    }

    impl Drop for Owned {
        fn drop(&mut self) {
            for r in self.0.drain(..) {
                // SAFETY: each was created or copied for this process and
                // is released once.
                unsafe { CFRelease(r) }
            }
        }
    }

    fn cf_string(o: &mut Owned, s: &str) -> Option<CFTypeRef> {
        let c = std::ffi::CString::new(s).ok()?;
        // SAFETY: c is a NUL-terminated UTF-8 string.
        o.keep(unsafe { CFStringCreateWithCString(std::ptr::null(), c.as_ptr(), K_CF_STRING_ENCODING_UTF8) })
    }

    /// The developer team that signed the service, none for an ad hoc or
    /// unsigned build.
    pub fn own_team() -> Option<String> {
        let mut o = Owned(Vec::new());
        let (mut code, mut stat, mut info) = (std::ptr::null(), std::ptr::null(), std::ptr::null());
        // SAFETY: each out pointer is valid; what is copied is released by o.
        unsafe {
            if SecCodeCopySelf(0, &mut code) != 0 {
                return None;
            }
            o.keep(code)?;
            if SecCodeCopyStaticCode(code, 0, &mut stat) != 0 {
                return None;
            }
            o.keep(stat)?;
            if SecCodeCopySigningInformation(stat, K_SEC_CS_SIGNING_INFORMATION, &mut info) != 0 {
                return None;
            }
            o.keep(info)?;
            let team = CFDictionaryGetValue(info, kSecCodeInfoTeamIdentifier);
            if team.is_null() {
                return None;
            }
            let mut buf = [0 as c_char; 64];
            if CFStringGetCString(team, buf.as_mut_ptr(), buf.len() as CFIndex, K_CF_STRING_ENCODING_UTF8) == 0 {
                return None;
            }
            let s = std::ffi::CStr::from_ptr(buf.as_ptr()).to_str().ok()?.to_string();
            (!s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric())).then_some(s)
        }
    }

    /// Whether the code at the other end of conn is valid and signed by
    /// the developer team `team`.
    pub fn signed_by(conn: &UnixStream, team: &str) -> Result<(), String> {
        let mut token = [0u8; 32];
        let mut len = token.len() as libc::socklen_t;
        // SAFETY: token has room for an audit token and len says so; the
        // descriptor stays open while conn lives.
        let ok = unsafe {
            libc::getsockopt(conn.as_raw_fd(), SOL_LOCAL, LOCAL_PEERTOKEN, token.as_mut_ptr().cast(), &mut len)
        };
        if ok != 0 || len as usize != token.len() {
            return Err("the system does not say which program connected".into());
        }
        let mut o = Owned(Vec::new());
        let fail = || "the program's signature could not be read".to_string();
        // SAFETY: the objects are valid Core Foundation objects held by o
        // for the calls, and the out pointers are valid.
        unsafe {
            let data =
                o.keep(CFDataCreate(std::ptr::null(), token.as_ptr(), token.len() as CFIndex)).ok_or_else(fail)?;
            let keys = [kSecGuestAttributeAudit];
            let values = [data];
            let attrs = o
                .keep(CFDictionaryCreate(
                    std::ptr::null(),
                    keys.as_ptr(),
                    values.as_ptr(),
                    1,
                    &raw const kCFTypeDictionaryKeyCallBacks,
                    &raw const kCFTypeDictionaryValueCallBacks,
                ))
                .ok_or_else(fail)?;
            let mut guest = std::ptr::null();
            if SecCodeCopyGuestWithAttributes(std::ptr::null(), attrs, 0, &mut guest) != 0 {
                return Err(fail());
            }
            o.keep(guest).ok_or_else(fail)?;
            let text = format!("anchor apple generic and certificate leaf[subject.OU] = \"{team}\"");
            let text = cf_string(&mut o, &text).ok_or_else(fail)?;
            let mut req = std::ptr::null();
            if SecRequirementCreateWithString(text, 0, &mut req) != 0 {
                return Err(fail());
            }
            o.keep(req).ok_or_else(fail)?;
            match SecCodeCheckValidity(guest, 0, req) {
                0 => Ok(()),
                st => Err(format!("the program is not signed by CBB's developer team (status {st})")),
            }
        }
    }

    /// The program file of the process at the other end of conn.
    pub fn program(conn: &UnixStream) -> Option<PathBuf> {
        let mut pid: libc::pid_t = 0;
        let mut len = std::mem::size_of::<libc::pid_t>() as libc::socklen_t;
        // SAFETY: pid and len are valid for the kernel to write.
        let ok =
            unsafe { libc::getsockopt(conn.as_raw_fd(), SOL_LOCAL, LOCAL_PEERPID, (&raw mut pid).cast(), &mut len) };
        if ok != 0 || pid <= 0 {
            return None;
        }
        let mut buf = vec![0u8; 4096];
        // SAFETY: buf has the room the call is told.
        let n = unsafe { proc_pidpath(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
        if n <= 0 {
            return None;
        }
        buf.truncate(n as usize);
        Some(PathBuf::from(String::from_utf8(buf).ok()?))
    }
}

#[cfg(windows)]
mod win {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::path::{Path, PathBuf};

    use sha2::{Digest, Sha256};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HWND, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Security::WinTrust::{
        WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO, WTD_CHOICE_FILE,
        WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WTD_UI_NONE, WTHelperGetProvSignerFromChain,
        WTHelperProvDataFromStateData, WinVerifyTrust,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };

    /// The program file of the process pid.
    pub fn program(pid: u32) -> Option<PathBuf> {
        // SAFETY: the handle is closed below; the buffer has the room the
        // call is told.
        unsafe {
            let h: HANDLE = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() || h == INVALID_HANDLE_VALUE {
                return None;
            }
            let mut buf = vec![0u16; 32768];
            let mut n = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut n);
            CloseHandle(h);
            if ok == 0 {
                return None;
            }
            buf.truncate(n as usize);
            Some(PathBuf::from(std::ffi::OsString::from_wide(&buf)))
        }
    }

    /// The SHA-256 of the certificate that validly signed the file at path
    /// (Authenticode), none when it carries no valid signature.
    pub fn signer(path: &Path) -> Option<[u8; 32]> {
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        // SAFETY: the structures live across the calls; the state that the
        // verification opens is closed before returning.
        unsafe {
            let mut file: WINTRUST_FILE_INFO = std::mem::zeroed();
            file.cbStruct = std::mem::size_of::<WINTRUST_FILE_INFO>() as u32;
            file.pcwszFilePath = wide.as_ptr();
            let mut data: WINTRUST_DATA = std::mem::zeroed();
            data.cbStruct = std::mem::size_of::<WINTRUST_DATA>() as u32;
            data.dwUIChoice = WTD_UI_NONE;
            data.fdwRevocationChecks = WTD_REVOKE_NONE;
            data.dwUnionChoice = WTD_CHOICE_FILE;
            data.Anonymous = WINTRUST_DATA_0 { pFile: &mut file };
            data.dwStateAction = WTD_STATEACTION_VERIFY;
            let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
            let valid = WinVerifyTrust(0 as HWND, &mut action, (&raw mut data).cast()) == 0;
            let mut out = None;
            if valid {
                let prov = WTHelperProvDataFromStateData(data.hWVTStateData);
                if !prov.is_null() {
                    let sgnr = WTHelperGetProvSignerFromChain(prov, 0, 0, 0);
                    if !sgnr.is_null() && (*sgnr).csCertChain > 0 && !(*sgnr).pasCertChain.is_null() {
                        let cert = (*(*sgnr).pasCertChain).pCert;
                        if !cert.is_null() {
                            let der = std::slice::from_raw_parts((*cert).pbCertEncoded, (*cert).cbCertEncoded as usize);
                            out = Some(Sha256::digest(der).into());
                        }
                    }
                }
            }
            data.dwStateAction = WTD_STATEACTION_CLOSE;
            WinVerifyTrust(0 as HWND, &mut action, (&raw mut data).cast());
            out
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn a_program_beside_the_service_and_owned_by_root_is_taken() {
        let own = own_program().unwrap();
        // The test's own program stands for both: beside itself, and taken
        // only when root owns it and every folder above it.
        let got = in_place(&own, &own);
        use std::os::unix::fs::MetadataExt;
        let rooted = own.ancestors().all(|p| std::fs::metadata(p).is_ok_and(|m| m.uid() == 0 && m.mode() & 0o022 == 0));
        assert_eq!(got.is_ok(), rooted, "{got:?}");
        let elsewhere = std::env::temp_dir().join("cbb-not-beside");
        std::fs::write(&elsewhere, b"").unwrap();
        let e = in_place(&elsewhere, &own).unwrap_err();
        assert!(e.contains("outside the service's folder"), "{e}");
        let _ = std::fs::remove_file(&elsewhere);
    }

    #[cfg(any(target_os = "linux", target_os = "android"))]
    #[test]
    fn the_kernel_names_the_program_at_the_other_end() {
        let (a, _b) = UnixStream::pair().unwrap();
        assert_eq!(program(&a).unwrap().canonicalize().unwrap(), own_program().unwrap());
    }
}
