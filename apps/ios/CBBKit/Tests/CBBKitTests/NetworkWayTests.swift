// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBModel
import XCTest

final class NetworkWayTests: XCTestCase {
    private let home = NetworkWay(interfaces: ["en0", "pdp_ip0"], addresses: ["en0 192.0.2.7"], gateways: ["192.0.2.1"])

    /// What the system tells at the start, and again with nothing new, is no
    /// change.
    func testTheSameNetwork() {
        var ways = NetworkWays()
        XCTAssertFalse(ways.changed(home))
        XCTAssertFalse(ways.changed(home))
    }

    /// Another way out, address or gateway is one, and so is no network and
    /// the same network after it.
    func testAnotherNetwork() {
        var mobile = home, address = home, gateway = home
        mobile.interfaces = ["pdp_ip0"]
        address.addresses = ["en0 192.0.2.8"]
        gateway.gateways = ["192.0.2.2"]
        for other in [mobile, address, gateway, NetworkWay()] {
            var ways = NetworkWays()
            XCTAssertFalse(ways.changed(home))
            XCTAssertTrue(ways.changed(other), "\(other)")
            XCTAssertFalse(ways.changed(other), "\(other)")
            XCTAssertTrue(ways.changed(home), "\(other)")
        }
    }

    func testWhichAddressesCount() {
        for a in ["192.0.2.7", "2001:db8::7", "fd00::7", "10.0.0.1"] { XCTAssertTrue(NetworkWay.far(a), a) }
        for a in ["", "127.0.0.1", "::1", "169.254.3.4", "fe80::1", "FEBF::1"] { XCTAssertFalse(NetworkWay.far(a), a) }
    }
}
