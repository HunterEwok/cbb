// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation
import XCTest
@testable import CBBKit

/// The connection between an iPhone and its watch that the apps carry
/// (AppWire): over a link of the test, with two real engines.
final class AppWireTests: XCTestCase {
    /// An app at one end: its engine, which may make a group, and its wire.
    private final class App: Engine.OwnerHost, @unchecked Sendable {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("cbb-kit-wire-\(UUID().uuidString)")
        private(set) var engine: Engine!
        private(set) var wire: AppWire!
        /// The app at the other end, and whether the link is there.
        weak var other: App?
        /// The pieces on whose way the link breaks.
        var breaks: Set<Int> = []
        private let lock = NSLock()
        private var _linked = true, _pieces = 0
        private var states: [Cbb_Api_V1_ProcessState] = []
        var linked: Bool {
            get { lock.withLock { _linked } }
            set { lock.withLock { _linked = newValue } }
        }
        var pieces: Int { lock.withLock { _pieces } }

        init(name: String, os: String) throws {
            try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
            var c = Cbb_Api_V1_EngineConfig()
            (c.dir, c.name, c.os, c.version) = (dir.path, name, os, "0.7.0")
            (c.folderKey, c.noMdns) = (Data(repeating: 7, count: 32), true)
            engine = try Engine.open(c, host: self)
            wire = AppWire(call: { [weak self] op in _ = try self?.engine.call(op) },
                           send: { [weak self] m in try await self?.bring(m) ?? false }, log: { _ in })
        }

        /// As the system's link does: a dictionary and its answer, or an
        /// error when the two do not reach each other.
        private func bring(_ m: AppWire.Message) async throws -> Bool {
            guard linked, let other, let there = AppWire.Message(m.dictionary) else { throw URLError(.notConnectedToInternet) }
            if case .bytes = m.says, lock.withLock({ _pieces += 1; return breaks.contains(_pieces) }) { throw URLError(.networkConnectionLost) }
            return await other.wire.came(there)
        }

        func end() {
            wire.lost()
            engine.close()
            try? FileManager.default.removeItem(at: dir)
        }

        func event(_ e: ApiEvent) {
            switch e.event {
            case let .hostWire(w)?: wire.event(w)
            case let .process(p)?: lock.withLock { states.append(p) }
            default: break
            }
        }
        func log(_: String) {}
        func transmit(_: Data, cap _: Int) -> Data? { nil }
        func ownerKey(open _: Bool, _ bytes: Data) throws -> Data { Data(bytes.map { $0 ^ 0x5a }) }

        func opens(_ o: Cbb_Api_V1_ProcessOpen) throws -> Cbb_Api_V1_ProcessOpenResult {
            let opened = try engine.ask(.processOpen(o), "process.open") { if case let .processOpen(o) = $0 { o } else { nil } }
            lock.withLock { states.append(opened.state) }
            return opened
        }

        func answers(_ process: String, _ a: (inout Cbb_Api_V1_ProcessAnswer) -> Void) throws {
            var answer = Cbb_Api_V1_ProcessAnswer()
            answer.process = process
            a(&answer)
            try engine.call(.processAnswer(answer))
        }

        /// The first state that `pick` takes something from, within a minute.
        func state<T>(_ what: String, _ pick: (Cbb_Api_V1_ProcessState.OneOf_State) -> T?) async throws -> (at: UInt64, T) {
            for _ in 0..<6000 {
                let all = lock.withLock { states }
                if let t = all.compactMap({ s in s.state.flatMap(pick).map { (s.version, $0) } }).first { return t }
                try await Task.sleep(nanoseconds: 10_000_000)
            }
            throw Engine.Mismatch(what)
        }

        var inGroup: Bool {
            (try? engine.ask(.engineHello(.init()), "engine.hello") { if case let .engineHello(h) = $0 { h.inGroup } else { nil } }) ?? false
        }

        var online: Int {
            (try? engine.ask(.devicesList(.init()), "devices.list") {
                if case let .devicesList(l) = $0 { l.devices.filter { $0.online && !$0.self_p }.count } else { nil }
            }) ?? 0
        }
    }

    private func pair() throws -> (phone: App, watch: App) {
        let (phone, watch) = (try App(name: "iPhone", os: "ios"), try App(name: "Watch", os: "watchos"))
        (phone.other, watch.other) = (watch, phone)
        return (phone, watch)
    }

    /// Opens the connection, and again after each end, until `done`.
    private func carries(_ app: App, _ dials: Cbb_Api_V1_HostWireOpen.Dials, until done: @escaping @Sendable () -> Bool) async throws {
        let again = Task {
            while !Task.isCancelled {
                try? await app.wire.run(dials)
                try? await Task.sleep(nanoseconds: 50_000_000)
            }
        }
        defer { again.cancel() }
        for _ in 0..<3000 where !done() { try await Task.sleep(nanoseconds: 20_000_000) }
        XCTAssertTrue(done())
    }

    /// The iPhone makes a group and adds its watch by the code that the watch
    /// shows: the person is asked nothing more, and the two stay connected
    /// afterwards, also after the link was gone.
    func testAWatchJoinsOverTheLinkOfItsPhone() async throws {
        let (phone, watch) = try pair()
        defer { phone.end(); watch.end() }
        try await joins(phone, watch)

        // The link goes, and both hear of it from nobody.
        (phone.linked, watch.linked) = (false, false)
        phone.wire.lost()
        watch.wire.lost()
        XCTAssertFalse(phone.wire.isOpen)
        do {
            try await phone.wire.run(.group)
            XCTFail("a link that is not there")
        } catch { XCTAssertTrue(error is URLError, "\(error)") }
        (phone.linked, watch.linked) = (true, true)
        try await carries(phone, .group) { phone.online == 1 && watch.online == 1 }
    }

    /// The link breaks on the way of a piece, at either end, and the next
    /// connection goes on.
    func testAWatchJoinsOverALinkThatBreaks() async throws {
        let (phone, watch) = try pair()
        defer { phone.end(); watch.end() }
        (phone.breaks, watch.breaks) = ([2, 7], [3])
        try await joins(phone, watch)
        XCTAssertGreaterThan(phone.pieces, 7)
    }

    private func joins(_ phone: App, _ watch: App) async throws {
        var open = Cbb_Api_V1_ProcessOpen()
        open.createGroup = .init()
        let made = try phone.opens(open)
        try phone.answers(made.process) { $0.saved = true }

        open = Cbb_Api_V1_ProcessOpen()
        open.join.ownCode.carried = true
        let joins = try watch.opens(open)
        guard case let .showCode(shown)? = joins.state.state else { return XCTFail("no code: \(joins)") }
        XCTAssertTrue(shown.qr.hasPrefix("cbb://watch?"), shown.qr)

        open = Cbb_Api_V1_ProcessOpen()
        (open.addDevice.joiner, open.addDevice.carries) = (shown.qr, true)
        let adds = try phone.opens(open)
        let (_, carrying) = try await phone.state("connecting") { if case let .connecting(c) = $0 { c.carried } else { nil } }
        XCTAssertTrue(carrying)
        let runs = Task { try await self.carries(phone, .new) { watch.inGroup } }
        let (at, asks) = try await phone.state("confirm") { if case let .confirm(c) = $0 { c } else { nil } }
        XCTAssertTrue(asks.agreed, "the person agreed with the code")
        XCTAssertEqual(asks.name, "Watch")
        try phone.answers(adds.process) { ($0.confirm, $0.version) = (true, at) }
        try await runs.value
        XCTAssertTrue(watch.inGroup)
        XCTAssertGreaterThan(phone.pieces, 0)
    }

    /// An end whose engine takes no connection refuses it, and the other one
    /// keeps none.
    func testAnEndThatTakesNone() async throws {
        let (phone, watch) = try pair()
        defer { phone.end(); watch.end() }
        do {
            try await phone.wire.run(.group)
            XCTFail("a watch in no group took it")
        } catch { XCTAssertTrue(error is AppWire.Refused, "\(error)") }
        XCTAssertFalse(phone.wire.isOpen)
        XCTAssertFalse(watch.wire.isOpen)
        let late = await watch.wire.came(.init(wire: "gone", says: .bytes(Data([1]))))
        XCTAssertFalse(late)
    }

    func testAMessageOverTheLink() {
        for says in [AppWire.Message.Says.open, .bytes(Data()), .bytes(Data([1, 2])), .over] {
            let m = AppWire.Message(wire: "w", says: says)
            XCTAssertEqual(AppWire.Message(m.dictionary), m)
        }
        XCTAssertNil(AppWire.Message(["near": true]))
    }
}
