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
        try tell(logic, e)
        return logic
    }

    private func tell(_ l: ScreenLogic, _ e: Engine) throws {
        var state = ApiEvent()
        state.stateChanged = try e.ask(.stateGet(.init()), "state.get") { if case let .state(s) = $0 { s } else { nil } }
        l.event(state)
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

    /// A group is made, closed for its devices, and left at last.
    func testAGroupIsMadeAndLeft() async throws {
        let e = try engine("no_group")
        defer { e.close() }
        let l = try logic(e)
        var open = Cbb_Api_V1_ScreenOpen()
        open.screen = Screens.CR.name
        await l.open(open)
        XCTAssertEqual(l.screens[Screens.CR.name]?.now, Screens.CR.create, "the app asks for the confirmation at once")
        await l.press(Screens.CR.create, on: Screens.CR.name)
        XCTAssertEqual(l.screens[Screens.CR.name]?.create.step, .key)
        XCTAssertEqual(l.screens[Screens.CR.name]?.create.key.text.count, 4)
        await l.press(Screens.CR.keySaved, on: Screens.CR.name)
        XCTAssertEqual(l.screens[Screens.CR.name]?.create.step, .done)
        XCTAssertTrue(try e.ask(.engineHello(.init()), "hello") { if case let .engineHello(h) = $0 { h } else { nil } }.inGroup)
        await l.close(Screens.CR.name)
        try tell(l, e)
        open.screen = Screens.LV.name
        await l.open(open)
        await l.press(Screens.LV.leave, on: Screens.LV.name)
        XCTAssertEqual(l.screens[Screens.LV.name]?.leave.step, .left)
        XCTAssertFalse(try e.ask(.engineHello(.init()), "hello") { if case let .engineHello(h) = $0 { h } else { nil } }.inGroup)
        XCTAssertEqual(logged, [])
    }

    /// The main device whose key for closing is gone: each refusal of the
    /// engine leads to the next question.
    func testTheQuestionsOfLeavingFollowTheEngine() async throws {
        let e = try engine("root_key_lost")
        defer { e.close() }
        let l = try logic(e)
        var open = Cbb_Api_V1_ScreenOpen()
        open.screen = Screens.LV.name
        await l.open(open)
        let first = try XCTUnwrap(l.screens[Screens.LV.name]?.leave)
        XCTAssertEqual(first.step, .close)
        XCTAssertFalse(first.others.isEmpty)
        await l.press(Screens.LV.close, on: Screens.LV.name)
        XCTAssertEqual(l.screens[Screens.LV.name]?.leave.step, .behind)
        await l.press(Screens.LV.leaveOpen, on: Screens.LV.name)
        XCTAssertEqual(l.screens[Screens.LV.name]?.leave.step, .left)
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

    /// Files that come, and how far those on their way are, reach the open
    /// screen without a question of the app.
    func testTheEventsOfFilesReachTheirScreen() async throws {
        let l = ScreenLogic(log: { [weak self] in self?.logged.append($0) }, send: { op in
            if case .clipFiles = op { .clipFiles(.init()) } else { .done(.init()) }
        })
        var state = ApiEvent(), open = Cbb_Api_V1_ScreenOpen()
        state.stateChanged = .init()
        state.stateChanged.group.role = .member
        l.event(state)
        open.screen = Screens.FL.name
        await l.open(open)
        XCTAssertEqual(l.screens[Screens.FL.name]?.files.came.count, 0)
        var arrived = ApiEvent(), files = Cbb_Api_V1_Files(), part = Cbb_Api_V1_MediaPart()
        (part.path, part.size) = ("a.txt", 5)
        (files.id, files.origin.name, files.parts) = (Data([7]), "Mac", [part])
        arrived.clipFilesArrived = files
        l.event(arrived)
        var moving = ApiEvent(), one = Cbb_Api_V1_FilesMoving()
        (one.device.name, one.incoming, one.done, one.total) = ("Mac", true, 1, 9)
        moving.clipFilesMoving.moving = [one]
        l.event(moving)
        for _ in 0..<200 where l.screens[Screens.FL.name]?.files.coming.isEmpty != false { try await Task.sleep(for: .milliseconds(5)) }
        let screen = try XCTUnwrap(l.screens[Screens.FL.name]?.files)
        XCTAssertEqual(screen.came.first?.id, Data([7]))
        XCTAssertEqual(screen.coming.first?.total, 9)
    }

    /// Why files did not go stands beside them on the screen, and once for each
    /// time in the log.
    func testWhyFilesDidNotGoIsInTheLog() async throws {
        let full = ApiFailure(code: "clip/disk", kind: .failed, message: "full", details: "no room")
        let l = ScreenLogic(log: { [weak self] in self?.logged.append($0) }, send: { op in
            if case .clipSendMedia = op { throw full }
            return .clipFiles(.init())
        })
        var state = ApiEvent(), open = Cbb_Api_V1_ScreenOpen()
        state.stateChanged.group.role = .member
        l.event(state)
        open.screen = Screens.FL.name
        await l.open(open)
        XCTAssertEqual(logged, [])
        var files = Cbb_Api_V1_ScreenFiles(), part = Cbb_Api_V1_MediaPart()
        (part.path, part.file, part.size) = ("a.txt", "/a.txt", 1)
        (files.device, files.parts) = (Data([7]), [part])
        await l.press(Screens.FL.send, on: Screens.FL.name, with: .files(files))
        let lot = try XCTUnwrap(l.screens[Screens.FL.name]?.files.going.first)
        XCTAssertEqual(lot.problem.code, "clip/disk")
        XCTAssertEqual(logged.count, 1)
        let said = logged.first ?? ""
        XCTAssertTrue(said.contains("clip/disk") && said.contains("no room"), said)
        // Another lot fails for the same reason: the first is not said again.
        await l.press(Screens.FL.send, on: Screens.FL.name, with: .files(files))
        XCTAssertEqual(l.screens[Screens.FL.name]?.files.going.filter(\.hasProblem).count, 2)
        XCTAssertEqual(logged.count, 2)
        await l.press(Screens.FL.sendAgain, on: Screens.FL.name, with: .going(lot.number))
        XCTAssertEqual(logged.count, 3)
    }

    /// A defect of the logic closes the screens: the app hears of it, the log
    /// has the cause, and the screen opens again.
    func testADefectClosesTheScreens() async throws {
        let e = try engine("member")
        defer { e.close() }
        let library = ScreenLogic.library()
        var defect: ApiFailure?
        let l = ScreenLogic(log: { [weak self] in self?.logged.append($0) }, take: { input in
            guard let defect else { return library(input) }
            var output = Cbb_Api_V1_ScreenOutput()
            output.bug = defect.error
            return output
        }, send: { try e.call($0) })
        try tell(l, e)
        var (changes, broke): ([String], [ApiFailure]) = ([], [])
        await l.open(Self.move)
        (l.changed, l.broke) = ({ changes.append($0) }, { broke.append($0) })
        defect = ApiFailure(code: "screens/panic", message: "closed", details: "the line of the defect")
        await l.press(Screens.MV.keySheet, on: Screens.MV.name, with: key())
        XCTAssertTrue(l.screens.isEmpty)
        XCTAssertEqual(changes, [Screens.MV.name])
        XCTAssertEqual(broke.map(\.code), ["screens/panic"])
        XCTAssertEqual(logged.count, 1)
        XCTAssertTrue(logged[0].contains("screens/panic") && logged[0].contains("the line of the defect"), logged[0])
        defect = nil
        await l.open(Self.move)
        XCTAssertEqual(try move(l).step, .key)
    }
}
