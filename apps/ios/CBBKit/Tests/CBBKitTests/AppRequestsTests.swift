// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation
import XCTest
@testable import CBBKit
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif

/// The engine's requests that the app sends with the system's HTTP
/// (AppRequests), with a network and an engine of the test.
final class AppRequestsTests: XCTestCase {
    private typealias Says = Cbb_Api_V1_HostRequestAnswer.OneOf_Says

    /// The network: what the system asks of it, and what the test answers.
    private final class Net: URLProtocol {
        private static let lock = NSLock()
        nonisolated(unsafe) private static var all: [Net] = [], stopped: [String] = []

        static func clear() { lock.withLock { (all, stopped) = ([], []) } }
        static func ended(_ path: String) -> Bool { lock.withLock { stopped.contains(path) } }
        static func asked(_ path: String) -> Net? { lock.withLock { all.last { $0.request.url?.path == path } } }

        override static func canInit(with _: URLRequest) -> Bool { true }
        override static func canonicalRequest(for r: URLRequest) -> URLRequest { r }
        override func startLoading() { Self.lock.withLock { Self.all.append(self) } }
        override func stopLoading() { Self.lock.withLock { Self.stopped.append(request.url?.path ?? "") } }

        /// With the type that the server names (docs/mailbox.md): without one the system
        /// keeps an answer back until it has guessed the type from its bytes.
        func head(_ status: Int, _ fields: [String: String] = [:]) {
            let fields = fields.merging(["Content-Type": "application/octet-stream"]) { own, _ in own }
            let r = HTTPURLResponse(url: request.url!, statusCode: status, httpVersion: "HTTP/2", headerFields: fields)!
            client?.urlProtocol(self, didReceive: r, cacheStoragePolicy: .notAllowed)
        }
        func brings(_ text: String) { client?.urlProtocol(self, didLoad: Data(text.utf8)) }
        func ends() { client?.urlProtocolDidFinishLoading(self) }
        func fails(_ code: URLError.Code) { client?.urlProtocol(self, didFailWithError: URLError(code)) }
    }

    /// The engine: what the app said of each request, and whether anybody waits.
    private final class Asks: @unchecked Sendable {
        private let lock = NSLock()
        private var said: [(UInt64, Says)] = []
        private var gone: Set<UInt64> = []
        private(set) var requests: AppRequests!

        init() {
            requests = AppRequests(call: { [weak self] in try self?.takes($0) }, log: { _ in }, protocols: [Net.self])
        }

        private func takes(_ op: ApiRequest.OneOf_Op) throws {
            switch op {
            case let .hostRequestAnswer(a):
                try lock.withLock {
                    if gone.contains(a.request) { throw Engine.Failure(code: "host/request", kind: .refused, message: "") }
                    a.says.map { said.append((a.request, $0)) }
                }
            case let .hostRequestServer(s):
                if s.certificates != [Data("right".utf8)] { throw Engine.Failure(code: "server/another", kind: .refused, message: "") }
            default: XCTFail("\(op)")
            }
        }

        func forgets(_ number: UInt64) { lock.withLock { _ = gone.insert(number) } }

        func says(_ number: UInt64) -> [Says] { lock.withLock { said.filter { $0.0 == number }.map(\.1) } }

        func bytes(_ number: UInt64) -> String {
            says(number).map { if case let .bytes(b) = $0 { String(decoding: b, as: UTF8.self) } else { "" } }.joined()
        }

        func end(_ number: UInt64) -> Cbb_Api_V1_HostRequestAnswer.End? {
            if case let .end(e)? = says(number).last { e } else { nil }
        }

        func sends(_ number: UInt64, _ path: String, method: String = "GET", body: String = "") {
            var e = Cbb_Api_V1_HostRequest()
            e.request = number
            e.send.url = "https://one.example\(path)"
            e.send.method = method
            var f = Cbb_Api_V1_HostRequest.Field()
            (f.name, f.value) = ("cbb-token", "secret")
            e.send.fields = [f]
            e.send.body = Data(body.utf8)
            requests.event(e)
        }

        func over(_ number: UInt64) {
            var e = Cbb_Api_V1_HostRequest()
            (e.request, e.over) = (number, true)
            requests.event(e)
        }
    }

    private let engine = Asks()

    override func setUp() { Net.clear() }
    override func tearDown() { engine.requests.close() }

    private func until(_ what: String, _ done: () -> Bool) async throws {
        for _ in 0..<2000 where !done() { try await Task.sleep(nanoseconds: 5_000_000) }
        XCTAssertTrue(done(), what)
    }

    private func asked(_ path: String) async throws -> Net {
        try await until("\(path) is asked") { Net.asked(path) != nil }
        return try XCTUnwrap(Net.asked(path))
    }

    func testAnAnswerComesAsItIs() async throws {
        engine.sends(1, "/live")
        let net = try await asked("/live")
        XCTAssertEqual(net.request.value(forHTTPHeaderField: "cbb-token"), "secret")
        net.head(200, ["Retry-After": "7"])
        net.brings("one")
        // The engine has it before the answer is over.
        try await until("the first piece") { engine.bytes(1) == "one" }
        guard case let .head(h)? = engine.says(1).first else { return XCTFail("no head") }
        XCTAssertEqual([String(h.status), h.retryAfter], ["200", "7"])
        net.brings("two")
        net.ends()
        try await until("the end") { engine.end(1) != nil }
        XCTAssertEqual([engine.bytes(1), "\(engine.end(1)!.why)", engine.end(1)!.details], ["onetwo", "\(Cbb_Api_V1_HostRequestAnswer.Why.done)", ""])
        XCTAssertEqual(engine.requests.count, 0)
    }

    /// The engine asked one server: a redirect brings its request to no other.
    func testARedirectIsNotFollowed() throws {
        let from = try XCTUnwrap(URL(string: "https://one.example/a")), to = try XCTUnwrap(URL(string: "https://two.example/a"))
        let r = try XCTUnwrap(HTTPURLResponse(url: from, statusCode: 302, httpVersion: "HTTP/2", headerFields: nil))
        let session = URLSession(configuration: .ephemeral)
        defer { session.invalidateAndCancel() }
        var goes: [URLRequest?] = []
        engine.requests.urlSession(session, task: session.dataTask(with: from), willPerformHTTPRedirection: r,
                                   newRequest: URLRequest(url: to)) { goes.append($0) }
        XCTAssertEqual(goes, [nil])
    }

    /// Nobody waits any more: the engine says so itself, or refuses what comes.
    func testARequestIsCancelled() async throws {
        engine.sends(1, "/over")
        engine.sends(2, "/gone")
        _ = try await asked("/over")
        engine.over(1)
        try await until("the first is cancelled") { Net.ended("/over") }
        let net = try await asked("/gone")
        net.head(200)
        try await until("the head") { !engine.says(2).isEmpty }
        engine.forgets(2)
        net.brings("too late")
        try await until("the second is cancelled") { Net.ended("/gone") && engine.requests.count == 0 }
        XCTAssertEqual(engine.bytes(2), "")
    }

    /// What was under way ends where it began, and what follows goes too.
    func testAnotherNetworkCutsNothing() async throws {
        engine.sends(1, "/before")
        let before = try await asked("/before")
        engine.requests.moved()
        engine.sends(2, "/after")
        let after = try await asked("/after")
        for net in [before, after] { net.head(200); net.ends() }
        try await until("both end") { engine.end(1)?.why == .done && engine.end(2)?.why == .done }
    }

    func testAFailureSaysWhyAndNamesNoAddress() async throws {
        engine.sends(1, "/hidden-path")
        try await asked("/hidden-path").fails(.cannotConnectToHost)
        engine.sends(2, "/hidden-too")
        let net = try await asked("/hidden-too")
        net.head(200)
        try await until("the head") { !engine.says(2).isEmpty }
        net.fails(.networkConnectionLost)
        try await until("both end") { engine.end(1) != nil && engine.end(2) != nil }
        XCTAssertEqual([engine.end(1)!.why, engine.end(2)!.why], [.unreachable, .cut])
        XCTAssertTrue(engine.end(1)!.details.contains("-1004"), engine.end(1)!.details)

        let url = URL(string: "https://one.example/hidden-path")!
        let under = NSError(domain: "under", code: 5, userInfo: [NSURLErrorFailingURLErrorKey: url])
        let error = NSError(domain: NSURLErrorDomain, code: -1005, userInfo: [NSURLErrorFailingURLErrorKey: url, NSUnderlyingErrorKey: under])
        let words = AppRequests.words(error)
        XCTAssertTrue(words.hasSuffix("(NSURLErrorDomain -1005, under 5)"), words)
        XCTAssertFalse(words.contains("hidden"), words)
    }

    /// Whether the server may have taken a request, and who refused the server.
    func testWhyARequestFailed() {
        func why(_ c: URLError.Code, sent: Bool = false, head: Bool = false, right: Bool = false) -> Cbb_Api_V1_HostRequestAnswer.Why {
            AppRequests.why(URLError(c), sent: sent, head: head, right: right)
        }
        XCTAssertEqual(why(.notConnectedToInternet), .unreachable)
        XCTAssertEqual(why(.cannotFindHost, sent: true), .cut)
        XCTAssertEqual(why(.networkConnectionLost), .cut)
        XCTAssertEqual(why(.timedOut, head: true), .cut)
        // The engine took it, and the system did not.
        XCTAssertEqual(why(.serverCertificateUntrusted, right: true), .system)
        XCTAssertEqual(why(.secureConnectionFailed, right: true), .system)
        XCTAssertEqual(why(.secureConnectionFailed), .unreachable)
        XCTAssertEqual(AppRequests.why(CancellationError(), sent: false, head: false, right: false), .cut)
    }

    func testTheEngineLooksWhichServerItIs() {
        XCTAssertTrue(engine.requests.isRight(1, [Data("right".utf8)]))
        XCTAssertFalse(engine.requests.isRight(1, [Data("another".utf8)]))
    }
}
