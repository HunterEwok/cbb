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
    private final class Got: @unchecked Sendable { var ops: [String] = [], parts: [Control.Part] = [], bytes = Data(), device = "", asks = false }

    /// A service for one request: it takes the files, all of them or only
    /// the request, and answers with lines.
    private func service(takesAll: Bool = true, _ lines: [String]) throws -> (ControlClient, Got) {
        let path = dir.appendingPathComponent("s").path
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
                if let d = h.device { (got.device, got.asks) = (d, h.moved != nil) }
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

    private func send(_ c: ControlClient, _ moved: @escaping (Control.Moved) -> Void = { _ in }) throws {
        try FileSender(client: c).sendNow(FileTree([dir.appendingPathComponent("trip")]), to: "ab12", name: "deck", moved: moved)
    }

    /// The service gets the request, each part with its bytes and the end,
    /// as from `cbb send -on`, and the app hears how far the files are.
    func testFilesGo() throws {
        let (c, got) = try service([#"{"ok":{"moved":{"done":2,"total":5}}}"#, #"{"ok":{"name":"deck"},"done":true}"#])
        var heard: [Control.Moved] = []
        try send(c) { heard.append($0) }
        XCTAssertEqual(heard, [Control.Moved(done: 2, total: 5)])
        XCTAssertEqual(got.ops, ["send_media", "part", "part", "data", "part"])
        XCTAssertEqual(got.parts, [Control.Part(path: "trip", dir: true), Control.Part(path: "trip/a.txt", size: 5)])
        XCTAssertEqual(got.bytes, Data("hello".utf8))
        XCTAssertEqual(got.device, "ab12")
        XCTAssertTrue(got.asks)
    }

    /// Why they did not go: what the device said, in the app's words.
    func testARefusal() throws {
        let (c, _) = try service([#"{"error":"deck takes no files","details":"command/no_files: none","why":"no_files","done":true}"#])
        XCTAssertThrowsError(try send(c)) {
            XCTAssertEqual(MacModel.describe($0, details: false), MacModel.refusal("no_files", on: "deck"))
        }
    }

    /// An error of the engine by its code, also when the service did not
    /// take all the files.
    func testAnErrorOfTheEngine() throws {
        let (c, _) = try service(takesAll: false, [#"{"error":"the device is not connected","details":"commands/not_done (EngineError)","done":true}"#])
        XCTAssertThrowsError(try send(c)) {
            XCTAssertEqual(($0 as? ApiFailure)?.code, "commands/not_done", "\($0)")
            XCTAssertTrue(MacModel.describe($0, details: true).contains("EngineError"))
        }
    }

    /// An error without a code keeps the service's text, and a connection
    /// that broke is an error too.
    func testOtherErrors() throws {
        var h = Control.Header(op: "reply")
        XCTAssertNil(FileSender.failure(h, "deck"))
        (h.error, h.details) = ("no device named deck", "looked: in the group")
        XCTAssertEqual(FileSender.failure(h, "deck") as? Control.Failure, .refused("no device named deck", detail: "looked: in the group"))
        let (c, _) = try service([])
        XCTAssertThrowsError(try send(c)) {
            guard case .broken? = $0 as? Control.Failure else { return XCTFail("\($0)") }
        }
    }
}
