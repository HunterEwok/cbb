// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBModel
import Foundation

/// What the iPhone app and the Mac app say when the group does not move to this
/// device, or a group is not made on it, by the code of the engine or of the shared logic. Nil for a code of
/// something else.
func moveText(_ failure: ApiFailure, _ bundle: Bundle) -> String? {
    switch failure.code {
    case "move/host": String(localized: "This device is the group's main device already.", bundle: bundle)
    case "move/key": String(localized: "This recovery key does not open the group.", bundle: bundle)
    case "move/used": String(localized: "This recovery key has moved the group already. Use the newer recovery key.", bundle: bundle)
    case "move/same_key": String(localized: "This is the same recovery key again. Give the one that the lost main device made.", bundle: bundle)
    case "move/removed":
        String(localized: "This device was removed from the group. Leave the group here, then use the recovery key again.", bundle: bundle)
    case "move/other":
        String(localized: "This device cannot take the group from this copy. Use a device that was off during the last move, or a new one.", bundle: bundle)
    case "move/damaged": String(localized: "The copy of the group is damaged.", bundle: bundle)
    case "move/changed": String(localized: "The group has changed. Look at its devices again.", bundle: bundle)
    case "process/stale": String(localized: "This has changed meanwhile. Look at it again.", bundle: bundle)
    case "move/no_copy":
        String(localized: "No copy of the group was found. Turn on another device of the group, then try again.", bundle: bundle)
    case "move/going": String(localized: "The group is moving to this device. Try again in a moment.", bundle: bundle)
    case "move/interrupted": String(localized: "This was interrupted, and the group did not move. Begin again.", bundle: bundle)
    case "create/interrupted":
        String(localized: "This was interrupted, and no group was made. Destroy the recovery key, and begin again.", bundle: bundle)
    case "recovery/sheet":
        String(localized: "This is not a recovery key of CBB, or it has a mistake. Check it against the sheet.", bundle: bundle)
    case "recovery/card": cardText(.of(message: failure.message, details: failure.error.details), bundle)
    #if os(iOS)
    case "recovery/no_card": String(localized: "No YubiKey was held to the phone or plugged in. Try again.", bundle: bundle)
    case "recovery/no_nfc":
        String(localized: "This device cannot read a YubiKey over NFC. Plug the YubiKey into the USB-C port, or use the printed sheet.", bundle: bundle)
    #endif
    case "screens/panic", "screens/bytes":
        String(localized: "Something in CBB broke, and the screen closed. Open it again.", bundle: bundle)
    case "host/unreachable": String(localized: "CBB did not answer. Try again.", bundle: bundle)
    case "owner/declined": String(localized: "You did not confirm it, so nothing changed.", bundle: bundle)
    default: nil
    }
}

/// What a YubiKey with a recovery key refused.
func cardText(_ failure: RecoveryCard.Failure, _ bundle: Bundle) -> String {
    switch failure.kind {
    case .wrongPIN: String(localized: "Wrong PIN. Tries left before the YubiKey blocks it: \(failure.left).", bundle: bundle)
    case .blocked: String(localized: "The YubiKey's PIN is blocked. Unblock it with its PUK in Yubico Authenticator, then try again.", bundle: bundle)
    case .oldFirmware: String(localized: "This YubiKey is older than firmware 5.3, which the recovery key needs. Use the printed sheet instead.", bundle: bundle)
    case .noKey: String(localized: "This YubiKey holds no recovery key.", bundle: bundle)
    case .holdsOne: String(localized: "This YubiKey holds this group's recovery key already.", bundle: bundle)
    case .noFreeSlot: String(localized: "Every place for keys on this YubiKey is in use. Use another YubiKey or the sheet.", bundle: bundle)
    case .twoSlots: String(localized: "This YubiKey holds two recovery keys for this group. Use the sheet instead.", bundle: bundle)
    case .managementKey: String(localized: "The app cannot use this YubiKey's management key. Use the printed sheet instead.", bundle: bundle)
    #if os(iOS)
    case .card where YubiKeyNfc.available:
        String(localized: "The YubiKey did not answer as expected. Hold it still to the phone and try again.", bundle: bundle)
    #endif
    case .card: String(localized: "The YubiKey did not answer as expected. Plug it in again and try again.", bundle: bundle)
    }
}

/// What becomes of the recovery key that moved the group here (docs/apps.md,
/// "Notices"), for the iPhone app and the Mac app. Nil for a notice of
/// something else.
func usedKeyText(_ kind: String, _ args: [String: String], _ bundle: Bundle) -> String? {
    switch kind {
    case "last_recovery_key":
        return String(localized: "Keep the recovery key you used: no other phone or computer of the group has the new copy of the group yet.", bundle: bundle)
    case "former_recovery_key":
        let has = args["name"].map { String(localized: "\($0) has the new copy of the group.", bundle: bundle) + " " } ?? ""
        guard let card = args["yubikey"] else {
            return has + String(localized: "The recovery key you used is not needed any more. Destroy its sheet.", bundle: bundle)
        }
        return has + String(localized: "The recovery key you used is not needed any more. It is still on the YubiKey \(card).", bundle: bundle)
    default:
        return nil
    }
}
