// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

@testable import CBBKit
import Foundation
import XCTest

/// What the core gets from the app through its callbacks (cbb_host): each
/// carries bytes both ways and answers -1 when the app has nothing to give,
/// which it logs, and nothing it cannot read or hold gets through.
final class EngineCallbackTests: XCTestCase {
    private final class Phone: Engine.Host, @unchecked Sendable {
        var card: Data?
        var sent: [Data] = []
        var events: [ApiEvent] = []
        var lines: [String] = []

        func event(_ event: ApiEvent) { events.append(event) }
        func log(_ line: String) { lines.append(line) }
        func transmit(_ apdu: Data, cap _: Int) -> Data? {
            sent.append(apdu)
            return card
        }
    }

    private let phone = Phone()
    private lazy var ctx = Unmanaged.passRetained(Box(phone)).toOpaque()

    override func tearDown() {
        Unmanaged<Box>.fromOpaque(ctx).release()
        super.tearDown()
    }

    func testEventsAndLinesReachTheApp() throws {
        var event = ApiEvent()
        event.process.process = "p9"
        let bytes = [UInt8](try event.serializedData())
        engineEvent(ctx, bytes, bytes.count)
        XCTAssertEqual(phone.events, [event])
        engineEvent(ctx, [0x80], 1)
        XCTAssertEqual(phone.events.count, 1)
        XCTAssertTrue(phone.lines.first?.contains("does not read") ?? false, "\(phone.lines)")
        engineLog(ctx, Array("a line".utf8), 6)
        XCTAssertEqual(phone.lines.last, "a line")
        engineEvent(nil, nil, 0)
        engineLog(nil, nil, 0)
        XCTAssertEqual(phone.lines.count, 2)
    }

    func testACardsAnswerFitsWhatTheCoreHasRoomFor() {
        var out = [UInt8](repeating: 0, count: 4)
        var len = 0
        XCTAssertEqual(engineTransmit(ctx, [1, 2], 2, &out, 4, &len), -1, "there is no card")
        phone.card = Data([0x90, 0])
        XCTAssertEqual(engineTransmit(ctx, nil, 0, &out, 4, &len), 0)
        XCTAssertEqual(Data(out.prefix(len)), Data([0x90, 0]))
        XCTAssertEqual(phone.sent, [Data([1, 2]), Data()])
        phone.card = Data(count: 5)
        XCTAssertEqual(engineTransmit(ctx, [1], 1, &out, 4, &len), -1)
        XCTAssertEqual(engineTransmit(nil, nil, 0, nil, 0, nil), -1)
    }

    private final class Keeper: Engine.OwnerHost, @unchecked Sendable {
        var answer: Result<Data, Error> = .success(Data([9, 8]))
        var asked: [(open: Bool, bytes: Data)] = []
        var lines: [String] = []
        func ownerKey(open: Bool, _ bytes: Data) throws -> Data {
            asked.append((open, bytes))
            return try answer.get()
        }

        func event(_: ApiEvent) {}
        func log(_ line: String) { lines.append(line) }
        func transmit(_: Data, cap _: Int) -> Data? { nil }
    }

    /// The core tells a person who did not confirm from a key that is gone
    /// and from a fault.
    func testTheKeyOfTheGroupOwner() {
        let keeper = Keeper()
        let ctx = Unmanaged.passRetained(Box(keeper)).toOpaque()
        defer { Unmanaged<Box>.fromOpaque(ctx).release() }
        var out = [UInt8](repeating: 0, count: 512)
        var len = 0
        XCTAssertEqual(engineOwner(ctx, 0, [1, 2, 3], 3, &out, &len), 0)
        XCTAssertEqual(Data(out.prefix(len)), Data([9, 8]))
        XCTAssertEqual(engineOwner(ctx, 1, [4], 1, &out, &len), 0)
        XCTAssertEqual(keeper.asked.map(\.open), [false, true])
        XCTAssertEqual(keeper.asked.map(\.bytes), [Data([1, 2, 3]), Data([4])])
        let failures: [(Error, Int32)] = [
            (OwnerKeyFailure.declined, 1), (OwnerKeyFailure.lost, 2), (OwnerKeyFailure.unsupported, -1),
            (Engine.Failure(code: "test/no_key", message: "no key"), -1),
        ]
        for (error, code) in failures {
            keeper.answer = .failure(error)
            XCTAssertEqual(engineOwner(ctx, 1, [4], 1, &out, &len), code, "\(error)")
        }
        XCTAssertEqual(keeper.lines.count, failures.count, "each is in the log")
        keeper.answer = .success(Data(count: 513))
        XCTAssertEqual(engineOwner(ctx, 1, [4], 1, &out, &len), -1)
        XCTAssertEqual(engineOwner(self.ctx, 1, [4], 1, &out, &len), -1, "a host without such a key")
        XCTAssertEqual(engineOwner(nil, 1, nil, 0, nil, nil), -1)
    }

    private final class Chipped: Engine.ChipHost, @unchecked Sendable {
        var made: Result<ChipKey, Error> = .success(ChipKey(reference: Data([5, 6]), publicKey: Data(count: 2592)))
        var signed: [(bytes: Data, reference: Data, purpose: Engine.ChipPurpose)] = []
        var kept: [[Data]] = []
        var cancelled = 0
        func chipMake() throws -> ChipKey { try made.get() }
        func chipSign(_ bytes: Data, with reference: Data, for purpose: Engine.ChipPurpose, answer: @escaping @Sendable (Result<Data, ChipFailure>) -> Void) {
            signed.append((bytes, reference, purpose))
            answer(.success(Data([1])))
        }

        func chipCancel() { cancelled += 1 }
        func chipKeepOnly(_ references: [Data]) { kept.append(references) }
        func ownerKey(open _: Bool, _ bytes: Data) throws -> Data { bytes }
        func event(_: ApiEvent) {}
        func log(_: String) {}
        func transmit(_: Data, cap _: Int) -> Data? { nil }
    }

    /// The chip's keys and signatures, and why there is none, reach the core.
    func testTheChipOfTheOwnerKey() {
        let phone = Chipped()
        let ctx = Unmanaged.passRetained(Box(phone)).toOpaque()
        defer { Unmanaged<Box>.fromOpaque(ctx).release() }
        var out = [UInt8](repeating: 0, count: 16384), publicKey = [UInt8](repeating: 1, count: 2592)
        var len = 0
        XCTAssertEqual(engineChipMake(ctx, &out, &len, &publicKey), 0)
        XCTAssertEqual(Data(out.prefix(len)), Data([5, 6]))
        XCTAssertEqual(publicKey, [UInt8](repeating: 0, count: 2592))
        let cause = ChipCause(type: "T", code: -7, message: "why")
        let failures: [(Error, Int32, String)] = [
            (ChipFailure.declined, 1, ""), (ChipFailure.lost(cause), 2, "T -7: why"), (ChipFailure.unsupported(cause), 3, "T -7: why"),
            (ChipFailure.failed(cause), -1, "T -7: why"),
        ]
        for (error, outcome, why) in failures {
            phone.made = .failure(error)
            XCTAssertEqual(engineChipMake(ctx, &out, &len, &publicKey), outcome)
            XCTAssertEqual(String(decoding: out.prefix(len), as: UTF8.self), why)
        }
        phone.made = .success(ChipKey(reference: Data([5]), publicKey: Data(count: 32)))
        XCTAssertEqual(engineChipMake(ctx, &out, &len, &publicKey), 3, "a key of another kind")
        XCTAssertEqual(engineChipMake(self.ctx, &out, &len, &publicKey), -1, "a host without a chip")

        // Nobody waits for request 0, so its answers go nowhere.
        engineChipSign(ctx, 0, 1, [5, 6], 2, [7, 8, 9], 3)
        XCTAssertEqual(phone.signed.map(\.bytes), [Data([7, 8, 9])])
        XCTAssertEqual(phone.signed.map(\.reference), [Data([5, 6])])
        XCTAssertEqual(phone.signed.map(\.purpose), [.move])
        engineChipSign(ctx, 0, 9, [5], 1, [7], 1)
        engineChipSign(nil, 0, 1, nil, 0, nil, 0)
        XCTAssertEqual(phone.signed.count, 1)
        engineChipCancel(ctx)
        XCTAssertEqual(phone.cancelled, 1)
        let first: [UInt8] = [1, 2], second: [UInt8] = [3]
        first.withUnsafeBufferPointer { a in
            second.withUnsafeBufferPointer { b in
                engineChipKeepOnly(ctx, [a.baseAddress, b.baseAddress], [2, 1], 2)
            }
        }
        engineChipKeepOnly(ctx, nil, nil, 0)
        XCTAssertEqual(phone.kept, [[Data([1, 2]), Data([3])], []])
    }

    /// The core that gives no answer at all has a bug, and the app says so.
    func testNoAnswerIsAFailure() {
        XCTAssertEqual(Engine.take(nil, 0).error.code, "engine/bug")
    }

    /// The host of an engine of no group logs and has no card.
    func testTheToolsHost() {
        final class Lines: @unchecked Sendable { var all: [String] = [] }
        let lines = Lines()
        let host = ToolsHost { lines.all.append($0) }
        host.log("a line")
        host.event(ApiEvent())
        XCTAssertEqual(lines.all, ["a line"])
        XCTAssertNil(host.transmit(Data([1]), cap: 1))
    }
}
