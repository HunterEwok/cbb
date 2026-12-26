// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Crypto
import Foundation
import XCTest
@testable import CBBKit

/// The engine inside the app (Engine): the fake engine answers the API,
/// the tools engine makes push keys, many threads call at once, and a phone
/// makes a group.
final class EngineTests: XCTestCase {
    private final class Quiet: Engine.Host, @unchecked Sendable {
        private let lock = NSLock()
        private var _events: [ApiEvent] = []
        var events: [ApiEvent] { lock.withLock { _events } }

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

    /// The main device whose key for closing the group is gone: closing says
    /// so, leaving is still refused, and leaving without closing works. Where
    /// the key opens, leaving without closing is refused like leaving.
    func testAMainDeviceWithoutItsKeyLeavesWithoutClosing() throws {
        func refusal(_ e: Engine, _ how: Leaving) -> Error? {
            do { try e.call(.groupLeave(how.request)) } catch { return error }
            return nil
        }
        let e = try fake("root_key_lost")
        defer { e.close() }
        let unclosed = try XCTUnwrap(refusal(e, .close))
        XCTAssertTrue(Leaving.close.keysGone(unclosed), "\(unclosed)")
        XCTAssertFalse(Leaving.leave.keysGone(unclosed), "only closing asks the question")
        XCTAssertEqual((refusal(e, .leave) as? Engine.Failure)?.code, "group/root_leaves")
        XCTAssertNil(refusal(e, .withoutClosing))
        let keyed = try fake("root")
        defer { keyed.close() }
        let refused = try XCTUnwrap(refusal(keyed, .withoutClosing) as? Engine.Failure)
        XCTAssertEqual(refused.code, "group/root_leaves")
        XCTAssertFalse(Leaving.close.keysGone(refused))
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

    func testTheToolsEngineHasNoGroup() throws {
        let h = try hello(Tools.engine)
        XCTAssertFalse(h.inGroup)
        XCTAssertEqual(h.core, "cpb")
        XCTAssertFalse(h.capabilities.contains("group.create"), "an engine of no group's key makes no group")
        XCTAssertThrowsError(try ToolsSigns().sign()) { XCTAssertTrue($0 is Engine.Failure) }
    }

    /// The app hears from the core that push does not work yet
    /// (docs/bus.md, "Not built").
    func testPushIsNotWrittenYet() {
        XCTAssertThrowsError(try Push.register(Tools.engine, token: Data([1]), env: Push.Env.apns)) {
            XCTAssertEqual(($0 as? Engine.Failure)?.code, "engine/not_written")
        }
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

    /// A host that keeps the keys of the group owner as the app does: it
    /// makes a new key to seal, in place of the one before. It has none while
    /// `gone`.
    private final class Keeper: Engine.OwnerHost, @unchecked Sendable {
        private let lock = NSLock()
        private var key: SymmetricKey?
        private var last = Data()
        private var none = true

        var gone: Bool {
            get { lock.withLock { none } }
            set { lock.withLock { none = newValue } }
        }

        /// What it sealed last.
        var sealed: Data { lock.withLock { last } }

        func ownerKey(open: Bool, _ bytes: Data) throws -> Data {
            try lock.withLock {
                if !open { key = SymmetricKey(size: .bits256) }
                guard let key, !none else { throw OwnerKeyFailure.lost }
                if open { return try ChaChaPoly.open(ChaChaPoly.SealedBox(combined: bytes), using: key) }
                last = try ChaChaPoly.seal(bytes, using: key).combined
                return last
            }
        }

        func event(_: ApiEvent) {}
        func log(_: String) {}
        func transmit(_: Data, cap _: Int) -> Data? { nil }
    }

    func testAPhoneHearsWhatTheBusCannotDoYet() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("cbb-kit-join-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        var c = Cbb_Api_V1_EngineConfig()
        (c.dir, c.name, c.os, c.version) = (dir.path, "iPhone", "ios", "0.7.0")
        c.noMdns = true
        let e = try Engine.open(c, host: Quiet())
        defer { e.close() }
        var open = Cbb_Api_V1_ProcessOpen()
        open.join.invite = "x"
        XCTAssertThrowsError(try e.call(.processOpen(open))) { err in
            let f = err as? Engine.Failure
            XCTAssertEqual(f?.code, "engine/not_written")
            XCTAssertFalse(f?.error.details.isEmpty ?? true, "the details name what it waits for")
        }
        // This app has no place for the keys of a group.
        open.changeRoot = Cbb_Api_V1_ProcessOpen.ChangeRoot()
        XCTAssertThrowsError(try e.call(.processOpen(open))) { err in
            XCTAssertEqual((err as? Engine.Failure)?.code, "records/key")
        }
        // The digits are the new device's own: it shows them, and the main
        // device enters them.
        open.join.digits = "55667788"
        XCTAssertThrowsError(try e.call(.processOpen(open))) { err in
            XCTAssertEqual((err as? Engine.Failure)?.code, "join/host_digits")
        }
        XCTAssertFalse(try hello(e).inGroup)
    }

    /// A phone makes a group: its keys are sealed by the app's key, and the
    /// phone is in it once its person kept the recovery key, not before.
    func testAPhoneMakesAGroup() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("cbb-kit-group-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        var c = Cbb_Api_V1_EngineConfig()
        (c.dir, c.name, c.os, c.version) = (dir.path, "iPhone", "ios", "0.7.0")
        (c.folderKey, c.noMdns) = (Data(repeating: 7, count: 32), true)
        let none = try Engine.open(c, host: Quiet())
        XCTAssertFalse(try hello(none).capabilities.contains("group.create"), "a host without such a key")
        none.close()
        let keeper = Keeper()
        let e = try Engine.open(c, host: keeper)
        defer { e.close() }
        XCTAssertTrue(try hello(e).capabilities.contains("group.create"))
        var open = Cbb_Api_V1_ProcessOpen()
        open.createGroup = .init()
        XCTAssertThrowsError(try e.call(.processOpen(open))) { XCTAssertEqual(($0 as? Engine.Failure)?.code, "records/key_lost") }
        keeper.gone = false
        let opened = try e.ask(.processOpen(open), "process.open") { if case let .processOpen(o) = $0 { o } else { nil } }
        guard case let .showRecovery(sheet)? = opened.state.state else { return XCTFail("no recovery key: \(opened)") }
        XCTAssertEqual(sheet.text.count, 4)
        XCTAssertFalse(try hello(e).inGroup)
        var a = Cbb_Api_V1_ProcessAnswer()
        (a.process, a.saved) = (opened.process, true)
        try e.call(.processAnswer(a))
        XCTAssertTrue(try hello(e).inGroup)
        XCTAssertEqual(try hello(e).role, .root)
        // Another group is refused before the app is asked for a key: the one
        // of this group still opens.
        XCTAssertThrowsError(try e.call(.processOpen(open))) { XCTAssertEqual(($0 as? Engine.Failure)?.code, "group/already") }
        XCTAssertEqual(try keeper.ownerKey(open: true, keeper.sealed).count, 32)
    }

    #if compiler(>=6.2)
    /// A phone whose chip signs, here with a key in memory: the core takes its
    /// signatures, asks for one for the group and one for each change, and
    /// keeps the chip's reference alone.
    @available(iOS 26.0, macOS 26.0, watchOS 26.0, *)
    private final class Chipped: Engine.ChipHost, @unchecked Sendable {
        private let lock = NSLock()
        private var key: MLDSA87.PrivateKey?
        private var asked: [Engine.ChipPurpose] = []
        private let keeper = Keeper()

        init() { keeper.gone = false }

        var purposes: [Engine.ChipPurpose] { lock.withLock { asked } }

        func chipMake() throws -> ChipKey {
            let made = try MLDSA87.PrivateKey()
            lock.withLock { key = made }
            return ChipKey(reference: Data("reference".utf8), publicKey: made.publicKey.rawRepresentation)
        }

        func chipSign(_ bytes: Data, with reference: Data, for purpose: Engine.ChipPurpose,
                      answer: @escaping @Sendable (Result<Data, ChipFailure>) -> Void) {
            let key = lock.withLock { () -> MLDSA87.PrivateKey? in
                asked.append(purpose)
                return reference == Data("reference".utf8) ? self.key : nil
            }
            DispatchQueue.global().async {
                answer(Result { try key.unwrapped().signature(for: bytes) }.mapError { $0 as? ChipFailure ?? .failed(ChipCause($0)) })
            }
        }

        func chipCancel() {}
        func chipKeepOnly(_ references: [Data]) { if references.isEmpty { lock.withLock { key = nil } } }
        func ownerKey(open: Bool, _ bytes: Data) throws -> Data { try keeper.ownerKey(open: open, bytes) }
        func event(_: ApiEvent) {}
        func log(_: String) {}
        func transmit(_: Data, cap _: Int) -> Data? { nil }
    }

    @available(iOS 26.0, macOS 26.0, watchOS 26.0, *)
    func testAPhoneMakesAGroupWithAKeyInItsChip() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("cbb-kit-chip-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        var c = Cbb_Api_V1_EngineConfig()
        (c.dir, c.name, c.os, c.version) = (dir.path, "iPhone", "ios", "0.7.0")
        (c.folderKey, c.noMdns) = (Data(repeating: 7, count: 32), true)
        let phone = Chipped()
        let e = try Engine.open(c, host: phone)
        defer { e.close() }
        var open = Cbb_Api_V1_ProcessOpen()
        open.createGroup = .init()
        let opened = try e.ask(.processOpen(open), "process.open") { if case let .processOpen(o) = $0 { o } else { nil } }
        var a = Cbb_Api_V1_ProcessAnswer()
        (a.process, a.saved) = (opened.process, true)
        try e.call(.processAnswer(a))
        let group = try e.ask(.groupSnapshot(.init()), "group.snapshot") { if case let .groupSnapshot(s) = $0 { s } else { nil } }
        XCTAssertEqual(group.ownerKey, "chip")
        var times = Cbb_Api_V1_GroupLifetimes()
        times.copyMs = 60_000
        try e.call(.groupLifetimes(times))
        XCTAssertEqual(phone.purposes, [.create, .change])
    }
    #endif
}

private extension Optional {
    func unwrapped() throws -> Wrapped {
        guard let self else { throw ChipFailure.lost(ChipCause(type: "test", code: 0, message: "no value")) }
        return self
    }
}
