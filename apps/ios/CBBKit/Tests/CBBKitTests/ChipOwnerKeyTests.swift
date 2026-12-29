// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

@testable import CBBKit
import Foundation
import XCTest
#if canImport(LocalAuthentication)
import CryptoKit
import LocalAuthentication
#endif

/// The owner key born in a chip (ChipOwnerKey), with a chip in memory.
final class ChipOwnerKeyTests: XCTestCase {
    private typealias Owner = ChipOwnerKey<FakeOwnerChip>

    /// The time the tests set.
    private final class Clock: @unchecked Sendable {
        private let lock = NSLock()
        private var at = ContinuousClock.now
        var now: ContinuousClock.Instant { lock.withLock { at } }
        func pass(_ time: Duration) { lock.withLock { at += time } }
    }

    /// The answers of one signature: there is to be one.
    private final class Answers: @unchecked Sendable {
        private let lock = NSLock()
        private var all: [Result<Owner.Signed, ChipFailure>] = []
        let came = XCTestExpectation(description: "an answer")
        var count: Int { lock.withLock { all.count } }
        var signed: Owner.Signed? { lock.withLock { try? all.first?.get() } }
        var failure: ChipFailure? {
            lock.withLock { if case let .failure(f)? = all.first { f } else { nil } }
        }
        func take(_ r: Result<Owner.Signed, ChipFailure>) {
            lock.withLock { all.append(r) }
            came.fulfill()
        }
    }

    private let chip = FakeOwnerChip()
    private let clock = Clock()
    private lazy var owner = Owner(chip, now: { [clock] in clock.now })

    private func begin(_ bytes: Data, _ reference: Data, again: Bool = false, reason: String = "change the group") -> Answers {
        let a = Answers()
        owner.sign(bytes, with: reference, reason: reason, askAgain: again) { a.take($0) }
        return a
    }

    private func sign(_ bytes: Data, _ reference: Data, again: Bool = false) -> Answers {
        let a = begin(bytes, reference, again: again)
        wait(for: [a.came], timeout: 10)
        return a
    }

    private func begin(_ reference: Data) -> Answers { begin(Data([1, 2, 3]), reference) }

    private func sign(_ reference: Data, again: Bool = false) -> Answers { sign(Data([1, 2, 3]), reference, again: again) }

    /// Waits until the person was asked count times.
    private func asked(_ count: Int) {
        let there = XCTNSPredicateExpectation(predicate: NSPredicate { [chip] _, _ in chip.reasons.count == count }, object: nil)
        wait(for: [there], timeout: 10)
    }

    func testANewKeySignsWhatItIsGivenAfterThePerson() throws {
        let key = try owner.make()
        XCTAssertEqual(key.publicKey.count, 2592)
        XCTAssertEqual(chip.reasons, [], "making a key asks nobody")
        let bytes = Data((0..<65536).map { UInt8(truncatingIfNeeded: $0) })
        let a = sign(bytes, key.reference)
        XCTAssertEqual(a.signed?.signature.count, 4627)
        XCTAssertEqual(chip.signed, [bytes], "no hash and no prefix")
        XCTAssertEqual(chip.reasons, ["change the group"])
        XCTAssertEqual(a.signed?.confirmation.forgotten, false, "the closure is sealed with the same confirmation")
    }

    func testOneConfirmationServesThirtySeconds() throws {
        let key = try owner.make().reference
        let first = sign(key)
        clock.pass(.milliseconds(29_999))
        XCTAssertTrue(sign(key).signed?.confirmation === first.signed?.confirmation)
        XCTAssertEqual(chip.reasons.count, 1)
        clock.pass(.milliseconds(1))
        XCTAssertNotNil(sign(key).signed)
        XCTAssertEqual(chip.reasons.count, 2)
        XCTAssertEqual(first.signed?.confirmation.forgotten, true)
    }

    func testMakingAGroupAsksAlsoWithinTheTime() throws {
        let key = try owner.make().reference
        let first = sign(key)
        XCTAssertNotNil(sign(key, again: true).signed)
        XCTAssertEqual(chip.reasons.count, 2)
        XCTAssertEqual(first.signed?.confirmation.forgotten, true)
        XCTAssertNotNil(sign(key).signed)
        XCTAssertEqual(chip.reasons.count, 2, "the new one serves on")
    }

    /// Nothing asks for the confirmation any more, and it still goes.
    func testTheConfirmationIsForgottenByItself() throws {
        let over = expectation(description: "its time is over")
        let owner = Owner(chip, lasts: .milliseconds(50), expired: { over.fulfill() })
        let a = Answers()
        try owner.sign(Data([1]), with: owner.make().reference, reason: "r", askAgain: false) { a.take($0) }
        wait(for: [a.came, over], timeout: 10)
        XCTAssertEqual(a.signed?.confirmation.forgotten, true)
    }

    func testAForgottenConfirmationServesNoMore() throws {
        let key = try owner.make().reference
        let first = sign(key)
        owner.forgetConfirmation()
        XCTAssertEqual(first.signed?.confirmation.forgotten, true)
        XCTAssertNotNil(sign(key).signed)
        XCTAssertEqual(chip.reasons.count, 2)
    }

    func testAPersonWhoDeclines() throws {
        let key = try owner.make().reference
        chip.person = .says(.declined)
        XCTAssertEqual(sign(key).failure, .declined)
        XCTAssertEqual(chip.signed, [])
        chip.person = .confirms
        XCTAssertNotNil(sign(key).signed)
        XCTAssertEqual(chip.reasons.count, 2, "a refusal is no confirmation")
    }

    func testAKeyThatIsGoneAsksNobody() throws {
        let key = try owner.make().reference
        chip.lose(key)
        XCTAssertEqual(sign(key).failure, .lost(.own("no key")))
        XCTAssertEqual(chip.reasons, [])
    }

    func testAChipThatCannotIsToldFromOneThatFails() throws {
        let cause = ChipCause(type: "t", code: 5, message: "m")
        for failure in [ChipFailure.unsupported(cause), .failed(cause)] {
            chip.broken = failure
            XCTAssertThrowsError(try owner.make()) { XCTAssertEqual($0 as? ChipFailure, failure) }
        }
        chip.broken = NSError(domain: "system", code: -25300)
        XCTAssertThrowsError(try owner.make()) { error in
            guard case let .failed(c)? = error as? ChipFailure else { return XCTFail("\(error)") }
            XCTAssertEqual(c.type, "system")
            XCTAssertEqual(c.code, -25300)
        }
        let none = ChipOwnerKey(NoOwnerChip(cause))
        XCTAssertThrowsError(try none.make()) { XCTAssertEqual($0 as? ChipFailure, .unsupported(cause)) }
    }

    /// A system without such keys says so to every call, and asks nobody.
    func testASystemWithoutSuchKeys() {
        let cause = ChipCause(type: "t", code: 5, message: "m")
        let chip = NoOwnerChip(cause)
        XCTAssertThrowsError(try chip.trial()) { XCTAssertEqual($0 as? ChipFailure, .unsupported(cause)) }
        let answered = expectation(description: "an answer")
        ChipOwnerKey(chip).sign(Data([1]), with: Data([2]), reason: "r", askAgain: false) { result in
            if case let .failure(f) = result { XCTAssertEqual(f, .unsupported(cause)) } else { XCTFail("signed") }
            answered.fulfill()
        }
        wait(for: [answered], timeout: 10)
        let asked = expectation(description: "the person's answer")
        let confirmation = chip.confirmation()
        confirmation.ask("r") { failure in
            XCTAssertEqual(failure, .declined)
            asked.fulfill()
        }
        wait(for: [asked], timeout: 10)
        confirmation.forget()
    }

    /// A signature that fails takes its confirmation with it.
    func testAFailedSignature() throws {
        let key = try owner.make().reference
        XCTAssertNotNil(sign(key).signed)
        chip.broken = NSError(domain: "system", code: 1)
        guard case let .failed(c)? = sign(key).failure else { return XCTFail("no failure") }
        XCTAssertEqual(c.type, "system")
        chip.broken = nil
        XCTAssertNotNil(sign(key).signed)
        XCTAssertEqual(chip.reasons.count, 2)
    }

    func testLengths() throws {
        let key = try owner.make().reference
        guard case .failed? = sign(Data(count: 65537), key).failure else { return XCTFail("too many bytes") }
        XCTAssertEqual(chip.reasons, [])
        chip.signatureLength = 4626
        guard case .unsupported? = sign(key).failure else { return XCTFail("a short signature") }
        chip.publicKeyLength = 1952
        XCTAssertThrowsError(try owner.make()) { error in
            guard case .unsupported? = error as? ChipFailure else { return XCTFail("\(error)") }
        }
    }

    func testCancelAnswersAtOnceAndTheLateAnswerGoesNowhere() throws {
        let key = try owner.make().reference
        chip.person = .silent
        let a = begin(key)
        asked(1)
        owner.cancel()
        wait(for: [a.came], timeout: 10)
        XCTAssertEqual(a.failure, .declined)
        chip.waiting[0](nil)
        chip.waiting[0](nil)
        chip.person = .confirms
        XCTAssertNotNil(sign(key).signed)
        XCTAssertEqual(a.count, 1)
        XCTAssertEqual(chip.signed.count, 1, "nothing was signed for the late answer")
        XCTAssertEqual(chip.reasons.count, 2, "the late answer confirms nothing")
        owner.cancel()
    }

    func testOneSignatureAtATime() throws {
        let key = try owner.make().reference
        chip.person = .silent
        let a = begin(key)
        asked(1)
        guard case .failed? = sign(key).failure else { return XCTFail("a second one began") }
        XCTAssertEqual(a.count, 0)
        chip.waiting[0](nil)
        wait(for: [a.came], timeout: 10)
        XCTAssertNotNil(a.signed)
        XCTAssertEqual(chip.reasons.count, 1)
    }

    /// A refusal that may mean a key of another chip: a trial key tells.
    func testARefusalInDoubtIsTriedWithAnotherKey() throws {
        let key = try owner.make().reference
        let doubt = ChipDoubt(ChipCause(type: "t", code: -3, message: "m"))
        chip.refusals = [doubt, doubt]
        XCTAssertEqual(sign(key).failure, .lost(ChipCause(type: "t", code: -3, message: "m; a trial key of this chip signed")))
        XCTAssertEqual(chip.trials, 1)
        // The chip signs nothing now: the key may be there.
        chip.refusals = [doubt]
        chip.trialError = ChipCause(type: "u", code: 5, message: "locked")
        guard case let .failed(cause)? = sign(key).failure else { return XCTFail("no failure") }
        XCTAssertEqual(cause.type, "t")
        XCTAssertEqual(cause.code, -3)
        XCTAssertTrue(cause.message.hasPrefix("m; a trial key did not sign either: "), cause.message)
        // It refused for a moment only.
        chip.refusals = [doubt]
        chip.trialError = nil
        XCTAssertNotNil(sign(key).signed)
        XCTAssertEqual(chip.trials, 3)
        // The second refusal says what it is.
        chip.refusals = [doubt, ChipFailure.declined]
        XCTAssertEqual(sign(key).failure, .declined)
        // Any other error needs no trial.
        chip.refusals = [doubt.cause]
        guard case .failed? = sign(key).failure else { return XCTFail("no failure") }
        XCTAssertEqual(chip.trials, 4)
    }

    #if (os(iOS) || os(macOS)) && compiler(>=6.2)
    /// The one refusal in doubt, by both of its codes.
    @available(iOS 26.0, macOS 26.0, *)
    func testWhichRefusalIsInDoubt() {
        let doubt = { (domain: String, code: Int, info: [String: Any]) in
            SecureEnclaveOwnerChip.doubt(NSError(domain: domain, code: code, userInfo: info))
        }
        XCTAssertEqual(doubt("CryptoTokenKit", -3, ["AKSError": -536_362_989])?.cause.code, -3)
        XCTAssertNil(doubt("CryptoTokenKit", -3, ["AKSError": -536_362_988]))
        XCTAssertNil(doubt("CryptoTokenKit", -3, [:]))
        XCTAssertNil(doubt("CryptoTokenKit", -2, ["AKSError": -536_362_989]))
        XCTAssertNil(doubt(NSOSStatusErrorDomain, -3, ["AKSError": -536_362_989]))
    }

    /// The person's refusal is told from a fault, as of OwnerKey.
    @available(iOS 26.0, macOS 26.0, *)
    func testWhatARefusalOfTheSystemMeans() {
        let failure = { (domain: String, code: Int) in SecureEnclaveOwnerChip.failure(NSError(domain: domain, code: code)) }
        for code in [LAError.Code.userCancel, .userFallback, .appCancel, .systemCancel, .authenticationFailed] {
            XCTAssertEqual(failure(LAError.errorDomain, code.rawValue), .declined, "\(code)")
        }
        XCTAssertEqual(failure(NSOSStatusErrorDomain, Int(errSecUserCanceled)), .declined)
        guard case let .failed(c) = failure(LAError.errorDomain, LAError.Code.notInteractive.rawValue) else { return XCTFail("no failure") }
        XCTAssertEqual(c.type, LAError.errorDomain)
        XCTAssertEqual(c.code, -1004)
    }

    /// A confirmation that was forgotten asks nobody any more and confirms
    /// nothing.
    @available(iOS 26.0, macOS 26.0, *)
    func testAForgottenConfirmationOfTheSystem() {
        let confirmation = SecureEnclaveOwnerChip().confirmation()
        confirmation.forget()
        let answered = expectation(description: "an answer")
        confirmation.ask("r") { failure in
            if case let .failed(c)? = failure { XCTAssertEqual(c.type, LAError.errorDomain) } else { XCTFail("\(String(describing: failure))") }
            answered.fulfill()
        }
        wait(for: [answered], timeout: 10)
    }

    /// The chip of the computer that runs the tests, if it has one: making a
    /// key asks nobody, and dropping it deletes it. Without a chip there is no
    /// key in software instead.
    @available(iOS 26.0, macOS 26.0, *)
    private func check<Chip: OwnerChip>(_ chip: Chip) {
        switch Result(catching: { try ChipOwnerKey(chip).make() }) {
        case let .success(key):
            XCTAssertTrue(SecureEnclave.isAvailable)
            XCTAssertFalse(key.reference.isEmpty)
        case let .failure(error):
            guard let failure = error as? ChipFailure else { return XCTFail("\(error)") }
            if case .unsupported = failure { return }
            XCTAssertTrue(SecureEnclave.isAvailable, "\(failure)")
        }
        if SecureEnclave.isAvailable { return }
        XCTAssertThrowsError(try chip.trial())
    }

    /// What names no key gives no signer.
    @available(iOS 26.0, macOS 26.0, *)
    func testTheChipOfThisComputer() {
        let chip = SecureEnclaveOwnerChip()
        check(chip)
        XCTAssertThrowsError(try chip.signer(Data("no reference".utf8), chip.confirmation()))
        let checked = CheckedOwnerChip { LAContext() }
        check(checked)
        XCTAssertThrowsError(try checked.signer(Data("no reference".utf8), checked.confirmation()))
        XCTAssertThrowsError(try checked.signer(Data("no reference".utf8), CheckedOwnerChip { nil }.confirmation()))
    }
    #endif

    #if canImport(LocalAuthentication)
    /// The app asks its person itself: the check they passed confirms, and
    /// without one nothing is signed.
    func testTheCheckOfTheAppConfirms() {
        for confirms in [true, false] {
            let confirmation = CheckedOwnerChip { confirms ? LAContext() : nil }.confirmation()
            let answered = expectation(description: "an answer")
            confirmation.ask("r") { failure in
                switch failure {
                case nil: XCTAssertTrue(confirms)
                case .failed?: XCTAssertFalse(confirms)
                default: XCTFail("\(String(describing: failure))")
                }
                answered.fulfill()
            }
            wait(for: [answered], timeout: 10)
            confirmation.forget()
        }
    }
    #endif
}
