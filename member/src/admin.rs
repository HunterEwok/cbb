// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What a computer says about itself to its group, how long a quick action
//! may take, and whether it may hold the keys of the group's root or an
//! admin (docs/design.md, "Full members, admins and the operating
//! system").

use std::time::Duration;

use crate::error::{Error, Result};

/// The name of this system in a device record and a hello.
pub fn os_name() -> &'static str {
    match std::env::consts::OS {
        "macos" => "macos",
        "windows" => "windows",
        _ => "linux",
    }
}

/// What kind of computer this is, where it is not an ordinary one: "board"
/// for a small one such as a Raspberry Pi or a router.
pub(crate) fn form() -> &'static str {
    if std::path::Path::new("/proc/device-tree/model").exists() { "board" } else { "" }
}

/// The system's version, as a person names it; empty where nothing says.
pub(crate) fn os_version() -> String {
    os_release(&std::fs::read_to_string("/etc/os-release").unwrap_or_default())
}

/// The pretty name of os-release, or its name and version when that is too
/// long.
fn os_release(text: &str) -> String {
    let get = |key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(key).and_then(|v| v.strip_prefix('=')))
            .map(|v| v.trim_matches(|c| c == '"' || c == '\'').to_string())
            .unwrap_or_default()
    };
    let pretty = get("PRETTY_NAME");
    if !pretty.is_empty() && pretty.len() <= 32 {
        return pretty;
    }
    format!("{} {}", get("NAME"), get("VERSION_ID")).trim().to_string()
}

/// How long a quick action may take on its device, as Go's actionWait.
pub const ACTION_WAIT: Duration = Duration::from_secs(20);

/// The image sets CBB_CONTAINER (packaging/docker/Dockerfile). A container
/// keeps its keys in a file in its volume, which whoever copies the volume
/// has, so it holds no key that admits or removes devices: it is never the
/// group's root and takes no admin key, unless the user allowed it with
/// CBB_KEYS_IN_FILE=yes after reading why not, as Go's keysAllowed.
const CONTAINER_ENV: &str = "CBB_CONTAINER";
const KEYS_IN_FILE_ENV: &str = "CBB_KEYS_IN_FILE";

/// Why this device may not hold a key that admits devices (the group's
/// root's, an admin's, a recovery claim's): a rootless install never, a
/// container only with its user's consent.
pub(crate) fn keys_allowed() -> Result<()> {
    if crate::rootless::is() {
        return Err(Error::msg(cbb_core::en!(
            "this device is installed without root, so every program of its user can read its keys; such a device never holds the group's keys (D-79)"
        )));
    }
    let container = std::env::var_os(CONTAINER_ENV).is_some_and(|v| !v.is_empty());
    if container && std::env::var(KEYS_IN_FILE_ENV).as_deref() != Ok("yes") {
        return Err(Error::msg(cbb_core::en!(
            "this device runs in a container, whose keys are in a file in its volume, where anyone who copies the volume has them; the group's root and admins belong on the devices you hold, so make the group or the admin there. To allow it here anyway, set {}=yes in the container's environment",
            KEYS_IN_FILE_ENV
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_release_names() {
        assert_eq!(
            os_release(
                "NAME=\"Raspbian GNU/Linux\"\nVERSION_ID=\"13\"\nPRETTY_NAME=\"Raspbian GNU/Linux 13 (trixie)\"\n"
            ),
            "Raspbian GNU/Linux 13 (trixie)"
        );
        assert_eq!(
            os_release("NAME=SteamOS\nVERSION_ID=3.7\nPRETTY_NAME=\"SteamOS Holo with a very long pretty name\"\n"),
            "SteamOS 3.7"
        );
    }
}
