// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation

/// The bug report (docs/core-api.md, "Bug reports"): the engine's host.bug
/// operations (docs/api.md) build and seal the report and keep the state,
/// as JSON (`State`); this class keeps that state where
/// `load` and `save` say (the app's settings), posts with `post` and sends
/// again what waits. `post` takes the URL and the body and returns the
/// server's answer, or throws when the report did not go.
public final class BugReports: @unchecked Sendable {
    /// Where reports go (`cbb_core::bug::URL`).
    public static let url = "https://bug.cbb.tools/"

    /// What the app keeps between reports, as the engine gives it.
    public struct State: Codable, Equatable, Sendable {
        public struct Sent: Codable, Equatable, Sendable {
            public var fingerprint: String
            public var version: String
            public var fixed_in: String?
        }

        public struct Queued: Codable, Equatable, Sendable {
            public var fingerprint: String
            public var version: String
            public var post: String
            public var at_ms: Int64
        }

        public var sent: [Sent] = []
        public var allowed: UInt32 = 0
        public var always = false
        public var queue: [Queued] = []

        public init() {}

        public init(from d: Decoder) throws {
            let c = try d.container(keyedBy: CodingKeys.self)
            sent = try c.decodeIfPresent([Sent].self, forKey: .sent) ?? []
            allowed = try c.decodeIfPresent(UInt32.self, forKey: .allowed) ?? 0
            always = try c.decodeIfPresent(Bool.self, forKey: .always) ?? false
            queue = try c.decodeIfPresent([Queued].self, forKey: .queue) ?? []
        }
    }

    /// The report as it is sealed, and as "Technical details" shows it.
    public struct Report: Codable, Equatable, Sendable {
        public var v: Int
        public var kind: String
        public var code: Int64
        public var name: String
        public var `where`: String
        public var message: String
        public var details: String
        public var app: String
        public var version: String
        public var build: String
        public var os: String
        public var os_version: String
        public var model: String
        public var arch: String
        public var day: String
        public var log: [String]

        /// The report as readable text, for "Technical details".
        public var text: String {
            let e = JSONEncoder()
            e.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
            return (try? e.encode(self)).map { String(decoding: $0, as: UTF8.self) } ?? ""
        }
    }

    /// What the core made of a break: the report, the body to post, what
    /// the app does (`ask`, `send` or `skip`), whether the dialog offers
    /// "Always allow", and the version that fixes this break.
    public struct Offer: Sendable, Identifiable {
        public var report: Report
        public var fingerprint: String
        public var post: String
        public var url: String
        public var action: String
        public var offer_always: Bool
        public var fixed_in: String
        public var id: String { fingerprint }
    }

    /// The break the app tells: `kind` panic or error, the error's `name`
    /// (its code), message and details, the app and system, CBB's `log`
    /// (oldest first) and `names` that must not leave the device.
    public struct Input: Sendable {
        public var kind: String
        public var name: String
        public var message: String
        public var details: String
        public var app: String
        public var version: String
        public var build = ""
        public var os = ""
        public var os_version = ""
        public var model = ""
        public var arch = ""
        public var log: [String] = []
        public var names: [String] = []

        public init(kind: String, name: String, message: String, details: String, app: String, version: String) {
            (self.kind, self.name, self.message, self.details, self.app, self.version) = (kind, name, message, details, app, version)
        }
    }

    private let engine: @Sendable () throws -> Engine
    private let load: () -> Data?
    private let save: (Data) -> Void
    private let post: (String, Data) throws -> Data
    private let now: () -> Int64
    private let lock = NSLock()

    public init(engine: @escaping @Sendable () throws -> Engine = Engine.shared, load: @escaping () -> Data?, save: @escaping (Data) -> Void,
                post: @escaping (String, Data) throws -> Data,
                now: @escaping () -> Int64 = { Int64(Date().timeIntervalSince1970 * 1000) }) {
        (self.engine, self.load, self.save, self.post, self.now) = (engine, load, save, post, now)
    }

    /// The state as the engine reads it: what `save` kept, or none.
    private var state: Data { load() ?? Data() }

    private func keep(_ r: ApiResponse.OneOf_Result?, _ what: String) throws -> Cbb_Api_V1_HostBugResult {
        guard case let .hostBug(b)? = r else { throw Engine.Mismatch(what) }
        save(b.state)
        return b
    }

    /// What the core makes of a break.
    public func offer(_ i: Input) throws -> Offer {
        var b = Cbb_Api_V1_HostBugReport()
        b.kind = i.kind
        b.error = Engine.Failure(code: i.name, message: i.message, details: i.details).error
        (b.app, b.version, b.build, b.os, b.osVersion, b.model, b.arch) = (i.app, i.version, i.build, i.os, i.os_version, i.model, i.arch)
        b.log = i.log.joined(separator: "\n")
        b.names = i.names
        lock.lock()
        defer { lock.unlock() }
        b.nowMs = UInt64(max(0, now()))
        b.state = state
        let a = try engine().ask(.hostBugReport(b), "host.bug.report") { if case let .hostBugReport(a) = $0 { a } else { nil } }
        let report = try JSONDecoder().decode(Report.self, from: Data(a.report.utf8))
        return Offer(report: report, fingerprint: a.fingerprint, post: String(decoding: a.post, as: UTF8.self), url: a.url,
                     action: a.action, offer_always: a.offerAlways, fixed_in: a.fixedIn)
    }

    /// The user allowed a report, and maybe always.
    public func allow(always: Bool) throws {
        var r = Cbb_Api_V1_HostBugAllow()
        lock.lock()
        defer { lock.unlock() }
        (r.state, r.always) = (state, always)
        _ = try keep(engine().call(.hostBugAllow(r)), "host.bug.allow")
    }

    /// Posts the report; one that does not go waits for `resend`. Returns
    /// the version the server says fixes the break, empty when none, or nil
    /// when the report did not go.
    @discardableResult
    public func send(_ o: Offer) -> String? { send(o.fingerprint, o.report.version, o.post, o.url) }

    private func send(_ fingerprint: String, _ version: String, _ body: String, _ url: String) -> String? {
        guard !body.isEmpty else { return nil }
        struct Answer: Decodable { var fixed_in: String? }
        let fixed: String? = (try? post(url, Data(body.utf8))).map { (try? JSONDecoder().decode(Answer.self, from: $0))?.fixed_in ?? "" }
        var r = Cbb_Api_V1_HostBugSent()
        lock.lock()
        defer { lock.unlock() }
        (r.state, r.fingerprint, r.version, r.post) = (state, fingerprint, version, Data(body.utf8))
        (r.ok, r.fixedIn, r.nowMs) = (fixed != nil, fixed ?? "", UInt64(max(0, now())))
        _ = try? keep(engine().call(.hostBugSent(r)), "host.bug.sent")
        return fixed
    }

    /// Sends the reports that wait, as when the network is back; returns
    /// how many went.
    @discardableResult
    public func resend(url: String = BugReports.url) -> Int {
        var r = Cbb_Api_V1_HostBugPending()
        lock.lock()
        (r.state, r.nowMs) = (state, UInt64(max(0, now())))
        let pending = try? keep(engine().call(.hostBugPending(r)), "host.bug.pending")
        lock.unlock()
        return (pending?.queue ?? []).filter { send($0.fingerprint, $0.version, String(decoding: $0.post, as: UTF8.self), url) != nil }.count
    }
}
