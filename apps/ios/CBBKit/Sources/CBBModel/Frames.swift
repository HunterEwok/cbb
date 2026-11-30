// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation

/// The API's frames on the service's socket (docs/api.md, "The engine in
/// the service"): a 4-byte big-endian length, at most `max`, then that many
/// bytes of an encoded Request, Response or Event. A frame's first byte is
/// therefore 0, which tells the service the connection speaks the API.
public enum ApiFrames {
    /// The largest frame: 1 MiB and 64 KiB.
    public static let max = (1 << 20) + (64 << 10)

    /// A frame that breaks the rules.
    public struct Bad: Error, CustomStringConvertible, Equatable {
        public let size: Int
        public init(size: Int) { self.size = size }
        public var description: String { "a frame of \(size) bytes" }
    }

    /// The frame that carries body.
    public static func frame(_ body: Data) throws -> Data {
        guard !body.isEmpty, body.count <= max else { throw Bad(size: body.count) }
        let n = UInt32(body.count)
        var out = Data([UInt8(n >> 24), UInt8(n >> 16 & 0xff), UInt8(n >> 8 & 0xff), UInt8(n & 0xff)])
        out.append(body)
        return out
    }

    /// The first frame's body in buffer, which loses it; nil while buffer
    /// holds only a part of it.
    public static func take(_ buffer: inout Data) throws -> Data? {
        guard buffer.count >= 4 else { return nil }
        let b = [UInt8](buffer.prefix(4))
        let n = Int(b[0]) << 24 | Int(b[1]) << 16 | Int(b[2]) << 8 | Int(b[3])
        guard n > 0, n <= max else { throw Bad(size: n) }
        guard buffer.count >= 4 + n else { return nil }
        let body = Data(buffer.dropFirst(4).prefix(n))
        buffer = Data(buffer.dropFirst(4 + n))
        return body
    }
}
