// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation
import XCTest

/// cbb-owner-key over its pipes, with a chip in memory.
final class OwnerKeyProgramTests: XCTestCase {
    /// The program on a thread of its own, and the agent's ends of its pipes.
    private final class Running: @unchecked Sendable {
        let chip = FakeOwnerChip()
        let requests = Pipe()
        let answers = Pipe()
        let ended = XCTestExpectation(description: "the program ended")
        let expired = XCTestExpectation(description: "the confirmation is over")
        private(set) var error: Error?

        init(lasts: Duration = .seconds(30)) {
            let program = OwnerKeyProgram(chip, requests: requests.fileHandleForReading, answers: answers.fileHandleForWriting,
                                          lasts: lasts) { [expired] in expired.fulfill() }
            Thread.detachNewThread { [self] in
                do { try program.run() } catch { self.error = error }
                ended.fulfill()
            }
        }

        func send(_ json: String) throws { try OwnerKeyFrames.write(Data(json.utf8), requests.fileHandleForWriting) }
        func answer() throws -> OwnerKeyAnswer {
            let body = try XCTUnwrap(OwnerKeyFrames.read(answers.fileHandleForReading))
            return try JSONDecoder().decode(OwnerKeyAnswer.self, from: body)
        }
        func close() throws { try requests.fileHandleForWriting.close() }
    }

    private let sign = #"{"id":2,"do":"sign","key":"AQ==","bytes":"AAEC","reason":"create a group"}"#

    private func asked(_ r: Running) {
        let there = XCTNSPredicateExpectation(predicate: NSPredicate { _, _ in !r.chip.reasons.isEmpty }, object: nil)
        wait(for: [there], timeout: 10)
    }

    func testMakeAndSign() throws {
        let r = Running()
        try r.send(#"{"id":1,"do":"make"}"#)
        XCTAssertEqual(try r.answer(), OwnerKeyAnswer(id: 1, outcome: .done, key: Data([1]), publicKey: Data(repeating: 1, count: 2592)))
        try r.send(sign)
        XCTAssertEqual(try r.answer(), OwnerKeyAnswer(id: 2, outcome: .done, signature: Data(repeating: 1, count: 4627)))
        XCTAssertEqual(r.chip.reasons, ["create a group"])
        XCTAssertEqual(r.chip.signed, [Data([0, 1, 2])])
        try r.send(sign.replacingOccurrences(of: "}", with: #","ask_again":true}"#))
        XCTAssertEqual(try r.answer().outcome, .done)
        XCTAssertEqual(r.chip.reasons.count, 2)
        try r.close()
        wait(for: [r.ended], timeout: 10)
        XCTAssertNil(r.error)
    }

    func testEachOutcome() throws {
        let r = Running(), cause = ChipCause(type: "t", code: -1004, message: "m")
        try r.send(sign)
        XCTAssertEqual(try r.answer(), OwnerKeyAnswer(id: 2, outcome: .lost, cause: .own("no key")))
        r.chip.broken = ChipFailure.unsupported(cause)
        try r.send(#"{"id":3,"do":"make"}"#)
        XCTAssertEqual(try r.answer(), OwnerKeyAnswer(id: 3, outcome: .unsupported, cause: cause))
        r.chip.broken = nil
        try r.send(#"{"id":4,"do":"make"}"#)
        _ = try r.answer()
        for (says, outcome) in [(ChipFailure.declined, OwnerKeyAnswer(id: 2, outcome: .declined)),
                                (.failed(cause), OwnerKeyAnswer(id: 2, outcome: .failed, cause: cause))] {
            r.chip.person = .says(says)
            try r.send(sign)
            XCTAssertEqual(try r.answer(), outcome)
        }
        try r.send(#"{"id":5,"do":"sign","key":"AQ==","bytes":"AAEC","reason":""}"#)
        XCTAssertEqual(try r.answer().outcome, .failed, "the system shows no question without a reason")
        try r.close()
    }

    func testCancel() throws {
        let r = Running()
        r.chip.person = .silent
        try r.send(#"{"id":1,"do":"make"}"#)
        _ = try r.answer()
        try r.send(sign)
        asked(r)
        try r.send(#"{"id":7,"do":"cancel"}"#)
        // A second signature is refused, and the first one still waits.
        try r.send(sign.replacingOccurrences(of: #""id":2"#, with: #""id":3"#))
        let second = try r.answer()
        XCTAssertEqual(second.id, 3)
        XCTAssertEqual(second.outcome, .failed)
        try r.send(#"{"id":2,"do":"cancel"}"#)
        XCTAssertEqual(try r.answer(), OwnerKeyAnswer(id: 2, outcome: .declined))
        try r.close()
    }

    func testTheEndOfTheRequestsTakesTheQuestionAway() throws {
        let r = Running()
        r.chip.person = .silent
        try r.send(#"{"id":1,"do":"make"}"#)
        _ = try r.answer()
        try r.send(sign)
        asked(r)
        try r.close()
        wait(for: [r.ended], timeout: 10)
        XCTAssertEqual(try r.answer().outcome, .declined)
    }

    func testTheTimeOfTheConfirmationEndsIt() throws {
        let r = Running(lasts: .milliseconds(50))
        try r.send(#"{"id":1,"do":"make"}"#)
        _ = try r.answer()
        try r.send(sign)
        XCTAssertEqual(try r.answer().outcome, .done)
        wait(for: [r.expired], timeout: 10)
        try r.close()
    }

    func testWhatIsNoFrameEndsIt() throws {
        for bytes in [Data([0, 2, 0, 1]), Data([0, 0, 0, 2, 0x7b, 0x7d]), Data([0, 0, 0, 9, 1]), Data([0, 0])] {
            let r = Running()
            try r.requests.fileHandleForWriting.write(contentsOf: bytes)
            try r.close()
            wait(for: [r.ended], timeout: 10)
            XCTAssertTrue(r.error is OwnerKeyFrames.Broken, "\(Array(bytes))")
        }
    }
}
