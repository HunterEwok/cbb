// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation

/// Bug reports (docs/api.md, "Bug reports"): the app files a break with the
/// engine, which builds, filters and seals the report and keeps what was
/// sent and what the person allowed in its folder; one report waits for the
/// person's answer. The engine posts nothing itself: this class posts what
/// it hands out with `post`, which takes the URL and the body and returns the
/// server's answer, or throws when the report did not go.
public final class BugReports: @unchecked Sendable {
    /// The report that waits: as "Technical details" shows it, what the app
    /// does (`ask`, `send` or `skip`), whether the dialog offers "Always
    /// allow", and the version that fixes this break.
    public struct Offer: Sendable, Identifiable, Equatable {
        public var text: String
        public var details: String
        public var action: String
        public var offer_always: Bool
        public var fixed_in: String
        public var id: String { text }
    }

    /// The break the app tells: `kind` panic or error, the error's `name`
    /// (its code), message and details, the build and device, CBB's `log`
    /// (oldest first) and `names` that must not leave the device.
    public struct Input: Sendable {
        public var kind: String
        public var name: String
        public var message: String
        public var details: String
        public var build = ""
        public var model = ""
        public var arch = ""
        public var log: [String] = []
        public var names: [String] = []

        public init(kind: String, name: String, message: String, details: String) {
            (self.kind, self.name, self.message, self.details) = (kind, name, message, details)
        }
    }

    private let engine: @Sendable () throws -> Engine
    private let post: (String, Data) throws -> Data

    public init(engine: @escaping @Sendable () throws -> Engine = Engine.shared, post: @escaping (String, Data) throws -> Data) {
        (self.engine, self.post) = (engine, post)
    }

    private static func offer(_ b: Cbb_Api_V1_EngineBugResult) -> Offer? {
        b.report.isEmpty ? nil : Offer(text: b.report, details: b.details, action: b.action, offer_always: b.offerAlways, fixed_in: b.fixedIn)
    }

    private static func pick(_ r: ApiResponse.OneOf_Result) -> Cbb_Api_V1_EngineBugResult? {
        if case let .engineBug(b) = r { b } else { nil }
    }

    /// Files a break; the report that waits for the person's answer, or nil
    /// when none does.
    public func file(_ i: Input) throws -> Offer? {
        var r = Cbb_Api_V1_EngineBugReport()
        r.kind = i.kind
        r.error = Engine.Failure(code: i.name, message: i.message, details: i.details).error
        (r.build, r.model, r.arch, r.log, r.names, r.app) = (i.build, i.model, i.arch, i.log, i.names, "ios")
        return try Self.offer(engine().ask(.engineBugReport(r), "engine.bug_report", Self.pick))
    }

    /// The report that waits for the person's answer, or nil.
    public func waiting() throws -> Offer? {
        try Self.offer(engine().ask(.engineBug(.init()), "engine.bug", Self.pick))
    }

    /// The person's answer: allow sends the report (and with `always` every
    /// later one by itself).
    public func answer(allow: Bool, always: Bool = false) throws {
        var a = Cbb_Api_V1_EngineBugAnswer()
        (a.allow, a.always) = (allow, always)
        _ = try engine().call(.engineBugAnswer(a))
    }

    /// Posts the reports the engine hands out: the allowed ones and those
    /// that wait to go again, as when the network is back. Returns how many
    /// went.
    @discardableResult
    public func send() throws -> Int {
        let e = try engine()
        let posts = try e.ask(.hostBugOutbox(.init()), "host.bug.outbox") { if case let .hostBugOutbox(o) = $0 { o.posts } else { nil } }
        struct Answer: Decodable { var fixed_in: String? }
        return posts.filter { p in
            let fixed: String? = (try? post(p.url, p.body)).map { (try? JSONDecoder().decode(Answer.self, from: $0))?.fixed_in ?? "" }
            var s = Cbb_Api_V1_HostBugSent()
            (s.fingerprint, s.ok, s.fixedIn) = (p.fingerprint, fixed != nil, fixed ?? "")
            _ = try? e.call(.hostBugSent(s))
            return fixed != nil
        }.count
    }
}
