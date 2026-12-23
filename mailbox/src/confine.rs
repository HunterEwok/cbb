// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Closes the process of a hub's server to everything but its folder and
//! its port (docs/mailbox-hub.md), with Landlock of
//! Linux: where the server runs as the user of the service, this alone keeps
//! it from the service's files. A process can close itself so without a
//! right to anything, and never opens again.

use std::path::Path;

/// What of a process Landlock closes, by the version that the kernel has.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Closed {
    /// Files and folders outside the server's own.
    pub files: bool,
    /// TCP connections to others, and every port but the server's.
    pub network: bool,
    /// Signals to other processes, and their abstract sockets.
    pub processes: bool,
}

/// Closes the process, which must have one thread; None where the system
/// has nothing for it. The folder exists.
#[cfg(target_os = "linux")]
pub fn confine(folder: &Path, port: u16) -> std::io::Result<Option<Closed>> {
    linux::confine(folder, port)
}

#[cfg(not(target_os = "linux"))]
pub fn confine(_folder: &Path, _port: u16) -> std::io::Result<Option<Closed>> {
    Ok(None)
}

#[cfg(target_os = "linux")]
mod linux {
    use std::ffi::c_int;
    use std::io::{Error, Result};
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::os::unix::fs::OpenOptionsExt;

    use super::*;

    // linux/landlock.h, which the crate libc does not have.

    /// `struct landlock_ruleset_attr`: what is closed unless a rule opens it.
    #[repr(C)]
    struct Ruleset {
        files: u64,
        network: u64,
        scopes: u64,
    }

    /// `struct landlock_path_beneath_attr`.
    #[repr(C, packed)]
    struct Beneath {
        allowed: u64,
        folder: c_int,
    }

    /// `struct landlock_net_port_attr`.
    #[repr(C)]
    struct Port {
        allowed: u64,
        port: u64,
    }

    /// `LANDLOCK_CREATE_RULESET_VERSION`.
    const VERSION: u32 = 1;
    /// `LANDLOCK_RULE_PATH_BENEATH` and `LANDLOCK_RULE_NET_PORT`.
    const BENEATH: u32 = 1;
    const PORT: u32 = 2;

    /// `LANDLOCK_ACCESS_FS_*` of the first version: the rights 0 to 12.
    const FILES: u64 = (1 << 13) - 1;
    /// To move into another folder, to cut a file, and to control a device,
    /// each with the version that began it.
    const LATER: [(c_int, u64); 3] = [(2, 1 << 13), (3, 1 << 14), (5, 1 << 15)];
    /// What the server does in its folder: write, read and list files,
    /// remove folders and files, make folders and files, move and cut them.
    const OWN: u64 = 1 << 1 | 1 << 2 | 1 << 3 | 1 << 4 | 1 << 5 | 1 << 7 | 1 << 8 | 1 << 13 | 1 << 14;
    /// `LANDLOCK_ACCESS_NET_BIND_TCP` and `_CONNECT_TCP`.
    const BIND: u64 = 1;
    const CONNECT: u64 = 1 << 1;
    /// `LANDLOCK_SCOPE_ABSTRACT_UNIX_SOCKET` and `_SIGNAL`.
    const SCOPES: u64 = 1 | 1 << 1;

    fn done(r: libc::c_long) -> Result<c_int> {
        if r < 0 { Err(Error::last_os_error()) } else { Ok(c_int::try_from(r).unwrap_or(c_int::MAX)) }
    }

    /// The version of Landlock in this kernel; None without it.
    fn version() -> Result<Option<c_int>> {
        // SAFETY: with VERSION the call takes no attributes.
        match done(unsafe {
            libc::syscall(libc::SYS_landlock_create_ruleset, std::ptr::null::<Ruleset>(), 0usize, VERSION)
        }) {
            Ok(v) => Ok(Some(v)),
            // Not built into the kernel, or turned off at its start.
            Err(e) if matches!(e.raw_os_error(), Some(libc::ENOSYS | libc::EOPNOTSUPP)) => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn rule<T>(ruleset: &OwnedFd, kind: u32, attr: &T) -> Result<()> {
        let attr = std::ptr::from_ref(attr);
        // SAFETY: attr is the attribute of that kind, and the call only reads it.
        done(unsafe { libc::syscall(libc::SYS_landlock_add_rule, ruleset.as_raw_fd(), kind, attr, 0u32) }).map(drop)
    }

    pub fn confine(folder: &Path, port: u16) -> Result<Option<Closed>> {
        let Some(version) = version()? else { return Ok(None) };
        let files = LATER.iter().filter(|(v, _)| *v <= version).fold(FILES, |all, (_, right)| all | right);
        let closed = Closed { files: true, network: version >= 4, processes: version >= 6 };
        let attr = Ruleset {
            files,
            network: if closed.network { BIND | CONNECT } else { 0 },
            scopes: if closed.processes { SCOPES } else { 0 },
        };
        // An older kernel takes the attribute too, as long as what it does
        // not know is 0.
        // SAFETY: attr is a valid attribute of that size.
        let ruleset = done(unsafe {
            libc::syscall(libc::SYS_landlock_create_ruleset, &raw const attr, size_of::<Ruleset>(), 0u32)
        })?;
        // SAFETY: the call returned a new descriptor that nothing else owns.
        let ruleset = unsafe { OwnedFd::from_raw_fd(ruleset) };
        let folder =
            std::fs::OpenOptions::new().read(true).custom_flags(libc::O_PATH | libc::O_CLOEXEC).open(folder)?;
        rule(&ruleset, BENEATH, &Beneath { allowed: OWN & files, folder: folder.as_raw_fd() })?;
        if closed.network {
            rule(&ruleset, PORT, &Port { allowed: BIND, port: port.into() })?;
        }
        // SAFETY: a plain system call with valid arguments. Without it the
        // kernel takes the rules of a privileged process only.
        done(unsafe { libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) }.into())?;
        // SAFETY: ruleset is a Landlock ruleset.
        done(unsafe { libc::syscall(libc::SYS_landlock_restrict_self, ruleset.as_raw_fd(), 0u32) })?;
        Ok(Some(closed))
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::net::{TcpListener, TcpStream};

    use super::*;

    /// Landlock closes the thread that asks for it, so the test has one of
    /// its own. A kernel without Landlock has nothing to try.
    #[test]
    fn a_closed_process_has_its_folder_and_port_only() {
        let dir = std::env::temp_dir().join(format!("cbb-confine-{}", std::process::id()));
        let (own, other) = (dir.join("own"), dir.join("other"));
        std::fs::create_dir_all(own.join("old")).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join("key"), "secret").unwrap();
        let there = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let listens = TcpListener::bind("127.0.0.1:0").unwrap();
        let (to, folder) = (listens.local_addr().unwrap(), own.clone());
        let end = std::thread::spawn(move || {
            let Some(closed) = confine(&folder, there.port()).unwrap() else { return };
            let refused = |r: std::io::Result<()>| {
                assert_eq!(r.unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
            };
            refused(std::fs::read(other.join("key")).map(drop));
            refused(std::fs::read_dir(&other).map(drop));
            refused(std::fs::write(other.join("new"), ""));
            refused(std::fs::remove_file(other.join("key")));
            refused(std::process::Command::new("/bin/true").status().map(drop));
            // What the server does.
            std::fs::write(folder.join("new"), "an item").unwrap();
            std::fs::rename(folder.join("new"), folder.join("old").join("item")).unwrap();
            assert_eq!(std::fs::read(folder.join("old").join("item")).unwrap(), b"an item");
            std::fs::OpenOptions::new().write(true).open(folder.join("old/item")).unwrap().set_len(2).unwrap();
            std::fs::remove_dir_all(folder.join("old")).unwrap();
            assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
            if closed.network {
                TcpListener::bind(there).unwrap();
                refused(TcpListener::bind("127.0.0.1:0").map(drop));
                refused(TcpStream::connect(to).map(drop));
            }
        });
        end.join().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
