// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Crypto
import Foundation
import XCTest
@testable import CBBKit

/// The engine inside the app (Engine): the fake engine answers the API,
/// the tools engine makes push keys, many threads call at once, and a phone
/// makes a group on the core 0.6 with its keys signing through the host.
final class EngineTests: XCTestCase {
    private final class Quiet: Engine.Host, @unchecked Sendable {
        private let lock = NSLock()
        private var _events: [ApiEvent] = []
        var events: [ApiEvent] { lock.withLock { _events } }

        func sign(key _: Data, digest _: Data) throws -> Data { throw Engine.Failure(code: "test/no_key", message: "no key") }
        func event(_ e: ApiEvent) { lock.withLock { _events.append(e) } }
        func log(_: String) {}
        func transmit(_: Data, cap _: Int) -> Data? { nil }
    }

    private func fake(_ scenario: String, host: Engine.Host = Quiet(), stepMS: UInt32 = 0) throws -> Engine {
        var c = Cbb_Api_V1_EngineConfig()
        c.os = "ios"
        c.fake.scenario = scenario
        c.fake.stepMs = stepMS
        return try Engine.open(c, host: host)
    }

    private func hello(_ e: Engine) throws -> Cbb_Api_V1_EngineHelloResult {
        try e.ask(.engineHello(.init()), "engine.hello") { if case let .engineHello(h) = $0 { h } else { nil } }
    }

    func testTheFakeEngineAnswersTheApi() throws {
        let e = try fake("member")
        defer { e.close() }
        let h = try hello(e)
        XCTAssertEqual(h.api, Engine.api)
        XCTAssertEqual(h.place, "fake")
        XCTAssertFalse(h.capabilities.isEmpty)
        XCTAssertNoThrow(try e.call(.clipCurrent(.init())))
    }

    /// The app's folders stay out of the device's backups.
    func testAnAppFolderStaysOutOfBackups() throws {
        #if canImport(Darwin)
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("cbb-folder-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        AppFolder.protect(dir)
        XCTAssertEqual(try dir.resourceValues(forKeys: [.isExcludedFromBackupKey]).isExcludedFromBackup, true)
        #endif
    }

    func testARefusalIsAFailure() throws {
        let e = try fake("no_group")
        defer { e.close() }
        XCTAssertThrowsError(try e.call(ApiRequest())) { err in
            XCTAssertEqual((err as? Engine.Failure)?.code, "engine/unavailable")
            XCTAssertTrue(String(describing: err).hasPrefix("engine: engine/unavailable: "))
        }
        XCTAssertThrowsError(try e.ask(.engineHello(.init()), "engine.hello") { _ in Int?.none }) { err in
            XCTAssertEqual((err as? Engine.Mismatch)?.what, "engine.hello")
        }
    }

    /// A config the engine refuses throws its Failure, and the Failure says
    /// all of it.
    func testAConfigTheEngineRefuses() {
        var c = Cbb_Api_V1_EngineConfig()
        c.fake.scenario = "no such scenario"
        XCTAssertThrowsError(try Engine.open(c, host: Quiet())) { XCTAssertTrue($0 is Engine.Failure, "\($0)") }
        let f = Engine.Failure(code: "c", message: "m", details: "d")
        XCTAssertEqual(f.description, "engine: c: m: d")
        XCTAssertEqual(Engine.Failure(code: "c", message: "m").description, "engine: c: m")
        XCTAssertEqual(f.code, "c")
        XCTAssertEqual(f.message, "m")
        XCTAssertEqual(f, Engine.Failure(f.error))
    }

    /// A process of the fake engine follows its script, and each state
    /// arrives as an event too.
    func testAProcessFollowsItsScript() throws {
        let host = Quiet()
        let e = try fake("no_group", host: host, stepMS: 5)
        defer { e.close() }
        var open = Cbb_Api_V1_ProcessOpen()
        open.createGroup = .init()
        let o = try e.ask(.processOpen(open), "process.open") { if case let .processOpen(o) = $0 { o } else { nil } }
        var st = o.state
        var answered = false
        for _ in 0..<200 {
            if case .done? = st.state { break }
            if case .showRecovery? = st.state, !answered {
                var a = Cbb_Api_V1_ProcessAnswer()
                (a.process, a.saved) = (o.process, true)
                try e.call(.processAnswer(a))
                answered = true
            }
            var n = Cbb_Api_V1_ProcessNext()
            (n.process, n.version, n.timeoutMs) = (o.process, st.version, 1000)
            st = try e.ask(.processNext(n), "process.next") { if case let .processState(s) = $0 { s } else { nil } }
        }
        guard case .done? = st.state else { return XCTFail("the process did not end: \(st)") }
        XCTAssertTrue(answered)
        XCTAssertTrue(host.events.contains { if case .process? = $0.event { true } else { false } })
        var close = Cbb_Api_V1_ProcessClose()
        close.process = o.process
        XCTAssertNoThrow(try e.call(.processClose(close)))
    }

    func testTheToolsEngineHasNoGroupAndMakesPushKeys() throws {
        let h = try hello(Tools.engine)
        XCTAssertFalse(h.inGroup)
        XCTAssertEqual(h.core, "0.6")
        XCTAssertFalse(h.capabilities.contains("group.create"), "an engine of no group's key makes no group")
        let a = try Push.newKeys(Tools.engine), b = try Push.newKeys(Tools.engine)
        XCTAssertEqual(a.key.count, 32)
        XCTAssertNotEqual(a.key, b.key)
        XCTAssertThrowsError(try ToolsSigns().sign()) { XCTAssertTrue($0 is Engine.Failure) }
    }

    /// The process's shared engine of no group opens once and stays.
    func testTheSharedEngineOpensOnce() throws {
        let a = try Engine.shared(), b = try Engine.shared()
        XCTAssertTrue(a === b)
        XCTAssertFalse(try hello(a).inGroup)
    }

    /// An engine of no group signs nothing: its host refuses.
    private struct ToolsSigns {
        func sign() throws {
            let dir = FileManager.default.temporaryDirectory.appendingPathComponent("cbb-kit-\(UUID().uuidString)")
            try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
            defer { try? FileManager.default.removeItem(at: dir) }
            let e = try Engine.tools(dir: dir) { _ in }
            defer { e.close() }
            var open = Cbb_Api_V1_ProcessOpen()
            open.createGroup = .init()
            _ = try e.call(.processOpen(open))
        }
    }

    /// The app calls the engine from many threads at once: each answer is
    /// the one asked for.
    func testManyThreadsCallAtOnce() {
        let ok = NSLock()
        var good = 0
        DispatchQueue.concurrentPerform(iterations: 64) { _ in
            if (try? hello(Tools.engine).api) == Engine.api { ok.withLock { good += 1 } }
        }
        XCTAssertEqual(good, 64)
    }

    /// The point of a P-256 key, the last 65 bytes of its
    /// SubjectPublicKeyInfo, as the engine names keys.
    private func point(_ s: SoftwareSigner) -> Data { s.publicKeyDER.suffix(65) }

    /// A phone makes a group on the core 0.6 through the engine, with its
    /// keys signing through the host's sign as the app's keychain does
    /// (SoftwareSigner standing in for it): the group's root is this device.
    func testAPhoneMakesAGroupWithItsKeys() throws {
        let device = SoftwareSigner(engine: Tools.engine), root = SoftwareSigner(engine: Tools.engine)
        final class Keys: Engine.Host, @unchecked Sendable {
            let keys: [Data: SoftwareSigner]
            private let lock = NSLock()
            private var _signed = 0
            var signed: Int { lock.withLock { _signed } }
            init(_ keys: [Data: SoftwareSigner]) { self.keys = keys }
            func sign(key: Data, digest: Data) throws -> Data {
                lock.withLock { _signed += 1 }
                guard let s = keys[key] else { throw Engine.Failure(code: "test/no_key", message: "no such key") }
                return try s.signature(digest: digest)
            }
            func event(_: ApiEvent) {}
            func log(_: String) {}
            func transmit(_: Data, cap _: Int) -> Data? { nil }
        }
        let host = Keys([point(device): device, point(root): root])
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("cbb-kit-group-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        var c = Cbb_Api_V1_EngineConfig()
        (c.dir, c.name, c.os, c.version) = (dir.path, "iPhone", "ios", "0.6.0")
        (c.deviceKey, c.groupKey, c.noMdns) = (point(device), point(root), true)
        let e = try Engine.open(c, host: host)
        defer { e.close() }
        XCTAssertTrue(try hello(e).capabilities.contains("group.create"))
        var open = Cbb_Api_V1_ProcessOpen()
        open.createGroup = .init()
        let o = try e.ask(.processOpen(open), "process.open") { if case let .processOpen(o) = $0 { o } else { nil } }
        guard case .showRecovery? = o.state.state else { return XCTFail("the recovery sheet comes first: \(o.state)") }
        var a = Cbb_Api_V1_ProcessAnswer()
        (a.process, a.saved) = (o.process, true)
        try e.call(.processAnswer(a))
        var st = o.state
        while true {
            switch st.state {
            case .done?, .failed?, .closed?: break
            default:
                var n = Cbb_Api_V1_ProcessNext()
                (n.process, n.version, n.timeoutMs) = (o.process, st.version, 30000)
                st = try e.ask(.processNext(n), "process.next") { if case let .processState(s) = $0 { s } else { nil } }
                continue
            }
            break
        }
        guard case .done? = st.state else { return XCTFail("the group is not made: \(st)") }
        let h = try hello(e)
        XCTAssertTrue(h.inGroup)
        XCTAssertEqual(h.role, .root)
        XCTAssertGreaterThan(host.signed, 0, "the keys signed through the host")
    }
}
