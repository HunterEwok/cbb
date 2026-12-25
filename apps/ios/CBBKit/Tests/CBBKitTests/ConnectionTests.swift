// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBModel
import XCTest

/// Which of the four symbols shows (docs/apps.md, "The reference apps").
final class ConnectionTests: XCTestCase {
    private let stop = WhyReason(code: "key_copied", level: "stop")
    private let warn = WhyReason(code: "not_met", level: "warn")
    private let info = WhyReason(code: "devices_offline", level: "info")
    private let off = WhyReason(code: "sync_off", level: "stop")

    func testWithoutReasons() {
        XCTAssertEqual(Connection(syncOff: false, reasons: [], internet: true), .good)
        XCTAssertEqual(Connection(syncOff: false, reasons: [info], internet: true), .good)
        XCTAssertEqual(Connection(syncOff: false, reasons: [info], internet: false), .local)
        XCTAssertEqual(Connection(syncOff: false, reasons: [], internet: nil), .good)
    }

    func testTroubleBeforeLocal() {
        XCTAssertEqual(Connection(syncOff: false, reasons: [warn], internet: true), .trouble)
        XCTAssertEqual(Connection(syncOff: false, reasons: [info, stop], internet: false), .trouble)
    }

    /// The engine's reason and the switch come one after the other: the
    /// reason alone is no trouble.
    func testOffBeforeTrouble() {
        XCTAssertEqual(Connection(syncOff: true, reasons: [off, stop], internet: false), .off)
        XCTAssertEqual(Connection(syncOff: false, reasons: [off], internet: true), .good)
    }

    func testExplained() {
        XCTAssertEqual(Connection.allCases.filter(\.explained), [.off, .trouble])
    }
}
