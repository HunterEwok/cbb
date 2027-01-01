// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation

/// Files of a copy, or files that another device sent here, opened for the
/// person to save or share (docs/apps.md, "Files on the iPhone, iPad and
/// Mac"). The engine keeps them sealed; here they lie open, in the temporary
/// folder, until close or the app's next start.
public struct OpenedFiles: Sendable {
    /// The folder of all that is open now.
    public static var root: URL { FileManager.default.temporaryDirectory.appendingPathComponent("cbb-opened", isDirectory: true) }

    private let folder: URL
    /// Where the engine puts them (clip.media): a folder that is not there
    /// yet.
    public var into: URL { folder.appendingPathComponent("files", isDirectory: true) }
    /// What the engine opened, each with the file it is in.
    public private(set) var parts: [Cbb_Api_V1_MediaPart] = []

    /// A new folder for them, out of the backups, and closed while the phone
    /// is locked unless whileLocked.
    public init(in root: URL = root, whileLocked: Bool = false) throws {
        folder = root.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        AppFolder.protect(folder, whileLocked: whileLocked)
    }

    /// Takes what the engine opened in `into`.
    public mutating func opened(_ parts: [Cbb_Api_V1_MediaPart]) { self.parts = parts }

    /// What the person saves or shares: the files and folders at the top,
    /// each under its own name, in the order they came.
    public var tops: [URL] {
        let here = into.standardizedFileURL.pathComponents
        var seen = Set<String>()
        return parts.compactMap { p in
            let way = URL(fileURLWithPath: p.file).standardizedFileURL.pathComponents
            guard way.count > here.count, way.starts(with: here), seen.insert(way[here.count]).inserted else { return nil }
            return into.appendingPathComponent(way[here.count], isDirectory: p.dir || way.count > here.count + 1)
        }
    }

    /// Erases them.
    public func close() { try? FileManager.default.removeItem(at: folder) }

    /// Erases all that an app that ended left open.
    public static func closeAll(in root: URL = root) { try? FileManager.default.removeItem(at: root) }
}
