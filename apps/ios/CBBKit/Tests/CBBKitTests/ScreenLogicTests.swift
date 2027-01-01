// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBKit
import CBBModel
import CBBScreens
import XCTest

/// The shared logic of the screens with the fake engine, from the first press
/// to the end.
@MainActor
final class ScreenLogicTests: XCTestCase {
    private static let move: Cbb_Api_V1_ScreenOpen = {
        var open = Cbb_Api_V1_ScreenOpen()
        open.screen = Screens.MV.name
        return open
    }()

    private final class Host: Engine.Host, @unchecked Sendable {
        func event(_: ApiEvent) {}
        func log(_: String) {}
        func transmit(_: Data, cap _: Int) -> Data? { nil }
    }

    private var logged: [String] = []

    private func engine(_ scenario: String) throws -> Engine {
        var c = Cbb_Api_V1_EngineConfig()
        (c.name, c.os, c.version, c.fake.scenario) = ("iPhone", "ios", "0.7.0", scenario)
        return try Engine.open(c, host: Host())
    }

    /// The logic over the engine, which knows the app's state as an app says it.
    private func logic(_ e: Engine) throws -> ScreenLogic {
        let logic = ScreenLogic(log: { [weak self] in self?.logged.append($0) }, send: { try e.call($0) })
        var state = ApiEvent()
        state.stateChanged = try e.ask(.stateGet(.init()), "state.get") { if case let .state(s) = $0 { s } else { nil } }
        logic.event(state)
        return logic
    }

    private func move(_ l: ScreenLogic) throws -> Cbb_Api_V1_MoveScreen {
        try XCTUnwrap(l.screens[Screens.MV.name]?.move, "the screen is not there")
    }

    private func key() -> Cbb_Api_V1_ScreenPress.OneOf_With {
        var sheet = Cbb_Api_V1_ProcessAnswer.Sheet()
        sheet.text = "ABCD EFGH IJKL MNOP"
        return .sheet(sheet)
    }

    func testAMemberMovesTheGroupHere() async throws {
        let e = try engine("member")
        defer { e.close() }
        let l = try logic(e)
        await l.open(Self.move)
        XCTAssertEqual(try move(l).step, .key)
        XCTAssertFalse(try move(l).restores)
        await l.press(Screens.MV.keySheet, on: Screens.MV.name, with: key())
        let listed = try move(l)
        XCTAssertEqual(listed.step, .devices)
        XCTAssertTrue(listed.devices.allSatisfy(\.stays), "a device leaves that nobody chose")
        let main = try XCTUnwrap(listed.devices.first(where: \.main)).device
        var choice = Cbb_Api_V1_ScreenPress.DeviceChoice()
        choice.device = main.id
        await l.press(Screens.MV.device, on: Screens.MV.name, with: .device(choice))
        XCTAssertEqual(try move(l).devices.filter { !$0.stays }.map(\.device), [main])
        await l.press(Screens.MV.devicesNext, on: Screens.MV.name)
        XCTAssertEqual(try move(l).step, .newKey)
        XCTAssertEqual(try move(l).key.text.count, 4)
        await l.press(Screens.MV.newKeySaved, on: Screens.MV.name)
        XCTAssertEqual(try move(l).step, .done)
        let hello = try e.ask(.engineHello(.init()), "hello") { if case let .engineHello(h) = $0 { h } else { nil } }
        XCTAssertEqual(hello.role, .root)
        await l.close(Screens.MV.name)
        XCTAssertTrue(l.screens.isEmpty)
        XCTAssertEqual(logged, [])
    }

    func testADeviceInNoGroupRestoresIt() async throws {
        let e = try engine("no_group")
        defer { e.close() }
        let l = try logic(e)
        await l.open(Self.move)
        XCTAssertTrue(try move(l).restores)
        await l.press(Screens.MV.keySheet, on: Screens.MV.name, with: key())
        await l.press(Screens.MV.devicesNext, on: Screens.MV.name)
        await l.press(Screens.MV.newKeySkip, on: Screens.MV.name)
        XCTAssertEqual(try move(l).step, .done)
        XCTAssertTrue(try e.ask(.engineHello(.init()), "hello") { if case let .engineHello(h) = $0 { h } else { nil } }.inGroup)
    }

    /// The way to the engine breaks: the screen says so, the log has the cause,
    /// and the person goes on once it is back.
    func testTheEngineIsOutOfReach() async throws {
        struct Broken: Error {}
        final class Way: @unchecked Sendable { var broken = false }
        let (e, way) = (try engine("member"), Way())
        defer { e.close() }
        let l = ScreenLogic(log: { [weak self] in self?.logged.append($0) }, send: { op in
            if way.broken { throw Broken() }
            return try e.call(op)
        })
        await l.open(Self.move)
        way.broken = true
        await l.press(Screens.MV.keySheet, on: Screens.MV.name, with: key())
        let screen = try XCTUnwrap(l.screens[Screens.MV.name])
        XCTAssertEqual(screen.problem.code, "host/unreachable")
        XCTAssertEqual(logged.count, 1)
        XCTAssertTrue(logged[0].contains("Broken"), logged[0])
        way.broken = false
        await l.press(Screens.MV.retry, on: Screens.MV.name)
        XCTAssertEqual(try move(l).step, .key)
        XCTAssertFalse(try XCTUnwrap(l.screens[Screens.MV.name]).hasProblem)
    }
}
