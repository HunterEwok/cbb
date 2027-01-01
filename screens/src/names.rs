// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The names of the screens and their buttons, by the rows of docs/scenario.md.
// Written by go run ./tools/screens from screens/names.json; do not edit.

/// Move the group to this device.
pub const MV: &str = "MV";

/// The buttons of [`MV`].
pub mod mv {
    /// Try again when nothing began.
    pub const RETRY: &str = "MV0.retry";
    /// The keys of the group may lie in a file.
    pub const KEYS_IN_FILE: &str = "MV0.file";
    /// The recovery key, scanned or typed.
    pub const KEY_SHEET: &str = "MV1.sheet";
    /// The recovery key on a YubiKey.
    pub const KEY_CARD: &str = "MV1.card";
    /// A device stays or is removed.
    pub const DEVICE: &str = "MV4";
    /// On with these devices.
    pub const DEVICES_NEXT: &str = "MV5";
    /// The new key is on a sheet.
    pub const NEW_KEY_SAVED: &str = "MV6.saved";
    /// The new key goes to a YubiKey.
    pub const NEW_KEY_CARD: &str = "MV6.card";
    /// On without the new key.
    pub const NEW_KEY_SKIP: &str = "MV6.skip";
    /// The move after the devices were shown again.
    pub const MOVE_AGAIN: &str = "MV6.again";
    /// Leave, with nothing changed.
    pub const CANCEL: &str = "MV7";
    /// The key that an earlier move made, scanned or typed.
    pub const EARLIER_SHEET: &str = "MV10.sheet";
    /// The key that an earlier move made, on a YubiKey.
    pub const EARLIER_CARD: &str = "MV10.card";
}

/// Create a group.
pub const CR: &str = "CR";

/// The buttons of [`CR`].
pub mod cr {
    /// Make the keys of the group.
    pub const CREATE: &str = "CR1";
    /// The keys of the group may lie in a file.
    pub const KEYS_IN_FILE: &str = "CR1.file";
    /// Leave, without a group.
    pub const CANCEL: &str = "CR1.cancel";
    /// The recovery key goes to a YubiKey.
    pub const KEY_CARD: &str = "CR3";
    /// The recovery key is on a sheet.
    pub const KEY_SAVED: &str = "CR4";
    /// On without the recovery key.
    pub const KEY_SKIP: &str = "CR5";
}

/// Leave the group.
pub const LV: &str = "LV";

/// The buttons of [`LV`].
pub mod lv {
    /// Leave the group.
    pub const LEAVE: &str = "LV1";
    /// Close the group for every device.
    pub const CLOSE: &str = "LV2";
    /// Leave the group to the others, without closing it.
    pub const LEAVE_OPEN: &str = "LV7";
}

/// Join a group.
pub const JN: &str = "JN";

/// The buttons of [`JN`].
pub mod jn {
    /// Show this device's own code.
    pub const OWN_CODE: &str = "JN4";
    /// Read the code of the main device with the camera.
    pub const SCAN: &str = "JN6.scan";
    /// The code of the main device, scanned or typed.
    pub const CODE: &str = "JN6.code";
    /// Show other digits.
    pub const NEW_DIGITS: &str = "JN8";
    /// Try again.
    pub const AGAIN: &str = "JN10";
}

/// Join by an invitation.
pub const JI: &str = "JI";

/// The buttons of [`JI`].
pub mod ji {
    /// Read the invitation with the camera.
    pub const SCAN: &str = "JI1.scan";
    /// The invitation, scanned, pasted or from a file.
    pub const CODE: &str = "JI1.code";
    /// Do not join.
    pub const DECLINE: &str = "JI4";
    /// Join by the invitation.
    pub const JOIN: &str = "JI5";
    /// Try again.
    pub const AGAIN: &str = "JI7";
}

/// Add a device.
pub const AD: &str = "AD";

/// The buttons of [`AD`].
pub mod ad {
    /// Read the code of the new device with the camera.
    pub const SCAN: &str = "AD1";
    /// The code or the digits of the new device.
    pub const CODE: &str = "AD2";
    /// Let the device in.
    pub const ADD: &str = "AD3";
    /// Do not let it in.
    pub const REFUSE: &str = "AD4";
    /// Show this device's own code.
    pub const OWN_CODE: &str = "AD5";
    /// Open again.
    pub const AGAIN: &str = "AD8";
    /// The network this computer is on is the group's.
    pub const TRUST: &str = "AD12";
    /// Send the code to the main device.
    pub const SEND: &str = "AD13";
}

/// Send an invitation.
pub const IN: &str = "IN";

/// The buttons of [`IN`].
pub mod r#in {
    /// Let the device in.
    pub const ACCEPT: &str = "IN5";
    /// Do not let it in, which ends the invitation.
    pub const DECLINE: &str = "IN6.decline";
    /// Make a new invitation.
    pub const AGAIN: &str = "IN6.again";
}

/// Files that came, and files on their way.
pub const FL: &str = "FL";

/// The buttons of [`FL`].
pub mod fl {
    /// Open the files that came.
    pub const OPEN: &str = "FL1";
    /// Save to Files: the files are in the folder that the person chose.
    pub const SAVED: &str = "FL2";
    /// Save to Photos: the images and videos are there.
    pub const PHOTOS: &str = "FL3";
    /// Hand the files to another app.
    pub const SHARE: &str = "FL4";
    /// Delete the files.
    pub const DELETE: &str = "FL5";
    /// Close the files; they go on waiting.
    pub const CLOSE: &str = "FL6";
    /// Send again what did not go.
    pub const SEND_AGAIN: &str = "FL9.again";
    /// Do not send it.
    pub const DROP: &str = "FL9.drop";
    /// Send the files chosen for a device.
    pub const SEND: &str = "FL10";
}

/// Choose the device for files that another app shared.
pub const SF: &str = "SF";

/// The buttons of [`SF`].
pub mod sf {
    /// The files go to this device.
    pub const DEVICE: &str = "SF2";
}
