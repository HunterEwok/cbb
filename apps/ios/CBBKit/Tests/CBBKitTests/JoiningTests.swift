// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
@testable import CBBModel
import XCTest

/// The process of a device that the phone adds for its watch.
@MainActor final class JoiningTests: XCTestCase {
    /// An engine of one process, which `says` moves on.
    private final class Stand {
        var state = Cbb_Api_V1_ProcessState()
        var asked: [String] = []
        var refuses: String?

        func says(_ s: Cbb_Api_V1_ProcessState.OneOf_State) {
            state.version += 1
            state.state = s
        }

        func answer(_ op: ApiRequest.OneOf_Op) async throws -> ApiResponse.OneOf_Result? {
            switch op {
            case let .processOpen(o):
                asked.append(o.kind == .addDevice(.init()) ? "add" : "other")
                if let refuses { throw ApiFailure(code: refuses, message: "no") }
                var c = Cbb_Api_V1_ProcessState.ShowCode()
                (c.qr, c.digits) = ("cbb://pair?code", "12345678")
                says(.showCode(c))
                var r = Cbb_Api_V1_ProcessOpenResult()
                (r.process, r.state) = ("p", state)
                return .processOpen(r)
            case let .processNext(n):
                if n.version == state.version { try? await Task.sleep(nanoseconds: 1_000_000) }
                return .processState(state)
            case let .processAnswer(a):
                asked.append("\(a.confirm ? "yes" : "no") \(a.version)")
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
        let ends = Task { await run.run() }
        await until("the code") { run.at.step == .shows }
        XCTAssertEqual(run.at.qr, "cbb://pair?code")

        engine.says(asks("Pixel"))
        await until("the question") { run.at.step == asked("Pixel") }
        run.answer(true)
        // A yes to a question that is over goes to nobody.
        engine.says(asks("Tablet"))
        await until("the yes, or the next question") { run.at.step == asked("Tablet") }
        run.answer(true)
        await until("the yes") { engine.asked.last == "yes 3" }
        XCTAssertEqual(run.at.step, .adds("Tablet"))
        var d = Cbb_Api_V1_ProcessState.Done()
        d.device.name = "Tablet"
        engine.says(.done(d))
        let joined = await ends.value
        XCTAssertTrue(joined)
        XCTAssertEqual(run.at.step, .done("Tablet"))
        XCTAssertEqual(engine.asked.filter { $0 != "yes 2" }, ["add", "yes 3", "close p"])
    }

    /// It ends with why, whether it began or not.
    func testItEnds() async {
        let engine = Stand()
        let run = JoiningRun(ask: engine.answer) { _ in }
        let ends = Task { await run.run() }
        await until("the code") { run.at.step == .shows }
        var f = Cbb_Api_V1_ProcessState.Failed()
        (f.error.code, f.retry) = ("join/lost", true)
        engine.says(.failed(f))
        let joined = await ends.value
        XCTAssertFalse(joined)
        XCTAssertEqual(run.at.step, .over)
        XCTAssertEqual((run.at.why as? ApiFailure)?.code, "join/lost")
        XCTAssertEqual(engine.asked, ["add", "close p"])

        let refused = Stand()
        refused.refuses = "join/no_network"
        let other = JoiningRun(ask: refused.answer) { _ in }
        let began = await other.run()
        XCTAssertFalse(began)
        XCTAssertEqual((other.at.why as? ApiFailure)?.code, "join/no_network")
        XCTAssertEqual(refused.asked, ["add"])
    }

    /// Who leaves the question answers it with no.
    func testLeavingSaysNo() async {
        let engine = Stand()
        let run = JoiningRun(ask: engine.answer) { _ in }
        let ends = Task { await run.run() }
        await until("the code") { run.at.step == .shows }
        engine.says(asks("Mac"))
        await until("a question") { run.at.step == asked("Mac") }
        ends.cancel()
        let joined = await ends.value
        XCTAssertFalse(joined)
        XCTAssertEqual(engine.asked, ["add", "no 2", "close p"])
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
        let screen = Task { await run.run() }
        await until("the code") { run.at.step == .shows }
        engine.says(asks("Pixel"))
        await until("the question") { run.at.step == asked("Pixel") }
        run.answer(true)
        await until("why") { (run.at.why as? ApiFailure)?.code == "host/authorize" }
        XCTAssertEqual(run.at.step, asked("Pixel"), "what it says stays with the question")
        run.answer(true)
        await until("the yes") { engine.asked.last == "yes 2" }
        XCTAssertEqual(run.at.step, .adds("Pixel"))
        XCTAssertNil(run.at.why)
        screen.cancel()
        _ = await screen.value
    }
}
