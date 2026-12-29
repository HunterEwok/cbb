// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

/// Which copy of the group the phone's clipboard has, by its place
/// (`Copy.place`), which grows from copy to copy. The event of a copy that came
/// and the answer to one made here reach the app in either order, and an image
/// takes a while to fetch: a copy never goes over a newer one, however late the
/// app hears of it. The write follows the answer at once, with nothing awaited
/// between.
public struct BoardOrder: Sendable {
    private var place: UInt64 = 0

    /// How many copies of the group went into the clipboard: note it before
    /// reading the clipboard to send it.
    public private(set) var writes: UInt64 = 0

    public init() {}

    /// Whether a copy goes in now: not when one newer than the copy at the place
    /// `over` is there.
    public mutating func put(over: UInt64) -> Bool {
        guard place <= over else { return false }
        place = over
        writes += 1
        return true
    }

    /// What the clipboard held when `writes` was `before` is the group's copy at
    /// `at` now. Whether it has to go back there, since an older copy went over
    /// it meanwhile.
    @discardableResult
    public mutating func sent(at: UInt64, before: UInt64) -> Bool {
        guard place <= at else { return false }
        place = at
        return writes != before
    }
}
