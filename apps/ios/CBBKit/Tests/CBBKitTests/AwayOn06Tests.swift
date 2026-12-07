// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

@testable import CBBKit
import Foundation
import XCTest

/// The cards' states on a group of 0.6, from where the engine says sync
/// over the internet stands (away.status).
final class AwayOn06Tests: XCTestCase {
    let hubID = Data(repeating: 0x0f, count: 16)

    private func away(on: Bool = true, hub: Data? = nil, through: Bool = false, relay: Cbb_Api_V1_Endpoint? = nil) -> Cbb_Api_V1_Away {
        var a = Cbb_Api_V1_Away()
        a.on = on
        if let hub {
            var d = Cbb_Api_V1_DeviceRef()
            d.id = hub
            a.hub = d
            if through { a.through = d }
        }
        if let relay { a.relay = relay }
        return a
    }

    func testAwayStatus() {
        XCTAssertEqual(AwayOn06.awayStatus(nil) { _ in false }, .off)
        XCTAssertEqual(AwayOn06.awayStatus(away(on: false, hub: hubID)) { _ in true }, .off)
        XCTAssertEqual(AwayOn06.awayStatus(away()) { _ in false }, .waitingForHub)
        XCTAssertEqual(AwayOn06.awayStatus(away(hub: hubID)) { $0 == self.hubID.hex }, .atHome)
        XCTAssertEqual(AwayOn06.awayStatus(away(hub: hubID)) { _ in false }, .connecting)
        XCTAssertEqual(AwayOn06.awayStatus(away(hub: hubID, through: true)) { _ in false }, .connected)
    }

    func testRelayStatus() {
        XCTAssertEqual(AwayOn06.relayStatus(nil).0, .off)
        XCTAssertEqual(AwayOn06.relayStatus(away()).0, .off)
        var r = Cbb_Api_V1_Endpoint()
        r.endpoint = "203.0.113.9:8764"
        XCTAssertEqual(AwayOn06.relayStatus(away(on: false, relay: r)).0, .off)
        XCTAssertEqual(AwayOn06.relayStatus(away(relay: r)).0, .connecting)
        var up = r
        up.connected = true
        XCTAssertEqual(AwayOn06.relayStatus(away(relay: up)).0, .connected)
        var failed = r
        (failed.error, failed.detail) = ("timed out", "udp")
        let (s, e) = AwayOn06.relayStatus(away(relay: failed))
        XCTAssertEqual(s, .failed)
        XCTAssertEqual(e, "timed out (udp)")
        failed.detail = "timed out"
        XCTAssertEqual(AwayOn06.relayStatus(away(relay: failed)).1, "timed out")
    }
}
