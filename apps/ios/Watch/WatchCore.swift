// SPDX-License-Identifier: AGPL-3.0-only

import CCbbCore
import Foundation

/// The core on the wrist (ffi/bind.sh watch): the watch reads every message
/// its key signs through it, so that it signs only what it was asked to
/// sign, whatever its phone sends (D-140; docs/core-api.md,
/// describe_signed).
enum WatchCore {
    enum Failure: Error, Equatable {
        /// The core cannot read the message: the watch signs nothing.
        case unreadable(String)
        /// The message says something else than the watch asked.
        case mismatch(String)
    }

    /// What a record's or a command's message says, as describe_signed
    /// answers it; by_key says whether it names key as its signer.
    static func describe(_ message: Data, key: Data) throws -> [String: Any] {
        let request: [String: Any] = [
            "abi": 1, "op": "describe_signed",
            "args": ["message": message.base64EncodedString(), "key": key.base64EncodedString()],
        ]
        let body = try JSONSerialization.data(withJSONObject: request)
        var length = 0
        let answer = body.withUnsafeBytes { raw in
            cbb_call(raw.bindMemory(to: UInt8.self).baseAddress, raw.count, &length)
        }
        defer { cbb_free(answer, length) }
        guard let answer else { throw Failure.unreadable("no answer") }
        let out = try JSONSerialization.jsonObject(with: Data(bytes: answer, count: length)) as? [String: Any]
        guard let ok = out?["ok"] as? [String: Any] else {
            let e = out?["error"] as? [String: Any]
            throw Failure.unreadable(e?["message"] as? String ?? "no ok")
        }
        return ok
    }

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

    /// Whether a message says what the watch asked: signed by the watch's
    /// own key, in its group, and of the kind that action writes, to that
    /// device where the message names one. The keys a freeze or a removal
    /// names are the engine's to pick from the records, which the watch
    /// does not hold.
    static func check(_ m: [String: Any], action: String, device: String, group: String) throws {
        guard m["by_key"] as? Bool == true else { throw Failure.mismatch("not signed by this watch") }
        // A watch added before 0.7 kept the group's tag, the start of its ID.
        guard !group.isEmpty, (m["group"] as? String)?.hasPrefix(group) == true else { throw Failure.mismatch("another group") }
        let label = m["label"] as? String, type = m["type"] as? String
        let on = switch (action, label, type) {
        case ("mute", "command", "mute"), ("unmute", "command", "unmute"), ("make_hub", "command", "hub"):
            m["device"] as? String == device
        case ("freeze", "record", "freeze"), ("remove", "record", "revoke"):
            true
        default:
            false
        }
        guard on else { throw Failure.mismatch("\(label ?? "?") \(type ?? "?") for \(action)") }
    }
}
