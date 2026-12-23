// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The group of CBB 0.6 in a device's folder. A group on the bus is made
//! anew, so the first start erases what the group of 0.6, or one before it,
//! left there, and reads none of it. The settings of the device stay.

use std::fs;
use std::io::{ErrorKind, Result};
use std::path::Path;

/// Either marks a folder with a group. They go last, so that an erasing cut
/// short goes on at the next start.
const MARKS: [&str; 2] = ["identity.json", "group.cbor"];

/// What else the group keeps.
const FILES: [&str; 34] = [
    "local.json",
    "seal.json",
    "keys.json",
    "tunnel.json",
    "server-secret",
    "period-key",
    "server-credentials.cbor",
    "credentials.json",
    "server-keys.json",
    "admin-offer",
    "offered.json",
    "invite-guest",
    "statements.json",
    "epochs.json",
    "push.cbor",
    "push-previous.cbor",
    "content",
    "tmp",
    "before-0.6",
    "records.json",
    "signed.json",
    "signed-records.json",
    "commands.cbor",
    "marks.cbor",
    "mute.json",
    "limits",
    "entries.json",
    "networks.json",
    "attest-status.json",
    "hub-allow",
    "hub-forwarders.json",
    "pastes.json",
    "actions-log.json",
    "arrangement.json",
];

/// Erases the group of 0.6 from `dir`, unread. It says whether there was
/// one; an error leaves the rest for the next start.
pub fn group_of_0_6(dir: &Path) -> Result<bool> {
    if MARKS.iter().all(|m| fs::symlink_metadata(dir.join(m)).is_err()) {
        return Ok(false);
    }
    let mut first = Ok(());
    for name in FILES {
        first = first.and(erase(&dir.join(name)));
    }
    // A write cut short leaves its file under a name of its own.
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_name().to_str().is_some_and(cut_short) {
            first = first.and(erase(&entry.path()));
        }
    }
    first?;
    for mark in MARKS {
        erase(&dir.join(mark))?;
    }
    Ok(true)
}

fn erase(path: &Path) -> Result<()> {
    let gone = match fs::symlink_metadata(path) {
        Ok(m) if m.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(e) => Err(e),
    };
    match gone {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Whether `name` is `.NAME.<16 hex digits>.tmp` for a file of the group.
fn cut_short(name: &str) -> bool {
    let parts = name.strip_prefix('.').and_then(|n| n.strip_suffix(".tmp")).and_then(|n| n.rsplit_once('.'));
    parts.is_some_and(|(file, random)| {
        random.len() == 16
            && random.bytes().all(|b| b.is_ascii_hexdigit())
            && (MARKS.contains(&file) || FILES.contains(&file))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("cbb-engine-erase-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn left(d: &Path) -> Vec<String> {
        let mut names: Vec<String> =
            fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }

    #[test]
    fn the_group_goes_and_the_settings_stay() {
        let d = dir("all");
        for name in FILES {
            if matches!(name, "content" | "tmp" | "before-0.6") {
                fs::create_dir_all(d.join(name)).unwrap();
                fs::write(d.join(name).join("part"), b"x").unwrap();
            } else {
                // No reader of the file would take this.
                fs::write(d.join(name), b"\xff").unwrap();
            }
        }
        fs::write(d.join("group.cbor"), b"\xff").unwrap();
        for name in ["bug.json", "panic.json", "sync.json", "paste-receive", ".bug.json.0123456789abcdef.tmp"] {
            fs::write(d.join(name), b"kept").unwrap();
        }
        fs::write(d.join(".local.json.0123456789abcdef.tmp"), b"a key").unwrap();
        assert!(group_of_0_6(&d).unwrap());
        assert_eq!(
            left(&d),
            [".bug.json.0123456789abcdef.tmp", "bug.json", "panic.json", "paste-receive", "sync.json"]
        );
        assert!(!group_of_0_6(&d).unwrap());
        // A group from before it had no set.
        fs::write(d.join("identity.json"), b"\xff").unwrap();
        fs::write(d.join("records.json"), b"\xff").unwrap();
        assert!(group_of_0_6(&d).unwrap());
        assert_eq!(left(&d).len(), 5);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_folder_without_that_group_stays_as_it_is() {
        let d = dir("none");
        fs::write(d.join("arrangement.json"), b"{}").unwrap();
        assert!(!group_of_0_6(&d).unwrap());
        assert_eq!(left(&d), ["arrangement.json"]);
        assert!(!group_of_0_6(&d.join("missing")).unwrap());
        fs::remove_dir_all(&d).unwrap();
    }
}
