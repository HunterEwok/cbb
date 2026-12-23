// SPDX-License-Identifier: AGPL-3.0-only

@testable import CBBKit
import Foundation
import XCTest

final class LocalAddressesTests: XCTestCase {
    func testHomeAddresses() {
        XCTAssertTrue(LocalAddresses.isHome("10.1.2.3:8764"))
        XCTAssertFalse(LocalAddresses.isHome("100.64.0.1:8764"))
        XCTAssertFalse(LocalAddresses.isHome("[fd00::5]"))
    }
}
