// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

@testable import CBBKit
import CryptoKit
import Foundation
import XCTest

/// The kit's small rules at their edges, from docs/protocol.md.
final class KitEdgesTests: XCTestCase {
    /// Pairing in 0.6: a joiner's TXT has no group tag, a window's names
    /// its group, ID and fingerprint and never its digits; the link escapes
    /// what a URL query cannot hold, keeping an IPv6 host's brackets.
    func testPairingRecords() {
        XCTAssertEqual(Discovery.joinerTXT(fingerprint: "ab"), ["v": "1", "j": "1", "f": "ab"])
        let w = Discovery.windowTXT(group: "tag", fingerprint: "ab", id: "w1")
        XCTAssertEqual(w, ["v": "1", "g": "tag", "p": "1", "f": "ab", "i": "w1"])
        XCTAssertNil(w.values.first { $0.count == 6 && $0.allSatisfy(\.isNumber) })
        XCTAssertEqual(
            Discovery.windowLink(address: "[fe80::1%en0]:3277", fingerprint: "ab", id: "w1", digits: "123456"),
            "cbb://pair?addr=[fe80::1%25en0]:3277&fp=ab&i=w1&c=123456")
        XCTAssertEqual(
            Discovery.windowLink(address: "192.168.0.5:3277", fingerprint: "f", id: "i", digits: "000001"),
            "cbb://pair?addr=192.168.0.5:3277&fp=f&i=i&c=000001")
        // An empty window ID or fingerprint is none.
        let id = String(repeating: "ab", count: 16)
        let m = Discovery.member(instance: id, txt: ["v=1", "g=tag", "p=1", "i=", "f="])
        XCTAssertNil(m?.windowID)
        XCTAssertNil(m?.fingerprint)
        XCTAssertEqual(m?.pairing, true)
    }

    /// A release file is taken only when release.json lists it with its
    /// size and SHA-256.
    func testReleaseFiles() throws {
        let data = Data("cbb".utf8)
        let sum = Data(SHA256.hash(data: data)).map { String(format: "%02x", $0) }.joined()
        let r = Releases.Release(
            version: "0.7.0", channel: "stable", time_ms: 1, min_from: nil,
            files: [Releases.Asset(name: "cbb.tar.gz", size: 3, sha256: sum, binaries: nil)], docker: nil)
        XCTAssertNoThrow(try r.checkFile("cbb.tar.gz", data))
        XCTAssertThrowsError(try r.checkFile("other.tar.gz", data)) {
            XCTAssertTrue("\($0)".contains("is not in the release"))
        }
        XCTAssertThrowsError(try r.checkFile("cbb.tar.gz", Data("cbc".utf8))) {
            XCTAssertTrue("\($0)".contains("does not match release.json"))
        }
        XCTAssertThrowsError(try r.checkFile("cbb.tar.gz", Data("cbbx".utf8)))
        XCTAssertTrue(r.direct(from: "0.1.0"))
        var e = r
        e.min_from = ""
        XCTAssertTrue(e.direct(from: "0.1.0"))
        // Not a version sorts below every version; two such are equal.
        XCTAssertEqual(Releases.compare("0.6.0", "next"), 1)
        XCTAssertEqual(Releases.compare("a", "b"), 0)
        XCTAssertEqual(Releases.compare("0.6", "0.0.0"), -1)
        XCTAssertEqual(Releases.compare("0.6.0-rc.x", "0.0.0"), -1)
    }

    /// entries.json: a forwarder found by its name, its empty list of ways
    /// in left out by the core.
    func testEntriesForwarders() throws {
        let json = #"{"seq":1,"time_ms":2,"expires_ms":3,"forwarders":[{"name":"a:1"},{"name":"b:2","vless":[{"transport":"xhttp","server_name":"s","port":443,"path":"/p"}]}]}"#
        let e = try JSONDecoder().decode(Releases.Entries.self, from: Data(json.utf8))
        XCTAssertEqual(e.forwarder("a:1")?.vless, [])
        XCTAssertEqual(e.forwarder("b:2")?.vless, [Releases.EntryVLESS(transport: "xhttp", server_name: "s", port: 443, path: "/p")])
        XCTAssertNil(e.forwarder("c:3"))
    }

    /// The YubiKey's refusal says its details when it has them.
    func testRecoveryCardFailureText() {
        XCTAssertEqual(RecoveryCard.Failure(kind: .card, message: "no card").description, "yubikey: no card")
        let f = RecoveryCard.Failure.of(message: "wrong PIN for the YubiKey", details: "")
        XCTAssertEqual(f.kind, .wrongPIN)
        XCTAssertEqual(f.left, 0)
    }

    /// docs/format.md, section 10.3: a path of names joined by "/", none
    /// empty, "." or "..", each at most 765 bytes and all at most 16 KiB.
    func testCopyPathsAtTheirLimits() {
        XCTAssertTrue(Media.checkPath("a/b.txt"))
        XCTAssertFalse(Media.checkPath("a//b"))
        XCTAssertFalse(Media.checkPath("a/./b"))
        XCTAssertFalse(Media.checkPath("../b"))
        XCTAssertTrue(Media.checkName(String(repeating: "a", count: Media.maxName)))
        XCTAssertFalse(Media.checkName(String(repeating: "a", count: Media.maxName + 1)))
        let long = Array(repeating: String(repeating: "a", count: 700), count: 24).joined(separator: "/")
        XCTAssertFalse(Media.checkPath(long))
        XCTAssertTrue(Media.checkPath(Array(repeating: "a", count: 100).joined(separator: "/")))
    }
}
