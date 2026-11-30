// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

@testable import CBBKit
import Foundation
import XCTest

/// The names of the files a phone shares (Media, Content), against the
/// vectors in testdata/interop.
final class ContentTests: XCTestCase {
    func testCleanNames() {
        for (given, want) in [("report.pdf", "report.pdf"), ("a/b:c?.txt", "a_b_c_.txt"), ("CON.txt", "CON_.txt"), ("lpt1", "lpt1_"),
                              ("dots...", "dots..._"), ("", "_"), ("..", "_"), ("tab\there", "tab_here"),
                              (String(repeating: "x", count: 800), String(repeating: "x", count: 765)),
                              ("CON." + String(repeating: "a", count: 759) + ".x", "CON_." + String(repeating: "a", count: 759)),
                              (String(repeating: "a", count: 764) + ".", String(repeating: "a", count: 764))] {
            let got = Media.cleanName(given)
            XCTAssertEqual(got, want, given)
            XCTAssertTrue(Media.checkName(got), got)
        }
        XCTAssertEqual(Content.names(["a.txt", "A.txt", "a.txt", "CON", ".x", "a/b"]), ["a.txt", "A (2).txt", "a (3).txt", "CON_", ".x", "a_b"])
    }

    /// testdata/interop/media-names.json, as Go's TestNameVectors writes
    /// it: the kit takes the names Go takes, writes the device names of
    /// Windows under Go's names and cleans names as Go does.
    func testNameVectors() throws {
        struct Case: Decodable {
            var name, clean: String
            var valid: Bool
            var save: String?
        }
        var url = URL(fileURLWithPath: #filePath)
        for _ in 0..<6 { url.deleteLastPathComponent() }
        let cases = try JSONDecoder().decode([Case].self, from: Data(contentsOf: url.appendingPathComponent("testdata/interop/media-names.json")))
        XCTAssertFalse(cases.isEmpty)
        for c in cases {
            XCTAssertEqual(Media.checkName(c.name), c.valid, c.name)
            if c.valid { XCTAssertEqual(Media.saveName(c.name), c.save, c.name) }
            XCTAssertEqual(Media.cleanName(c.name), c.clean, c.name)
        }
    }

    /// A picture keeps its type; files carry their bytes under names every
    /// system takes, none twice.
    func testMediaParts() {
        let picture = Cbb_Api_V1_MediaPart.picture(Data([1, 2]), type: "image/png")
        XCTAssertEqual(picture.type, "image/png")
        XCTAssertEqual(picture.data, Data([1, 2]))
        XCTAssertTrue(picture.path.isEmpty)
        let files = Cbb_Api_V1_MediaPart.files([("a.txt", Data([1])), ("A.txt", Data([2]))])
        XCTAssertEqual(files.map(\.path), Content.names(["a.txt", "A.txt"]))
        XCTAssertEqual(files.map(\.data), [Data([1]), Data([2])])
        XCTAssertNotEqual(files[0].path.lowercased(), files[1].path.lowercased())
    }
}
