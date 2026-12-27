// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

@testable import CBBKit
import XCTest

/// What the screens show, from where the engine says this device stands with
/// the server (away.status).
final class ServerLinkTests: XCTestCase {
    private func away(on: Bool, connected: Bool) -> Cbb_Api_V1_Away {
        var a = Cbb_Api_V1_Away()
        a.on = on
        (a.server.endpoint, a.server.connected) = ("server.example.org:8765", connected)
        return a
    }

    func testStatus() {
        XCTAssertEqual(ServerLink.status(nil), .off)
        XCTAssertEqual(ServerLink.status(away(on: false, connected: false)), .off)
        XCTAssertEqual(ServerLink.status(away(on: true, connected: false)), .connecting)
        XCTAssertEqual(ServerLink.status(away(on: true, connected: true)), .connected)
        var unheard = Cbb_Api_V1_Away()
        unheard.on = true
        XCTAssertEqual(ServerLink.status(unheard), .connecting, "before it heard of the server")
    }

    func testReason() {
        XCTAssertEqual(ServerLink.reason("timed out", "tcp"), "timed out (tcp)")
        XCTAssertEqual(ServerLink.reason("timed out", "timed out"), "timed out")
        XCTAssertEqual(ServerLink.reason("timed out", ""), "timed out")
    }
}
