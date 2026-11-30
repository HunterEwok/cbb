// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation
import XCTest

@testable import CBBKit

final class BugReportsTests: XCTestCase {
    /// The kit files a break with the engine and posts what it hands out;
    /// nothing private leaves the device.
    func testFilesAReportAndPostsWhatTheEngineHandsOut() throws {
        var posted: [String] = []
        let bugs = BugReports(engine: { Tools.engine }, post: { url, _ in
            posted.append(url)
            return Data(#"{"fixed_in":"0.6.1"}"#.utf8)
        })
        var i = BugReports.Input(kind: "panic", name: "app/panic", message: "Something in CBB broke.",
                                 details: "panic: boom at LiveGroup.swift:1 for Pixel")
        i.log = ["dialed 192.168.0.2:8764 for Pixel"]
        i.names = ["Pixel"]
        if let o = try bugs.file(i) {
            XCTAssertEqual(o.action, "ask")
            XCTAssertFalse(o.text.contains("192.168.0.2") || o.text.contains("Pixel"), o.text)
            try bugs.answer(allow: true)
        }
        // This build may have no robot key: then the engine skips the
        // report and none waits.
        XCTAssertNil(try bugs.waiting())
        XCTAssertEqual(try bugs.send(), posted.count)
        XCTAssertEqual(try bugs.send(), 0)
    }
}
