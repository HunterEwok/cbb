// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import Foundation

/// How far a device that joins is, as the screens that add a device and join
/// a group show it (docs/scenario.md, AD and JN).
public struct Joining {
    public enum Step: Equatable, Sendable {
        /// The process opens.
        case begins
        /// This device shows its code, and a new one its digits too.
        case shows
        /// It looks for the other device.
        case looks
        /// The person decides about the device of this name, which says what
        /// it is and where its key is.
        case asks(String, kind: Cbb_Api_V1_DeviceKind = .unspecified, key: Cbb_Api_V1_KeyLevel = .unspecified)
        /// The device of this name gets all it needs.
        case adds(String)
        /// The person at the main device decides.
        case waits
        /// The code was no good: the person gives another one.
        case failed
        /// It ended without a device; the person may try again.
        case over
        /// The device of this name is in the group.
        case done(String)
    }

    public var step = Step.begins
    /// The text of the QR code, and a new device's eight digits.
    public var qr = "", digits = ""
    /// When the code is over; nil when it does not say.
    public var ends: Date?
    /// Why the digits are of no use, or what failed.
    public var why: (any Error)?
    /// On a computer, its interfaces on networks that are none of the group's:
    /// a new device there cannot use the code.
    public var strange: [String] = []

    public init() {}

    /// Where `s` is; nil for one that is nothing new, or not of a joining.
    init?(_ s: Cbb_Api_V1_ProcessState) {
        switch s.state {
        case .starting?: step = .looks
        case let .connecting(c)?: step = c.name.isEmpty ? .looks : .adds(c.name)
        case let .showCode(c)?:
            step = .shows
            (qr, digits) = (c.qr, c.digits)
            if c.expiresMs > 0 { ends = Date(timeIntervalSince1970: TimeInterval(c.expiresMs) / 1000) }
            strange = c.strange
            if c.hasDigitsError { why = ApiFailure(c.digitsError) }
        case let .confirm(c)?: step = .asks(c.name, kind: c.kind, key: c.key)
        case .sentToRoot?: step = .waits
        case let .failed(f)?:
            step = f.retry ? .failed : .over
            why = ApiFailure(f.error)
        case let .done(d)?: step = .done(d.device.name)
        case .closed?:
            (step, why) = (.over, ApiFailure(code: "process/closed", kind: .failed, message: "another program took its place"))
        default: return nil
        }
    }

    /// The digits in two groups of four, as they show.
    public var digitsShown: String {
        digits.count == 8 ? digits.prefix(4) + " " + digits.suffix(4) : digits
    }

    /// What `text`, typed or scanned, says about the other device.
    public enum Code: Equatable, Sendable {
        /// Eight digits, or the code of a new device: for the main device.
        case digits(String), joiner(String)
        /// The code of the main device: for a new one.
        case pair(String)
    }

    public static func code(_ text: String) -> Code? {
        let t = text.trimmingCharacters(in: .whitespacesAndNewlines)
        if t.lowercased().hasPrefix("cbb://joiner?") { return .joiner(t) }
        if t.lowercased().hasPrefix("cbb://pair?") { return .pair(t) }
        let d = t.filter { $0 != " " && $0 != "-" }
        return d.count == 8 && d.allSatisfy { $0.isASCII && $0.isNumber } ? .digits(d) : nil
    }

    /// What the scanned `text` begins on the main device (`adds`) or on a new
    /// one; the error of the engine for a code that is of no use there.
    public static func scanned(_ text: String, adds: Bool, name: String = "") throws -> Cbb_Api_V1_ProcessOpen.OneOf_Kind {
        switch code(text) {
        case let .joiner(c)? where adds: return add(c)
        case let .pair(c)? where !adds: return join(c, name: name)
        case .joiner?: throw ApiFailure(code: "join/own_code", kind: .failed, message: "this is the code of a new device")
        case .pair?: throw ApiFailure(code: "join/group_code", kind: .failed, message: "this is the code of a group")
        default: throw ApiFailure(code: "join/not_code", kind: .failed, message: "this is not a code of CBB")
        }
    }

    /// What joins by the code `text`, or by this device's own when it is empty.
    public static func join(_ text: String = "", name: String = "") -> Cbb_Api_V1_ProcessOpen.OneOf_Kind {
        var j = Cbb_Api_V1_ProcessOpen.Join()
        j.name = name
        if text.isEmpty { j.ownCode = .init() } else { j.qr = text.trimmingCharacters(in: .whitespacesAndNewlines) }
        return .join(j)
    }

    /// What adds the device of the code or the digits `text`, or shows a code
    /// of this one when it is empty.
    public static func add(_ text: String = "") -> Cbb_Api_V1_ProcessOpen.OneOf_Kind {
        var a = Cbb_Api_V1_ProcessOpen.AddDevice()
        let t = text.trimmingCharacters(in: .whitespacesAndNewlines)
        if t.contains("://") { a.joiner = t } else { a.digits = t }
        return .addDevice(a)
    }
}

/// Follows a process that joins a device from its beginning to its end, and
/// carries the person's part to it. The screen runs it, and leaves it by
/// cancelling its task: a device that waits for the person's yes hears no.
@MainActor public final class JoiningRun {
    public typealias Ask = @MainActor (ApiRequest.OneOf_Op) async throws -> ApiResponse.OneOf_Result?

    public private(set) var at = Joining() {
        didSet { changed(at) }
    }

    private let ask: Ask
    private let changed: @MainActor (Joining) -> Void
    /// The process now, and the version of the state that `at` shows.
    private var process = "", version: UInt64 = 0
    /// What the person did since the last answer.
    private var act: Act?

    private enum Act {
        case answers(yes: Bool, version: UInt64)
        case digits
        case goes(Cbb_Api_V1_ProcessOpen.OneOf_Kind)
    }

    public init(ask: @escaping Ask, changed: @escaping @MainActor (Joining) -> Void) {
        (self.ask, self.changed) = (ask, changed)
    }

    /// The person decided about the device that `at` names.
    public func answer(_ yes: Bool) { act = .answers(yes: yes, version: version) }

    /// The person wants other digits.
    public func newDigits() { act = .digits }

    /// The person gave another code, or tries again: `kind` takes the place of
    /// the process there is, so nobody confirms it again on a computer.
    public func go(_ kind: Cbb_Api_V1_ProcessOpen.OneOf_Kind) { act = .goes(kind) }

    /// Opens `kind` and follows it. True once the device is in the group;
    /// false when the task was cancelled.
    public func run(_ kind: Cbb_Api_V1_ProcessOpen.OneOf_Kind) async -> Bool {
        await tries { try await self.open(kind) }
        while !Task.isCancelled {
            if case .done = at.step { break }
            if let act {
                self.act = nil
                await tries { try await self.does(act) }
            } else if at.step == .over {
                // It has no news; the person may try again.
                try? await Task.sleep(nanoseconds: 100_000_000)
            } else {
                await tries { try await self.next() }
            }
        }
        // A cancelled task would cancel these calls too.
        let last = (at.step, process, version)
        await Task { @MainActor in await self.leave(last.0, last.1, last.2) }.value
        if case .done = at.step { return true }
        return false
    }

    private func leave(_ step: Joining.Step, _ process: String, _ version: UInt64) async {
        guard !process.isEmpty else { return }
        if case .asks = step { try? await says(.confirm(false), version) }
        var c = Cbb_Api_V1_ProcessClose()
        c.process = process
        _ = try? await ask(.processClose(c))
    }

    private func tries(_ work: () async throws -> Void) async {
        do { try await work() } catch {
            guard !Task.isCancelled else { return }
            var j = Joining()
            (j.step, j.why) = (.over, error)
            at = j
        }
    }

    private func does(_ act: Act) async throws {
        switch act {
        case let .answers(yes, seen):
            // It is to the question the person saw.
            let asked = at.step
            guard seen == version, case let .asks(name, _, _) = asked else { return }
            if yes {
                var j = Joining()
                j.step = .adds(name)
                at = j
            }
            do { try await says(.confirm(yes), seen) } catch {
                // The person did not confirm it to the system: the question
                // stays, and they may answer again.
                guard yes else { throw error }
                (at.step, at.why) = (asked, error)
            }
        case .digits: try await says(.digits(true), version)
        case let .goes(kind): try await open(kind)
        }
    }

    private func says(_ answer: Cbb_Api_V1_ProcessAnswer.OneOf_Answer, _ version: UInt64) async throws {
        var a = Cbb_Api_V1_ProcessAnswer()
        (a.process, a.answer, a.version) = (process, answer, version)
        _ = try await ask(.processAnswer(a))
    }

    private func open(_ kind: Cbb_Api_V1_ProcessOpen.OneOf_Kind) async throws {
        var o = Cbb_Api_V1_ProcessOpen()
        (o.kind, o.replaces) = (kind, process)
        var answer: ApiResponse.OneOf_Result?
        do { answer = try await ask(.processOpen(o)) } catch let e as ApiFailure where e.code == "process/unknown" && !process.isEmpty {
            // The one before is gone already.
            o.replaces = ""
            process = ""
            answer = try await ask(.processOpen(o))
        }
        guard case let .processOpen(r)? = answer else { throw ApiMismatch("process.open") }
        process = r.process
        version = 0
        shows(r.state)
    }

    private func next() async throws {
        var n = Cbb_Api_V1_ProcessNext()
        (n.process, n.version, n.timeoutMs) = (process, version, 500)
        guard case let .processState(s)? = try await ask(.processNext(n)) else { throw ApiMismatch("process.next") }
        shows(s)
    }

    private func shows(_ s: Cbb_Api_V1_ProcessState) {
        guard s.version > version, let j = Joining(s) else { return }
        version = s.version
        at = j
    }
}
