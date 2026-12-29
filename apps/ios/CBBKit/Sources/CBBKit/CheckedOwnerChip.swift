// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#if canImport(LocalAuthentication)
import Foundation
import LocalAuthentication

/// The chip of a phone whose app asks its person before it calls the engine:
/// a signature takes the check they passed (docs/bus-owner.md, "An owner key
/// born in the chip"), and so does the key that the closure of the group is
/// sealed to (`OwnerKey`). So one check does for both. Without a check there is
/// no signature.
public struct CheckedOwnerChip: OwnerChip {
    public final class Confirmation: ChipConfirmation, @unchecked Sendable {
        let context: LAContext?

        init(_ context: LAContext?) { self.context = context }

        public func ask(_: String, _ answered: @escaping @Sendable (ChipFailure?) -> Void) {
            answered(context == nil ? .failed(.own("the owner key signs only for an action the person asked for")) : nil)
        }

        /// The app ends its check itself.
        public func forget() {}
    }

    private let check: @Sendable () -> LAContext?

    /// `check` gives the check that the person passed last, while it lasts.
    public init(_ check: @escaping @Sendable () -> LAContext?) { self.check = check }

    /// What the system says about a device that has no such chip.
    private static var old: ChipCause { .own("such keys need iOS 26") }

    public func make() throws -> ChipKey {
        #if (os(iOS) || os(macOS)) && compiler(>=6.2)
        if #available(iOS 26.0, macOS 26.0, *) { return try SecureEnclaveOwnerChip().make() }
        #endif
        throw ChipFailure.unsupported(Self.old)
    }

    public func confirmation() -> Confirmation { Confirmation(check()) }

    public func signer(_ reference: Data, _ confirmation: Confirmation) throws -> (Data) throws -> Data {
        #if (os(iOS) || os(macOS)) && compiler(>=6.2)
        if #available(iOS 26.0, macOS 26.0, *) {
            // ask() refuses before anything is signed without a check.
            return try SecureEnclaveOwnerChip().signer(reference, .init(confirmation.context ?? LAContext()))
        }
        #endif
        throw ChipFailure.unsupported(Self.old)
    }

    public func trial() throws {
        #if (os(iOS) || os(macOS)) && compiler(>=6.2)
        if #available(iOS 26.0, macOS 26.0, *) { return try SecureEnclaveOwnerChip().trial() }
        #endif
        throw ChipFailure.unsupported(Self.old)
    }
}
#endif
