// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation

/// The images and files of copies (docs/protocol.md, section 4, "Content"):
/// the engine sends and fetches them; the app names what it shares.
public enum Content {
    /// The names of files the user shared, side by side without folders:
    /// each made one every system takes (Media.cleanName), and a name taken
    /// already, in any case, given " (2)" and so on before its extension.
    public static func names(_ given: [String]) -> [String] {
        var taken = Set<String>()
        return given.map { g in
            let clean = Media.cleanName(g)
            var name = clean
            var n = 2
            while !taken.insert(name.lowercased()).inserted {
                let dot = clean.lastIndex(of: ".").flatMap { $0 > clean.startIndex ? $0 : nil } ?? clean.endIndex
                name = Media.cleanName(String(clean[..<dot]) + " (\(n))" + String(clean[dot...]))
                n += 1
            }
            return name
        }
    }

    public enum Failure: Error, Equatable {
        /// The copy is over the receiver's limit.
        case tooLarge(size: Int64, limit: Int64)
        /// The copy is not sealed to this phone, or names no blob.
        case unread
        /// The engine fetched no part the copy names.
        case noParts
    }
}

extension Cbb_Api_V1_MediaPart {
    /// A picture carried whole, of type image/png, image/jpeg or image/gif.
    public static func picture(_ data: Data, type: String) -> Self {
        var p = Self()
        (p.type, p.data) = (type, data)
        return p
    }

    /// Files carried whole, side by side, each under a name every system
    /// takes (Content.names).
    public static func files(_ files: [(name: String, data: Data)]) -> [Self] {
        zip(Content.names(files.map(\.name)), files).map { name, f in
            var p = Self()
            (p.path, p.data) = (name, f.data)
            return p
        }
    }
}
