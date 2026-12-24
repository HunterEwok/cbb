// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#if canImport(Security) && canImport(Network)
@testable import CBBKit
import Crypto
import Foundation
import LocalAuthentication
import XCTest

/// The key that the keys of the group owner are sealed to (OwnerKey), with a
/// software key in place of the Secure Enclave's.
final class OwnerKeyTests: XCTestCase {
    private func key() throws -> OwnerKey { OwnerKey(try KeychainIdentity.secKey(P256.Signing.PrivateKey())) }

    func testWhatItSealsItAloneOpens() throws {
        let k = try key(), bytes = Data((0..<32).map { UInt8($0) })
        let sealed = try k.seal(bytes)
        XCTAssertNil(sealed.range(of: bytes))
        XCTAssertNotEqual(sealed, try k.seal(bytes))
        XCTAssertLessThanOrEqual(sealed.count, 512, "the core has room for 512 bytes")
        XCTAssertEqual(try k.open(sealed), bytes)
        XCTAssertThrowsError(try key().open(sealed))
        var changed = sealed
        changed[changed.endIndex - 1] ^= 1
        XCTAssertThrowsError(try k.open(changed))
    }

    func testAKeyThatIsGone() {
        for used in [{ try OwnerKey(nil).seal(Data([1])) }, { try OwnerKey(nil).open(Data([1])) }] {
            XCTAssertThrowsError(try used()) { error in
                guard case OwnerKeyFailure.lost = error else { return XCTFail("\(error)") }
            }
        }
    }

    /// The person's refusal is told from a key that is gone and from a fault.
    func testWhatARefusalMeans() {
        func failure(_ domain: String, _ code: Int) -> String {
            switch OwnerKey.failure(NSError(domain: domain, code: code)) {
            case .declined: "declined"
            case .lost: "lost"
            case .unsupported: "unsupported"
            case .keychain: "keychain"
            }
        }
        for code in [LAError.Code.userCancel, .appCancel, .systemCancel, .authenticationFailed] {
            XCTAssertEqual(failure(LAError.errorDomain, code.rawValue), "declined", "\(code)")
        }
        XCTAssertEqual(failure(LAError.errorDomain, -8), "keychain")
        XCTAssertEqual(failure(NSOSStatusErrorDomain, Int(errSecUserCanceled)), "declined")
        XCTAssertEqual(failure(NSOSStatusErrorDomain, Int(errSecItemNotFound)), "lost")
        XCTAssertEqual(failure(NSOSStatusErrorDomain, Int(errSecParam)), "keychain")
    }
}
#endif
