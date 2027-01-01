// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import Foundation

/// The files and folders a person picked, as one copy of files carries them
/// (docs/protocol.md, section 1): each under a name every system takes, a
/// folder with all that is in it. Links and special files are neither
/// followed nor sent.
public struct FileTree: Equatable, Sendable {
    /// The largest copy, all its files together, as in the core.
    public static let maxSize: UInt64 = 1 << 30
    /// The most files and folders of a copy, and the most bytes of all
    /// their paths.
    public static let maxParts = 10_000
    public static let maxPaths = 2 << 20

    /// A file or a folder, and where it is now.
    public struct Item: Equatable, Sendable {
        public let path: String
        public let file: URL
        public let dir: Bool
        public let size: UInt64
    }

    public enum Failure: Error, Equatable {
        /// There is no file and no folder among them.
        case nothing
        case tooLarge(UInt64)
        case tooMany
        /// A path, or all of them together, is longer than a copy takes.
        case longPath(String)
        /// It cannot be read, or changed while it was read.
        case unread(String, why: String)
    }

    public private(set) var items: [Item] = []
    public private(set) var size: UInt64 = 0
    /// How many links and special files were left out.
    public private(set) var skipped = 0
    private var names = Set<String>()
    private var paths = 0

    public init() {}

    /// The tree of the files and folders at urls.
    public init(_ urls: [URL]) throws {
        for url in urls { try add(url) }
        if items.isEmpty { throw Failure.nothing }
    }

    /// The tree that `parts` was made of.
    public init(parts: [Cbb_Api_V1_MediaPart]) {
        items = parts.map { Item(path: $0.path, file: URL(fileURLWithPath: $0.file), dir: $0.dir, size: $0.size) }
        size = items.reduce(0) { $0 + $1.size }
    }

    /// The files and folders as the engine and the screens take them, each
    /// with where it is.
    public var parts: [Cbb_Api_V1_MediaPart] {
        items.map { i in
            var p = Cbb_Api_V1_MediaPart()
            (p.path, p.dir, p.size, p.file) = (i.path, i.dir, i.size, i.file.path)
            return p
        }
    }

    /// Adds the file or the folder at url, under name when it is given; one
    /// whose name is taken gets a number.
    public mutating func add(_ url: URL, named name: String? = nil) throws {
        switch try Self.kind(url) {
        case let .file(size):
            try put(Media.free(name ?? url.lastPathComponent, taken: &names), url, dir: false, size: size)
        case .folder:
            let top = Media.free(name ?? url.lastPathComponent, taken: &names)
            try put(top, url, dir: true, size: 0)
            try walk(url, top)
        case .other:
            skipped += 1
        }
    }

    private mutating func walk(_ dir: URL, _ path: String) throws {
        let found: [String]
        do { found = try FileManager.default.contentsOfDirectory(atPath: dir.path).sorted() } catch {
            throw Failure.unread(path, why: String(reflecting: error))
        }
        // Two names may become one, as "a:b" and "a_b" do.
        var taken = Set<String>()
        for name in found {
            let url = dir.appendingPathComponent(name)
            let kind = try Self.kind(url)
            if case .other = kind {
                skipped += 1
                continue
            }
            let child = path + "/" + Media.free(name, taken: &taken)
            if case let .file(size) = kind {
                try put(child, url, dir: false, size: size)
            } else {
                try put(child, url, dir: true, size: 0)
                try walk(url, child)
            }
        }
    }

    private mutating func put(_ path: String, _ file: URL, dir: Bool, size more: UInt64) throws {
        paths += path.utf8.count
        guard Media.checkPath(path), paths <= Self.maxPaths else { throw Failure.longPath(path) }
        guard items.count < Self.maxParts else { throw Failure.tooMany }
        size += more
        guard size <= Self.maxSize else { throw Failure.tooLarge(size) }
        items.append(Item(path: path, file: file, dir: dir, size: more))
    }

    private enum Kind { case file(UInt64), folder, other }

    /// What is at url itself, never what a link there points to.
    private static func kind(_ url: URL) throws -> Kind {
        let found: [FileAttributeKey: Any]
        do { found = try FileManager.default.attributesOfItem(atPath: url.path) } catch {
            throw Failure.unread(url.lastPathComponent, why: String(reflecting: error))
        }
        switch found[.type] as? FileAttributeType {
        case .typeRegular?: return .file((found[.size] as? NSNumber)?.uint64Value ?? 0)
        case .typeDirectory?: return .folder
        default: return .other
        }
    }

    /// Hands the bytes of the file of item to take, at most a mebibyte at a
    /// time; a file that has not as many as it had throws.
    public static func read(_ item: Item, _ take: (Data) throws -> Void) throws {
        let f: FileHandle
        do { f = try FileHandle(forReadingFrom: item.file) } catch {
            throw Failure.unread(item.path, why: String(reflecting: error))
        }
        defer { try? f.close() }
        var left = item.size
        while left > 0 {
            left -= try pooled {
                let bytes: Data?
                do { bytes = try f.read(upToCount: Int(min(left, 1 << 20))) } catch {
                    throw Failure.unread(item.path, why: String(reflecting: error))
                }
                guard let bytes, !bytes.isEmpty else { throw Failure.unread(item.path, why: "it got shorter by \(left) bytes") }
                try take(bytes)
                return UInt64(bytes.count)
            }
        }
    }

    /// Frees what each round of a loop read at once: an extension gets
    /// little memory.
    private static func pooled<T>(_ work: () throws -> T) rethrows -> T {
        #if canImport(ObjectiveC)
        try autoreleasepool(invoking: work)
        #else
        try work()
        #endif
    }
}
