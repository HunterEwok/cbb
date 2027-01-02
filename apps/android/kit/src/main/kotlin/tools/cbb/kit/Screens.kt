// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Written by go run ./tools/screens from screens/names.json; do not edit.

package tools.cbb.kit

/** The names of the screens and their buttons, by the rows of docs/scenario.md. */
object Screens {
    /** Move the group to this device. */
    object MV {
        const val name = "MV"

        /** Try again when nothing began. */
        const val retry = "MV0.retry"

        /** The keys of the group may lie in a file. */
        const val keysInFile = "MV0.file"

        /** The recovery key, scanned or typed. */
        const val keySheet = "MV1.sheet"

        /** The recovery key on a YubiKey. */
        const val keyCard = "MV1.card"

        /** A device stays or is removed. */
        const val device = "MV4"

        /** On with these devices. */
        const val devicesNext = "MV5"

        /** The new key is on a sheet. */
        const val newKeySaved = "MV6.saved"

        /** The new key goes to a YubiKey. */
        const val newKeyCard = "MV6.card"

        /** On without the new key. */
        const val newKeySkip = "MV6.skip"

        /** The move after the devices were shown again. */
        const val moveAgain = "MV6.again"

        /** Leave, with nothing changed. */
        const val cancel = "MV7"

        /** The key that an earlier move made, scanned or typed. */
        const val earlierSheet = "MV10.sheet"

        /** The key that an earlier move made, on a YubiKey. */
        const val earlierCard = "MV10.card"
    }

    /** Create a group. */
    object CR {
        const val name = "CR"

        /** Make the keys of the group. */
        const val create = "CR1"

        /** The keys of the group may lie in a file. */
        const val keysInFile = "CR1.file"

        /** Leave, without a group. */
        const val cancel = "CR1.cancel"

        /** The recovery key goes to a YubiKey. */
        const val keyCard = "CR3"

        /** The recovery key is on a sheet. */
        const val keySaved = "CR4"

        /** On without the recovery key. */
        const val keySkip = "CR5"
    }

    /** Leave the group. */
    object LV {
        const val name = "LV"

        /** Leave the group. */
        const val leave = "LV1"

        /** Close the group for every device. */
        const val close = "LV2"

        /** Leave the group to the others, without closing it. */
        const val leaveOpen = "LV7"
    }

    /** Join a group. */
    object JN {
        const val name = "JN"

        /** Show this device's own code. */
        const val ownCode = "JN4"

        /** Read the code of the main device with the camera. */
        const val scan = "JN6.scan"

        /** The code of the main device, scanned or typed. */
        const val code = "JN6.code"

        /** Show other digits. */
        const val newDigits = "JN8"

        /** Try again. */
        const val again = "JN10"
    }

    /** Join by an invitation. */
    object JI {
        const val name = "JI"

        /** Read the invitation with the camera. */
        const val scan = "JI1.scan"

        /** The invitation, scanned, pasted or from a file. */
        const val code = "JI1.code"

        /** Do not join. */
        const val decline = "JI4"

        /** Join by the invitation. */
        const val join = "JI5"

        /** Try again. */
        const val again = "JI7"
    }

    /** Add a device. */
    object AD {
        const val name = "AD"

        /** Read the code of the new device with the camera. */
        const val scan = "AD1"

        /** The code or the digits of the new device. */
        const val code = "AD2"

        /** Let the device in. */
        const val add = "AD3"

        /** Do not let it in. */
        const val refuse = "AD4"

        /** Show this device's own code. */
        const val ownCode = "AD5"

        /** Open again. */
        const val again = "AD8"

        /** The network this computer is on is the group's. */
        const val trust = "AD12"

        /** Send the code to the main device. */
        const val send = "AD13"
    }

    /** Send an invitation. */
    object IN {
        const val name = "IN"

        /** Let the device in. */
        const val accept = "IN5"

        /** Do not let it in, which ends the invitation. */
        const val decline = "IN6.decline"

        /** Make a new invitation. */
        const val again = "IN6.again"
    }

    /** Files that came, and files on their way. */
    object FL {
        const val name = "FL"

        /** Open the files that came. */
        const val open = "FL1"

        /** Save to Files: the files are in the folder that the person chose. */
        const val saved = "FL2"

        /** Save to Photos: the images and videos are there. */
        const val photos = "FL3"

        /** Hand the files to another app. */
        const val share = "FL4"

        /** Delete the files. */
        const val delete = "FL5"

        /** Close the files; they go on waiting. */
        const val close = "FL6"

        /** Send again what did not go. */
        const val sendAgain = "FL9.again"

        /** Do not send it. */
        const val drop = "FL9.drop"

        /** Send the files chosen for a device. */
        const val send = "FL10"
    }

    /** Choose the device for files that another app shared. */
    object SF {
        const val name = "SF"

        /** The files go to this device. */
        const val device = "SF2"
    }

    /** The card of a device. */
    object DC {
        const val name = "DC"

        /** The device gets a new name. */
        const val rename = "DC1"

        /** Its copies reach no device of the group. */
        const val mute = "DC2"

        /** Its copies reach the group again. */
        const val unmute = "DC3"

        /** Paste on the device: open PS. */
        const val paste = "DC4"

        /** Run a quick action there. */
        const val action = "DC5"

        /** Turn every quick action off there. */
        const val actionsOff = "DC5.off"

        /** Make it an admin. */
        const val makeAdmin = "DC6"

        /** Remove admin rights. */
        const val takeAdmin = "DC7"

        /** Send files to it: the files go with FL10. */
        const val sendFiles = "DC8"

        /** Remove it from the group. */
        const val remove = "DC12"

        /** Cancel what waits for the device. */
        const val cancel = "DC15"

        /** Ask this person again about what the admin brings. */
        const val askAgain = "DC22"
    }

    /** Paste on a device. */
    object PS {
        const val name = "PS"

        /** The text goes there. */
        const val paste = "PS1"

        /** The files go there. */
        const val files = "PS3"
    }

    /** The copies of the group. */
    object GC {
        const val name = "GC"

        /** The device keeps a copy. */
        const val keep = "GC1"

        /** The device erases its copy. */
        const val drop = "GC2"
    }

    /** Notices of the group. */
    object NT {
        const val name = "NT"

        /** The change of the main device was not the person's: the app says what it means and opens LV. */
        const val notMe = "NT2"

        /** Close the notice. */
        const val close = "NT9"

        /** Answer for the new device: open AD. */
        const val answer = "NT10"

        /** Erase the former recovery key from the YubiKey. */
        const val erase = "NT12.erase"

        /** The former recovery key is destroyed, or its YubiKey is gone. */
        const val gone = "NT12.gone"

        /** Move the group here: open MV. */
        const val move = "NT13"

        /** Open DC of the device. */
        const val device = "NT14"
    }

    /** Home. */
    object HM {
        const val name = "HM"

        /** Turn CBB off on this device. */
        const val off = "HM5"

        /** Turn CBB on. */
        const val on = "HM7"

        /** Sync over the internet, for the first time. */
        const val agree = "HM8.yes"

        /** Do not sync over the internet. */
        const val decline = "HM8.no"

        /** Turn sync over the internet on. */
        const val internetOn = "HM9.on"

        /** Turn it off. */
        const val internetOff = "HM9.off"

        /** Mute a device from its tile, or unmute it. */
        const val mute = "HM11"
    }

    /** Why it does not sync. */
    object WH {
        const val name = "WH"

        /** Turn CBB on. */
        const val on = "WH1"

        /** Turn sync over the internet on. */
        const val internetOn = "WH2"

        /** Open SV. */
        const val server = "WH3"

        /** The network this computer is on is the group's. */
        const val trust = "WH4"

        /** Bring the group back: open MV. */
        const val restore = "WH6"

        /** Update CBB. */
        const val update = "WH7"

        /** Leave the group: open LV. */
        const val leave = "WH12"
    }

    /** The server of the group. */
    object SV {
        const val name = "SV"

        /** The link of another server, scanned or pasted. */
        const val link = "SV2"

        /** Back to the project's own server. */
        const val project = "SV3"

        /** The group goes to that server. */
        const val change = "SV4"

        /** The server stays. */
        const val stay = "SV5"
    }
}
