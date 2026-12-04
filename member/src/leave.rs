// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Leaving the group (cbb leave, D-83): the device deletes its keys and
//! the group's files, keeps its settings, and may join a group again.

use std::path::Path;
use std::time::Duration;

use cbb_core::records::eval::DeviceState;
use cbb_core::records::{DeviceId, State};

use crate::error::{Error, Result};
use crate::{actions, identity, records, remotepaste};

/// The answer to a leave in no group.
pub const NOTHING_TO_LEAVE: &str =
    cbb_core::en!("this device is in no group, so there is nothing to leave; cbb pair joins one");

/// How long the group's root that leaves with others in the group waits
/// for the devices connected now to take their removals
/// (`Mesh::farewell`), when the caller names no other time.
pub const FAREWELL_WAIT: Duration = Duration::from_secs(10);

/// The rule of every leave (cbb leave with and without the service, and
/// the apps' engine): a device that is not the group's root leaves as it
/// is; the root leaves alone, or with `force` by removing every other
/// device first, a watch too. The devices that the leave of `me` removes
/// then; none when me is not the root.
pub fn others_of_root<'a>(state: &'a State, me: &DeviceId) -> Vec<&'a DeviceState> {
    if state.root_device != Some(*me) {
        return Vec::new();
    }
    state.devices.iter().filter(|d| d.id != *me).collect()
}

/// The answer to the root's leave without force while others are in the
/// group.
pub fn root_refusal(names: &[String]) -> String {
    cbb_core::en!(
        "this device is the group's root, and the group has other devices ({}): remove them first, or leave with -force, which removes them all",
        names.join(", ")
    )
}

/// The other devices' names that the leave of the device in dir removes
/// (`others_of_root`), from its own files while the service does not run;
/// none when they cannot be read, as a damaged group leaves as it is.
pub fn others_in(dir: &Path) -> Vec<String> {
    let exists = |f: &str| dir.join(f).exists();
    if !exists(crate::own::FILE_NAME) || !exists(crate::set::LOCAL_FILE) || !exists(crate::set::FILE_NAME) {
        return Vec::new();
    }
    let (Ok(own), Ok(local)) = (crate::own::Own::load(dir), crate::set::local_key(dir)) else {
        return Vec::new();
    };
    let Ok(Some(set)) = crate::set::load(dir, &local) else {
        return Vec::new();
    };
    let st = set.state();
    others_of_root(&st, &own.device()).iter().map(|d| d.name.clone()).collect()
}

/// What a device keeps of its group in the state directory, as Go's
/// groupFiles: its keys, the tunnel's (only in builds with it), the entry
/// points and the revocation list it took, the parts of copies, the logs
/// that name the group's devices, the mute, a group left before 0.6, the
/// group's faces toward its servers and the phones' push registrations,
/// and the records last, so that a leave cut short is seen as a group
/// still.
pub const GROUP_FILES: &[&str] = &[
    identity::FILE_NAME,
    // The secret for sealed commands of a group made before 0.6.
    "seal.json",
    "tunnel.json",
    crate::entries::FILE,
    crate::evidence::STATUS_FILE,
    crate::content::DIR,
    crate::networks::FILE,
    // The hub credentials and server keys of a group made before 0.6.
    "credentials.json",
    "server-keys.json",
    remotepaste::LOG_FILE,
    // Admins of this group may make it a hub; the next group asks again.
    crate::huballow::FILE,
    actions::LOG_FILE,
    crate::mute::FILE_NAME,
    // The log of the records signed in a group made before 0.6.
    "signed.json",
    crate::set::OLD_GROUP_DIR,
    crate::set::LOCAL_FILE,
    crate::offered::FILE_NAME,
    crate::own::FILE_NAME,
    crate::epochs::FILE_NAME,
    crate::sealed::FILE_NAME,
    crate::commands::FILE_NAME,
    crate::mesh::MARKS_FILE,
    crate::mesh::SIGNED_FILE,
    crate::mesh::PUSH_FILE,
    crate::mesh::PUSH_PREVIOUS_FILE,
    crate::faces::FILE,
    crate::faces::PERIOD_KEY_FILE,
    crate::faces::SECRET_FILE,
    crate::faces::FORWARDERS_FILE,
    crate::live::invite::GUEST_FILE,
    records::FILE_NAME,
    crate::set::FILE_NAME,
];

/// Whether dir holds a group, of 0.6 or from before it: its records or
/// the device's identity, as a leave cut short leaves them last. A file
/// this user cannot see counts as there.
pub fn in_group(dir: &Path) -> bool {
    [identity::FILE_NAME, records::FILE_NAME, crate::set::FILE_NAME]
        .iter()
        .any(|f| dir.join(f).try_exists().unwrap_or(true))
}

/// Deletes the group's files from dir and turns remote paste and the quick
/// actions off, since they were allowed to the admins of the group it
/// leaves; the rest of the settings stay.
pub fn leave_group(dir: &Path) -> Result<()> {
    let mut failed = Vec::new();
    for name in GROUP_FILES {
        let path = dir.join(name);
        let res = if path.is_dir() { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
        match res {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => failed.push(format!("{}: {e}", path.display())),
        }
    }
    if let Err(e) = remotepaste::save(dir, remotepaste::Settings::default()) {
        failed.push(format!("turning remote paste off: {}", e.for_log()));
    }
    match actions::load(dir) {
        Ok(mut s) if !s.on().is_empty() => {
            s.all_off();
            if let Err(e) = actions::save(dir, &s) {
                failed.push(format!("turning the quick actions off: {}", e.for_log()));
            }
        }
        Ok(_) => {}
        Err(e) => failed.push(format!("turning the quick actions off: {}", e.for_log())),
    }
    if failed.is_empty() { Ok(()) } else { Err(Error::msg(cbb_core::en!("leaving the group: {}", failed.join("; ")))) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deletes_the_group_and_keeps_the_settings() {
        let dir = std::env::temp_dir().join(format!("cbb-leave-{}", std::process::id()));
        std::fs::create_dir_all(dir.join(crate::set::OLD_GROUP_DIR)).unwrap();
        for name in GROUP_FILES.iter().filter(|n| **n != crate::set::OLD_GROUP_DIR) {
            std::fs::write(dir.join(name), b"{}").unwrap();
        }
        std::fs::write(dir.join("sync.json"), br#"{"off":true}"#).unwrap();
        remotepaste::save(&dir, remotepaste::Settings { on: true, enter: true, ..Default::default() }).unwrap();
        let mut set = actions::Settings::default();
        set.set(actions::Action { name: actions::RESTART.into(), on: true, ..Default::default() });
        actions::save(&dir, &set).unwrap();

        leave_group(&dir).unwrap();
        for name in GROUP_FILES {
            assert!(!dir.join(name).exists(), "{name} is left");
        }
        assert!(dir.join("sync.json").exists(), "sync off went");
        assert!(!remotepaste::load(&dir).unwrap().on, "remote paste stayed on");
        assert!(actions::load(&dir).unwrap().on().is_empty(), "an action stayed on");
        leave_group(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
