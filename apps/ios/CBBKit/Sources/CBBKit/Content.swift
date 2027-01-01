// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation

/// The images and files of copies (docs/protocol.md, section 4):
/// the engine sends and fetches them; the app names what it shares.
public enum Content {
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
    /// takes (Media.names).
    public static func files(_ files: [(name: String, data: Data)]) -> [Self] {
        zip(Media.names(files.map(\.name)), files).map { name, f in
            var p = Self()
            (p.path, p.data) = (name, f.data)
            return p
        }
    }
}
