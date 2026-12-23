// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBModel
import XCTest

/// The recovery key's grid (docs/scenario.md, MV1).
final class RecoveryGridTests: XCTestCase {
    func testAFullGroupMovesOnAndLettersBecomeCapitals() {
        var g = RecoveryGrid()
        XCTAssertEqual(g.take("ab", at: 0), 0)
        XCTAssertEqual(g.cells[0], "AB")
        XCTAssertEqual(g.take("abcd", at: 0), 1)
        XCTAssertEqual(g.take("1234", at: 15), 15)
    }

    func testAPastedKeySpreadsOverEveryGroup() {
        let groups = Array(repeating: "a1b2", count: RecoveryGrid.groups)
        for pasted in [groups.joined(separator: " "), groups.joined(), groups.joined(separator: "\n")] {
            var g = RecoveryGrid()
            XCTAssertEqual(g.take(pasted, at: 5), RecoveryGrid.groups - 1)
            XCTAssertTrue(g.isComplete)
            XCTAssertEqual(g.text, Array(repeating: "A1B2 A1B2 A1B2 A1B2", count: 4).joined(separator: "\n"))
        }
    }

    func testPartOfAKeyFillsOnFromItsGroup() {
        var g = RecoveryGrid()
        XCTAssertEqual(g.take("wxyz-12", at: 3), 5)
        XCTAssertEqual(Array(g.cells[3...4]), ["WXYZ", "12"])
        XCTAssertFalse(g.isComplete)
    }

    func testAnEmptyGrid() {
        var g = RecoveryGrid()
        XCTAssertTrue(g.isEmpty)
        XCTAssertEqual(g.take("abcd", at: RecoveryGrid.groups), RecoveryGrid.groups)
        XCTAssertTrue(g.isEmpty, "there is no such group")
        g.take("a", at: 2)
        XCTAssertFalse(g.isEmpty)
    }

    func testTheGridKeepsOnlyLettersAndDigits() {
        XCTAssertEqual(RecoveryGrid.clean("ab-c\nd é"), "ABCD")
    }
}
