// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import XCTest
@testable import CBBKit

/// The files a person sends and gets: the tree of what was picked, the
/// outbox, and the files opened to be saved.
final class FilesTests: XCTestCase {
    private var dir = URL(fileURLWithPath: "/")
    private let fm = FileManager.default

    override func setUpWithError() throws {
        dir = fm.temporaryDirectory.appendingPathComponent("cbb-files-\(UUID().uuidString)", isDirectory: true)
        try fm.createDirectory(at: dir, withIntermediateDirectories: true)
    }

    override func tearDown() { try? fm.removeItem(at: dir) }

    /// Writes bytes at path in the test's folder, with its folders.
    @discardableResult
    private func make(_ path: String, _ bytes: Data = Data("x".utf8)) throws -> URL {
        let url = dir.appendingPathComponent(path)
        try fm.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try bytes.write(to: url)
        return url
    }

    private func names(_ url: URL) -> [String] { ((try? fm.contentsOfDirectory(atPath: url.path)) ?? []).sorted() }

    // MARK: The tree

    /// A folder goes with all that is in it, in the order of the names, and
    /// without its links, which might lead out of it.
    func testAFolderGoesWithoutItsLinks() throws {
        try make("a/b/two", Data("22".utf8))
        try make("a/one", Data("1".utf8))
        try make("secret", Data("no".utf8))
        try fm.createSymbolicLink(at: dir.appendingPathComponent("a/link"), withDestinationURL: dir.appendingPathComponent("secret"))
        try fm.createSymbolicLink(at: dir.appendingPathComponent("a/b/up"), withDestinationURL: dir)
        let t = try FileTree([dir.appendingPathComponent("a", isDirectory: true)])
        XCTAssertEqual(t.items.map(\.path), ["a", "a/b", "a/b/two", "a/one"])
        XCTAssertEqual(t.items.map(\.dir), [true, true, false, false])
        XCTAssertEqual(t.items.map(\.size), [0, 0, 2, 1])
        XCTAssertEqual(t.size, 3)
        XCTAssertEqual(t.skipped, 2)
        // A link alone is nothing to send.
        XCTAssertThrowsError(try FileTree([dir.appendingPathComponent("a/link")])) { XCTAssertEqual($0 as? FileTree.Failure, .nothing) }
    }

    /// Two files of one name from two folders go side by side, and a name
    /// that other systems do not take is made one that they do.
    func testNamesSideBySide() throws {
        let t = try FileTree([make("a/photo.jpg"), make("b/photo.jpg"), make("c/PHOTO.jpg"), make("d/what: now?")])
        XCTAssertEqual(t.items.map(\.path), ["photo.jpg", "photo (2).jpg", "PHOTO (3).jpg", "what_ now_"])
        // In a folder too, where two names may become one.
        try make("e/a:b")
        try make("e/a_b")
        XCTAssertEqual(try FileTree([dir.appendingPathComponent("e")]).items.map(\.path), ["e", "e/a_b", "e/a_b (2)"])
    }

    /// More than a copy carries is refused before anything is read.
    func testTheLimitsOfACopy() throws {
        let big = try make("big", Data())
        let f = try FileHandle(forWritingTo: big)
        try f.truncate(atOffset: FileTree.maxSize)
        try f.close()
        XCTAssertEqual(try FileTree([big]).size, FileTree.maxSize)
        XCTAssertThrowsError(try FileTree([big, make("one")])) { XCTAssertEqual($0 as? FileTree.Failure, .tooLarge(FileTree.maxSize + 1)) }
        XCTAssertThrowsError(try FileTree([dir.appendingPathComponent("gone")])) {
            guard case .unread("gone", _)? = $0 as? FileTree.Failure else { return XCTFail("\($0)") }
        }
        let many = dir.appendingPathComponent("many", isDirectory: true)
        try fm.createDirectory(at: many, withIntermediateDirectories: true)
        for n in 0 ... FileTree.maxParts { XCTAssertTrue(fm.createFile(atPath: many.appendingPathComponent(String(n)).path, contents: nil)) }
        XCTAssertThrowsError(try FileTree([many])) { XCTAssertEqual($0 as? FileTree.Failure, .tooMany) }
    }

    /// A file is read in pieces, whole and in order; one that got shorter
    /// meanwhile is an error, and one that grew goes as it was counted.
    func testAFileIsReadInPieces() throws {
        let bytes = Data((0 ..< (2 << 20) + 5).map { UInt8(truncatingIfNeeded: $0 / 1000) })
        let url = try make("f", bytes)
        let item = try FileTree([url]).items[0]
        var got = Data(), pieces: [Int] = []
        try FileTree.read(item) { got.append($0); pieces.append($0.count) }
        XCTAssertEqual(got, bytes)
        XCTAssertEqual(pieces, [1 << 20, 1 << 20, 5])
        try (bytes + Data("more".utf8)).write(to: url)
        got = Data()
        try FileTree.read(item) { got.append($0) }
        XCTAssertEqual(got, bytes)
        try bytes.dropLast().write(to: url)
        XCTAssertThrowsError(try FileTree.read(item) { _ in }) {
            guard case .unread("f", _)? = $0 as? FileTree.Failure else { return XCTFail("\($0)") }
        }
    }

    // MARK: The outbox

    /// A clock that the test sets.
    private final class Clock: @unchecked Sendable { var now = Date(timeIntervalSince1970: 1_800_000_000) }

    private func box(_ clock: Clock = Clock()) -> Outbox { Outbox(dir.appendingPathComponent("outbox", isDirectory: true), now: { clock.now }) }

    /// What was put in comes out as the engine takes it, after a restart
    /// too, with the bytes of the files as they were then.
    func testALotIsWhole() throws {
        let clock = Clock(), box = box(clock)
        let photo = try make("from/photo.jpg", Data("photo".utf8))
        try make("from/trip/notes.txt", Data("notes".utf8))
        let draft = try box.draft()
        try draft.add(photo)
        try draft.add(dir.appendingPathComponent("from/trip"))
        try draft.add(photo, named: "other.jpg")
        XCTAssertEqual(box.lots(), [], "a lot that is not whole is not sent")
        let lot = try draft.finish()
        try fm.removeItem(at: dir.appendingPathComponent("from"))
        clock.now += 1
        let next = try box.draft()
        try next.add(make("b"))
        let second = try next.finish()

        XCTAssertEqual(box.lots(), [lot, second])
        let parts = self.box().lots()[0].parts
        XCTAssertEqual(parts.map(\.path), ["photo.jpg", "trip", "trip/notes.txt", "other.jpg"])
        XCTAssertEqual(parts.map(\.dir), [false, true, false, false])
        XCTAssertEqual(parts.map(\.size), [5, 0, 5, 5])
        XCTAssertEqual(parts[1].file, "")
        XCTAssertEqual(try parts.filter { !$0.dir }.map { try String(contentsOfFile: $0.file, encoding: .utf8) }, ["photo", "notes", "photo"])
        XCTAssertEqual(lot.size, 15)

        box.remove(lot)
        XCTAssertEqual(box.lots(), [second])
        XCTAssertEqual(names(box.dir), [second.id])
    }

    /// A lot whose copying failed or was dropped is not sent in part, and
    /// leaves nothing on the disk.
    func testALotInPartIsNone() throws {
        let box = box()
        var draft: Outbox.Draft? = try box.draft()
        try draft?.add(make("good"))
        XCTAssertThrowsError(try draft?.add(dir.appendingPathComponent("gone")))
        XCTAssertThrowsError(try draft?.finish()) {
            guard case .unread("gone", _)? = $0 as? FileTree.Failure else { return XCTFail("\($0)") }
        }
        XCTAssertEqual(names(box.dir).count, 1)
        draft = nil
        XCTAssertEqual(names(box.dir), [])
        XCTAssertThrowsError(try box.draft().finish()) { XCTAssertEqual($0 as? FileTree.Failure, .nothing) }
        XCTAssertEqual(names(box.dir), [])
    }

    /// What nobody sent goes after a day, and what was never copied whole,
    /// after an hour; what came from a wrong clock goes too.
    func testTheOutboxIsCleaned() throws {
        let clock = Clock(), box = box(clock)
        let draft = try box.draft()
        let old = try box.draft()
        try old.add(make("a"))
        let lot = try old.finish()
        clock.now += 3599
        box.clean()
        XCTAssertEqual(names(box.dir).count, 2)
        clock.now += 2
        box.clean()
        XCTAssertEqual(names(box.dir), [lot.id])
        clock.now += Outbox.kept - 3602
        box.clean()
        XCTAssertEqual(box.lots(), [lot])
        clock.now += 2
        box.clean()
        XCTAssertEqual(names(box.dir), [])

        let late = try box.draft()
        try late.add(make("b"))
        _ = try late.finish()
        try fm.createDirectory(at: box.dir.appendingPathComponent("no time"), withIntermediateDirectories: true)
        clock.now -= Outbox.kept + 1
        box.clean()
        XCTAssertEqual(names(box.dir), [])
        withExtendedLifetime(draft) {}
    }

    /// A lot that cannot be read now, as while the phone is locked, is not
    /// sent and not lost.
    func testALockedLotStays() throws {
        let box = box()
        let draft = try box.draft()
        try draft.add(make("a"))
        let lot = try draft.finish()
        let list = lot.folder.appendingPathComponent("files.json")
        let kept = try Data(contentsOf: list)
        try fm.removeItem(at: list)
        XCTAssertEqual(box.lots(), [])
        try kept.write(to: list)
        XCTAssertEqual(box.lots(), [lot])
    }

    // MARK: Opened files

    /// The person saves what is at the top, each once and under its own
    /// name; closing erases it, and so does the app's next start.
    func testOpenedFiles() throws {
        let root = dir.appendingPathComponent("opened", isDirectory: true)
        var opened = try OpenedFiles(in: root)
        XCTAssertFalse(fm.fileExists(atPath: opened.into.path), "the engine makes it")
        try fm.createDirectory(at: opened.into, withIntermediateDirectories: false)
        func part(_ path: String, dir: Bool = false) -> Cbb_Api_V1_MediaPart {
            var p = Cbb_Api_V1_MediaPart()
            (p.path, p.dir, p.file) = (path, dir, opened.into.appendingPathComponent(path).path)
            return p
        }
        opened.opened([part("b.txt"), part("trip", dir: true), part("trip/1.jpg"), part("trip/2.jpg"), part("a b.txt")])
        XCTAssertEqual(opened.tops.map(\.lastPathComponent), ["b.txt", "trip", "a b.txt"])
        XCTAssertEqual(opened.tops.map(\.hasDirectoryPath), [false, true, false])
        XCTAssertEqual(opened.tops[0].path, opened.into.appendingPathComponent("b.txt").path)
        // A file outside is never offered.
        opened.opened([{ var p = part("x"); p.file = root.appendingPathComponent("another/files/x").path; return p }()])
        XCTAssertEqual(opened.tops, [])

        _ = try OpenedFiles(in: root)
        XCTAssertEqual(names(root).count, 2)
        opened.close()
        XCTAssertEqual(names(root).count, 1)
        OpenedFiles.closeAll(in: root)
        XCTAssertFalse(fm.fileExists(atPath: root.path))
    }

    /// The files that wait in the engine open in the folder made for them,
    /// wait on until the person has them, and are gone then.
    func testFilesThatWait() throws {
        var c = Cbb_Api_V1_EngineConfig()
        c.dir = dir.path
        c.fake.scenario = "member"
        let e = try Engine.open(c, host: ToolsHost(log: { _ in }))
        func waiting() throws -> [Cbb_Api_V1_Files] {
            try e.ask(.clipFiles(.init()), "clip.files") { if case let .clipFiles(r) = $0 { r.files } else { nil } }
        }
        let files = try XCTUnwrap(waiting().first)
        var opened = try OpenedFiles(in: dir.appendingPathComponent("opened"))
        var m = Cbb_Api_V1_ClipMedia()
        (m.copy, m.into) = (files.id, opened.into.path)
        opened.opened(try e.ask(.clipMedia(m), "clip.media") { if case let .clipMedia(r) = $0 { r.parts } else { nil } })
        // A folder of another device may come as its files alone.
        XCTAssertEqual(opened.tops.map(\.lastPathComponent), ["Trip"])
        XCTAssertTrue(files.parts.allSatisfy { $0.path.hasPrefix("Trip/") })
        opened.close()
        XCTAssertTrue(try waiting().contains(files))
        var t = Cbb_Api_V1_ClipFilesTook()
        t.id = files.id
        _ = try e.call(.clipFilesTook(t))
        XCTAssertFalse(try waiting().contains(files))
        XCTAssertThrowsError(try e.call(.clipFilesTook(t))) { XCTAssertEqual(($0 as? Engine.Failure)?.code, "clip/gone") }
    }
}
