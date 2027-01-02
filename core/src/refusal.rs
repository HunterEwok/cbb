// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Why a device refused what another asked of it: words with one meaning on
//! every device, so that the sender's app gives its own advice in the
//! person's language; the reason beside a word stays for the log. The ones
//! a device's own user can lift there ([`LIFTED_HERE`]) also reach that
//! device's app, which offers to lift them.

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
/// The device's user is asked there, in a dialog, to allow remote paste.
pub const PASTE_ASKED: &str = "paste_asked";
/// The device's user said no in that dialog.
pub const PASTE_DECLINED: &str = "paste_declined";
/// What has the focus on the device took no paste.
pub const NO_FIELD: &str = "no_field";
/// The window in front runs as administrator, which Windows lets CBB send no
/// keys to.
pub const ADMIN_WINDOW: &str = "admin_window";
/// The session is locked, or no one is at the screen.
pub const LOCKED: &str = "locked";
/// The place to paste did not answer or is busy: try again.
pub const BUSY: &str = "busy";
/// Too many pastes or actions from one device: wait a little.
pub const TOO_MANY: &str = "too_many";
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
/// Nobody is signed in on the device, and what was asked runs for its user.
pub const NO_USER: &str = "no_user";
/// The device saves no files that others send.
pub const NO_FILES: &str = "no_files";
/// The files are larger than the device takes.
pub const TOO_LARGE: &str = "too_large";
/// Files that came before still wait on the device, and there is no room for
/// more.
pub const NO_ROOM: &str = "no_room";
/// The exchange is off on the device.
pub const SYNC_OFF: &str = "sync_off";
/// The device has no such command.
pub const NO_COMMAND: &str = "no_command";
/// It came too late: the device does nothing that was asked of it so long ago.
pub const LATE: &str = "late";
/// No answer came: the device may have done it. The sender's own word, which
/// no device sends.
pub const NO_ANSWER: &str = "no_answer";
/// Every word; a receiver takes another as none.
pub const ALL: [&str; 25] = [
    PASTE_OFF,
    ENTER_OFF,
    CONSOLE_OFF,
    APP_CLOSED,
    NO_TARGET,
    PASTE_ASKED,
    PASTE_DECLINED,
    NO_FIELD,
    ADMIN_WINDOW,
    LOCKED,
    BUSY,
    TOO_MANY,
    COPY_MISSING,
    ACTION_OFF,
    ACTION_MISSING,
    ACTION_NOT_FOR_YOU,
    ACTION_KEY_IN_FILE,
    NO_USER,
    NO_FILES,
    TOO_LARGE,
    NO_ROOM,
    SYNC_OFF,
    NO_COMMAND,
    LATE,
    NO_ANSWER,
];
/// The words the device's own user can lift there, which its app
/// offers to lift when it refused.
pub const LIFTED_HERE: [&str; 6] = [PASTE_OFF, ENTER_OFF, CONSOLE_OFF, APP_CLOSED, ACTION_OFF, ACTION_KEY_IN_FILE];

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
        PASTE_ASKED => "That device asks its user to allow pasting. Allow it there, then paste again.",
        PASTE_DECLINED => "Pasting was not allowed on that device. To be asked again, sign out there and sign in.",
        NO_FIELD => "Nothing on that device took the paste. Click in a text field there, then try again.",
        ADMIN_WINDOW => {
            "The window in front on that device runs as administrator, and CBB cannot paste into it. Choose another window there, then try again."
        }
        LOCKED => "That device is locked, or no one is at it. Unlock it and try again.",
        BUSY => "That device did not answer in time. Try again.",
        TOO_MANY => "Too many at once. Wait a moment and try again.",
        COPY_MISSING => "The images or files did not reach that device. Try again.",
        ACTION_OFF => {
            "This quick action is off on that device. Its user turns it on there with sudo cbb action enable."
        }
        ACTION_MISSING => "That device has no such quick action.",
        ACTION_NOT_FOR_YOU => "That device runs this quick action only for other devices.",
        ACTION_KEY_IN_FILE => "That device runs this quick action only for devices whose keys are in hardware.",
        NO_USER => "Nobody is signed in on that device, so it did nothing. Sign in there, then try again.",
        NO_FILES => "That device does not save files from other devices.",
        TOO_LARGE => "The files are larger than that device takes. Its user raises the limit there.",
        NO_ROOM => "That device still keeps files that came before. Save them there first, then try again.",
        SYNC_OFF => "Sync is off on that device. Turn it on there, then try again.",
        NO_COMMAND => "That device does not have this command.",
        LATE => "It took too long to reach that device, so nothing was done there. Try again.",
        NO_ANSWER => "No answer came. That device may have done it: look before you try again.",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_word_has_advice_and_fits_the_field() {
        for w in super::ALL {
            assert!(super::advice(w).is_some(), "{w}");
            assert!(w.len() <= 32 && w.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'), "{w}");
        }
        for w in super::LIFTED_HERE {
            assert!(super::ALL.contains(&w), "{w}");
        }
        assert_eq!(super::advice("later_word"), None);
    }

    /// Every app, cbb and the error reference have each word: a device would
    /// show a bare code for one that is missing.
    #[test]
    fn every_client_knows_every_word() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let clients = [
            ("apps/android/app/src/main/kotlin/tools/cbb/DeviceTexts.kt", '"'),
            ("apps/harmony/entry/src/main/ets/core/Words.ets", '\''),
            ("apps/ios/CBB/Screens/DeviceTexts.swift", '"'),
            ("apps/silica/src/words.cpp", '"'),
            ("apps/windows/Core/Model/Told.cs", '"'),
            ("desk/src/model/told.rs", '"'),
            ("docs/reference/errors.md", '`'),
        ];
        for (file, quote) in clients {
            let text = std::fs::read_to_string(root.join(file)).unwrap();
            let missing: Vec<_> =
                super::ALL.into_iter().filter(|w| !text.contains(&format!("{quote}{w}{quote}"))).collect();
            assert!(missing.is_empty(), "{file} has no words for {missing:?}");
        }
    }
}
