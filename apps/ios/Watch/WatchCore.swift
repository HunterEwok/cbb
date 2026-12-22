// SPDX-License-Identifier: AGPL-3.0-only

import CCbbCore
import Foundation

/// The core on the wrist (ffi/bind.sh watch).
enum WatchCore {
    /// The QR code of text, a row of '1' (dark) and '0' each, drawn by the
    /// core (cbb_qr_make): watchOS has no QR code filter. Nil when the core
    /// cannot make one.
    static func qr(_ text: String) -> [String]? {
        let bytes = Array(text.utf8)
        var length = 0
        let answer = bytes.withUnsafeBufferPointer { cbb_qr_make($0.baseAddress, $0.count, &length) }
        defer { cbb_free(answer, length) }
        guard let answer,
              let out = try? JSONSerialization.jsonObject(with: Data(bytes: answer, count: length)) as? [String: Any],
              let ok = out["ok"] as? [String: Any] else { return nil }
        return ok["modules"] as? [String]
    }
}
