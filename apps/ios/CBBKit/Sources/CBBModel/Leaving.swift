// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI

/// How a device ends its time in a group (docs/api.md, `group.leave`).
public enum Leaving: Sendable {
    /// As a member, or as the main device alone in its group or in a closed
    /// one.
    case leave
    /// As the main device, which ends the group for every device and stays.
    case close
    /// As a main device whose key for closing is gone for good: the others
    /// keep the group and do not hear of it.
    case withoutClosing

    public var request: Cbb_Api_V1_GroupLeave {
        var l = Cbb_Api_V1_GroupLeave()
        l.close = self == .close
        l.withoutClosing = self == .withoutClosing
        return l
    }

    /// Whether closing failed because the key for it is gone, so that the
    /// person is asked about leaving without closing.
    public func keysGone(_ error: Error) -> Bool {
        self == .close && (error as? ApiFailure)?.code == "records/key_lost"
    }
}
