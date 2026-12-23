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
        var signature: Data?
        var card: Data?
        var signed: [Data] = []
        var sent: [Data] = []
        var events: [ApiEvent] = []
        var lines: [String] = []

        func sign(key: Data, digest: Data) throws -> Data {
            signed = [key, digest]
            guard let signature else { throw Engine.Failure(code: "test/no_key", message: "no key") }
            return signature
        }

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

    private func sign() -> (code: Int32, sig: Data) {
        let key = [UInt8](repeating: 4, count: 65), digest = [UInt8](repeating: 7, count: 32)
        var sig = [UInt8](repeating: 0, count: 72)
        var len = 0
        let code = engineSign(ctx, key, key.count, digest, &sig, &len)
        return (code, Data(sig.prefix(len)))
    }

    func testTheCoreGetsASignature() {
        phone.signature = Data([1, 2, 3])
        let got = sign()
        XCTAssertEqual(got.code, 0)
        XCTAssertEqual(got.sig, Data([1, 2, 3]))
        XCTAssertEqual(phone.signed, [Data(repeating: 4, count: 65), Data(repeating: 7, count: 32)])
    }

    func testNoSignatureIsLoggedAndOneTooLongIsRefused() {
        XCTAssertEqual(sign().code, -1)
        XCTAssertTrue(phone.lines.first?.contains("test/no_key") ?? false, "\(phone.lines)")
        phone.signature = Data(count: 73)
        XCTAssertEqual(sign().code, -1)
        XCTAssertEqual(engineSign(nil, nil, 0, nil, nil, nil), -1)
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

    /// The core that gives no answer at all has a bug, and the app says so.
    func testNoAnswerIsAFailure() {
        XCTAssertEqual(Engine.take(nil, 0).error.code, "engine/bug")
    }

    /// The host of an engine of no group logs, signs nothing and has no card.
    func testTheToolsHost() {
        final class Lines: @unchecked Sendable { var all: [String] = [] }
        let lines = Lines()
        let host = ToolsHost { lines.all.append($0) }
        host.log("a line")
        host.event(ApiEvent())
        XCTAssertEqual(lines.all, ["a line"])
        XCTAssertNil(host.transmit(Data([1]), cap: 1))
        XCTAssertThrowsError(try host.sign(key: Data(), digest: Data())) { XCTAssertEqual(($0 as? Engine.Failure)?.code, "engine/bug") }
    }
}
