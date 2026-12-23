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
/// Sync over the internet is off on the device, and its user has not let
/// admins make it a hub.
pub const HUB_OFF: &str = "hub_off";
/// The group's records do not make the device a hub yet.
pub const NOT_A_HUB: &str = "not_a_hub";
/// The device has no such command.
pub const NO_COMMAND: &str = "no_command";
/// No answer came: the device may have done it. The sender's own word, which
/// no device sends.
pub const NO_ANSWER: &str = "no_answer";
/// Every word; a receiver takes another as none.
pub const ALL: [&str; 18] = [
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
    NO_ANSWER,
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
        HUB_OFF => "That computer becomes a hub once Internet is turned on there.",
        NOT_A_HUB => "That device cannot be a hub.",
        NO_COMMAND => "That device does not have this command.",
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
}
