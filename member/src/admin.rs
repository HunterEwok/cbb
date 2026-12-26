// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What a computer says about itself to its group, how long a quick action
//! may take, and whether it may hold the keys of the group's owner or of an
//! admin (docs/design.md, "Full members, admins and the operating
//! system").

use std::ffi::OsStr;
use std::path::Path;
use std::time::Duration;

use cbb_core::bus::member::About;
use cbb_core::bus::message::Mac;

use crate::error::{Error, Result};

/// The name of this system in a device record and a hello.
pub fn os_name() -> &'static str {
    match std::env::consts::OS {
        "macos" => "macos",
        "windows" => "windows",
        _ => "linux",
    }
}

/// What kind of computer this is: "board" for a small one such as a Raspberry
/// Pi or a router; else what the apps draw for its system.
pub(crate) fn form() -> &'static str {
    match os_name() {
        "macos" => "laptop",
        "linux" if Path::new("/proc/device-tree/model").exists() => "board",
        _ => "desktop",
    }
}

/// What this computer says of itself to its group.
pub(crate) fn about() -> About {
    About {
        version: crate::service::VERSION.into(),
        form: form().into(),
        os: os_name().into(),
        os_version: os_version(),
        mac: if cfg!(target_os = "linux") { mac(Path::new("/sys/class/net")) } else { None },
        // The start of the group knows where its key is.
        ..Default::default()
    }
}

/// The hardware address of the first network card that is up, by its name,
/// of those Linux lists in `cards`: wired or wireless, no bridge, container
/// or tunnel.
fn mac(cards: &Path) -> Option<Mac> {
    let mut names: Vec<_> = std::fs::read_dir(cards).ok()?.filter_map(|e| Some(e.ok()?.file_name())).collect();
    names.sort();
    let read = |name: &OsStr, file: &str| std::fs::read_to_string(cards.join(name).join(file)).unwrap_or_default();
    let card = names.iter().find(|n| {
        let name = n.to_string_lossy();
        ["eth", "en", "wl"].iter().any(|p| name.starts_with(p)) && read(n, "operstate").trim() == "up"
    })?;
    let address = read(card, "address");
    let bytes: Option<Vec<u8>> = address.trim().split(':').map(|b| u8::from_str_radix(b, 16).ok()).collect();
    bytes?.try_into().ok()
}

/// The system's version, as a person names it; empty where nothing says.
#[cfg(not(any(target_os = "macos", windows)))]
pub(crate) fn os_version() -> String {
    os_release(&std::fs::read_to_string("/etc/os-release").unwrap_or_default())
}

/// The version of macOS, "26.1".
#[cfg(target_os = "macos")]
pub(crate) fn os_version() -> String {
    let file = "/System/Library/CoreServices/SystemVersion.plist";
    macos_version(&std::fs::read_to_string(file).unwrap_or_default())
}

/// The version of Windows, "11" or "Server 2025".
#[cfg(windows)]
pub(crate) fn os_version() -> String {
    let says = |name| crate::sys::windows_says(name).unwrap_or_default();
    windows_version(&says("InstallationType"), &says("ProductName"), &says("CurrentBuildNumber"))
}

#[cfg(any(target_os = "macos", test))]
fn macos_version(plist: &str) -> String {
    let after = |text: &'static str| move |s: &str| s.split_once(text).map(|(_, rest)| rest.to_string());
    let value = after("<key>ProductVersion</key>")(plist).and_then(|s| after("<string>")(&s));
    value.and_then(|s| Some(s.split_once("</string>")?.0.trim().to_string())).unwrap_or_default()
}

/// Windows 11 still names itself Windows 10 in `product`: its build number tells.
#[cfg(any(windows, test))]
fn windows_version(kind: &str, product: &str, build: &str) -> String {
    if kind.starts_with("Server") {
        let name: Vec<&str> = product.split(' ').skip_while(|w| *w != "Server").take(2).collect();
        return name.join(" ");
    }
    match build.parse::<u32>() {
        Ok(22_000..) => "11".into(),
        Ok(10_240..) => "10".into(),
        _ => String::new(),
    }
}

/// The pretty name of os-release, or its name and version when that is too
/// long.
#[cfg(any(not(any(target_os = "macos", windows)), test))]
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
/// main device and takes no admin key, unless the user allowed it with
/// CBB_KEYS_IN_FILE=yes after reading why not, as Go's keysAllowed.
const CONTAINER_ENV: &str = "CBB_CONTAINER";
const KEYS_IN_FILE_ENV: &str = "CBB_KEYS_IN_FILE";

fn container() -> bool {
    in_container(std::env::var_os(CONTAINER_ENV).as_deref())
}

fn in_container(name: Option<&OsStr>) -> bool {
    name.is_some_and(|v| !v.is_empty())
}

/// Whether the owner of a container allowed the group's keys in a file of its
/// volume.
pub(crate) fn keys_in_file() -> bool {
    allowed(std::env::var_os(CONTAINER_ENV).as_deref(), std::env::var_os(KEYS_IN_FILE_ENV).as_deref())
}

/// The consent holds only in a container: anywhere else a person is there to
/// be asked, and a variable left in the environment is not their word.
fn allowed(container: Option<&OsStr>, consent: Option<&OsStr>) -> bool {
    in_container(container) && consent == Some(OsStr::new("yes"))
}

/// Why this device may not hold a key that admits devices (the group
/// owner's, an admin's): a rootless install never, a
/// container only with its user's consent.
pub(crate) fn keys_allowed() -> Result<()> {
    if crate::rootless::is() {
        return Err(Error::msg(cbb_core::en!(
            "this device is installed without root, so every program of its user can read its keys; such a device never holds the group's keys"
        )));
    }
    if container() && !keys_in_file() {
        return Err(Error::msg(cbb_core::en!(
            "this device runs in a container, whose keys are in a file in its volume, where anyone who copies the volume has them; the group's main device and admins belong on the devices you hold, so make the group or the admin there. To allow it here anyway, set {}=yes in the container's environment",
            KEYS_IN_FILE_ENV
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_in_a_file_are_allowed_ahead_only_in_a_container() {
        let allowed = |container: Option<&str>, consent: Option<&str>| {
            super::allowed(container.map(OsStr::new), consent.map(OsStr::new))
        };
        assert!(allowed(Some("docker"), Some("yes")));
        for container in [None, Some("")] {
            assert!(!allowed(container, Some("yes")), "no container: the person is asked");
        }
        for consent in [None, Some(""), Some("no"), Some("YES"), Some("1")] {
            assert!(!allowed(Some("docker"), consent), "{consent:?}");
        }
    }

    /// A folder like /sys/class/net, with these cards: name, state, address.
    fn cards(test: &str, cards: &[(&str, &str, &str)]) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("cbb-cards-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (name, state, address) in cards {
            let card = dir.join(name);
            std::fs::create_dir(&card).unwrap();
            std::fs::write(card.join("operstate"), format!("{state}\n")).unwrap();
            std::fs::write(card.join("address"), format!("{address}\n")).unwrap();
        }
        dir
    }

    #[test]
    fn the_first_real_card_that_is_up_gives_the_address() {
        let found = |test, list: &[_]| {
            let dir = cards(test, list);
            let m = mac(&dir);
            std::fs::remove_dir_all(dir).unwrap();
            m
        };
        let docker = ("docker0", "up", "02:42:00:00:00:01");
        let down = ("eth0", "down", "02:00:00:00:00:01");
        let wireless = ("wlan0", "up", "02:00:00:00:0A:ff");
        let list = [docker, down, wireless, ("wlan1", "up", "02:00:00:00:00:03")];
        assert_eq!(found("up", &list), Some([2, 0, 0, 0, 0x0A, 0xFF]));
        assert_eq!(found("none", &[docker, down]), None);
        for (test, odd) in [("long", "02:00:00:00:00:01:02"), ("empty", ""), ("words", "02:00:00:00:00:zz")] {
            assert_eq!(found(test, &[("eth0", "up", odd)]), None, "{odd}");
        }
        assert_eq!(mac(Path::new("/nonexistent/net")), None);
    }

    #[test]
    fn a_computer_says_what_the_group_takes() {
        use cbb_core::bus::message::{os_ok, os_version_ok};
        let a = about();
        assert!(os_ok(&a.os), "{a:?}");
        assert!(a.os_version.is_empty() && cfg!(target_os = "linux") || os_version_ok(&a.os_version), "{a:?}");
        assert!(cfg!(target_os = "linux") || a.mac.is_none(), "{a:?}");
    }

    #[test]
    fn the_version_of_macos_is_found() {
        let plist = "<plist><dict>\n<key>ProductName</key>\n<string>macOS</string>\n\
            <key>ProductVersion</key>\n\t<string>26.1</string>\n</dict></plist>";
        assert_eq!(macos_version(plist), "26.1");
        for odd in ["", "<key>ProductVersion</key>", "<key>ProductVersion</key><string>26.1"] {
            assert_eq!(macos_version(odd), "", "{odd}");
        }
    }

    #[test]
    fn the_version_of_windows_is_the_one_a_person_knows() {
        for (kind, product, build, version) in [
            ("Client", "Windows 10 Pro", "26100", "11"),
            ("Client", "Windows 10 Home", "19045", "10"),
            ("Server", "Windows Server 2025 Datacenter Azure Edition", "26100", "Server 2025"),
            ("Server Core", "Windows Server 2022 Standard", "20348", "Server 2022"),
            ("", "", "", ""),
        ] {
            assert_eq!(windows_version(kind, product, build), version, "{product} {build}");
        }
    }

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
