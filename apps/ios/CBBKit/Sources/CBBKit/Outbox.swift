// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation

/// Files that wait on this phone to go to a device (docs/apps.md, "Files on
/// the iPhone, iPad and Mac"): the Share extension and the pickers copy
/// them here, each choice of the person in a folder of its own, and the app
/// sends it from here. The folder is in the app group, out of the backups,
/// and its files close when the phone is locked. What was sent goes at once,
/// and what nobody sent, after a day.
public struct Outbox: Sendable {
    public let dir: URL
    private let now: @Sendable () -> Date

    public init(_ dir: URL, now: @escaping @Sendable () -> Date = { Date() }) { (self.dir, self.now) = (dir, now) }

    /// How long files wait to be sent, and how long the copying of some may
    /// take before it counts as broken off.
    public static let kept: TimeInterval = 24 * 3600
    static let copying: TimeInterval = 3600

    /// One choice of files, whole.
    public struct Lot: Equatable, Sendable {
        public let folder: URL
        /// Its files and folders, each file with where it is in the lot.
        public let parts: [Cbb_Api_V1_MediaPart]

        public var size: UInt64 { parts.reduce(0) { $0 + $1.size } }
        /// Names the lot for as long as it is there.
        public var id: String { folder.lastPathComponent }
    }

    private struct Part: Codable {
        var path: String
        var size: UInt64?
        /// The file's name in the lot; nil for a folder.
        var file: String?
    }

    /// What a lot's folder says it holds.
    private static let list = "files.json"

    /// Begins a lot, which waits here only once it is whole (Draft.finish).
    public func draft() throws -> Draft {
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        AppFolder.protect(dir, whileLocked: false)
        // Named by time, for their order and their age.
        let name = String(format: "%013.0f-", now().timeIntervalSince1970 * 1000) + UUID().uuidString
        return try Draft(name: name, in: self)
    }

    /// The lots that wait, oldest first. A lot that cannot be read now, as
    /// while the phone is locked, stays and is not among them.
    public func lots() -> [Lot] {
        names().filter { !$0.hasPrefix(".") }.sorted().compactMap { lot(dir.appendingPathComponent($0, isDirectory: true)) }
    }

    private func lot(_ folder: URL) -> Lot? {
        guard let data = try? Data(contentsOf: folder.appendingPathComponent(Self.list)),
              let parts = try? JSONDecoder().decode([Part].self, from: data) else { return nil }
        return Lot(folder: folder, parts: parts.map { p in
            var m = Cbb_Api_V1_MediaPart()
            (m.path, m.dir, m.size) = (p.path, p.file == nil, p.size ?? 0)
            if let f = p.file { m.file = folder.appendingPathComponent(f).path }
            return m
        })
    }

    /// Erases a lot: it was sent, or the person does not want to send it.
    public func remove(_ lot: Lot) { try? FileManager.default.removeItem(at: lot.folder) }

    /// Erases what waited too long, and what was never copied whole.
    public func clean() {
        let now = now()
        for name in names() {
            let began = Double(name.drop { $0 == "." }.prefix { $0 != "-" }).map { Date(timeIntervalSince1970: $0 / 1000) }
            let age = began.map { now.timeIntervalSince($0) } ?? .infinity
            // A time to come is of a clock that was wrong.
            guard age > (name.hasPrefix(".") ? Self.copying : Self.kept) || age < -Self.kept else { continue }
            try? FileManager.default.removeItem(at: dir.appendingPathComponent(name))
        }
    }

    private func names() -> [String] { (try? FileManager.default.contentsOfDirectory(atPath: dir.path)) ?? [] }

    /// A lot while its files are copied into it. Dropped without finish, it
    /// leaves nothing.
    public final class Draft: @unchecked Sendable {
        private let box: Outbox
        private let name: String
        private let folder: URL
        // The system hands the files over on threads of its own.
        private let lock = NSLock()
        private var tree = FileTree()
        private var copied = 0
        private var failed: Error?
        private var finished = false

        fileprivate init(name: String, in box: Outbox) throws {
            (self.box, self.name) = (box, name)
            folder = box.dir.appendingPathComponent("." + name, isDirectory: true)
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: false)
            AppFolder.protect(folder, whileLocked: false)
        }

        deinit {
            if !finished { try? FileManager.default.removeItem(at: folder) }
        }

        /// The name that its lot will have (Lot.id).
        public var id: String { name }

        private func at(_ n: Int) -> URL { folder.appendingPathComponent(String(n)) }

        /// Copies the file or the folder at url, under name when it is
        /// given. It is read in pieces, never whole.
        public func add(_ url: URL, named name: String? = nil) throws {
            try lock.withLock {
                do {
                    // Counted first: too much copies nothing.
                    try tree.add(url, named: name)
                    while copied < tree.items.count {
                        try copy(tree.items[copied], to: at(copied))
                        copied += 1
                    }
                } catch {
                    failed = error
                    throw error
                }
            }
        }

        private func copy(_ item: FileTree.Item, to: URL) throws {
            guard !item.dir else { return }
            try Data().write(to: to, options: .withoutOverwriting)
            AppFolder.protect(to, whileLocked: false)
            let f = try FileHandle(forWritingTo: to)
            defer { try? f.close() }
            try FileTree.read(item) { try f.write(contentsOf: $0) }
        }

        /// The lot, whole: it waits in the outbox from now on. After an
        /// add that failed there is none, so that nobody sends a part of
        /// what the person chose.
        public func finish() throws -> Lot {
            try lock.withLock {
                if let failed { throw failed }
                guard !tree.items.isEmpty else { throw FileTree.Failure.nothing }
                let parts = tree.items.enumerated().map { n, i in Part(path: i.path, size: i.dir ? nil : i.size, file: i.dir ? nil : String(n)) }
                let list = folder.appendingPathComponent(Outbox.list)
                try JSONEncoder().encode(parts).write(to: list)
                AppFolder.protect(list, whileLocked: false)
                let whole = box.dir.appendingPathComponent(name, isDirectory: true)
                try FileManager.default.moveItem(at: folder, to: whole)
                finished = true
                guard let lot = box.lot(whole) else { throw FileTree.Failure.unread(name, why: "the list of the lot") }
                return lot
            }
        }
    }
}
