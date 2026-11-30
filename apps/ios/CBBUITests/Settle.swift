// SPDX-License-Identifier: AGPL-3.0-only

import XCTest

extension XCUIApplication {
    /// Waits until the screen stands still: the element tree the same in
    /// three snapshots a third of a second apart. XCTest waits for the app
    /// to be idle before each action, and a tap for its element to exist,
    /// but not for an animation to end or the keyboard's focus to land; an
    /// action that aims at no element (a key, an audit, a picture) comes
    /// after this, as a person acts on what they see. `screen` names it in
    /// the log and in a failure.
    func settle(_ screen: String, file: StaticString = #filePath, line: UInt = #line) {
        // The tree's lines name each element by an address that can change
        // between snapshots of the same element.
        let address = try! NSRegularExpression(pattern: "0x[0-9a-fA-F]+")
        func tree() -> String {
            let d = debugDescription
            return address.stringByReplacingMatches(in: d, range: NSRange(d.startIndex..., in: d), withTemplate: "")
        }
        let start = Date()
        let deadline = start.addingTimeInterval(20)
        var last = tree()
        var same = 0
        while Date() < deadline {
            Thread.sleep(forTimeInterval: 0.33)
            let now = tree()
            if now == last {
                same += 1
                if same == 2 {
                    print("settle: \(screen) settled in \(String(format: "%.1f", Date().timeIntervalSince(start))) s")
                    return
                }
            } else {
                same = 0
                last = now
            }
        }
        XCTFail("\(screen): the screen was still changing after 20 seconds", file: file, line: line)
    }
}

extension XCUIElement {
    /// Whether the element shows as selected within a few seconds: a tap or
    /// a key reaches the app's state and then the accessibility tree a
    /// moment later, more so on a loaded simulator, so reading isSelected
    /// at once can see the state before it.
    ///
    /// The time limit bounds when a check may start, not how long it takes:
    /// one snapshot of the accessibility tree can take 19 seconds on CI's
    /// small machine, and a waiter that ran out of time in the middle of one
    /// threw away a check that found the element chosen (CI, 2026-11-29).
    func becomesSelected(timeout: TimeInterval = 5) -> Bool {
        let deadline = Date().addingTimeInterval(timeout)
        repeat {
            if exists && isSelected { return true }
            Thread.sleep(forTimeInterval: 0.2)
        } while Date() < deadline
        return false
    }
}
