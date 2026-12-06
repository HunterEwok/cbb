// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What members say to one another beside the records: their
//! capabilities, the answer to a command as the service hands it on, what a
//! device says about itself, the hub's offer for a tunnel key and the size
//! of a blob's chunks.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::bytes::b64;

/// What a member can do (section 4, "Capabilities"), facts of its build:
/// dial other members, and be one of the group's hubs (a build outside a
/// sandbox). `admin` is what 0.6.3 and earlier said of a device that may
/// hold an admin key: read, needed nowhere and written no more (D-148). A
/// capability gives no right: only a record a root or an admin signed
/// does. Every capability name, sorted.
pub const CAPS: [&str; 3] = ["admin", "dials", "hub"];

/// The answer to a command (section 15): `done`, `refused` or `failed`, and
/// why for the last two.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
pub struct CommandResult {
    #[serde(default)]
    pub id: String,
    /// The receiver of the command, which names itself, so that a sender
    /// takes a result a member in between passed back only from it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub by: String,
    #[serde(default)]
    pub status: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reason: String,
    /// For a refusal, one of the words of `why`, from which the apps give
    /// their own advice; the reason stays for the log.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
    /// In the result of a hub command, the new hub's offer (section 11,
    /// "Moving the hub"), kept as it came, so a phone passes it back and
    /// its app reads it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tunnel: Option<Value>,
}

/// The most bytes of a result's reason (section 15).
pub const MAX_REASON: usize = 256;

/// The words for why a device refused a command (result field 7, section
/// 15), so that the sender's app gives its own advice in the person's
/// language; the reason (field 5) stays for the log. The ones a device's
/// own user can lift there (`LIFTED_HERE`) also reach that device's app,
/// which offers to lift them.
pub mod why {
    /// Remote paste is off on the device.
    pub const PASTE_OFF: &str = "paste_off";
    /// The device takes pastes without Enter or a line break only.
    pub const ENTER_OFF: &str = "enter_off";
    /// Only a text console is there, and its user did not allow consoles.
    pub const CONSOLE_OFF: &str = "console_off";
    /// A Mac pastes through its app, which is not open there or not
    /// allowed in Accessibility.
    pub const APP_CLOSED: &str = "app_closed";
    /// Nothing on the device can paste.
    pub const NO_TARGET: &str = "no_target";
    /// The session is locked, or no one is at the screen.
    pub const LOCKED: &str = "locked";
    /// The place to paste did not answer or is busy: try again.
    pub const BUSY: &str = "busy";
    /// Too many pastes or actions from one device: wait a little.
    pub const TOO_MANY: &str = "too_many";
    /// The group's records stop secrets until its root decides.
    pub const SECRETS_STOPPED: &str = "secrets_stopped";
    /// The copy of images or files to paste did not arrive there.
    pub const COPY_MISSING: &str = "copy_missing";
    /// The quick action is off on the device.
    pub const ACTION_OFF: &str = "action_off";
    /// The device has no such quick action.
    pub const ACTION_MISSING: &str = "action_missing";
    /// The device runs the action only for other kinds of devices.
    pub const ACTION_NOT_FOR_YOU: &str = "action_not_for_you";
    /// The device runs the action only for admins whose keys are in
    /// hardware.
    pub const ACTION_KEY_IN_FILE: &str = "action_key_in_file";
    /// Sync away from home is off on the device, and its user has not let
    /// admins make it a hub.
    pub const HUB_OFF: &str = "hub_off";
    /// The group's records do not make the device a hub yet.
    pub const NOT_A_HUB: &str = "not_a_hub";
    /// The device has no such command.
    pub const NO_COMMAND: &str = "no_command";
    /// Every word, which a result's field 7 carries as it is; a receiver
    /// takes another as none.
    pub const ALL: [&str; 17] = [
        PASTE_OFF,
        ENTER_OFF,
        CONSOLE_OFF,
        APP_CLOSED,
        NO_TARGET,
        LOCKED,
        BUSY,
        TOO_MANY,
        SECRETS_STOPPED,
        COPY_MISSING,
        ACTION_OFF,
        ACTION_MISSING,
        ACTION_NOT_FOR_YOU,
        ACTION_KEY_IN_FILE,
        HUB_OFF,
        NOT_A_HUB,
        NO_COMMAND,
    ];
    /// The words the device's own user can lift there, which its app
    /// offers to lift when it refused.
    pub const LIFTED_HERE: [&str; 7] =
        [PASTE_OFF, ENTER_OFF, CONSOLE_OFF, APP_CLOSED, HUB_OFF, ACTION_OFF, ACTION_KEY_IN_FILE];

    /// The message catalogue's English for a word (docs/reference/errors.md,
    /// "Refused commands"): what happened and what to do, as the sender's
    /// app and `cbb` say it; the apps translate it by the word. None for a
    /// word that is not one of ALL.
    pub fn advice(word: &str) -> Option<&'static str> {
        Some(match word {
            PASTE_OFF => {
                "Remote paste is off on that device. Turn it on there: Settings, Advanced, Paste from other devices."
            }
            ENTER_OFF => {
                "That device does not take Enter or line breaks. Send one line, or allow Enter there: Settings, Advanced, Paste from other devices."
            }
            CONSOLE_OFF => "Only a text console is open on that device, and pasting into consoles is off there.",
            APP_CLOSED => {
                "Open the CBB app on that computer. On a Mac, also allow it in System Settings, Privacy & Security, Accessibility."
            }
            NO_TARGET => "Nothing on that device can paste now: no one is signed in, or CBB does not run there.",
            LOCKED => "That device is locked, or no one is at it. Unlock it and try again.",
            BUSY => "That device did not answer in time. Try again.",
            TOO_MANY => "Too many at once. Wait a moment and try again.",
            SECRETS_STOPPED => "Secrets are paused in the group until the main device decides.",
            COPY_MISSING => "The images or files did not reach that device. Try again.",
            ACTION_OFF => {
                "This quick action is off on that device. Its user turns it on there with sudo cbb action enable."
            }
            ACTION_MISSING => "That device has no such quick action.",
            ACTION_NOT_FOR_YOU => "That device runs this quick action only for other devices.",
            ACTION_KEY_IN_FILE => "That device runs this quick action only for devices whose keys are in hardware.",
            HUB_OFF => {
                "That computer cannot be made a hub yet. On it, turn on Away from home, or allow it: Settings, Advanced, Can be made a hub."
            }
            NOT_A_HUB => "The main device must make that computer a hub first.",
            NO_COMMAND => "That device does not have this command.",
            _ => return None,
        })
    }
}

#[cfg(test)]
mod why_tests {
    #[test]
    fn every_word_has_advice_and_fits_the_field() {
        for w in super::why::ALL {
            assert!(super::why::advice(w).is_some(), "{w}");
            assert!(w.len() <= 32 && w.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'), "{w}");
        }
        for w in super::why::LIFTED_HERE {
            assert!(super::why::ALL.contains(&w), "{w}");
        }
        assert_eq!(super::why::advice("later_word"), None);
    }
}

/// Makes a result's reason one the message carries (section 15): a control
/// character (escape included) becomes a space, and it is cut to MAX_REASON
/// bytes at a character boundary. The member that answers cleans it before
/// it writes the result; the message drops a reason that is not clean.
pub fn clean_reason(s: &str) -> String {
    let mut out: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    if out.len() > MAX_REASON {
        let end = (0..=MAX_REASON).rev().find(|&i| out.is_char_boundary(i)).unwrap_or(0);
        out.truncate(end);
    }
    out
}

/// The largest frame between members.
pub const MAX_FRAME: usize = 7 << 20;

/// The most data a chunk of a blob carries.
pub const MAX_CHUNK_DATA: usize = 256 << 10;
/// A chunk frame's size with its padding at most, its length word apart.
pub const MAX_CHUNK_FRAME: usize = 278_528;

/// What a hello says about the sender's device (section 4, "Device"): its
/// form, its system's version, its own version and its network card's MAC
/// address. Shown, never trusted; any field may be empty.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
pub struct DeviceInfo {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub form: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub os_version: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub version: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mac: String,
    /// The release archive this device updates from with cbb update
    /// (cbb-linux-arm64.tar.gz), for its group's hub to fetch (section 16).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub archive: String,
}

/// Whether name is a release archive's, as packaging/archive.sh makes
/// them: cbb and two or three dash-separated words of up to 16 lowercase
/// letters and digits, then .tar.gz or .zip.
pub fn archive_name_valid(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".tar.gz").or_else(|| name.strip_suffix(".zip")) else { return false };
    let Some(rest) = stem.strip_prefix("cbb-") else { return false };
    let words: Vec<&str> = rest.split('-').collect();
    (2..=3).contains(&words.len())
        && words
            .iter()
            .all(|w| (1..=16).contains(&w.len()) && w.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}

/// The forms a device may name, for its icon.
pub const FORMS: [&str; 12] =
    ["laptop", "desktop", "phone", "tablet", "tv", "board", "server", "router", "console", "watch", "retro", "other"];

impl DeviceInfo {
    /// The same without its invalid fields: an unknown form, a version
    /// longer than 32 bytes or with control characters, a MAC address other
    /// than six lowercase hex bytes with colons.
    pub fn cleaned(&self) -> DeviceInfo {
        let short =
            |s: &str| if s.len() <= 32 && !s.chars().any(char::is_control) { s.to_string() } else { String::new() };
        let mac_ok = self.mac.len() == 17
            && self.mac.split(':').count() == 6
            && self
                .mac
                .split(':')
                .all(|p| p.len() == 2 && p.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
        DeviceInfo {
            form: if FORMS.contains(&self.form.as_str()) { self.form.clone() } else { String::new() },
            os_version: short(&self.os_version),
            version: short(&self.version),
            mac: if mac_ok { self.mac.clone() } else { String::new() },
            archive: if archive_name_valid(&self.archive) { self.archive.clone() } else { String::new() },
        }
    }

    /// Whether it says nothing.
    pub fn is_empty(&self) -> bool {
        *self == DeviceInfo::default()
    }
}

/// The group's hub's offer for a member's tunnel key (section 11).
#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
pub struct TunnelOffer {
    #[serde(with = "b64")]
    pub hub_key: Vec<u8>,
    #[serde(with = "b64")]
    pub psk: Vec<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub endpoints: Vec<String>,
    /// AmneziaWG's settings, when the hub's tunnel is obfuscated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub obfuscation: Option<Value>,
    /// The way to the hub's forwarder over VLESS, then the only way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vless: Option<Value>,
    /// In an offer a hub passes on, the hub it is for: another of the
    /// group's hubs, or the new hub when the sender hands the hub over
    /// (section 11, "Several hubs" and "Moving the hub").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hub: Option<String>,
    /// In an offer passed on, that the sender is no hub any more.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub moved: bool,
    /// The key the hub serves with in the next period, which the member
    /// tries after `hub_key` (section 11, "The hub's key"); empty for none.
    #[serde(with = "b64", default, skip_serializing_if = "Vec::is_empty")]
    pub next_key: Vec<u8>,
    /// The AmneziaWG settings the hub serves with together with `next_key`
    /// (section 11, "The hub's key"); absent for the same as `obfuscation`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_obfuscation: Option<Value>,
    /// The way to the hub's forwarder over VLESS with `next_key`: a new
    /// user ID and the path made for it; absent for the same as `vless`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_vless: Option<Value>,
}

impl core::fmt::Debug for TunnelOffer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("TunnelOffer")
            .field("hub_key", &self.hub_key)
            .field("psk", &crate::secret::Redacted(self.psk.len()))
            .field("endpoints", &self.endpoints)
            .field("obfuscation", &self.obfuscation.as_ref().map(|_| "<hidden>"))
            .field("vless", &self.vless.as_ref().map(|_| "<hidden>"))
            .field("hub", &self.hub)
            .field("moved", &self.moved)
            .field("next_key", &self.next_key)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::{CommandResult, DeviceInfo, MAX_REASON, archive_name_valid, clean_reason};

    /// A result's reason keeps its text, loses its control characters and
    /// is cut whole characters at a time.
    #[test]
    fn reasons_are_cleaned() {
        for (input, want) in [
            ("the screen is locked", "the screen is locked"),
            ("", ""),
            ("a\x1b[2Jb\x1b]52;c;ZXZpbA==\x07c", "a [2Jb ]52;c;ZXZpbA== c"),
            ("a\nb\tc\r", "a b c "),
            ("a\u{9b}b", "a b"),
            ("écran verrouillé", "écran verrouillé"),
        ] {
            assert_eq!(clean_reason(input), want, "{input:?}");
        }
        assert_eq!(clean_reason(&"a".repeat(1000)).len(), MAX_REASON);
        let cut = clean_reason(&format!("{}é", "a".repeat(MAX_REASON - 1)));
        assert_eq!(cut, "a".repeat(MAX_REASON - 1));
        assert!(clean_reason(&"é".repeat(MAX_REASON)).len() <= MAX_REASON);
    }

    /// A hello's archive is kept only when it is named as
    /// packaging/archive.sh names them, as Go's archivePattern.
    #[test]
    fn archive_names() {
        for ok in ["cbb-linux-arm64.tar.gz", "cbb-windows-amd64.zip", "cbb-linux-mipsle.tar.gz"] {
            assert!(archive_name_valid(ok), "{ok}");
        }
        for bad in [
            "",
            "cbb.tar.gz",
            "cbb-linux.tar.gz",
            "cbb-a-b-c-d.tar.gz",
            "cbb-Linux-arm64.zip",
            "cbb-linux-arm64.tgz",
            "../cbb-linux-arm64.zip",
        ] {
            assert!(!archive_name_valid(bad), "{bad}");
        }
        let d = DeviceInfo { archive: "cbb-linux-arm64.tar.gz/..".into(), ..Default::default() };
        assert!(d.cleaned().archive.is_empty());
    }

    /// A hub command's result keeps the new hub's offer, so a phone that
    /// passes it back, and its app, read it (section 11, "Moving the hub").
    #[test]
    fn a_result_keeps_its_tunnel() {
        let r: CommandResult = serde_json::from_str(r#"{"id":"c","status":"done","tunnel":{"hub_key":"x"}}"#).unwrap();
        assert_eq!(r.tunnel.as_ref().and_then(|t| t["hub_key"].as_str()), Some("x"));
        let again = serde_json::to_value(&r).unwrap();
        assert_eq!(again["tunnel"]["hub_key"], "x");
        assert!(serde_json::to_value(CommandResult::default()).unwrap().get("tunnel").is_none());
    }
}
