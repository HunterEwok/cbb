// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

@testable import CBB
import CBBKit
import UniformTypeIdentifiers
import XCTest

/// Files on the phone: what other apps hand over, how long the network stays
/// for them in the background, and the words for what goes wrong.
@MainActor
final class FilesTests: XCTestCase {
    private var dir = URL(fileURLWithPath: "/")

    override func setUp() async throws {
        dir = FileManager.default.temporaryDirectory.appendingPathComponent("cbb-test-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    }

    override func tearDown() async throws { try? FileManager.default.removeItem(at: dir) }

    private func make(_ name: String, _ text: String) throws -> URL {
        let url = dir.appendingPathComponent(name)
        try Data(text.utf8).write(to: url)
        return url
    }

    /// Of the forms an app offers the phone takes its file, never a link.
    func testTheFormToTake() {
        XCTAssertEqual(HandedFiles.type(of: ["public.heic", "public.jpeg"]), "public.heic")
        XCTAssertEqual(HandedFiles.type(of: ["com.apple.live-photo-bundle", "public.heic"]), "public.heic")
        XCTAssertEqual(HandedFiles.type(of: ["public.file-url", "com.adobe.pdf"]), "com.adobe.pdf")
        XCTAssertEqual(HandedFiles.type(of: ["public.folder"]), "public.folder")
        XCTAssertNil(HandedFiles.type(of: ["public.url"]))
        XCTAssertNil(HandedFiles.type(of: []))
    }

    /// What was shared comes whole into the outbox, under its own name.
    func testHandedFiles() async throws {
        let box = Outbox(dir.appendingPathComponent("outbox", isDirectory: true))
        let draft = try box.draft()
        let a = try XCTUnwrap(NSItemProvider(contentsOf: make("a.pdf", "first")))
        let b = try XCTUnwrap(NSItemProvider(contentsOf: make("b.txt", "second")))
        let named = try XCTUnwrap(NSItemProvider(contentsOf: make("c.pdf", "third")))
        named.suggestedName = "Report"
        let trip = dir.appendingPathComponent("trip", isDirectory: true)
        try FileManager.default.createDirectory(at: trip, withIntermediateDirectories: true)
        _ = try make("trip/1.txt", "fourth")
        let folder = try XCTUnwrap(NSItemProvider(contentsOf: trip))
        try await HandedFiles.add([a, b, named, folder], to: draft)
        let parts = try draft.finish().parts
        XCTAssertEqual(parts.map(\.path), ["a.pdf", "b.txt", "Report.pdf", "trip", "trip/1.txt"])
        XCTAssertEqual(try parts.filter { !$0.dir }.map { try String(contentsOfFile: $0.file, encoding: .utf8) }, ["first", "second", "third", "fourth"])

        let link = NSItemProvider(object: try XCTUnwrap(NSURL(string: "https://example.com")))
        let none = try box.draft()
        do {
            try await HandedFiles.add([link], to: none)
            XCTFail("a link is no file")
        } catch { XCTAssertEqual(error as? FileTree.Failure, .nothing) }
    }

    /// What was picked in Files comes into the outbox, a folder with what
    /// is in it.
    func testPickedFiles() async throws {
        let trip = dir.appendingPathComponent("trip", isDirectory: true)
        try FileManager.default.createDirectory(at: trip, withIntermediateDirectories: true)
        let box = Outbox(dir.appendingPathComponent("outbox", isDirectory: true))
        let draft = try box.draft()
        try await PickedFiles.add([make("trip/1.txt", "one"), trip], to: draft)
        XCTAssertEqual(try draft.finish().parts.map(\.path), ["1.txt", "trip", "trip/1.txt"])
    }

    /// Photos takes only images and videos, all of them or none.
    func testWhatPhotosTakes() {
        func url(_ name: String, dir: Bool = false) -> URL { URL(fileURLWithPath: "/tmp/" + name, isDirectory: dir) }
        XCTAssertEqual(Gallery.kinds(of: [url("a.heic"), url("b.mov")])?.map(\.1), [.image, .video])
        XCTAssertNil(Gallery.kinds(of: [url("a.heic"), url("b.pdf")]))
        XCTAssertNil(Gallery.kinds(of: [url("a.jpg", dir: true)]))
        XCTAssertNil(Gallery.kinds(of: []))
    }

    /// iOS's time in the background, as the test gives it.
    @MainActor private final class Time {
        var asked = 0, givenBack = 0, left = 0
        var over: (@MainActor () async -> Void)?
        lazy var files = FilesInBackground(ask: { [unowned self] over in
            asked += 1
            self.over = over
            return { [unowned self] in givenBack += 1 }
        }, leave: { [unowned self] in left += 1 })
    }

    private func settled() async { for _ in 0 ..< 20 { await Task.yield() } }

    /// Without files on their way the phone leaves the network at once; with
    /// them it stays until the last is there, and gives the time back.
    func testTheNetworkStaysForFiles() async {
        let t = Time()
        XCTAssertFalse(t.files.wentAway())
        XCTAssertEqual(t.asked, 0)
        t.files.moving(true)
        XCTAssertTrue(t.files.wentAway())
        XCTAssertTrue(t.files.wentAway())
        XCTAssertTrue(t.files.holds)
        t.files.moving(true)
        await settled()
        XCTAssertEqual([t.asked, t.left, t.givenBack], [1, 0, 0])
        t.files.moving(false)
        await settled()
        XCTAssertEqual([t.asked, t.left, t.givenBack], [1, 1, 1])
        XCTAssertFalse(t.files.holds)
        XCTAssertEqual(t.files.cutOffs, 0)

        // Back at the front in time: it never left.
        t.files.moving(true)
        XCTAssertTrue(t.files.wentAway())
        t.files.cameBack()
        t.files.moving(false)
        await settled()
        XCTAssertEqual([t.asked, t.left, t.givenBack], [2, 1, 2])
    }

    /// A sending that iOS's end of the time broke says so; any other error
    /// stays what it is.
    func testTheReasonOfABreak() async {
        struct Broken: Error {}
        let t = Time()
        do {
            try await t.files.sending {
                XCTAssertTrue(t.files.wentAway())
                await t.over?()
                throw Broken()
            }
            XCTFail("it broke")
        } catch {
            XCTAssertTrue((error as? LiveGroup.FilesCutOff)?.underlying is Broken, "\(error)")
            let text = AppModel.describe(error, details: false, log: false)
            XCTAssertTrue(text.contains("keep CBB open"), text)
            XCTAssertTrue(AppModel.describe(error, details: true, log: false).contains("Broken"))
        }
        XCTAssertEqual([t.left, t.givenBack], [1, 1])
        do {
            try await t.files.sending { throw Broken() }
            XCTFail("it broke")
        } catch { XCTAssertTrue(error is Broken, "\(error)") }
    }

    /// Every reason why files do not go or open has the app's own words.
    func testErrorsOfFiles() {
        let other = AppModel.describe(CocoaError(.fileNoSuchFile), details: false, log: false)
        let errors: [Error] = [FileTree.Failure.nothing, FileTree.Failure.tooLarge(1), FileTree.Failure.tooMany, FileTree.Failure.longPath("a"),
                               FileTree.Failure.unread("a", why: "b"), Gallery.NotAllowed(),
                               Engine.Failure(code: "clip/gone", kind: .refused, message: "no")]
        let texts = errors.map { AppModel.describe($0, details: false, log: false) }
        XCTAssertEqual(Set(texts + [other]).count, errors.count + 1, "\(texts)")
    }
}
