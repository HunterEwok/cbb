// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CCbbCore
import Foundation

/// The digits of a new device that a person typed, in ASCII, as the core reads
/// them: without spaces and hyphens, and in any script that it knows. Nil when
/// the text is something else.
public func typedDigits(_ text: String) -> String? {
    struct Answer: Decodable {
        struct Ok: Decodable { let digits: String }
        let ok: Ok?
    }
    let bytes = Array(text.utf8)
    var length = 0
    let answer = bytes.withUnsafeBufferPointer { cbb_digits_read($0.baseAddress, $0.count, &length) }
    defer { cbb_free(answer, length) }
    guard let answer else { return nil }
    return try? JSONDecoder().decode(Answer.self, from: Data(bytes: answer, count: length)).ok?.digits
}
