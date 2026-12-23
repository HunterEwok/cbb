// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

@testable import CBBKit
import Foundation
import XCTest

/// What the screens show, from where the engine says sync over the internet
/// stands (away.status).
final class AwayFromHomeTests: XCTestCase {
    let hubID = Data(repeating: 0x0f, count: 16)

    private func away(on: Bool = true, hub: Data? = nil, through: Bool = false) -> Cbb_Api_V1_Away {
        var a = Cbb_Api_V1_Away()
        a.on = on
        if let hub {
            var d = Cbb_Api_V1_DeviceRef()
            d.id = hub
            a.hub = d
            if through { a.through = d }
        }
        return a
    }

    func testAwayStatus() {
        XCTAssertEqual(AwayFromHome.status(nil) { _ in false }, .off)
        XCTAssertEqual(AwayFromHome.status(away(on: false, hub: hubID)) { _ in true }, .off)
        XCTAssertEqual(AwayFromHome.status(away()) { _ in false }, .waitingForHub)
        XCTAssertEqual(AwayFromHome.status(away(hub: hubID)) { $0 == self.hubID.hex }, .atHome)
        XCTAssertEqual(AwayFromHome.status(away(hub: hubID)) { _ in false }, .connecting)
        XCTAssertEqual(AwayFromHome.status(away(hub: hubID, through: true)) { _ in false }, .connected)
    }

    func testReason() {
        XCTAssertEqual(AwayFromHome.reason("timed out", "udp"), "timed out (udp)")
        XCTAssertEqual(AwayFromHome.reason("timed out", "timed out"), "timed out")
        XCTAssertEqual(AwayFromHome.reason("timed out", ""), "timed out")
    }
}
