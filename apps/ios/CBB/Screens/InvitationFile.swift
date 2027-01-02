// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBModel
import Foundation
import os

/// An invitation as a file of one line, which the system's sheet shares and
/// another device opens (docs/scenario.md, IN3 and JI1).
enum InvitationFile {
    private static let log = Logger(subsystem: "tools.cbb", category: "invitation")
    private static var folder: URL { FileManager.default.temporaryDirectory.appendingPathComponent("invites", isDirectory: true) }

    /// The file to share, until `remove`; nil when it cannot be written, and
    /// the text is shared then.
    static func write(_ text: String) -> URL? {
        let url = folder.appendingPathComponent("cbb.cbbinvite")
        do {
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true, attributes: [.posixPermissions: 0o700])
            try Data((text + "\n").utf8).write(to: url, options: [.atomic, .completeFileProtection])
            return url
        } catch {
            log.error("the file of the invitation: \(String(reflecting: error), privacy: .public)")
            return nil
        }
    }

    static func remove() { try? FileManager.default.removeItem(at: folder) }

    /// The text of a file that the person chose. It is one short line: a big
    /// file is none.
    static func read(_ url: URL) throws -> String {
        let bytes: Data
        do {
            let file = try FileHandle(forReadingFrom: url)
            defer { try? file.close() }
            bytes = try file.read(upToCount: 4097) ?? Data()
        } catch {
            throw ApiFailure(code: "join/file", kind: .failed, message: "The file did not read.", details: String(reflecting: error))
        }
        guard bytes.count <= 4096, let text = String(data: bytes, encoding: .utf8) else {
            throw ApiFailure(code: "join/not_invite", kind: .refused, message: "This file is no invitation.")
        }
        return text.trimmingCharacters(in: .whitespacesAndNewlines)
    }
}
