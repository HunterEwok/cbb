// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import XCTest

@testable import CBBKit

/// A copy never goes over a newer one in the phone's clipboard, in whichever
/// order the app hears of them.
final class BoardOrderTests: XCTestCase {
    func testAnOlderCopyStaysOut() {
        var order = BoardOrder()
        XCTAssertTrue(order.put(over: 2))
        XCTAssertFalse(order.put(over: 1))
        XCTAssertTrue(order.put(over: 2), "the same copy goes in again")
        XCTAssertEqual(order.writes, 2)
    }

    func testAnOlderCopyThatComesLateDoesNotCoverTheUsersOwn() {
        var order = BoardOrder()
        XCTAssertFalse(order.sent(at: 2, before: order.writes))
        XCTAssertFalse(order.put(over: 1))
    }

    func testTheUsersOwnComesBackAfterAnOlderCopyWentOverIt() {
        var order = BoardOrder()
        var before = order.writes
        XCTAssertTrue(order.put(over: 1))
        XCTAssertTrue(order.sent(at: 2, before: before))
        before = order.writes
        XCTAssertTrue(order.put(over: 4))
        XCTAssertFalse(order.sent(at: 3, before: before), "a newer one is there")
        XCTAssertFalse(order.put(over: 3))
    }

    func testTheButtonsSwapPutsInTheOlderCopy() {
        var order = BoardOrder()
        XCTAssertTrue(order.put(over: 1))
        order.sent(at: 2, before: order.writes)
        XCTAssertTrue(order.put(over: 2), "the copy at 1 again, after the phone's own went")
        XCTAssertTrue(order.put(over: 3))
        XCTAssertFalse(order.put(over: 2), "the swap is over")
    }
}
