// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
@testable import CBBModel
import XCTest

/// The process of a device that joins, as the iPhone and the Mac follow it.
@MainActor final class JoiningTests: XCTestCase {
    /// An engine of one process, which `says` moves on.
    private final class Stand {
        var state = Cbb_Api_V1_ProcessState()
        var number = 0
        var asked: [String] = []
        var refuses: [String] = []

        func says(_ s: Cbb_Api_V1_ProcessState.OneOf_State) {
            state.version += 1
            state.state = s
        }

        func answer(_ op: ApiRequest.OneOf_Op) async throws -> ApiResponse.OneOf_Result? {
            switch op {
            case let .processOpen(o):
                let what = switch o.kind {
                case let .addDevice(a)?: "add " + a.joiner + a.digits
                case let .join(j)?: "join " + j.qr
                default: "other"
                }
                asked.append("\(what) for \(o.replaces)")
                if let code = refuses.popLast() { throw ApiFailure(code: code, message: "no") }
                number += 1
                state = Cbb_Api_V1_ProcessState()
                var c = Cbb_Api_V1_ProcessState.ShowCode()
                (c.qr, c.digits) = ("cbb://joiner?\(number)", "12345678")
                says(.showCode(c))
                var r = Cbb_Api_V1_ProcessOpenResult()
                (r.process, r.state) = ("p\(number)", state)
                return .processOpen(r)
            case let .processNext(n):
                if n.version == state.version { try? await Task.sleep(nanoseconds: 1_000_000) }
                return .processState(state)
            case let .processAnswer(a):
                asked.append("\(a.process) \(a.answer == .digits(true) ? "digits" : a.answer == .confirm(true) ? "yes" : "no") \(a.version)")
                return .done(.init())
            case let .processClose(c):
                asked.append("close \(c.process)")
                return .done(.init())
            default: return nil
            }
        }
    }

    private func until(_ what: String, _ f: () -> Bool) async {
        for _ in 0 ..< 5000 where !f() { try? await Task.sleep(nanoseconds: 1_000_000) }
        XCTAssertTrue(f(), what)
    }

    private func asks(_ name: String) -> Cbb_Api_V1_ProcessState.OneOf_State {
        var c = Cbb_Api_V1_ProcessState.Confirm()
        (c.name, c.kind, c.key) = (name, .phone, .keyFiles)
        return .confirm(c)
    }

    private func asked(_ name: String) -> Joining.Step { .asks(name, kind: .phone, key: .keyFiles) }

    func testADeviceIsAdded() async {
        let engine = Stand()
        let run = JoiningRun(ask: engine.answer) { _ in }
        let ends = Task { await run.run(Joining.add()) }
        await until("the code") { run.at.step == .shows }
        XCTAssertEqual(run.at.qr, "cbb://joiner?1")
        run.go(Joining.add(" 8765 4321 "))
        await until("the next process") { run.at.qr == "cbb://joiner?2" }

        engine.says(asks("Pixel"))
        await until("the question") { run.at.step == asked("Pixel") }
        run.answer(true)
        // A yes to a question that is over goes to nobody.
        engine.says(asks("Tablet"))
        await until("the yes, or the next question") { run.at.step == asked("Tablet") }
        run.answer(true)
        await until("the yes") { engine.asked.last == "p2 yes 3" }
        XCTAssertEqual(run.at.step, .adds("Tablet"))
        var d = Cbb_Api_V1_ProcessState.Done()
        d.device.name = "Tablet"
        engine.says(.done(d))
        let joined = await ends.value
        XCTAssertTrue(joined)
        XCTAssertEqual(run.at.step, .done("Tablet"))
        XCTAssertEqual(engine.asked.filter { $0 != "p2 yes 2" }, ["add  for ", "add 8765 4321 for p1", "p2 yes 3", "close p2"])
    }

    /// The digits of a new device are of no use until the person wants others;
    /// what failed is told, and another try begins again.
    func testDigitsAndAnotherTry() async {
        let engine = Stand()
        let run = JoiningRun(ask: engine.answer) { _ in }
        let ends = Task { await run.run(Joining.join(name: "Pixel")) }
        await until("the digits") { run.at.digitsShown == "1234 5678" }
        var c = Cbb_Api_V1_ProcessState.ShowCode()
        c.digitsError.code = "join/digits_wrong"
        c.strange = ["en1"]
        engine.says(.showCode(c))
        await until("why") { (run.at.why as? ApiFailure)?.code == "join/digits_wrong" }
        XCTAssertEqual(run.at.strange, ["en1"])
        run.newDigits()
        await until("other digits") { engine.asked.last == "p1 digits 2" }

        var f = Cbb_Api_V1_ProcessState.Failed()
        f.error.code = "join/lost"
        engine.says(.failed(f))
        await until("the end") { run.at.step == .over }
        engine.refuses = ["join/no_network", "process/unknown"]
        run.go(Joining.join())
        await until("the refusal") { (run.at.why as? ApiFailure)?.code == "join/no_network" }
        run.go(Joining.join("cbb://pair?x"))
        await until("another process") { run.at.step == .shows }

        engine.says(asks("Mac"))
        await until("a question") { run.at.step == asked("Mac") }
        ends.cancel()
        let joined = await ends.value
        XCTAssertFalse(joined)
        XCTAssertEqual(engine.asked, ["join  for ", "p1 digits 2", "join  for p1", "join  for ", "join cbb://pair?x for ", "p2 no 2", "close p2"])
    }

    /// Who does not confirm a yes to the system may answer once more.
    func testAYesThatIsNotConfirmed() async {
        let engine = Stand()
        var refused = false
        let run = JoiningRun(ask: { op in
            if case .processAnswer = op, !refused {
                refused = true
                throw ApiFailure(code: "host/authorize", message: "no")
            }
            return try await engine.answer(op)
        }) { _ in }
        let screen = Task { await run.run(Joining.add("12345678")) }
        await until("the code") { run.at.step == .shows }
        engine.says(asks("Pixel"))
        await until("the question") { run.at.step == asked("Pixel") }
        run.answer(true)
        await until("why") { (run.at.why as? ApiFailure)?.code == "host/authorize" }
        XCTAssertEqual(run.at.step, asked("Pixel"), "what it says stays with the question")
        run.answer(true)
        await until("the yes") { engine.asked.last == "p1 yes 2" }
        XCTAssertEqual(run.at.step, .adds("Pixel"))
        XCTAssertNil(run.at.why)
        screen.cancel()
        _ = await screen.value
    }
}

/// What the codes of a device that joins and of a main device are.
final class JoiningCodeTests: XCTestCase {
    func testWhatACodeIs() throws {
        XCTAssertEqual(Joining.code("1234 5678"), .digits("12345678"))
        XCTAssertEqual(Joining.code("1234-5678\n"), .digits("12345678"))
        for no in ["1234567", "123456789", "1234567a", "١٢٣٤٥٦٧٨", "https://cbb.tools", ""] {
            XCTAssertNil(Joining.code(no), no)
        }
        XCTAssertEqual(Joining.code(" CBB://joiner?AbC "), .joiner("CBB://joiner?AbC"))
        XCTAssertEqual(Joining.code("cbb://pair?AbC"), .pair("cbb://pair?AbC"))
    }

    /// A code that is of no use to the camera is told by the engine's error.
    func testWhatIsScanned() throws {
        XCTAssertEqual(try Joining.scanned("cbb://joiner?a", adds: true), Joining.add("cbb://joiner?a"))
        XCTAssertEqual(try Joining.scanned("cbb://pair?a", adds: false, name: "Pixel"), Joining.join("cbb://pair?a", name: "Pixel"))
        for (text, adds, code) in [("cbb://pair?a", true, "join/group_code"), ("cbb://joiner?a", false, "join/own_code"),
                                   ("https://cbb.tools", true, "join/not_code"), ("12345678", false, "join/not_code")] {
            XCTAssertThrowsError(try Joining.scanned(text, adds: adds), text) { XCTAssertEqual(($0 as? ApiFailure)?.code, code) }
        }
    }
}
