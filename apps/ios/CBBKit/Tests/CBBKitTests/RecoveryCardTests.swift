// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

@testable import CBBKit
import Foundation
import XCTest

/// The recovery key on a YubiKey (RecoveryCard): the core's refusals reach
/// the app as kinds it explains. The card's own steps through the engine
/// are checked in EngineTests and on the core's fake card
/// (TestFFIPhoneYubiKey).
final class RecoveryCardTests: XCTestCase {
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
}
