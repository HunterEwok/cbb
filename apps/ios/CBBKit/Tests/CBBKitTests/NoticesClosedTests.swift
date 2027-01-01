// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBModel
import XCTest

final class NoticesClosedTests: XCTestCase {
    private func shown(_ notices: [(id: String, dismissable: Bool)], closed: String = "") -> [String] {
        NoticesClosed.shown(notices, closed: closed, id: \.id, dismissable: \.dismissable).map(\.id)
    }

    /// Those the person may close show one at a time, the next after Close.
    func testOneAtATime() {
        let notices = [("a", true), ("b", true)]
        XCTAssertEqual(shown(notices), ["a"])
        XCTAssertEqual(shown(notices, closed: NoticesClosed.adding("a", to: "")), ["b"])
        XCTAssertEqual(shown(notices, closed: "a\nb"), [])
    }

    /// One that stays until its cause is gone hides none of the others, and
    /// an earlier Close does not hide it.
    func testWhatStays() {
        let notices = [("copied", false), ("a", true), ("conflict", false), ("b", true)]
        XCTAssertEqual(shown(notices), ["copied", "a", "conflict"])
        XCTAssertEqual(shown(notices, closed: "copied\na"), ["copied", "conflict", "b"])
    }

    func testClosedOnce() {
        XCTAssertEqual(NoticesClosed.adding("b", to: "a"), "a\nb")
        XCTAssertEqual(NoticesClosed.adding("a", to: "a\nb"), "a\nb")
        XCTAssertFalse(NoticesClosed.has("a", in: "ab\nb"))
    }
}
