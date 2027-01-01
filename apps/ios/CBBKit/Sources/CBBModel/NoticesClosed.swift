// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

/// Which of the engine's notices a screen shows (docs/apps.md, "Notices"),
/// and those the person closed on this device, by ID, one per line: none of
/// them shows again.
public enum NoticesClosed {
    public static let key = "ClosedNotices"

    public static func has(_ id: String, in closed: String) -> Bool {
        closed.split(separator: "\n").contains { $0 == id }
    }

    public static func adding(_ id: String, to closed: String) -> String {
        has(id, in: closed) ? closed : (closed.isEmpty ? id : closed + "\n" + id)
    }

    /// Every notice that stays until its cause is gone, and the first of
    /// those the person may close and did not yet, in the engine's order.
    /// One that may not be closed is never hidden by the list of the closed.
    public static func shown<N>(_ notices: [N], closed: String, id: (N) -> String, dismissable: (N) -> Bool) -> [N] {
        var one = false
        return notices.filter { n in
            guard dismissable(n) else { return true }
            guard !one, !has(id(n), in: closed) else { return false }
            one = true
            return true
        }
    }
}
