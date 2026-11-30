// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation

public extension Data {
    /// The bytes in lowercase hex, as the apps name devices by their IDs.
    var hex: String { map { String(format: "%02x", $0) }.joined() }

    /// The bytes of hex digits, nil when s is not an even count of them.
    init?(hex s: String) {
        guard s.count % 2 == 0 else { return nil }
        var out = Data(capacity: s.count / 2)
        var i = s.startIndex
        while i < s.endIndex {
            let j = s.index(i, offsetBy: 2)
            guard let b = UInt8(s[i..<j], radix: 16) else { return nil }
            out.append(b)
            i = j
        }
        self = out
    }
}
