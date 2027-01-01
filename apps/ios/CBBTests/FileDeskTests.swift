// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

@testable import CBB
import CBBAPI
import CBBKit
import CBBScreens
import XCTest

/// What the phone has around the screens FL and SF: the outbox's copies and
/// the folder of the open files, against a stand-in for the engine.
@MainActor
final class FileDeskTests: XCTestCase {
    private var dir = URL(fileURLWithPath: "/")
    private var box = Outbox(URL(fileURLWithPath: "/"))

    override func setUp() async throws {
        dir = FileManager.default.temporaryDirectory.appendingPathComponent("cbb-test-\(UUID().uuidString)", isDirectory: true)
        box = Outbox(dir.appendingPathComponent("outbox", isDirectory: true))
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        try Data("hello".utf8).write(to: dir.appendingPathComponent("a.txt"))
    }

    override func tearDown() async throws { try? FileManager.default.removeItem(at: dir) }

    /// The engine: one lot waits, and a sending ends as the test says.
    private final class Engine: @unchecked Sendable {
        var sent: [Cbb_Api_V1_ClipSendMedia] = []
        var refuses: String?
        var into = ""

        func answer(_ op: ApiRequest.OneOf_Op) async throws -> ApiResponse.OneOf_Result? {
            switch op {
            case .clipFiles:
                var list = Cbb_Api_V1_ClipFilesResult(), files = Cbb_Api_V1_Files(), part = Cbb_Api_V1_MediaPart()
                (part.path, part.size) = ("b.png", 3)
                (files.id, files.origin.name, files.parts) = (Data([9]), "Mac", [part])
                list.files = [files]
                return .clipFiles(list)
            case let .clipMedia(m):
                into = m.into
                try FileManager.default.createDirectory(atPath: m.into, withIntermediateDirectories: false)
                try Data("png".utf8).write(to: URL(fileURLWithPath: m.into).appendingPathComponent("b.png"))
                var r = Cbb_Api_V1_ClipMediaResult(), part = Cbb_Api_V1_MediaPart()
                (part.path, part.size, part.file) = ("b.png", 3, m.into + "/b.png")
                r.parts = [part]
                return .clipMedia(r)
            case let .clipSendMedia(m):
                sent.append(m)
                if let refuses { throw ApiFailure(code: refuses, kind: .refused, message: "no") }
                return .clipSendMedia(.init())
            default: return .done(.init())
            }
        }
    }

    private func desk(_ engine: Engine) async -> (FileDesk, ScreenStore) {
        let logic = ScreenLogic(log: { _ in }, send: { try await engine.answer($0) })
        var state = Cbb_Api_V1_AppState(), event = ApiEvent(), mac = Cbb_Api_V1_Device(), can = Cbb_Api_V1_DeviceCan(), files = Cbb_Api_V1_Allowed()
        (mac.id, mac.name, mac.online) = (Data([2]), "Mac", true)
        (files.action, files.allowed) = ("send_files", true)
        (can.device, can.actions) = (mac.id, [files])
        (state.devices, state.can.devices, state.group.role) = ([mac], [can], .member)
        event.stateChanged = state
        logic.event(event)
        let screens = ScreenStore(logic), desk = FileDesk(screens, outbox: box) { _ in }
        screens.changed = { desk.changed($0) }
        return (desk, screens)
    }

    /// Waits for what the desk does in its own time.
    private func until(_ what: String, _ met: () -> Bool) async {
        for _ in 0..<500 where !met() { try? await Task.sleep(for: .milliseconds(10)) }
        XCTAssertTrue(met(), what)
    }

    /// The copies go once the device has the files, and stay while the person
    /// may send them again.
    func testFilesForADevice() async throws {
        let engine = Engine(), (desk, screens) = await desk(engine)
        do {
            try await desk.send(to: "02") { try $0.add(self.dir.appendingPathComponent("a.txt")) }
            XCTFail("FL is not open")
        } catch {}
        await desk.start(inGroup: true)
        engine.refuses = "command/no_files"
        try await desk.send(to: "02") { try $0.add(self.dir.appendingPathComponent("a.txt")) }
        await until("why they did not go") { screens.screens["FL"]?.files.going.first?.hasProblem == true }
        XCTAssertEqual(engine.sent.first?.device, Data([2]))
        XCTAssertEqual(box.lots().count, 1)
        engine.refuses = nil
        let number = try XCTUnwrap(screens.screens["FL"]?.files.going.first?.number)
        await screens.press(Screens.FL.sendAgain, on: Screens.FL.name, with: .going(number))
        XCTAssertEqual(engine.sent.count, 2)
        XCTAssertTrue(box.lots().isEmpty)
        XCTAssertEqual(desk.copying, 0)
    }

    /// A file that cannot be read sends nothing and leaves nothing.
    func testAFileThatCannotBeRead() async {
        let engine = Engine(), (desk, _) = await desk(engine)
        await desk.start(inGroup: true)
        do {
            try await desk.send(to: "02") { try $0.add(self.dir.appendingPathComponent("none")) }
            XCTFail("there is no such file")
        } catch { XCTAssertTrue(error is FileTree.Failure, "\(error)") }
        XCTAssertTrue(engine.sent.isEmpty)
        XCTAssertTrue(box.lots().isEmpty)
    }

    /// What another app shared asks for its device, one after the other; what
    /// the person does not send is erased, and no paste is taken for it.
    func testSharedFiles() async throws {
        for _ in 0..<2 {
            let draft = try box.draft()
            try draft.add(dir.appendingPathComponent("a.txt"))
            _ = try draft.finish()
        }
        let engine = Engine(), (desk, screens) = await desk(engine)
        let paste = try await desk.copy { try $0.add(self.dir.appendingPathComponent("a.txt")) }
        await desk.start(inGroup: false)
        XCTAssertNil(screens.screens["SF"])
        await desk.start(inGroup: true)
        let first = try XCTUnwrap(screens.screens["SF"]?.send.lot)
        await desk.leave()
        await until("the next ones ask") { screens.screens["SF"]?.send.lot != first && screens.screens["SF"] != nil }
        XCTAssertEqual(box.lots().count, 2)
        var mac = Cbb_Api_V1_ScreenPress.DeviceChoice()
        mac.device = Data([2])
        await desk.choose(Screens.SF.device, .device(mac))
        await until("SF is over") { screens.screens["SF"] == nil }
        await until("the files are there") { self.box.lots().count == 1 }
        XCTAssertEqual(box.lots().map(\.id), [paste.id])
        desk.remove(paste)
        XCTAssertTrue(box.lots().isEmpty)
    }

    /// The open files lie in a folder that goes with them.
    func testFilesAreOpenedAndKept() async throws {
        let engine = Engine(), (desk, screens) = await desk(engine)
        // The notification came before the app knew of the files.
        await desk.press(Data([9]))
        XCTAssertNil(desk.opened)
        await desk.start(inGroup: true)
        await until("they are open") { desk.opened != nil }
        XCTAssertEqual(desk.opened?.tops.map(\.lastPathComponent), ["b.png"])
        XCTAssertTrue(FileManager.default.fileExists(atPath: engine.into + "/b.png"))
        await desk.done(Screens.FL.photos)
        XCTAssertNil(desk.opened)
        XCTAssertFalse(FileManager.default.fileExists(atPath: engine.into))
        XCTAssertEqual(screens.screens["FL"]?.files.came.count, 0)
    }
}
