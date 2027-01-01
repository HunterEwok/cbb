// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBKit
import Foundation
import WatchConnectivity

/// The connection between the iPhone's engine and the watch's, carried over
/// WatchConnectivity (docs/apps.md, "Apple Watch"): both apps have this end.
enum WatchWire {
    /// The other app does not answer now.
    struct Unreachable: Error {}

    static func make(call: @escaping AppWire.Call, log: @escaping @Sendable (String) -> Void) -> AppWire {
        AppWire(call: call, send: { try await send($0) }, log: log)
    }

    private static func send(_ m: AppWire.Message) async throws -> Bool {
        let session = WCSession.default
        guard session.activationState == .activated, session.isReachable else { throw Unreachable() }
        return try await withCheckedThrowingContinuation { c in
            session.sendMessage(m.dictionary, replyHandler: { c.resume(returning: $0[WatchState.doneKey] as? Bool == true) },
                                errorHandler: { c.resume(throwing: $0) })
        }
    }

    /// Hands `wire` a message about a connection, and the other app the
    /// answer. False for a message about something else.
    static func takes(_ message: [String: Any], _ wire: AppWire?, _ reply: @escaping ([String: Any]) -> Void) -> Bool {
        guard let m = AppWire.Message(message) else { return false }
        nonisolated(unsafe) let reply = reply
        Task { reply([WatchState.doneKey: await wire?.came(m) ?? false]) }
        return true
    }
}
