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
        i.names = ["Pixel"]
        // The builds carry the robot's key: the person is asked, and the
        // report they allow is posted once.
        let o = try XCTUnwrap(try bugs.file(i))
        XCTAssertEqual(o.action, "ask")
        XCTAssertFalse(o.text.contains("192.168.0.2") || o.text.contains("Pixel"), o.text)
        try bugs.answer(allow: true)
        XCTAssertNil(try bugs.waiting())
        XCTAssertEqual(try bugs.send(), 1)
        XCTAssertEqual(posted, ["https://bug.cbb.tools/"])
        XCTAssertEqual(try bugs.send(), 0)
    }

    /// The offer the app shows is told apart by its text.
    func testAnOfferIsItsText() {
        let o = BugReports.Offer(text: "t", details: "d", action: "ask", offer_always: false, fixed_in: "")
        XCTAssertEqual(o.id, "t")
    }
}
