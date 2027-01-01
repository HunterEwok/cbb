// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The names of the screens and their buttons, by the rows of docs/scenario.md.
// Written by go run ./tools/screens from screens/names.json; do not edit.

public enum Screens {
    /// Move the group to this device.
    public enum MV {
        public static let name = "MV"
        /// Try again when nothing began.
        public static let retry = "MV0.retry"
        /// The keys of the group may lie in a file.
        public static let keysInFile = "MV0.file"
        /// The recovery key, scanned or typed.
        public static let keySheet = "MV1.sheet"
        /// The recovery key on a YubiKey.
        public static let keyCard = "MV1.card"
        /// A device stays or is removed.
        public static let device = "MV4"
        /// On with these devices.
        public static let devicesNext = "MV5"
        /// The new key is on a sheet.
        public static let newKeySaved = "MV6.saved"
        /// The new key goes to a YubiKey.
        public static let newKeyCard = "MV6.card"
        /// On without the new key.
        public static let newKeySkip = "MV6.skip"
        /// The move after the devices were shown again.
        public static let moveAgain = "MV6.again"
        /// Leave, with nothing changed.
        public static let cancel = "MV7"
        /// The key that an earlier move made, scanned or typed.
        public static let earlierSheet = "MV10.sheet"
        /// The key that an earlier move made, on a YubiKey.
        public static let earlierCard = "MV10.card"
    }
}
