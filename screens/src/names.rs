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
