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

    /// Create a group.
    public enum CR {
        public static let name = "CR"
        /// Make the keys of the group.
        public static let create = "CR1"
        /// The keys of the group may lie in a file.
        public static let keysInFile = "CR1.file"
        /// Leave, without a group.
        public static let cancel = "CR1.cancel"
        /// The recovery key goes to a YubiKey.
        public static let keyCard = "CR3"
        /// The recovery key is on a sheet.
        public static let keySaved = "CR4"
        /// On without the recovery key.
        public static let keySkip = "CR5"
    }

    /// Leave the group.
    public enum LV {
        public static let name = "LV"
        /// Leave the group.
        public static let leave = "LV1"
        /// Close the group for every device.
        public static let close = "LV2"
        /// Leave the group to the others, without closing it.
        public static let leaveOpen = "LV7"
    }

    /// Join a group.
    public enum JN {
        public static let name = "JN"
        /// Show this device's own code.
        public static let ownCode = "JN4"
        /// Read the code of the main device with the camera.
        public static let scan = "JN6.scan"
        /// The code of the main device, scanned or typed.
        public static let code = "JN6.code"
        /// Show other digits.
        public static let newDigits = "JN8"
        /// Try again.
        public static let again = "JN10"
    }

    /// Join by an invitation.
    public enum JI {
        public static let name = "JI"
        /// Read the invitation with the camera.
        public static let scan = "JI1.scan"
        /// The invitation, scanned, pasted or from a file.
        public static let code = "JI1.code"
        /// Do not join.
        public static let decline = "JI4"
        /// Join by the invitation.
        public static let join = "JI5"
        /// Try again.
        public static let again = "JI7"
    }

    /// Add a device.
    public enum AD {
        public static let name = "AD"
        /// Read the code of the new device with the camera.
        public static let scan = "AD1"
        /// The code or the digits of the new device.
        public static let code = "AD2"
        /// Let the device in.
        public static let add = "AD3"
        /// Do not let it in.
        public static let refuse = "AD4"
        /// Show this device's own code.
        public static let ownCode = "AD5"
        /// Open again.
        public static let again = "AD8"
        /// The network this computer is on is the group's.
        public static let trust = "AD12"
        /// Send the code to the main device.
        public static let send = "AD13"
    }

    /// Send an invitation.
    public enum IN {
        public static let name = "IN"
        /// Let the device in.
        public static let accept = "IN5"
        /// Do not let it in, which ends the invitation.
        public static let decline = "IN6.decline"
        /// Make a new invitation.
        public static let again = "IN6.again"
    }

    /// Files that came, and files on their way.
    public enum FL {
        public static let name = "FL"
        /// Open the files that came.
        public static let open = "FL1"
        /// Save to Files: the files are in the folder that the person chose.
        public static let saved = "FL2"
        /// Save to Photos: the images and videos are there.
        public static let photos = "FL3"
        /// Hand the files to another app.
        public static let share = "FL4"
        /// Delete the files.
        public static let delete = "FL5"
        /// Close the files; they go on waiting.
        public static let close = "FL6"
        /// Send again what did not go.
        public static let sendAgain = "FL9.again"
        /// Do not send it.
        public static let drop = "FL9.drop"
        /// Send the files chosen for a device.
        public static let send = "FL10"
    }

    /// Choose the device for files that another app shared.
    public enum SF {
        public static let name = "SF"
        /// The files go to this device.
        public static let device = "SF2"
    }
}
