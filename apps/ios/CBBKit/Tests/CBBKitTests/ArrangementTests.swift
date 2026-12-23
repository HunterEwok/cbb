// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation
import XCTest
@testable import CBBKit

final class ArrangementTests: XCTestCase {
    /// The engine's view as the app holds it: its devices by their IDs, one
    /// the app does not know left out, and a tile of nothing too.
    func testAViewFindsItsDevices() {
        func device(_ b: UInt8) -> Cbb_Api_V1_Tile {
            var t = Cbb_Api_V1_Tile()
            t.device = Data([b])
            return t
        }
        var c = Cbb_Api_V1_Collection()
        (c.id, c.name, c.devices) = ("c1", "Work", [Data([1]), Data([9])])
        var work = Cbb_Api_V1_Tile()
        work.collection = c
        var v = Cbb_Api_V1_DevicesViewResult()
        v.tiles = [device(2), device(9), work, Cbb_Api_V1_Tile()]
        (v.online, v.others, v.custom) = (1, 2, true)
        let known = ["01": "Mac", "02": "Phone"]
        let view = Arrangement.View(v) { known[$0] }
        XCTAssertEqual(view.tiles.count, 2)
        if case let .device(d) = view.tiles[0] { XCTAssertEqual(d, "Phone") } else { XCTFail("\(view.tiles[0])") }
        if case let .collection(id, name, devices) = view.tiles[1] {
            XCTAssertEqual([id, name] + devices, ["c1", "Work", "Mac"])
        } else {
            XCTFail("\(view.tiles[1])")
        }
        XCTAssertEqual([view.online, view.others], [1, 2])
        XCTAssertTrue(view.custom && view.warnings.isEmpty)
        XCTAssertTrue(Arrangement.View<String>().tiles.isEmpty)
    }

    /// A vector's device name as an ID in hex: its UTF-8 bytes.
    private func hex(_ name: String) -> String { Data(name.utf8).hex }

    private func ref(_ o: [String: Any]) -> Arrangement.Ref {
        (o["device"] as? String).map { .device(hex($0)) } ?? .collection(o["collection"] as? String ?? "")
    }

    private func op(_ o: [String: Any]) -> Arrangement.Op? {
        func s(_ k: String) -> String { o[k] as? String ?? "" }
        switch s("op") {
        case "move": return (o["item"] as? [String: Any]).map { .move(ref($0), before: (o["before"] as? [String: Any]).map(ref)) }
        case "into": return .into(device: hex(s("device")), collection: s("collection"))
        case "out": return .out(device: hex(s("device")))
        case "new": return .new(name: s("name"), devices: (o["devices"] as? [String] ?? []).map(hex))
        case "rename": return .rename(collection: s("collection"), name: s("name"))
        case "ungroup": return .ungroup(collection: s("collection"))
        case "reset": return .reset
        default: return nil
        }
    }

    private func tile(_ o: [String: Any]) -> Cbb_Api_V1_Tile {
        var t = Cbb_Api_V1_Tile()
        if let d = o["device"] as? String {
            t.device = Data(d.utf8)
        } else {
            var c = Cbb_Api_V1_Collection()
            c.id = o["collection"] as? String ?? ""
            t.collection = c
        }
        return t
    }

    /// The change as devices.arrange takes it, read straight from the vector.
    private func want(_ o: [String: Any]) -> Cbb_Api_V1_DevicesArrange {
        func s(_ k: String) -> String { o[k] as? String ?? "" }
        var r = Cbb_Api_V1_DevicesArrange()
        switch s("op") {
        case "move":
            var m = Cbb_Api_V1_DevicesArrange.Move()
            m.item = tile(o["item"] as? [String: Any] ?? [:])
            if let b = o["before"] as? [String: Any] { m.before = tile(b) }
            r.move = m
        case "into":
            var m = Cbb_Api_V1_DevicesArrange.Into()
            (m.device, m.collection) = (Data(s("device").utf8), s("collection"))
            r.into = m
        case "out":
            var m = Cbb_Api_V1_DevicesArrange.Out()
            m.device = Data(s("device").utf8)
            r.out = m
        case "new":
            var m = Cbb_Api_V1_DevicesArrange.New()
            (m.name, m.devices) = (s("name"), (o["devices"] as? [String] ?? []).map { Data($0.utf8) })
            r.new = m
        case "rename":
            var m = Cbb_Api_V1_DevicesArrange.Rename()
            (m.collection, m.name) = (s("collection"), s("name"))
            r.rename = m
        case "ungroup":
            var m = Cbb_Api_V1_DevicesArrange.Ungroup()
            m.collection = s("collection")
            r.ungroup = m
        default:
            r.reset = .init()
        }
        return r
    }

    /// Each change of testdata/arrangement/vectors.json goes to the engine
    /// as devices.arrange names it; the engine hands it to cbb_core::arrange
    /// (engine/src/v06/convert.rs checks that the core reads every kind).
    func testChangesGoAsTheEngineTakesThem() throws {
        var url = URL(fileURLWithPath: #filePath)
        for _ in 0..<6 { url.deleteLastPathComponent() }
        let data = try Data(contentsOf: url.appendingPathComponent("testdata/arrangement/vectors.json"))
        let doc = try XCTUnwrap(JSONSerialization.jsonObject(with: data) as? [String: Any])
        let cases = try XCTUnwrap(doc["cases"] as? [[String: Any]])
        var n = 0
        for c in cases {
            for raw in c["ops"] as? [[String: Any]] ?? [] {
                guard let op = op(raw) else { continue }
                XCTAssertEqual(op.request, want(raw), "\(c["name"] ?? "")")
                n += 1
            }
        }
        XCTAssertGreaterThan(n, 10)
    }

    struct Dev: Sendable, Equatable { var id: String }

    /// The engine's view reads as tiles, each device as the app's list
    /// holds it; a device the list lacks is left out.
    func testView() {
        func id(_ b: UInt8) -> Data { Data(repeating: b, count: 16) }
        var v = Cbb_Api_V1_DevicesViewResult()
        var t1 = Cbb_Api_V1_Tile()
        t1.device = id(1)
        var c = Cbb_Api_V1_Collection()
        (c.id, c.name, c.devices) = ("c1", "Desk", [id(2), id(3), id(9)])
        var t2 = Cbb_Api_V1_Tile()
        t2.collection = c
        var w = Cbb_Api_V1_Why()
        (w.code, w.level, w.untilMs) = ("muted", .warn, 5000)
        (v.tiles, v.online, v.others, v.custom, v.warnings) = ([t1, t2], 1, 2, true, [w])
        let known = Set([id(1), id(2), id(3)].map(\.hex))
        let view = Arrangement.View<Dev>(v) { known.contains($0) ? Dev(id: $0) : nil }
        XCTAssertEqual(view.devices.map(\.id), [id(1).hex, id(2).hex, id(3).hex])
        XCTAssertTrue(view.custom)
        XCTAssertEqual([view.online, view.others], [1, 2])
        XCTAssertEqual(view.warnings, [WhyReason(code: "muted", level: "warn", untilMS: 5000)])
        guard case let .collection(cid, name, ds) = view.tiles[1] else { return XCTFail("no collection") }
        XCTAssertEqual([cid, name], ["c1", "Desk"])
        XCTAssertEqual(ds.count, 2)
    }

    /// A reason's empty fields are none, and its levels read as the screens
    /// name them.
    func testWhyReason() {
        var w = Cbb_Api_V1_Why()
        w.code = "hub_offline"
        w.level = .stop
        var d = Cbb_Api_V1_DeviceRef()
        d.name = "hub"
        w.device = d
        w.devices = [d]
        (w.value, w.detail) = ("3", "d")
        XCTAssertEqual(WhyReason(w), WhyReason(code: "hub_offline", level: "stop", device: "hub", devices: ["hub"], value: "3", detail: "d"))
        XCTAssertEqual(WhyReason(Cbb_Api_V1_Why()), WhyReason(code: "", level: "info"))
        XCTAssertNil(WhyReason(code: "c", level: "info", untilMS: 0).until)
        XCTAssertEqual(WhyReason(code: "c", level: "info", untilMS: 2000).until, Date(timeIntervalSince1970: 2))
    }

    func testHex() {
        XCTAssertEqual(Data([0, 0xab, 0x10]).hex, "00ab10")
        XCTAssertEqual(Data(hex: "00ab10"), Data([0, 0xab, 0x10]))
        XCTAssertNil(Data(hex: "abc"))
        XCTAssertNil(Data(hex: "zz"))
    }
}
