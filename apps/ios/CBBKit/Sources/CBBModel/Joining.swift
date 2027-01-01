// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import Foundation

/// How far a device is that the phone adds for its watch, which shows each
/// step (docs/apps.md). The app's own screens have the shared logic instead
/// (docs/screens.md).
public struct Joining {
    public enum Step: Equatable, Sendable {
        /// The process opens.
        case begins
        /// The code shows.
        case shows
        /// The phone looks for the other device.
        case looks
        /// The person decides about the device of this name, which says what
        /// it is and where its key is.
        case asks(String, kind: Cbb_Api_V1_DeviceKind = .unspecified, key: Cbb_Api_V1_KeyLevel = .unspecified)
        /// The device of this name gets all it needs.
        case adds(String)
        /// It ended without a device.
        case over
        /// The device of this name is in the group.
        case done(String)
    }

    public var step = Step.begins
    /// The text of the QR code.
    public var qr = ""
    /// What failed.
    public var why: (any Error)?

    public init() {}

    /// Where `s` is; nil for one that is nothing new, or not of a joining.
    init?(_ s: Cbb_Api_V1_ProcessState) {
        switch s.state {
        case .starting?: step = .looks
        case let .connecting(c)?: step = c.name.isEmpty ? .looks : .adds(c.name)
        case let .showCode(c)?: (step, qr) = (.shows, c.qr)
        case let .confirm(c)?: step = .asks(c.name, kind: c.kind, key: c.key)
        case let .failed(f)?: (step, why) = (.over, ApiFailure(f.error))
        case let .done(d)?: step = .done(d.device.name)
        case .closed?:
            (step, why) = (.over, ApiFailure(code: "process/closed", kind: .failed, message: "another program took its place"))
        default: return nil
        }
    }
}

/// Follows the process that adds a device from its beginning to its end, and
/// carries the person's answer to it. Cancelling its task leaves it: a device
/// that waits for the person's yes hears no.
@MainActor public final class JoiningRun {
    public typealias Ask = @MainActor (ApiRequest.OneOf_Op) async throws -> ApiResponse.OneOf_Result?

    public private(set) var at = Joining() {
        didSet { changed(at) }
    }

    private let ask: Ask
    private let changed: @MainActor (Joining) -> Void
    /// The process, and the version of the state that `at` shows.
    private var process = "", version: UInt64 = 0
    /// What the person answered, and to which state.
    private var said: (yes: Bool, version: UInt64)?

    public init(ask: @escaping Ask, changed: @escaping @MainActor (Joining) -> Void) {
        (self.ask, self.changed) = (ask, changed)
    }

    /// The person decided about the device that `at` names.
    public func answer(_ yes: Bool) { said = (yes, version) }

    /// Opens the process and follows it. True once the device is in the group;
    /// false when it ended without one, or the task was cancelled.
    public func run() async -> Bool {
        await tries { try await self.open() }
        while !Task.isCancelled, at.step != .over {
            if case .done = at.step { break }
            if let said {
                self.said = nil
                await tries { try await self.says(said.yes, to: said.version) }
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
        if case .asks = step { try? await answers(false, version) }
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

    private func says(_ yes: Bool, to seen: UInt64) async throws {
        // It is to the question the person saw.
        let asked = at.step
        guard seen == version, case let .asks(name, _, _) = asked else { return }
        if yes {
            var j = Joining()
            j.step = .adds(name)
            at = j
        }
        do { try await answers(yes, seen) } catch {
            // The person did not confirm it to the system: the question
            // stays, and they may answer again.
            guard yes else { throw error }
            (at.step, at.why) = (asked, error)
        }
    }

    private func answers(_ yes: Bool, _ version: UInt64) async throws {
        var a = Cbb_Api_V1_ProcessAnswer()
        (a.process, a.confirm, a.version) = (process, yes, version)
        _ = try await ask(.processAnswer(a))
    }

    private func open() async throws {
        var o = Cbb_Api_V1_ProcessOpen()
        o.addDevice = .init()
        guard case let .processOpen(r)? = try await ask(.processOpen(o)) else { throw ApiMismatch("process.open") }
        process = r.process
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
