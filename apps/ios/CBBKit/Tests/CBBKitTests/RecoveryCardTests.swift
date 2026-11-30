// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

@testable import CBBKit
import Foundation
import XCTest

/// The recovery key on a YubiKey (RecoveryCard): the core's refusals reach
/// the app as kinds it explains, and a card that leaves mid-step is a
/// refusal of the core, not a crash; the engine's host.card carries each
/// APDU through the host's transmit. The card's own steps are checked on
/// the core's fake card (TestFFIPhoneYubiKey). The same as the Android
/// kit's RecoveryCardTest.
final class RecoveryCardTests: XCTestCase {
    /// A group's tag, as the app names the group's slot.
    private let group = "0123456789abcdef"

    /// A host whose card answers each APDU with card.
    private final class Card: Engine.Host, @unchecked Sendable {
        private let lock = NSLock()
        private var _sent = 0
        private let card: @Sendable (Data) -> Data?
        var sent: Int { lock.withLock { _sent } }

        init(_ card: @escaping @Sendable (Data) -> Data?) { self.card = card }

        func sign(key _: Data, digest _: Data) throws -> Data { throw Engine.Failure(code: "test/no_key", message: "no key") }
        func event(_: ApiEvent) {}
        func log(_: String) {}
        func transmit(_ apdu: Data, cap _: Int) -> Data? {
            lock.withLock { _sent += 1 }
            return card(apdu)
        }
    }

    func testKindsOfTheCoresMessages() {
        let cases: [(String, RecoveryCard.Kind)] = [
            ("wrong PIN for the YubiKey; 2 attempts left before it is blocked", .wrongPIN),
            ("the YubiKey's PIN is blocked: unblock it with its PUK (ykman piv access unblock-pin)", .blocked),
            ("cbb keeps the recovery key on a YubiKey 5 with firmware 5.3 or later", .oldFirmware),
            ("this YubiKey holds no recovery key of cbb", .noKey),
            ("this YubiKey already holds this group's recovery key: cbb opens it and never seals it again", .holdsOne),
            ("every retired PIV slot of this YubiKey is in use", .noFreeSlot),
            ("this YubiKey holds two recovery keys for this group: cbb does not choose between them", .twoSlots),
            ("this YubiKey holds the recovery keys of more than one group: open it on a device of the group", .twoSlots),
            ("set a PIN-protected management key in YubiKey Manager first", .managementKey),
            ("the YubiKey left the phone: hold it still until it is done (code 1)", .card),
        ]
        for (message, kind) in cases {
            let f = RecoveryCard.Failure.of(message: message, details: "")
            XCTAssertEqual(f.kind, kind, message)
            XCTAssertEqual(f.message, message)
        }
        let wrong = RecoveryCard.Failure.of(message: cases[0].0, details: "")
        XCTAssertEqual(wrong.left, 2)
        XCTAssertEqual(RecoveryCard.Failure.of(message: "x", details: "y").description, "yubikey: x: y")
    }

    func testACardThatLeavesIsACardFailure() throws {
        let card = Card { _ in nil }
        var open = Cbb_Api_V1_HostCard()
        open.open.pin = "123456"
        XCTAssertThrowsError(try onCard(card, open)) { error in
            guard let f = error as? RecoveryCard.Failure else { return XCTFail("\(error)") }
            XCTAssertEqual(f.kind, .card)
            XCTAssertTrue(f.message.contains("left the phone"), f.message)
        }
        XCTAssertEqual(card.sent, 1, "the core stops at the first APDU the card does not answer")
    }

    func testACardWithoutPIVIsRefused() throws {
        let noPIV = Card { _ in Data([0x6A, 0x82]) }
        var open = Cbb_Api_V1_HostCard()
        open.open.pin = "123456"
        XCTAssertThrowsError(try onCard(noPIV, open)) { XCTAssertTrue($0 is RecoveryCard.Failure, "\($0)") }
        var seal = Cbb_Api_V1_HostCard()
        seal.seal.pin = "123456"
        seal.seal.recovery = "a typo"
        XCTAssertThrowsError(try onCard(noPIV, seal)) { XCTAssertTrue($0 is RecoveryCard.Failure, "\($0)") }
    }

    /// Asks an engine of no group, whose card is host, for the card step,
    /// as the app's onCard does: the core's refusal becomes a
    /// RecoveryCard.Failure.
    private func onCard(_ host: Card, _ step: Cbb_Api_V1_HostCard) throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("cbb-card-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        var c = Cbb_Api_V1_EngineConfig()
        c.os = "ios"
        c.dir = dir.path
        let e = try Engine.open(c, host: host)
        defer { e.close() }
        var step = step
        step.transport = "apdu"
        step.group = group
        do {
            _ = try e.call(.hostCard(step))
        } catch let f as Engine.Failure {
            throw RecoveryCard.Failure.of(message: f.message, details: f.error.details)
        }
    }
}
