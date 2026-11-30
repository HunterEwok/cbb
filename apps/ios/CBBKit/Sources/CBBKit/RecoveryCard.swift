// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation

/// A connection to a smart card, as the app gets one over NFC
/// (NFCISO7816Tag): transmit sends one APDU and returns the answer with its
/// status word last.
public protocol SmartCard: AnyObject {
    func transmit(_ apdu: Data) throws -> Data
}

/// The group's recovery secret on a YubiKey (docs/protocol.md, "The recovery
/// key on a YubiKey (0.6)"): the engine speaks PIV through the host's
/// `transmit` (docs/api.md) and the app only carries each APDU to the card.
/// The root phone seals the sheet's secret onto the card; a phone in the
/// group opens it with the PIN to change the root. This names what the core
/// refuses, as the Kotlin kit's RecoveryCard does.
public enum RecoveryCard {
    public enum Kind: Sendable, Equatable {
        /// The PIN is wrong; Failure.left says how many tries are left.
        case wrongPIN
        /// The PIN is blocked: the card's PUK unblocks it.
        case blocked
        /// The card is older than firmware 5.3 or no YubiKey 5.
        case oldFirmware
        /// The card holds no recovery key of cbb.
        case noKey
        /// The card holds this group's recovery key already, which is never sealed again.
        case holdsOne
        /// Every retired PIV slot of the card is in use.
        case noFreeSlot
        /// The card holds two recovery keys for the group, and cbb does not choose.
        case twoSlots
        /// The card's management key is one the app cannot use.
        case managementKey
        /// The card left, refused, or its answer does not parse.
        case card
    }

    /// The core's refusal, with what the app says of it.
    public struct Failure: Error, CustomStringConvertible {
        public let kind: Kind
        public let message: String
        public let details: String
        /// The PIN's tries left after .wrongPIN.
        public var left = 0
        public var description: String { details.isEmpty ? "yubikey: \(message)" : "yubikey: \(message): \(details)" }

        public init(kind: Kind, message: String, details: String = "", left: Int = 0) {
            (self.kind, self.message, self.details, self.left) = (kind, message, details, left)
        }

        /// The kind of the core's message (member/src/piv.rs and piv/recovery.rs).
        public static func of(message m: String, details: String) -> Failure {
            var f = Failure(kind: .card, message: m, details: details)
            if m.contains("wrong PIN") {
                f = Failure(kind: .wrongPIN, message: m, details: details)
                f.left = Int(m.split(separator: ";").last?.split(separator: " ").first { Int($0) != nil } ?? "") ?? 0
            } else if m.contains("PIN is blocked") {
                f = Failure(kind: .blocked, message: m, details: details)
            } else if m.contains("firmware 5.3") {
                f = Failure(kind: .oldFirmware, message: m, details: details)
            } else if m.contains("holds no recovery key") {
                f = Failure(kind: .noKey, message: m, details: details)
            } else if m.contains("already holds this group's recovery key") {
                f = Failure(kind: .holdsOne, message: m, details: details)
            } else if m.contains("retired PIV slot") {
                f = Failure(kind: .noFreeSlot, message: m, details: details)
            } else if m.contains("two recovery keys") || m.contains("more than one group") {
                f = Failure(kind: .twoSlots, message: m, details: details)
            } else if m.contains("management key") {
                f = Failure(kind: .managementKey, message: m, details: details)
            }
            return f
        }
    }
}
