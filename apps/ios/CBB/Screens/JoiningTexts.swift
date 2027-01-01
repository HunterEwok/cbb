// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBModel
import Foundation

/// What the iPhone app and the Mac app say when a device does not join, by the
/// code of the engine or of the shared logic. Nil for a code of something else.
func joiningText(_ failure: ApiFailure, _ bundle: Bundle) -> String? {
    switch failure.code {
    case "join/not_code": String(localized: "This is not a code of CBB.", bundle: bundle)
    case "join/newer": String(localized: "This code is of a newer version of CBB. Update CBB on this device.", bundle: bundle)
    case "join/digits": String(localized: "These are not the digits of a new device. Type all that it shows.", bundle: bundle)
    case "join/own_code": String(localized: "This is the code of a new device. Scan it with a device that is in the group.", bundle: bundle)
    case "join/group_code": String(localized: "This is the code of a group. Scan it with the new device.", bundle: bundle)
    case "join/watch": String(localized: "Only the iPhone this watch is paired with can add it.", bundle: bundle)
    case "join/watch_main": String(localized: "Only the main device adds a watch.", bundle: bundle)
    case "join/digits_wrong": String(localized: "Other digits were typed on the main device. Show new digits here.", bundle: bundle)
    case "join/digits_late": String(localized: "These digits are over. Show new digits here.", bundle: bundle)
    case "join/digits_tried": String(localized: "Wrong digits were typed too often. Show new digits here.", bundle: bundle)
    case "join/wrong_digits": String(localized: "These are not the digits of the new device. Show new digits on it, and type them here.", bundle: bundle)
    case "join/refused": String(localized: "The person at the main device did not let this device in.", bundle: bundle)
    case "join/invite_over": String(localized: "This invitation is no longer valid. Ask for a new one.", bundle: bundle)
    case "join/invite_late": String(localized: "The time of this invitation is over. Ask for a new one.", bundle: bundle)
    case "join/invite_used": String(localized: "Another device used this invitation first. Tell the person who invited you, and ask for a new one.", bundle: bundle)
    case "join/invite_refused": String(localized: "The device was not let in, and the invitation is no longer valid. Make a new one.", bundle: bundle)
    case "join/invite_ended": String(localized: "The invitation is no longer valid: this device uses another server now, or none. Make a new one.", bundle: bundle)
    case "away/off": String(localized: "Sync over the internet is off on this device. Turn it on to invite from another network.", bundle: bundle)
    case "away/not_yet": String(localized: "This device has not reached the group's server yet. Try again in a moment.", bundle: bundle)
    case "server/another": String(localized: "Another server answered in place of the group's. Try again from another network.", bundle: bundle)
    case "server/old_http": String(localized: "The server does not support HTTP/2. If it is your own, turn on HTTP/2 in the web server in front of it.", bundle: bundle)
    case "server/certificate": String(localized: "Apple Watch does not accept the certificate of the group's server.", bundle: bundle)
    case "server/full", "share/full", "mailbox/full", "mailbox/busy": String(localized: "The group's server has no room now. Try again later.", bundle: bundle)
    case let c where c.hasPrefix("server/"): String(localized: "The group's server did not answer. Check that this device is online, then try again.", bundle: bundle)
    case "join/lost": String(localized: "The main device is out of reach. Add this device once more.", bundle: bundle)
    case "join/no_answer": String(localized: "The main device did not answer. Show a new code on it, then try again.", bundle: bundle)
    case "join/late": String(localized: "No device joined in time. Add the device again.", bundle: bundle)
    case "join/tried": String(localized: "The code was wrong too often. Add the device again.", bundle: bundle)
    case "join/not_saved": String(localized: "This device could not save the request of the new one. Check its disk, then add the device again.", bundle: bundle)
    case "join/unfinished": String(localized: "The device is in the group, but it did not get all it needs. Remove it, and add it again.", bundle: bundle)
    case "join/strange_network": String(localized: "This computer is on a network that is none of the group's. New devices there cannot find it.", bundle: bundle)
    case "join/no_network": String(localized: "This device is on no local network where others reach it. Connect it to the network of the other device.", bundle: bundle)
    case "join/not_invite": String(localized: "This is not a CBB invitation.", bundle: bundle)
    case "join/file": String(localized: "CBB could not read this file.", bundle: bundle)
    case "join/interrupted": String(localized: "This was interrupted. Begin again.", bundle: bundle)
    case "join/carrying": String(localized: "The main device still has the code you sent before.", bundle: bundle)
    case "join/main_busy": String(localized: "Another device is being added on the main device. Finish that there, then try again.", bundle: bundle)
    case "join/main_refused": String(localized: "The person at the main device did not let the new device in.", bundle: bundle)
    case "join/main_late": String(localized: "The new device was not added in time. Check that it is on the same network as the main device, then add it again.", bundle: bundle)
    case "join/main_away": String(localized: "The main device was out of reach. Open CBB on it, then add the device again.", bundle: bundle)
    case "join/main_not_saved": String(localized: "The main device could not save the request. Check its disk, then add the device again.", bundle: bundle)
    case "join/main_ended": String(localized: "The request was closed on the main device. Add the device again.", bundle: bundle)
    case "join/main_old": String(localized: "Update CBB on the main device to add devices from this one.", bundle: bundle)
    case "join/main_failed": String(localized: "The main device did not take the code. Add the device again.", bundle: bundle)
    case "join/main_restarted": String(localized: "CBB on the main device started again. Look there whether the device was added.", bundle: bundle)
    case "join/request_over": String(localized: "This request is over. Add the device again.", bundle: bundle)
    default: nil
    }
}
