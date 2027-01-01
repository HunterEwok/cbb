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

    /// The card of a device.
    public enum DC {
        public static let name = "DC"
        /// The device gets a new name.
        public static let rename = "DC1"
        /// Its copies reach no device of the group.
        public static let mute = "DC2"
        /// Its copies reach the group again.
        public static let unmute = "DC3"
        /// Paste on the device: open PS.
        public static let paste = "DC4"
        /// Run a quick action there.
        public static let action = "DC5"
        /// Turn every quick action off there.
        public static let actionsOff = "DC5.off"
        /// Make it an admin.
        public static let makeAdmin = "DC6"
        /// Remove admin rights.
        public static let takeAdmin = "DC7"
        /// Send files to it: the files go with FL10.
        public static let sendFiles = "DC8"
        /// Remove it from the group.
        public static let remove = "DC12"
        /// Cancel what waits for the device.
        public static let cancel = "DC15"
        /// Ask this person again about what the admin brings.
        public static let askAgain = "DC22"
    }

    /// Paste on a device.
    public enum PS {
        public static let name = "PS"
        /// The text goes there.
        public static let paste = "PS1"
        /// The files go there.
        public static let files = "PS3"
    }

    /// The copies of the group.
    public enum GC {
        public static let name = "GC"
        /// The device keeps a copy.
        public static let keep = "GC1"
        /// The device erases its copy.
        public static let drop = "GC2"
    }

    /// Notices of the group.
    public enum NT {
        public static let name = "NT"
        /// The change of the main device was not the person's: the app says what it means and opens LV.
        public static let notMe = "NT2"
        /// Close the notice.
        public static let close = "NT9"
        /// Answer for the new device: open AD.
        public static let answer = "NT10"
        /// Erase the former recovery key from the YubiKey.
        public static let erase = "NT12.erase"
        /// The former recovery key is destroyed, or its YubiKey is gone.
        public static let gone = "NT12.gone"
        /// Move the group here: open MV.
        public static let move = "NT13"
        /// Open DC of the device.
        public static let device = "NT14"
    }

    /// Home.
    public enum HM {
        public static let name = "HM"
        /// Turn CBB off on this device.
        public static let off = "HM5"
        /// Turn CBB on.
        public static let on = "HM7"
        /// Sync over the internet, for the first time.
        public static let agree = "HM8.yes"
        /// Do not sync over the internet.
        public static let decline = "HM8.no"
        /// Turn sync over the internet on.
        public static let internetOn = "HM9.on"
        /// Turn it off.
        public static let internetOff = "HM9.off"
        /// Mute a device from its tile, or unmute it.
        public static let mute = "HM11"
    }

    /// Why it does not sync.
    public enum WH {
        public static let name = "WH"
        /// Turn CBB on.
        public static let on = "WH1"
        /// Turn sync over the internet on.
        public static let internetOn = "WH2"
        /// Open SV.
        public static let server = "WH3"
        /// The network this computer is on is the group's.
        public static let trust = "WH4"
        /// Bring the group back: open MV.
        public static let restore = "WH6"
        /// Update CBB.
        public static let update = "WH7"
        /// Leave the group: open LV.
        public static let leave = "WH12"
    }

    /// The server of the group.
    public enum SV {
        public static let name = "SV"
        /// The link of another server, scanned or pasted.
        public static let link = "SV2"
        /// Back to the project's own server.
        public static let project = "SV3"
        /// The group goes to that server.
        public static let change = "SV4"
        /// The server stays.
        public static let stay = "SV5"
    }
}
