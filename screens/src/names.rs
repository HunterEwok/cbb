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

/// The card of a device.
pub const DC: &str = "DC";

/// The buttons of [`DC`].
pub mod dc {
    /// The device gets a new name.
    pub const RENAME: &str = "DC1";
    /// Its copies reach no device of the group.
    pub const MUTE: &str = "DC2";
    /// Its copies reach the group again.
    pub const UNMUTE: &str = "DC3";
    /// Paste on the device: open PS.
    pub const PASTE: &str = "DC4";
    /// Run a quick action there.
    pub const ACTION: &str = "DC5";
    /// Turn every quick action off there.
    pub const ACTIONS_OFF: &str = "DC5.off";
    /// Make it an admin.
    pub const MAKE_ADMIN: &str = "DC6";
    /// Remove admin rights.
    pub const TAKE_ADMIN: &str = "DC7";
    /// Send files to it: the files go with FL10.
    pub const SEND_FILES: &str = "DC8";
    /// Remove it from the group.
    pub const REMOVE: &str = "DC12";
    /// Cancel what waits for the device.
    pub const CANCEL: &str = "DC15";
    /// Ask this person again about what the admin brings.
    pub const ASK_AGAIN: &str = "DC22";
}

/// Paste on a device.
pub const PS: &str = "PS";

/// The buttons of [`PS`].
pub mod ps {
    /// The text goes there.
    pub const PASTE: &str = "PS1";
    /// The files go there.
    pub const FILES: &str = "PS3";
}

/// The copies of the group.
pub const GC: &str = "GC";

/// The buttons of [`GC`].
pub mod gc {
    /// The device keeps a copy.
    pub const KEEP: &str = "GC1";
    /// The device erases its copy.
    pub const DROP: &str = "GC2";
}

/// Notices of the group.
pub const NT: &str = "NT";

/// The buttons of [`NT`].
pub mod nt {
    /// The change of the main device was not the person's: the app says what it means and opens LV.
    pub const NOT_ME: &str = "NT2";
    /// Close the notice.
    pub const CLOSE: &str = "NT9";
    /// Answer for the new device: open AD.
    pub const ANSWER: &str = "NT10";
    /// Erase the former recovery key from the YubiKey.
    pub const ERASE: &str = "NT12.erase";
    /// The former recovery key is destroyed, or its YubiKey is gone.
    pub const GONE: &str = "NT12.gone";
    /// Move the group here: open MV.
    pub const MOVE: &str = "NT13";
    /// Open DC of the device.
    pub const DEVICE: &str = "NT14";
}

/// Home.
pub const HM: &str = "HM";

/// The buttons of [`HM`].
pub mod hm {
    /// Turn CBB off on this device.
    pub const OFF: &str = "HM5";
    /// Turn CBB on.
    pub const ON: &str = "HM7";
    /// Sync over the internet, for the first time.
    pub const AGREE: &str = "HM8.yes";
    /// Do not sync over the internet.
    pub const DECLINE: &str = "HM8.no";
    /// Turn sync over the internet on.
    pub const INTERNET_ON: &str = "HM9.on";
    /// Turn it off.
    pub const INTERNET_OFF: &str = "HM9.off";
    /// Mute a device from its tile, or unmute it.
    pub const MUTE: &str = "HM11";
}

/// Why it does not sync.
pub const WH: &str = "WH";

/// The buttons of [`WH`].
pub mod wh {
    /// Turn CBB on.
    pub const ON: &str = "WH1";
    /// Turn sync over the internet on.
    pub const INTERNET_ON: &str = "WH2";
    /// Open SV.
    pub const SERVER: &str = "WH3";
    /// The network this computer is on is the group's.
    pub const TRUST: &str = "WH4";
    /// Bring the group back: open MV.
    pub const RESTORE: &str = "WH6";
    /// Update CBB.
    pub const UPDATE: &str = "WH7";
    /// Leave the group: open LV.
    pub const LEAVE: &str = "WH12";
}

/// The server of the group.
pub const SV: &str = "SV";

/// The buttons of [`SV`].
pub mod sv {
    /// The link of another server, scanned or pasted.
    pub const LINK: &str = "SV2";
    /// Back to the project's own server.
    pub const PROJECT: &str = "SV3";
    /// The group goes to that server.
    pub const CHANGE: &str = "SV4";
    /// The server stays.
    pub const STAY: &str = "SV5";
}
