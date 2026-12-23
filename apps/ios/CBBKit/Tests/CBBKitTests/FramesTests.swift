// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBModel
import Foundation
import XCTest

final class FramesTests: XCTestCase {
    func testAFrameIsItsLengthThenItsBody() throws {
        let f = try ApiFrames.frame(Data([1, 2, 3]))
        XCTAssertEqual([UInt8](f), [0, 0, 0, 3, 1, 2, 3])
        var buffer = f + (try ApiFrames.frame(Data(repeating: 9, count: 300)))
        XCTAssertEqual(try ApiFrames.take(&buffer), Data([1, 2, 3]))
        XCTAssertEqual(try ApiFrames.take(&buffer), Data(repeating: 9, count: 300))
        XCTAssertTrue(buffer.isEmpty)
    }

    func testAPartOfAFrameWaitsForTheRest() throws {
        let f = try ApiFrames.frame(Data("hello".utf8))
        var buffer = Data(f.prefix(6))
        XCTAssertNil(try ApiFrames.take(&buffer))
        buffer.append(f.dropFirst(6))
        XCTAssertEqual(try ApiFrames.take(&buffer), Data("hello".utf8))
    }

    func testFramesStayWithinTheirBounds() {
        XCTAssertThrowsError(try ApiFrames.frame(Data()))
        XCTAssertThrowsError(try ApiFrames.frame(Data(count: ApiFrames.max + 1)))
        XCTAssertNoThrow(try ApiFrames.frame(Data(count: ApiFrames.max)))
        var zero = Data([0, 0, 0, 0])
        XCTAssertThrowsError(try ApiFrames.take(&zero))
        var huge = Data([0, 0x11, 0, 1])
        XCTAssertThrowsError(try ApiFrames.take(&huge)) { XCTAssertEqual($0 as? ApiFrames.Bad, ApiFrames.Bad(size: 0x110001)) }
        XCTAssertEqual(ApiFrames.Bad(size: 7).description, "a frame of 7 bytes")
    }
}
