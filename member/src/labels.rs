// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The labels that AppArmor or SELinux puts on CBB's programs on Linux, by
//! which the service tells them from a user's other programs (docs/design.md,
//! "Labels on Linux").
//!
//! The kernel keeps the label of the program that opened a connection and says
//! it for as long as the connection lasts (SO_PEERSEC), so a program that
//! starts another one in its place does not change it. Whether the service
//! goes by it follows from the service's own label: its AppArmor profile
//! enforces or only complains, and SELinux's module has a switch.

use std::os::fd::AsRawFd;

use crate::sys::UnixStream;

/// The AppArmor profiles of packaging/linux/apparmor/cbb: the service's, and
/// those of the programs that are CBB's own: `cbb` and the window.
const PROFILE: &str = "cbb-service";
const PROFILES: [&str; 2] = ["cbb", "cbb-desktop"];

/// The domains of packaging/linux/selinux/cbb.cil, in the same way, and the
/// module's switch.
const DOMAIN: &str = "cbb_t";
const DOMAINS: [&str; 2] = ["cbb_client_t", "cbb_desktop_t"];
const SWITCH: &str = "/sys/fs/selinux/booleans/cbb_check_labels";

/// Whether SELinux enforces its policy or only logs, as after setenforce 0.
const ENFORCES: &str = "/sys/fs/selinux/enforce";

/// What the service does by the label at the other end of a connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The system labels no programs of CBB here, so the socket's own rights
    /// decide.
    None,
    /// The service runs with its label, but the kernel does not say the
    /// other's: an AppArmor of before Linux 6.17, without the change that
    /// Ubuntu has. The socket's rights decide.
    Unknown,
    /// A program of CBB's own.
    Own,
    /// Another program, with this label, which the service only logs.
    Observed(String),
    /// Another program, with this label, which it refuses.
    Refused(String),
}

/// What the service does with the program at the other end of conn.
pub fn of(conn: &UnixStream) -> Verdict {
    let Some(own) = own() else { return Verdict::None };
    judge(&own, switch_on(), peer(conn).as_deref())
}

/// The same for the service's own label, whether SELinux's switch is on, and
/// the label at the other end, None where the kernel does not say it.
pub fn judge(own: &str, switch: bool, peer: Option<&str>) -> Verdict {
    let (enforces, ours): (bool, fn(&str) -> bool) = if let Some(mode) = service_mode(own) {
        // A profile that only complains has the name too, but keeps nobody
        // out; and a program that gave itself the name may have another
        // label beside it.
        (mode == "enforce", |l| PROFILES.iter().any(|p| apparmor_mode(l, p) == Some("enforce")))
    } else if selinux_domain(own) == Some(DOMAIN) {
        (switch, |l| selinux_domain(l).is_some_and(|d| DOMAINS.contains(&d)))
    } else {
        return Verdict::None;
    };
    match peer {
        None => Verdict::Unknown,
        Some(l) if ours(l) => Verdict::Own,
        // While the profiles only complain, CBB's own programs are in one
        // that complains.
        Some(l) if !enforces && PROFILES.iter().any(|p| apparmor_mode(l, p).is_some()) => Verdict::Own,
        Some(l) if enforces => Verdict::Refused(l.into()),
        Some(l) => Verdict::Observed(l.into()),
    }
}

/// The mode of an AppArmor label that is this profile and no other, as
/// "cbb (enforce)" says it.
fn apparmor_mode<'a>(label: &'a str, profile: &str) -> Option<&'a str> {
    label.strip_prefix(profile)?.strip_prefix(" (")?.strip_suffix(')')
}

/// The mode of the service's own profile. Where the system keeps programs from
/// giving themselves a label (kernel.apparmor_restrict_unprivileged_unconfined),
/// systemd starts the service as "cbb-service//&unconfined (enforce)": its
/// profile holds beside that of a program without one, which forbids nothing.
fn service_mode(own: &str) -> Option<&str> {
    let (names, mode) = own.strip_suffix(')')?.rsplit_once(" (")?;
    let mut others = names.split("//&").filter(|n| *n != "unconfined");
    (others.next() == Some(PROFILE) && others.next().is_none()).then_some(mode)
}

/// The domain of an SELinux context: user, role, domain, level.
fn selinux_domain(context: &str) -> Option<&str> {
    let mut parts = context.splitn(4, ':');
    let domain = parts.nth(2)?;
    parts.next().map(|_| domain)
}

/// The service's own label, which labels.sh may change while it runs.
fn own() -> Option<String> {
    let of = |path| std::fs::read_to_string(path).ok().map(|l| clean(&l)).filter(|l| !l.is_empty());
    of("/proc/self/attr/apparmor/current").or_else(|| of("/proc/self/attr/current"))
}

fn clean(label: &str) -> String {
    label.trim_end_matches(['\0', '\n']).to_string()
}

/// Whether the module's switch is on, and SELinux keeps others out of the
/// label: each file begins with the value.
fn switch_on() -> bool {
    [SWITCH, ENFORCES].iter().all(|f| std::fs::read(f).is_ok_and(|v| v.first() == Some(&b'1')))
}

/// The label of the program that opened the other end of conn.
fn peer(conn: &UnixStream) -> Option<String> {
    let mut buf = vec![0u8; 256];
    loop {
        let mut len = buf.len() as libc::socklen_t;
        // SAFETY: buf and len are valid for the kernel to write at most len
        // bytes, and the descriptor stays open while conn lives.
        let ok = unsafe {
            libc::getsockopt(
                conn.as_raw_fd(),
                libc::SOL_SOCKET,
                libc::SO_PEERSEC,
                buf.as_mut_ptr().cast(),
                &raw mut len,
            )
        } == 0;
        let len = len as usize;
        if ok {
            buf.truncate(len);
            return String::from_utf8(buf).ok().map(|l| clean(&l)).filter(|l| !l.is_empty());
        }
        // Too short a buffer: the kernel says the length it takes.
        let short = std::io::Error::last_os_error().raw_os_error() == Some(libc::ERANGE);
        if !short || len <= buf.len() || len > 1 << 16 {
            return None;
        }
        buf.resize(len, 0);
    }
}

#[cfg(test)]
mod tests;
