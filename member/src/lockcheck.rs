// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Tells a remote paste target whether a session is locked (docs/design.md,
//! "The lock check"): synthetic keys do not stop at a lock screen, so a
//! target asks right before it presses them.

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
use std::collections::HashMap;
use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::error::{Context, Error, Result};

/// Lockers of screens and consoles that run only while they lock, for those
/// that do not tell logind. KDE's greeter is the only sign of its lock
/// screen on FreeBSD.
const LOCKERS: &[&str] = &[
    "swaylock",
    "hyprlock",
    "waylock",
    "gtklock",
    "i3lock",
    "slock",
    "xsecurelock",
    "physlock",
    "vlock",
    "kscreenlocker_greet",
];

/// The reason a target gives when nothing tells whether the session is
/// locked and its user did not allow pastes without the check.
pub const UNKNOWN: &str = cbb_core::en!(
    "this device cannot tell whether its session is locked, as logind does not say, so it takes no remote paste; its user may allow pastes without that check with cbb paste-receive on -no-lock-check"
);

/// How long logind's tool and ps may take.
const ANSWER: Duration = Duration::from_secs(2);

/// Why the graphical session of this process takes no keys now, or None if
/// it does: logind marks it locked, as GNOME, KDE and most lock screens tell
/// it, or a locker runs as this user, or logind does not tell, without
/// logind (as on FreeBSD) or when it does not answer, unless no_lock_check
/// lets the paste go on then.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub fn reason(no_lock_check: bool) -> Option<String> {
    // The session of a process started outside one, as a user's service, is
    // the one logind picks for its user.
    let id = std::env::var("XDG_SESSION_ID").ok().filter(|id| !id.is_empty()).unwrap_or_else(|| "auto".into());
    let hint = show(&id, &["LockedHint"]).remove("LockedHint");
    if hint.as_deref() == Some("yes") {
        return Some("the session is locked".into());
    }
    // SAFETY: getuid has no preconditions and cannot fail.
    if let Some(name) = locker(Some(unsafe { libc::getuid() })) {
        return Some(format!("the screen is locked ({name} runs)"));
    }
    (hint.as_deref() != Some("no") && !no_lock_check).then(|| UNKNOWN.to_string())
}

/// logind's properties of the session id, none when logind does not answer.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub fn show(id: &str, props: &[&str]) -> HashMap<String, String> {
    let mut args = vec!["show-session", id];
    for p in props {
        args.extend(["-p", p]);
    }
    let out = loginctl(&args).unwrap_or_default();
    out.lines().filter_map(|l| l.trim().split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

/// The session active on seat.
#[cfg(target_os = "linux")]
pub fn active_session(seat: &str) -> Option<String> {
    let out = loginctl(&["show-seat", seat, "-p", "ActiveSession", "--value"]).ok()?;
    Some(out.trim().to_string()).filter(|id| !id.is_empty())
}

/// What loginctl says to args.
pub fn loginctl(args: &[&str]) -> Result<String> {
    said("loginctl", args)
}

/// The name of a locker that runs, as the user uid or as anyone.
pub fn locker(uid: Option<u32>) -> Option<String> {
    locker_of(&processes(), uid)
}

/// The locker among processes, each a name and its user.
pub(crate) fn locker_of(processes: &[(String, u32)], uid: Option<u32>) -> Option<String> {
    let of = |p: &&(String, u32)| LOCKERS.contains(&p.0.as_str()) && uid.is_none_or(|u| u == p.1);
    processes.iter().find(of).map(|p| p.0.clone())
}

/// The running processes: the name of each and its user.
#[cfg(target_os = "linux")]
fn processes() -> Vec<(String, u32)> {
    use std::os::unix::fs::MetadataExt;
    let Ok(all) = std::fs::read_dir("/proc") else { return Vec::new() };
    all.flatten()
        .filter(|e| e.file_name().as_encoded_bytes().iter().all(u8::is_ascii_digit))
        .filter_map(|e| {
            let name = std::fs::read(e.path().join("comm")).ok()?;
            let uid = std::fs::metadata(e.path()).ok()?.uid();
            Some((String::from_utf8_lossy(&name).trim().to_string(), uid))
        })
        .collect()
}

/// The running processes from ps, since FreeBSD mounts no /proc by default.
#[cfg(not(target_os = "linux"))]
fn processes() -> Vec<(String, u32)> {
    // One -o each: FreeBSD's ps takes everything after "=" as the header,
    // commas too, so "uid=,comm=" would print the user alone.
    let list = said("ps", &["-ax", "-o", "uid=", "-o", "comm="]).unwrap_or_default();
    list.lines()
        .filter_map(|l| l.trim().split_once(' '))
        .filter_map(|(uid, name)| Some((name.trim().to_string(), uid.parse().ok()?)))
        .collect()
}

/// What program prints, run with args for at most ANSWER.
fn said(program: &str, args: &[&str]) -> Result<String> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context(cbb_core::en!("cannot run {}", program))?;
    let read = |from: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut b = Vec::new();
            if let Some(mut from) = from {
                let _ = from.read_to_end(&mut b);
            }
            String::from_utf8_lossy(&b).into_owned()
        })
    };
    let out = read(child.stdout.take().map(|o| Box::new(o) as _));
    let err = read(child.stderr.take().map(|o| Box::new(o) as _));
    let until = Instant::now() + ANSWER;
    let status = loop {
        match child.try_wait().context(cbb_core::en!("cannot wait for {}", program))? {
            Some(status) => break status,
            None if Instant::now() > until => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Error::msg(cbb_core::en!("{} did not answer", program)));
            }
            None => std::thread::sleep(Duration::from_millis(2)),
        }
    };
    if !status.success() {
        let why = err.join().unwrap_or_default();
        let what = args.first().copied().unwrap_or_default();
        return Err(Error::msg(format!("{} {}: {}", program, what, why.trim())));
    }
    Ok(out.join().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_locker_counts_as_one() {
        let all = |more: &[(&str, u32)]| -> Vec<(String, u32)> {
            [("sh", 1000), ("swaylockd", 1000), ("lock", 1000)]
                .iter()
                .chain(more)
                .map(|(n, u)| (n.to_string(), *u))
                .collect()
        };
        assert_eq!(locker_of(&all(&[]), None), None);
        for name in LOCKERS {
            let theirs = all(&[(name, 1001)]);
            assert_eq!(locker_of(&theirs, Some(1000)), None, "another user's");
            assert_eq!(locker_of(&theirs, Some(1001)).as_deref(), Some(*name));
            assert_eq!(locker_of(&theirs, None).as_deref(), Some(*name), "anyone's");
        }
    }

    /// The list has the programs that run, as swaylock is found by its name,
    /// with their users. This one has a name that no locker has: the tests
    /// beside it would see a locked screen.
    #[cfg(target_os = "linux")]
    #[test]
    fn lists_the_processes() {
        use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
        let name = "cbbtestproc";
        let path = std::env::temp_dir().join(format!("cbb-{}", std::process::id())).join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "#!/bin/sh\nread x\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut c = Command::new("/bin/sh")
            .arg("-c")
            .arg(format!("exec {}", path.display()))
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let me = std::fs::metadata(format!("/proc/{}", c.id())).unwrap().uid();
        let until = Instant::now() + Duration::from_secs(10);
        while !processes().contains(&(name.to_string(), me)) {
            assert!(Instant::now() < until, "{name} is not among the processes");
            std::thread::sleep(Duration::from_millis(10));
        }
        drop(c.stdin.take());
        c.wait().unwrap();
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
