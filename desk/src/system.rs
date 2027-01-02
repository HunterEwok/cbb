// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the app asks of the system it runs on. The model and the views know
//! nothing else of it, so the tests give them another one.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use crate::Later;
use crate::api::Notice;
use crate::engine::Failure;

/// What the person allows a remote paste in their own session beyond putting
/// text in, beside the service's switches: the service cannot have the session
/// press Enter on its own word (`member/src/actions.rs`, `PasteConsent`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PasteConsent {
    pub enter: bool,
    /// Also where nothing tells whether the session is locked.
    pub no_lock_check: bool,
}

impl PasteConsent {
    /// Keeps it where the session's helper of the service reads it: `folder`
    /// is `cbb` in the person's own settings.
    pub fn keep(self, folder: &Path) -> std::io::Result<()> {
        let values = serde_json::json!({ "enter": self.enter, "no_lock_check": self.no_lock_check });
        whole(&folder.join("paste-consent.json"), &serde_json::to_vec_pretty(&values)?)
    }
}

/// Writes a file of the person's own, whole or not at all.
pub(crate) fn whole(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let next = file.with_extension("new");
    _ = fs::remove_file(&next);
    let mut new = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&next)?;
    new.write_all(bytes)?;
    new.sync_all()?;
    fs::rename(&next, file)
}

/// What the system has to allow beside the service, which the service cannot do
/// itself: `cbb allow` asks for it and does it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Allow {
    /// This device came into a group, where the service turned everything on.
    Joined,
    /// Sync over the internet is on, or the group has another server.
    Internet,
    /// This device joins by this invitation.
    Invitation(String),
    /// The group goes to the server of this link.
    Server(String),
}

/// Why the system does not allow it.
#[derive(Debug, Clone)]
pub enum Refused {
    /// The person closed the question.
    Closed,
    /// A terminal asks no administrator: the command that the person runs.
    ByHand(String),
    Failed(Failure),
}

pub trait System {
    /// Has the system allow it, and says whether the administrator was asked:
    /// nobody is where nothing is missing.
    fn allow(&self, what: Allow) -> Later<Result<bool, Refused>>;

    /// Keeps what the person allows a remote paste in their session; why not, where it did not work.
    fn allow_enter(&self, consent: PasteConsent) -> Result<(), String>;

    /// The files, or the folders, that the person chose to send; none when they closed the picker.
    fn pick_files(&self, folder: bool) -> Later<Vec<PathBuf>>;

    /// The file with an invitation that the person chose.
    fn pick_invitation(&self) -> Later<Option<PathBuf>>;

    /// Keeps an invitation in a file that the person names.
    fn save_invitation(&self, text: &str) -> Later<Result<(), Failure>>;

    fn copy_text(&self, text: &str);

    fn browse(&self, link: &str);

    /// A camera is there, and the person did not forbid it.
    fn has_camera(&self) -> bool;

    /// The app installs its updates itself; a store does it for the app that came from there.
    fn updates_itself(&self) -> bool;

    /// Installs the newest release that the group passed around, as the
    /// administrator, and opens the new app. [`Failure::Cancelled`] when the
    /// person did not allow it, [`Failure::Said`] when it did not work.
    fn update(&self) -> Later<Result<(), Failure>>;

    /// The app opens when the person signs in; nothing where that is not the app's to say.
    fn opens_at_sign_in(&self) -> Option<bool>;

    fn set_opens_at_sign_in(&self, on: bool) -> Later<Result<(), Failure>>;

    /// A notification for a command that this computer refused, which needs the person.
    fn notify(&self, refusal: &Notice, text: &str, can_allow: bool);

    /// Takes back the notifications of notices that are gone.
    fn take_back(&self, ids: &[String]);

    /// The app can print the recovery sheet.
    fn prints(&self) -> bool {
        true
    }

    /// Prints the recovery sheet; a system's printers save it as a PDF too.
    fn print_recovery(&self, lines: &[String], modules: &[String]) -> Later<Result<(), Failure>>;

    /// The engine in the app keeps the keys in its file as they are: this
    /// desktop has no store of passwords for the key that seals them.
    fn keys_lie_open(&self) -> bool {
        false
    }

    /// The person's folder of downloads; the service puts files that came there by itself.
    fn downloads(&self) -> PathBuf;

    /// A folder of the app in which the engine inside it leaves files for a moment.
    fn incoming(&self) -> PathBuf;
}

#[cfg(test)]
mod tests;
