// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The tests of cbb-owner-key (apps/macos/OwnerKeyTests) take this file and
// the sources beside them, without the kit.
#if canImport(CBBKit)
@testable import CBBKit
#endif
import Foundation

/// A chip in memory: what it answers, and what it was asked.
final class FakeOwnerChip: OwnerChip, @unchecked Sendable {
    final class Confirmation: ChipConfirmation, @unchecked Sendable {
        fileprivate let chip: FakeOwnerChip
        fileprivate(set) var forgotten = false
        fileprivate var confirmed = false

        init(_ chip: FakeOwnerChip) { self.chip = chip }

        func ask(_ reason: String, _ answered: @escaping @Sendable (ChipFailure?) -> Void) {
            let answer: @Sendable (ChipFailure?) -> Void = { [self] failure in
                chip.lock.withLock { confirmed = failure == nil }
                answered(failure)
            }
            let person = chip.lock.withLock { () -> Person in
                chip.reasons.append(reason)
                if case .silent = chip.person { chip.waiting.append(answer) }
                return chip.person
            }
            switch person {
            case .confirms: answer(nil)
            case .says(let failure): answer(failure)
            case .silent: break
            }
        }

        func forget() { chip.lock.withLock { forgotten = true } }
    }

    enum Person { case confirms, says(ChipFailure), silent }

    fileprivate let lock = NSLock()
    private var number: UInt8 = 0
    /// The answers of the silent person, for the test to give.
    private(set) var waiting: [@Sendable (ChipFailure?) -> Void] = []
    /// What the person was asked, one for each question.
    private(set) var reasons: [String] = []
    private(set) var signed: [Data] = []
    var person = Person.confirms
    /// The error of make and of signing.
    var broken: Error?
    /// The errors of the next signatures, before the chip signs again.
    var refusals: [Error] = []
    /// The error of a trial key, and how many were made.
    var trialError: Error?
    private(set) var trials = 0
    var publicKeyLength = 2592
    var signatureLength = 4627
    /// The keys it has.
    private(set) var keys: Set<Data> = []

    func make() throws -> ChipKey {
        if let broken { throw broken }
        number += 1
        let reference = Data([number])
        keys.insert(reference)
        return ChipKey(reference: reference, publicKey: Data(repeating: number, count: publicKeyLength))
    }

    func lose(_ reference: Data) { keys.remove(reference) }

    func confirmation() -> Confirmation { Confirmation(self) }

    func trial() throws {
        trials += 1
        if let trialError { throw trialError }
    }

    func signer(_ reference: Data, _ confirmation: Confirmation) throws -> (Data) throws -> Data {
        guard keys.contains(reference) else { throw ChipFailure.lost(.own("no key")) }
        return { [self] bytes in
            if let broken { throw broken }
            if !refusals.isEmpty { throw refusals.removeFirst() }
            let live = lock.withLock { () -> Bool in
                signed.append(bytes)
                return confirmation.confirmed && !confirmation.forgotten
            }
            guard live else { throw ChipFailure.failed(.own("signed without the person")) }
            return Data(repeating: reference[reference.startIndex], count: signatureLength)
        }
    }
}
