// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The local control socket (docs/protocol.md, section 8): a JSON header on
//! one line, then exactly len bytes of payload. cbb serves the
//! operations a member without CA keys has: copy, paste, status, devices
//! and watch, so the Go command line and connectors can talk to it too.

use std::io::{BufRead, BufReader, Read, Write};

use serde::{Deserialize, Serialize};

use crate::error::{Context, Error, Result};

const MAX_HEADER: usize = 64 << 10;
const MAX_PAYLOAD: usize = (1 << 20) + 64;

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Header {
    #[serde(default)]
    pub op: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub via: String,
    /// In process: the version of the state that the asker has.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub seq: u64,
    #[serde(default, skip_serializing_if = "is_zero_i")]
    pub ttl_ms: i64,
    #[serde(default, skip_serializing_if = "is_zero_us")]
    pub len: usize,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub error: String,
    /// The causes behind error, for debug mode; Go clients ignore it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub details: String,
    /// With error: the word of the catalogue a device refused a command
    /// with (`cbb_core::refusal`), for which cbb and the tray app say
    /// what to turn on there.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub done: bool,
    /// cbb global on: the user agreed to what the warning says; cbb new:
    /// the user agreed to the group's keys in a file.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub consent: bool,
    /// An admin request on the control socket: what confirms that the user
    /// at the screen asked for it (confirm.rs): on a Mac the external form
    /// of the caller's authorization, on Windows a Windows Hello signature.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub auth: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// mode: the device whose mode an admin sets; this device if empty.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub device: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Status>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub devices: Vec<Device>,
    /// view and arrange (docs/apps.md, "What the member shows"): the
    /// tiles to draw in the answer, and the user's change in an arrange.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrange: Option<serde_json::Value>,
    /// Remote paste (docs/protocol.md, section 8): in an inject, paste or
    /// type, and Enter after the text; in paste-receive, the switches.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub method: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub enter: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub console: bool,
    /// In paste-receive on and in an inject: a target may paste where
    /// nothing tells whether the session is locked.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_lock_check: bool,
    /// In a watch request, the paste target the watcher offers: desktop,
    /// tmux or console.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub inject: String,
    /// In a watch request: the watcher holds no clipboard and only pastes.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub paste_only: bool,
    /// In a watch request: the watcher's clipboard takes and gives images,
    /// files and formatted text, each fetched with paste-media.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub images: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub files: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub html: bool,
    /// In an injected answer: error is a refusal, not a failure.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub refused: bool,
    /// The underlying error of a failed inject, as Go's watchers send it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub detail: String,
    /// In action-set, the quick action to set: on or off, and for whom.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<Action>,
    /// In actions-off, every device of the group; only an admin does it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub all: bool,
    /// In mute, how long, 0 for until unmute.
    #[serde(default, skip_serializing_if = "is_zero_i")]
    pub for_ms: i64,
    /// In config, the value of the setting name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub value: String,
    /// In copy-media and paste-media, the next part of the copy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<Part>,
    /// In sync: on or off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
    /// The answer to sync and muted: where sync and the mute stand.
    #[serde(flatten, default, skip_serializing_if = "Option::is_none")]
    pub standing: Option<Standing>,
    /// In rename, the device's new name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub new_name: String,
    /// In remote code: the code a TV shows. In recovery_key, and in the answers
    /// to new and recover: which group is being made or taken over. In process,
    /// and in the answers to pair and join: which process it is.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub code: String,
    /// In invite: how many seconds the invitation is valid.
    #[serde(default, skip_serializing_if = "is_zero_i")]
    pub expires: i64,
    /// In remote add: the TV's address.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub address: String,
    /// In away server: the link to the server that the group gets, whose path
    /// is a secret; none for the server of the project.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub link: String,
    /// In leave, on the main device: close the group for every device. Its
    /// answer has it when the group is closed and this device still in it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub close: bool,
    /// In leave, on the main device whose system lost the keys of the group
    /// owner: leave although the group goes on without it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub without_closing: bool,
    /// In new and recover: the owner key is sealed, and not in the security chip.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sealed: bool,
    /// In recovery_key leave: the devices that do not stay in the group, and in
    /// remove the ones beside `device`: names or device IDs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub leave: Vec<String>,
    /// In an inject to a desktop session, the grant its desktop connector
    /// hands the uinput helper, which asks with keys whether it may press
    /// the paste's keys.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub keys: String,
    /// In keyboard on: the keyboard's settings, as Go's control.Keyboard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyboard: Option<serde_json::Value>,
    /// In a watch: the watcher runs the quick actions in its user's
    /// session (CBB's agent), which the service hands it with act.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub act: bool,
    /// In send_media: the program hears how far the files are while it waits; in
    /// the answers before the last one, how far.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved: Option<Moved>,
    /// In an act: the program and arguments of the user's own action;
    /// empty for a preset.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub command: Vec<String>,
}

impl core::fmt::Debug for Header {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Header")
            .field("op", &self.op)
            .field("kind", &self.kind)
            .field("via", &self.via)
            .field("seq", &self.seq)
            .field("ttl_ms", &self.ttl_ms)
            .field("len", &self.len)
            .field("error", &self.error)
            .field("details", &self.details)
            .field("done", &self.done)
            .field("consent", &self.consent)
            .field("name", &self.name)
            .field("device", &self.device)
            .field("status", &self.status)
            .field("devices", &self.devices)
            .field("view", &self.view)
            .field("arrange", &self.arrange)
            .field("method", &self.method)
            .field("enter", &self.enter)
            .field("console", &self.console)
            .field("no_lock_check", &self.no_lock_check)
            .field("inject", &self.inject)
            .field("paste_only", &self.paste_only)
            .field("images", &self.images)
            .field("files", &self.files)
            .field("html", &self.html)
            .field("refused", &self.refused)
            .field("detail", &self.detail)
            .field("actions", &self.actions)
            .field("all", &self.all)
            .field("for_ms", &self.for_ms)
            .field("value", &self.value)
            .field("part", &self.part)
            .field("on", &self.on)
            .field("standing", &self.standing)
            .field("new_name", &self.new_name)
            .field("code", &cbb_core::secret::Redacted(self.code.len()))
            .field("link", &cbb_core::secret::Redacted(self.link.len()))
            .field("leave", &self.leave)
            .field("expires", &self.expires)
            .field("address", &self.address)
            .field("close", &self.close)
            .field("without_closing", &self.without_closing)
            .field("sealed", &self.sealed)
            .field("keys", &self.keys)
            .field("keyboard", &self.keyboard)
            .field("act", &self.act)
            .field("moved", &self.moved)
            .field("command", &self.command)
            .finish()
    }
}

/// How many bytes of the files that go to another device are there.
#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moved {
    pub done: u64,
    pub total: u64,
}

/// Where this device's sync stands (docs/design.md, "Sync on and off"): the
/// answer to sync and muted.
#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Standing {
    /// Sync is off here for sync_off_ms more, 0 for until it is turned on.
    pub sync_off: bool,
    pub sync_off_ms: i64,
    /// This device is muted for muted_ms more, 0 for until it is unmuted.
    pub muted: bool,
    pub muted_ms: i64,
}

/// An error of the engine as the cause of a request's: it keeps the code,
/// which the app API's answers and `why` carry.
#[derive(Debug)]
pub struct EngineError(pub cbb_api::v1::Error);

impl core::fmt::Display for EngineError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let e = &self.0;
        if e.details.is_empty() { f.write_str(&e.code) } else { write!(f, "{}: {}", e.code, e.details) }
    }
}

impl core::error::Error for EngineError {}

/// Where a process that joins a device stands: the payload of the answers to
/// pair, join and process.
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Process {
    pub version: u64,
    /// show (a code), connecting, confirm (the person decides), asked (the
    /// person at the main device does), fingerprint (the same, for a device with
    /// an invitation), failed (another try may do), done or
    /// closed. On an admin that adds a device also code (the person gives the
    /// code of the new one), waits (the main device is out of reach), looks (the
    /// main device looks for the new one) and asks (its person decides).
    pub state: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub qr: String,
    /// The text of an invitation, all of it secret.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub invite: String,
    /// The fingerprint of the new device's key, which both devices show when it
    /// came with an invitation.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub fingerprint: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub digits: String,
    /// When the code is over, in ms since 1970.
    #[serde(skip_serializing_if = "is_zero")]
    pub expires_ms: u64,
    /// The other device's name.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// On an admin that adds a device, the name of the main one, which decides.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub main: String,
    /// With the question whether to let a device in, the admin that brought its
    /// code; empty when the person has it from the device itself.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub by: String,
    /// After a yes the next devices of that admin come in without a question.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub then_alone: bool,
    /// What a new device says it is, with the question whether to let it in:
    /// computer, phone, watch or board; empty when it does not say.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub kind: String,
    /// Where that device says its key is, as a device's `store`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub store: String,
    /// Why the digits are of no use, or what failed.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub error: String,
    /// The code of that error, by which a window says it in its own words.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub reason: String,
    /// The interfaces on networks that are none of the group's: a new device
    /// there cannot use the code (cbb network changes that).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub strange: Vec<String>,
}

/// The devices of a group that this computer can take over: the payload of the
/// answers to recovery_key while the person looks at them.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[serde(default)]
pub struct Moving {
    /// Which list it is: the person's yes names it.
    pub version: u64,
    pub devices: Vec<MovingDevice>,
    /// When the main device made this copy of the group, in ms since 1970; 0
    /// when nobody knows.
    #[serde(skip_serializing_if = "is_zero")]
    pub made_ms: u64,
    /// Who had the copy.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub from: String,
    /// This computer knows of a later state of the group than the copy has.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub older: bool,
    /// No other device said what it has, so there may be a newer copy.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub alone: bool,
    /// The person gave the recovery key of a move to a device that is lost now.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub again: bool,
}

/// A device in [`Moving`].
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[serde(default)]
pub struct MovingDevice {
    /// Its ID in hex; empty for this computer when it comes in new.
    pub id: String,
    pub name: String,
    /// It does not stay.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub out: bool,
    /// It is the main device in this copy of the group.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub main: bool,
}

/// A part of a copy of images or files on the socket, as Go's
/// control.Part: clipboard data of a type, or a file or folder at a path.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
pub struct Part {
    #[serde(rename = "type", default, skip_serializing_if = "String::is_empty")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub path: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dir: bool,
    #[serde(default, skip_serializing_if = "is_zero_i")]
    pub size: i64,
}

/// Images and files in the status: this device's largest copy on the local network and
/// over the internet, as Go's control.Media.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
pub struct Media {
    pub max_copy: i64,
    pub max_copy_away: i64,
    /// Why the last copy's images or files were not fetched, as Go's.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub failed: String,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}
fn is_zero_i(n: &i64) -> bool {
    *n == 0
}
fn is_zero_us(n: &usize) -> bool {
    *n == 0
}

/// The way over the internet on this device.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[serde(default)]
pub struct Away {
    pub on: bool,
    /// The server of the group, as host and port.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub address: String,
    /// It is the one of the project.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub project: bool,
    /// It answers only those who know its secret path, which is not said here.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub secret_path: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub connected: bool,
    /// The longest text that goes over it, in bytes; 0 without a limit.
    #[serde(skip_serializing_if = "is_default")]
    pub most_text: u64,
    /// The hosts that this device reaches for it: after a change also that of the
    /// server before, while a device is only there.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub servers: Vec<String>,
    /// Why this device does not reach it.
    #[serde(skip_serializing_if = "Problem::is_none")]
    pub problem: Problem,
}

/// An error in the person's words, and its cause.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[serde(default)]
pub struct Problem {
    pub message: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub details: String,
}

impl Problem {
    pub fn is_none(&self) -> bool {
        self.message.is_empty()
    }
}

pub(crate) fn is_default<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
pub struct Status {
    pub device: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
    pub role: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub os: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub peers: Vec<Device>,
    pub version: String,
    /// Where the key of the group's records on this computer is: "tpm",
    /// "secure-enclave" or "file".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub keys_in: String,
    /// Where the owner key is, on the group's main device: "chip", the security
    /// chip that made it, "sealed", under a key of this computer's hardware, or
    /// "file".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub owner_key: String,
    /// The open port for the group's other devices; 0 when there is none.
    #[serde(default, skip_serializing_if = "is_zero_i")]
    pub port: i64,
    /// The interfaces of this device while it is on none of its group's
    /// networks, where it keeps silent (cbb network changes that).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quiet: Vec<String>,
    /// The device left a group made before 0.6 when it started, and is in
    /// no group now (Go's LeftOldGroup).
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub left_old_group: bool,
    /// The sync mode: shared (sync on) or own (sync off); empty when in no
    /// group. While sync is off, sync_until_ms is when it turns on again,
    /// in Unix milliseconds, 0 for until cbb sync on.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mode: String,
    #[serde(default, skip_serializing_if = "is_zero_i")]
    pub sync_until_ms: i64,
    /// A panic before the last restart waits for the user to allow or
    /// cancel its bug report (ops `bug`, `bug_allow`, `bug_cancel`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bug: bool,
    /// Whether this device is muted, until muted_until_ms in Unix
    /// milliseconds, 0 for until it is unmuted.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub muted: bool,
    #[serde(default, skip_serializing_if = "is_zero_i")]
    pub muted_until_ms: i64,
    /// Remote paste on this device; None when in no group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paste: Option<Paste>,
    /// The way over the internet; None when in no group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub away: Option<Away>,
    /// The Bluetooth keyboard, as Go's control.Keyboard, which cbb-helper
    /// gives; None where it was never turned on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyboard: Option<serde_json::Value>,
    /// The newest signed release the group passed around, and that
    /// version again in update when this device runs an older one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub release: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub update: String,
    /// The command that installs update when cbb update does not, since a
    /// package manager installed this copy (brew upgrade cbb ...); empty
    /// when cbb update installs it, or when there is no update.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub update_command: String,
    /// The TVs this device is the remote of, as Go's control.TV.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tvs: Vec<serde_json::Value>,
    /// This device's quick actions, the presets in their order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<Action>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<Media>,
    /// The group's key level: proven when it requires attestation of the
    /// main device's and admins' keys, else hardware.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub key_level: String,
    /// How long a copy lives in the group, by the main device's word.
    #[serde(default, skip_serializing_if = "is_zero_i")]
    pub ttl_ms: i64,
    /// How long a secret lives in the group.
    #[serde(default, skip_serializing_if = "is_zero_i")]
    pub secret_ttl_ms: i64,
    /// The main device may take in what admins bring without asking its person.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub admins_alone: bool,
    /// Why this device does not sync, the reason that stops the most first
    /// (cbb_core::why; docs/apps.md, "Why it does not sync"); empty when
    /// everything syncs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub why: Vec<cbb_core::why::Reason>,
    /// The notices for the person (docs/apps.md, "Notices"), as the phones'
    /// apps get them: `{id, kind, args, dismissable}`; the op `dismiss` hides
    /// one whose dismissable is true.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notices: Vec<serde_json::Value>,
}

/// A quick action as the device's user set it, with the names of the Go
/// service's status.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
pub struct Action {
    pub name: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub on: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub any_key: bool,
    /// The program and arguments of a user's own action.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub command: Vec<String>,
}

/// Remote paste on this device: the switches its user set and the targets
/// that run, with the names of the Go service's status.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
pub struct Paste {
    pub on: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub enter: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub console: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_lock_check: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<String>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
pub struct Device {
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub role: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub os: String,
    /// Where its keys live, as the device said when it joined: file,
    /// hardware, proven or rootless; empty when it did not say.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub store: String,
    /// What its hello says about its device; empty when it says nothing or
    /// is not connected.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub form: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub os_version: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub version: String,
    /// Its sync mode, as its hello says.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mode: String,
    /// It is muted, until muted_until_ms (Unix milliseconds; 0 for until it
    /// is unmuted).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub muted: bool,
    #[serde(default, skip_serializing_if = "is_zero_i")]
    pub muted_until_ms: i64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub admin: bool,
    /// It is the main device.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub root: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub online: bool,
    /// When this member last saw it connected, Unix milliseconds.
    #[serde(default, skip_serializing_if = "is_zero_i")]
    pub last_seen_ms: i64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[serde(rename = "self")]
    pub this: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub listed: bool,
    /// On the main device, whether this phone or computer keeps the present
    /// copy of the group; absent for one that keeps none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_copy: Option<bool>,
    /// On the main device, the devices that this admin brings come in without a
    /// question here.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub adds_alone: bool,
    /// What this device may do to it now (`roster::actions`), so that the
    /// apps show these actions and no others.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<String>,
}

/// A header and its payload.
#[derive(Default, Debug, Clone)]
pub struct Message {
    pub header: Header,
    pub payload: Vec<u8>,
}

impl Message {
    pub fn new(header: Header, payload: Vec<u8>) -> Message {
        Message { header, payload }
    }
}

/// Writes one message.
pub fn write(w: &mut impl Write, m: &Message) -> Result<()> {
    if m.payload.len() > MAX_PAYLOAD {
        return Err(Error::msg(cbb_core::en!("the text is larger than 1 MiB")));
    }
    let mut h = m.header.clone();
    h.len = m.payload.len();
    let mut buf = serde_json::to_vec(&envelope(&h)?).context(cbb_core::en!("cannot encode a message"))?;
    if buf.len() > MAX_HEADER {
        return Err(Error::msg(cbb_core::en!("the header is too long")));
    }
    buf.push(b'\n');
    buf.extend_from_slice(&m.payload);
    w.write_all(&buf).context(cbb_core::en!("the connection to the service broke"))?;
    w.flush().context(cbb_core::en!("the connection to the service broke"))
}

/// The fields of an answer that stand beside its `ok`, not in it.
const ANSWER_FIELDS: [&str; 7] = ["error", "detail", "details", "why", "done", "len", "seq"];
/// The fields of a request or a message that stand beside its `args`:
/// its payload's length and the sequence number that its answer repeats.
const REQUEST_FIELDS: [&str; 2] = ["len", "seq"];

/// What goes on the wire for h: a request or a watcher's message as
/// `{"op", "args", "len", "seq"}`, an answer as `{"ok", "len", "seq",
/// "done"}` or `{"error", "detail", "why", "seq", "done"}`, the envelope of cbb_member_call
/// (docs/core-api.md, "Operations").
fn envelope(h: &Header) -> Result<serde_json::Value> {
    let serde_json::Value::Object(mut fields) =
        serde_json::to_value(h).context(cbb_core::en!("cannot encode a message"))?
    else {
        return Err(Error::msg(cbb_core::en!("cannot encode a message")));
    };
    let op = fields.remove("op").and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
    let mut out = serde_json::Map::new();
    if op.is_empty() || op == "reply" {
        for k in ANSWER_FIELDS {
            if let Some(v) = fields.remove(k) {
                out.insert(k.to_string(), v);
            }
        }
        if !out.contains_key("error") {
            out.insert("ok".to_string(), serde_json::Value::Object(fields));
        }
    } else {
        for k in REQUEST_FIELDS {
            if let Some(v) = fields.remove(k) {
                out.insert(k.to_string(), v);
            }
        }
        out.insert("op".to_string(), serde_json::Value::String(op));
        out.insert("args".to_string(), serde_json::Value::Object(fields));
    }
    Ok(serde_json::Value::Object(out))
}

/// The header that the envelope v carries: a request's or a message's
/// args, or an answer's ok, with the fields beside them.
fn unwrap_envelope(v: serde_json::Value) -> Result<Header> {
    let serde_json::Value::Object(mut outer) = v else {
        return Err(Error::msg(cbb_core::en!("a bad header: not an object")));
    };
    let inner = match outer.remove("op") {
        Some(op) => {
            let args = outer.remove("args").unwrap_or_default();
            let mut fields = match args {
                serde_json::Value::Object(m) => m,
                serde_json::Value::Null => serde_json::Map::new(),
                _ => return Err(Error::msg(cbb_core::en!("a bad header: args is not an object"))),
            };
            fields.insert("op".to_string(), op);
            fields
        }
        None => {
            let mut fields = match outer.remove("ok") {
                Some(serde_json::Value::Object(m)) => m,
                None | Some(serde_json::Value::Null) => serde_json::Map::new(),
                Some(_) => return Err(Error::msg(cbb_core::en!("a bad header: ok is not an object"))),
            };
            fields.insert("op".to_string(), serde_json::Value::String("reply".into()));
            fields
        }
    };
    let mut fields = inner;
    for (k, v) in outer {
        if ANSWER_FIELDS.contains(&k.as_str()) {
            fields.insert(k, v);
        }
    }
    serde_json::from_value(serde_json::Value::Object(fields)).context(cbb_core::en!("a bad header"))
}

/// Reads messages from a connection.
pub struct Reader<R: Read> {
    r: BufReader<Head<R>>,
}

/// A connection whose first byte was already read, to tell a JSON header
/// from the app API's frame.
struct Head<R> {
    first: Option<u8>,
    r: R,
}

impl<R: Read> Read for Head<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match (self.first, buf.first_mut()) {
            (Some(b), Some(slot)) => {
                *slot = b;
                self.first = None;
                Ok(1)
            }
            _ => self.r.read(buf),
        }
    }
}

impl<R: Read> Reader<R> {
    pub fn new(r: R) -> Reader<R> {
        Reader { r: BufReader::new(Head { first: None, r }) }
    }

    /// A reader of a connection whose first byte, `first`, was read.
    pub fn after(first: u8, r: R) -> Reader<R> {
        Reader { r: BufReader::new(Head { first: Some(first), r }) }
    }

    /// What follows the messages read so far.
    #[cfg(unix)]
    pub fn rest(self) -> impl Read {
        self.r
    }

    /// Reads one message; None at the end of the stream.
    pub fn read(&mut self) -> Result<Option<Message>> {
        let mut line = Vec::new();
        let n = (&mut self.r)
            .take(MAX_HEADER as u64 + 1)
            .read_until(b'\n', &mut line)
            .context(cbb_core::en!("the connection broke"))?;
        if n == 0 {
            return Ok(None);
        }
        if line.last() != Some(&b'\n') {
            return Err(Error::msg(cbb_core::en!("the header is too long")));
        }
        let header = unwrap_envelope(serde_json::from_slice(&line).context(cbb_core::en!("a bad header"))?)?;
        if header.len > MAX_PAYLOAD {
            return Err(Error::msg(cbb_core::en!("a bad payload length {}", header.len)));
        }
        // Read the payload as it arrives, rather than allocating what the
        // header promises before a byte of it came.
        let mut payload = Vec::new();
        (&mut self.r)
            .take(header.len as u64)
            .read_to_end(&mut payload)
            .context(cbb_core::en!("the connection broke"))?;
        if payload.len() != header.len {
            return Err(Error::msg(cbb_core::en!("the connection broke in the middle of a message")));
        }
        Ok(Some(Message { header, payload }))
    }
}

/// The answer to a request: op reply, done.
pub fn reply(header: Header, payload: Vec<u8>) -> Message {
    Message::new(Header { op: "reply".into(), done: true, ..header }, payload)
}

/// An answer to a request that more answers follow: op reply, not done.
pub fn partial(header: Header) -> Message {
    Message::new(Header { op: "reply".into(), done: false, ..header }, Vec::new())
}

/// A failed request, with the word a device refused a command with.
pub fn failure(e: &Error) -> Message {
    let word = |e: &EngineError| e.0.code.strip_prefix("command/").filter(|w| *w != "refused").map(str::to_owned);
    let why = e.find::<EngineError>().and_then(word).unwrap_or_default();
    reply(Header { error: e.message().to_string(), details: e.details(), why, ..Default::default() }, Vec::new())
}

/// The names of the operations that the service dispatches on and that
/// the user confirms each time on the control socket (confirm.rs): one
/// list for both, so that a renamed operation cannot fall out of its tier.
pub mod op {
    pub const NEW: &str = "new";
    pub const LEAVE: &str = "leave";
    pub const RECOVER: &str = "recover";
    pub const KEY_LEVEL: &str = "key_level";
    pub const MAKE_ADMIN: &str = "make_admin";
    pub const TAKE_ADMIN: &str = "take_admin";
    pub const GROUP_COPY: &str = "group_copy";
    pub const ADMINS_ALONE: &str = "admins_alone";
    pub const ASK_AGAIN: &str = "ask_again";
    pub const RECOVERY_KEY: &str = "recovery_key";
    pub const RECOVERY_ERASE: &str = "recovery_erase";
    pub const PROCESS: &str = "process";
    pub const OWNER_KEY: &str = "owner_key";
}

/// Whether an operation changes the group or this device's place in it, so
/// that the service takes it only on the admin socket, which only root and
/// the service's own user reach, as on a full member.
pub fn is_admin(op: &str) -> bool {
    !matches!(
        op,
        "copy"
            | "paste"
            | "copy_media"
            | "copied_media"
            | "send_media"
            | "paste_media"
            | "files"
            | "files_took"
            | "part"
            | "data"
            | "config"
            | "status"
            | "version"
            | "devices"
            | "view"
            | "arrange"
            | "muted"
            | "watch"
            | "copied"
            | "clipboard"
            | "answer"
            | "reply"
            | "write"
            | "inject"
            | "injected"
            | "act"
            | "acted"
            // The signed release cbb update fetched, for the group, and the
            // one held.
            | "release"
            | "release_get"
            | "release_held"
            // The challenge that confirms an admin action (confirm.rs).
            | "confirm"
            // The way to the owner key in a Mac's chip (ownerkey.rs).
            | op::OWNER_KEY
            // The uinput helper, as root, through the socket's group; the
            // service checks that it is root.
            | "keys"
            // The user's answer to a bug report (src/bugs.rs).
            | "bug"
            | "bug_allow"
            | "bug_cancel"
            // A notice of the group hidden on this device, as a phone's
            // user hides it: the other devices still show theirs.
            | "dismiss"
            // What the person did with the recovery key of a group being
            // made: only who made it knows the code of it.
            | op::RECOVERY_KEY
            // The same about a device that joins, which who may do that began.
            | op::PROCESS
    )
}

/// Whether the service takes the request h only on its admin socket:
/// is_admin of its operation, except turning this device's
/// own sync on or off, which changes nothing for the group (design.md,
/// "Sync on or off"), and reading how the way over the internet stands.
pub fn needs_admin(h: &Header) -> bool {
    // The person is rid of the key that moved the group here: nobody else says so.
    let destroyed = h.op == "dismiss" && h.value.starts_with("former_recovery_key/");
    let reads = h.op == "away" && h.name.is_empty();
    !(h.op == "sync" && h.device.is_empty()) && !reads && (destroyed || is_admin(&h.op))
}

/// Whether op answers this device's bug report: on the control socket the
/// service takes it only from the user at the screen.
pub fn is_consent_op(op: &str) -> bool {
    matches!(op, "bug_allow" | "bug_cancel")
}

/// The admin socket next to the control socket at `socket`.
pub fn admin_socket(socket: &std::path::Path) -> std::path::PathBuf {
    // On Windows it sits in a folder of its own, whose access list lets
    // only the service and the administrators in.
    if cfg!(windows) { socket.with_file_name("admin").join("admin.sock") } else { socket.with_file_name("admin.sock") }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A request goes as {"op", "args", "len", "seq"}, an answer as {"ok"}
    /// or {"error", "detail", "why"}, as Go's control.TestEnvelope checks, and
    /// both read back.
    #[test]
    fn envelope() {
        let cases = [
            (
                Message::new(
                    Header { op: "mute".into(), device: "pi".into(), for_ms: 5, ..Default::default() },
                    vec![],
                ),
                r#"{"args":{"device":"pi","for_ms":5},"op":"mute"}"#,
            ),
            (
                Message::new(
                    Header { op: "inject".into(), seq: 7, method: "type".into(), ..Default::default() },
                    b"hi".to_vec(),
                ),
                r#"{"args":{"method":"type"},"len":2,"op":"inject","seq":7}"#,
            ),
            (reply(Header { name: "pi".into(), ..Default::default() }, vec![]), r#"{"done":true,"ok":{"name":"pi"}}"#),
            (failure(&Error::msg("no")), r#"{"done":true,"error":"no"}"#),
            // A refusal keeps its word of the catalogue beside the error.
            (
                reply(
                    Header {
                        error: "paste is off".into(),
                        why: cbb_core::refusal::PASTE_OFF.into(),
                        ..Default::default()
                    },
                    vec![],
                ),
                r#"{"done":true,"error":"paste is off","why":"paste_off"}"#,
            ),
        ];
        for (m, want) in cases {
            let mut buf = Vec::new();
            write(&mut buf, &m).unwrap();
            let line = String::from_utf8(buf.clone()).unwrap();
            assert_eq!(line.split('\n').next().unwrap(), want);
            let got = Reader::new(&buf[..]).read().unwrap().unwrap();
            assert_eq!(
                (got.header.op, got.header.name, got.header.seq, got.header.why, got.payload),
                (m.header.op, m.header.name, m.header.seq, m.header.why, m.payload)
            );
        }
        // A request with args of null has none.
        let got = Reader::new(&b"{\"op\":\"status\",\"args\":null}\n"[..]).read().unwrap().unwrap();
        assert_eq!(got.header.op, "status");
        for bad in [&b"[]\n"[..], b"{\"op\":\"copy\",\"args\":[]}\n", b"{\"ok\":1}\n"] {
            assert!(Reader::new(bad).read().is_err(), "{}", String::from_utf8_lossy(bad));
        }
    }

    fn json(h: &Header) -> serde_json::Value {
        serde_json::to_value(h).unwrap()
    }

    #[test]
    fn zeros_are_left_out() {
        let v = json(&Header::default());
        for k in ["seq", "ttl_ms", "len", "status"] {
            assert!(v.get(k).is_none(), "{k} in {v}");
        }
        let v = json(&Header { seq: 3, ttl_ms: -1, len: 2, ..Default::default() });
        assert_eq!((v["seq"].as_u64(), v["ttl_ms"].as_i64(), v["len"].as_u64()), (Some(3), Some(-1), Some(2)));
        let s = serde_json::to_value(Status::default()).unwrap();
        assert!(s.get("ttl_ms").is_none(), "{s}");
        let s = serde_json::to_value(Status { ttl_ms: 4, ..Default::default() }).unwrap();
        assert_eq!(s["ttl_ms"].as_i64(), Some(4));
        let limit = |most_text| serde_json::to_value(Away { most_text, ..Away::default() }).unwrap();
        assert!(limit(0).get("most_text").is_none(), "{}", limit(0));
        assert_eq!(limit(4)["most_text"].as_u64(), Some(4));
    }

    fn round_trip(m: &Message) -> Result<Option<Message>> {
        let mut buf = Vec::new();
        write(&mut buf, m)?;
        Reader::new(&buf[..]).read()
    }

    #[test]
    fn the_limits_are_inclusive() {
        // A text of 1 MiB with room for its frame.
        let big = Message::new(Header { op: "copy".into(), ..Default::default() }, vec![b'x'; (1 << 20) + 64]);
        let got = round_trip(&big).unwrap().unwrap();
        assert_eq!((got.header.len, got.payload.len()), (MAX_PAYLOAD, MAX_PAYLOAD));
        let over = Message::new(Header::default(), vec![b'x'; MAX_PAYLOAD + 1]);
        assert!(write(&mut Vec::new(), &over).is_err());

        // A header of MAX_HEADER bytes on the wire, its newline aside, is
        // taken; one byte more is not.
        let wire = |h: &Header| serde_json::to_vec(&super::envelope(h).unwrap()).unwrap();
        let at = |n: usize| {
            let one = wire(&Header { op: "x".into(), name: "n".into(), ..Default::default() }).len();
            Message::new(Header { op: "x".into(), name: "n".repeat(n - one + 1), ..Default::default() }, Vec::new())
        };
        let m = at(MAX_HEADER);
        assert_eq!(wire(&m.header).len(), MAX_HEADER);
        assert_eq!(round_trip(&m).unwrap().unwrap().header.name, m.header.name);
        assert!(write(&mut Vec::new(), &at(MAX_HEADER + 1)).is_err());
        let mut line = wire(&at(MAX_HEADER + 1).header);
        line.push(b'\n');
        assert!(Reader::new(&line[..]).read().is_err(), "a header longer than MAX_HEADER");

        // A header that promises more than MAX_PAYLOAD is refused before
        // its payload.
        let promise = |n: usize| {
            let mut b = wire(&Header { op: "copy".into(), len: n, ..Default::default() });
            b.push(b'\n');
            b.extend(std::iter::repeat_n(b'x', n.min(MAX_PAYLOAD)));
            b
        };
        assert!(Reader::new(&promise(MAX_PAYLOAD)[..]).read().unwrap().is_some());
        let e = Reader::new(&promise(MAX_PAYLOAD + 1)[..]).read().unwrap_err();
        assert!(e.message().contains("payload length"), "{}", e.message());
    }

    #[test]
    fn answers_say_whether_more_follow() {
        let base = Header { op: "status".into(), seq: 9, ..Default::default() };
        let r = reply(base.clone(), b"p".to_vec());
        assert_eq!(
            (r.header.op.as_str(), r.header.done, r.header.seq, r.payload.as_slice()),
            ("reply", true, 9, &b"p"[..])
        );
        let p = partial(Header { done: true, ..base });
        assert_eq!((p.header.op.as_str(), p.header.done, p.header.seq), ("reply", false, 9));
        let e = Error::msg("outer").context("why");
        let f = failure(&e);
        assert_eq!((f.header.op.as_str(), f.header.done), ("reply", true));
        assert_eq!((f.header.error.clone(), f.header.details.clone()), (e.message().to_string(), e.details()));
        assert!(!f.header.error.is_empty() && !f.header.details.is_empty());
    }

    #[test]
    fn which_requests_need_the_admin_socket() {
        let h = |op: &str, device: &str| Header { op: op.into(), device: device.into(), ..Default::default() };
        for op in ["copy", "paste", "status", "watch", "reply", "keys", "dismiss"] {
            assert!(!is_admin(op) && !needs_admin(&h(op, "")), "{op}");
        }
        for op in ["pair", "remove", "leave", "mode"] {
            assert!(is_admin(op) && needs_admin(&h(op, "")), "{op}");
        }
        // A notice hidden here, but not that the former recovery key is destroyed.
        let about = |op: &str, value: &str| needs_admin(&Header { value: value.into(), ..h(op, "") });
        assert!(about("dismiss", "former_recovery_key/3"));
        assert!(!about("dismiss", "device_joined/3") && !about("copy", "former_recovery_key/3"));
        // This device's own sync, but not another's.
        assert!(!needs_admin(&h("sync", "")));
        assert!(needs_admin(&h("sync", "desk")));
        assert!(needs_admin(&h("mode", "desk")));
        // Reading how the way over the internet stands does not.
        assert!(!needs_admin(&h("away", "")));
        for name in ["on", "server"] {
            assert!(needs_admin(&Header { name: name.into(), ..h("away", "") }), "{name}");
        }
    }

    /// What prints a request shows no secret path of a server.
    #[test]
    fn a_printed_request_hides_the_link() {
        let h = Header { link: "cbb://server?addr=a.example&path=SECRET".into(), ..Default::default() };
        let said = format!("{h:?}");
        assert!(said.contains("link") && !said.contains("SECRET") && !said.contains("a.example"), "{said}");
    }

    /// A refusal's word of the catalogue goes with its failure, so that
    /// the caller says in its language what to turn on.
    #[test]
    fn a_refusals_word_goes_with_its_failure() {
        let refused = |why: &str| {
            let e = cbb_engine::error::command_refused(why, "paste is off");
            failure(&Error::with("desk: paste is off", EngineError(e))).header
        };
        let h = refused(cbb_core::refusal::PASTE_OFF);
        assert_eq!((h.error.as_str(), h.why.as_str()), ("desk: paste is off", cbb_core::refusal::PASTE_OFF));
        // The apps read the code there, and say the error in their own words.
        assert!(h.details.starts_with("command/paste_off: paste is off"), "{}", h.details);
        assert_eq!(refused("").why, "");
        assert_eq!(failure(&Error::msg("broke")).header.why, "");
    }

    /// A bug report is answered only by the user at the screen.
    #[test]
    fn the_bug_reports_answers_ask_for_consent() {
        assert!(is_consent_op("bug_allow") && is_consent_op("bug_cancel"));
        assert!(!is_consent_op("bug") && !is_consent_op("copy") && !is_consent_op(""));
    }

    /// The admin socket sits beside the control socket (in a folder of its
    /// own on Windows).
    #[test]
    fn the_admin_socket_is_beside_the_control_socket() {
        let a = admin_socket(std::path::Path::new("/run/cbb/control.sock"));
        if cfg!(windows) {
            assert_eq!(a, std::path::Path::new("/run/cbb/admin/admin.sock"));
        } else {
            assert_eq!(a, std::path::Path::new("/run/cbb/admin.sock"));
        }
    }

    /// A connection whose first byte was read to tell the two protocols
    /// apart reads as if it had not been.
    #[test]
    fn the_first_byte_read_comes_back() {
        let mut out = Vec::new();
        write(&mut out, &Message::new(Header { op: "status".into(), ..Default::default() }, b"ab".to_vec())).unwrap();
        let m = Reader::after(out[0], &out[1..]).read().unwrap().unwrap();
        assert_eq!((m.header.op.as_str(), m.payload.as_slice()), ("status", &b"ab"[..]));
    }

    /// The debug form names the fields but never shows a TV's code or a
    /// confirmation's proof.
    #[test]
    fn the_debug_form_keeps_the_secrets_out() {
        let h = Header { op: "remote".into(), code: "123456".into(), auth: "secret-part".into(), ..Default::default() };
        let d = format!("{h:?}");
        assert!(d.starts_with("Header {") && d.contains(r#"op: "remote""#), "{d}");
        assert!(!d.contains("123456") && !d.contains("secret-part"), "{d}");
    }
}
