// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import Darwin
import XCTest
@testable import CBB

/// Files from this Mac to a device, against a stand-in for the service.
final class FileSenderTests: XCTestCase {
    private var dir = URL(fileURLWithPath: "/")

    override func setUpWithError() throws {
        // A socket's path is short.
        dir = URL(fileURLWithPath: "/tmp/cbb-\(UUID().uuidString.prefix(8))", isDirectory: true)
        try FileManager.default.createDirectory(at: dir.appendingPathComponent("trip"), withIntermediateDirectories: true)
        try Data("hello".utf8).write(to: dir.appendingPathComponent("trip/a.txt"))
    }

    override func tearDown() { try? FileManager.default.removeItem(at: dir) }

    /// What the service got, and the line of each message.
    private final class Got: @unchecked Sendable { var ops: [String] = [], parts: [Control.Part] = [], bytes = Data(), device = "" }

    /// How many services the test has had, each at a path of its own.
    private var services = 0

    /// A service for one request: it takes the files, all of them or only
    /// the request, and answers with lines.
    private func service(takesAll: Bool = true, _ lines: [String]) throws -> (ControlClient, Got) {
        services += 1
        let path = dir.appendingPathComponent("s\(services)").path
        let fd = socket(AF_UNIX, SOCK_STREAM, 0)
        var addr = sockaddr_un()
        addr.sun_family = sa_family_t(AF_UNIX)
        withUnsafeMutableBytes(of: &addr.sun_path) { $0.copyBytes(from: Array(path.utf8) + [0]) }
        let bound = withUnsafePointer(to: &addr) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { Darwin.bind(fd, $0, socklen_t(MemoryLayout<sockaddr_un>.size)) }
        }
        XCTAssertGreaterThanOrEqual(fd, 0)
        XCTAssertEqual(bound, 0)
        XCTAssertEqual(listen(fd, 1), 0)
        let got = Got()
        Thread.detachNewThread {
            let c = accept(fd, nil, nil)
            defer { close(c); close(fd) }
            var rest = Data()
            while let (h, body) = try? ControlClient.receive(c, into: &rest) {
                got.ops.append(h.op)
                if let p = h.part { got.parts.append(p) }
                if let d = h.device { got.device = d }
                got.bytes.append(body)
                if h.done == true || !takesAll { break }
            }
            for l in lines { try? ControlClient.send(c, Data((l + "\n").utf8)) }
            // Until the app has read them.
            shutdown(c, SHUT_WR)
            var one: UInt8 = 0
            while read(c, &one, 1) > 0 {}
        }
        return (ControlClient(path: path), got)
    }

    /// What the screen FL asks the engine for.
    private func send(_ c: ControlClient) async throws {
        var files = Cbb_Api_V1_ClipSendMedia()
        (files.parts, files.device) = (try FileTree([dir.appendingPathComponent("trip")]).parts, Data([0xAB, 0x12]))
        let answer = try await FileSender(client: c).send(files)
        XCTAssertEqual(answer, .clipSendMedia(.init()))
    }

    /// The code of the error that the sending ends with.
    private func code(_ c: ControlClient) async -> String {
        do { try await send(c) } catch { return (error as? ApiFailure)?.code ?? "\(error)" }
        return ""
    }

    /// The service gets the request, each part with its bytes and the end,
    /// as from `cbb send -on`.
    func testFilesGo() async throws {
        let (c, got) = try service([#"{"ok":{"name":"deck"},"done":true}"#])
        try await send(c)
        XCTAssertEqual(got.ops, ["send_media", "part", "part", "data", "part"])
        XCTAssertEqual(got.parts, [Control.Part(path: "trip", dir: true), Control.Part(path: "trip/a.txt", size: 5)])
        XCTAssertEqual(got.bytes, Data("hello".utf8))
        XCTAssertEqual(got.device, "ab12")
    }

    /// Why they did not go: what the device said, in the app's words.
    @MainActor func testARefusal() async throws {
        let (c, _) = try service([#"{"error":"deck takes no files","details":"command/no_files: none","why":"no_files","done":true}"#])
        do { try await send(c) } catch let why as ApiFailure {
            XCTAssertEqual(why.code, "command/no_files")
            XCTAssertTrue(MacModel().problem(of: why.error, on: "deck").hasPrefix(commandText("no_files", on: "deck", .main)))
            return
        }
        XCTFail("they went")
    }

    /// An error of the engine by its code, also when the service did not
    /// take all the files.
    func testAnErrorOfTheEngine() async throws {
        let (c, _) = try service(takesAll: false, [#"{"error":"the device is not connected","details":"commands/not_done (EngineError)","done":true}"#])
        let code = await code(c)
        XCTAssertEqual(code, "commands/not_done")
    }

    /// An error without a code keeps the service's text, a file that changed
    /// is an error of its own, and so is a connection that broke.
    func testOtherErrors() async throws {
        var h = Control.Header(op: "reply")
        XCTAssertNil(FileSender.failure(h))
        (h.error, h.details) = ("no device named deck", "looked: in the group")
        let why = try XCTUnwrap(FileSender.failure(h))
        XCTAssertEqual([why.code, why.message, why.error.details], ["service/refused", "no device named deck", "looked: in the group"])
        let (c, _) = try service([])
        let broke = await code(c)
        XCTAssertTrue(broke.contains("broken"), broke)
        var files = Cbb_Api_V1_ClipSendMedia()
        files.parts = try FileTree([dir.appendingPathComponent("trip")]).parts
        try FileManager.default.removeItem(at: dir.appendingPathComponent("trip/a.txt"))
        let (d, _) = try service(takesAll: false, [])
        do { _ = try await FileSender(client: d).send(files) } catch { return XCTAssertEqual((error as? ApiFailure)?.code, "clip/files", "\(error)") }
        XCTFail("they went")
    }
}
