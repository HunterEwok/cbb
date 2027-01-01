// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import XCTest

/// Every screen of the shared logic's examples (screens/examples) as the app
/// draws it (docs/screens.md): each button that the logic names is there, can
/// be pressed where the logic says so, and no other button is. The iPhone and
/// the Mac run it. It leaves a picture of each screen.
final class ExamplesUITests: XCTestCase {
    private struct Example {
        var json: [String: Any]
        var buttons: [String: Bool] {
            Dictionary((json["buttons"] as? [[String: Any]] ?? []).map { ($0["name"] as? String ?? "", $0["can"] as? Bool ?? false) },
                       uniquingKeysWith: { a, _ in a })
        }
        var move: [String: Any] { json["move"] as? [String: Any] ?? [:] }
        var devices: [[String: Any]] { move["devices"] as? [[String: Any]] ?? [] }
    }

    override func setUp() { continueAfterFailure = false }

    private static var file: URL {
        URL(fileURLWithPath: #filePath).deletingLastPathComponent().appendingPathComponent("../../../screens/examples/mv.json").standardized
    }

    /// Each screen once, in the file's order, as ExamplesView shows them.
    private func examples() throws -> [Example] {
        let file = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(contentsOf: Self.file)) as? [String: Any])
        var seen: [NSDictionary] = []
        for example in file["examples"] as? [[String: Any]] ?? [] {
            for step in example["steps"] as? [[String: Any]] ?? [] {
                guard var screen = step["screen"] as? [String: Any] else { continue }
                screen["version"] = nil
                if !seen.contains(screen as NSDictionary) { seen.append(screen as NSDictionary) }
            }
        }
        return seen.compactMap { $0 as? [String: Any] }.map(Example.init)
    }

    func testMoveEnglish() throws { try look("en") }
    func testMoveRussian() throws { try look("ru") }

    private func look(_ language: String) throws {
        let examples = try examples()
        XCTAssertGreaterThan(examples.count, 20)
        let app = XCUIApplication()
        app.launchArguments = ["-noEntry", "-AppleLanguages", "(\(language))", "-ShowErrorDetails", "NO", "-screenExamples", Self.file.path]
        #if os(macOS)
        app.launchArguments += ["-WindowAtLaunch", "YES"]
        app.launchEnvironment["CBB_SOCKET"] = "/tmp/cbb-ui-no-service-\(ProcessInfo.processInfo.processIdentifier).sock"
        #endif
        app.launch()
        for (i, example) in examples.enumerated() {
            let at = app.descendants(matching: .any)["example.at"]
            XCTAssertTrue(at.waitForExistence(timeout: 30), "no example \(i + 1)")
            let number = at.label.isEmpty ? at.value as? String ?? "" : at.label
            XCTAssertEqual(number, "\(i + 1)/\(examples.count)")
            check(example, in: app, "\(i + 1)")
            let picture = XCTAttachment(screenshot: app.screenshot())
            picture.name = String(format: "mv-%@-%02d-%@", language, i + 1, example.move["step"] as? String ?? "")
            picture.lifetime = .keepAlways
            add(picture)
            press(app.buttons["example.next"])
        }
    }

    private func check(_ example: Example, in app: XCUIApplication, _ which: String) {
        let step = example.move["step"] as? String ?? ""
        XCTAssertEqual(app.descendants(matching: .any)["MV.wait"].exists, example.json["wait"] != nil && example.move["key"] == nil, "\(which): what it waits for")
        XCTAssertEqual(app.descendants(matching: .any)["MV.problem"].exists, example.json["problem"] != nil, "\(which): why it did not work")
        // The new key's view has its own buttons for its answers.
        guard step != "NEW_KEY" else { return }
        let buttons = example.buttons
        for name in ["MV0.file", "MV5", "MV6.again"] {
            let button = app.buttons[name]
            XCTAssertEqual(button.exists, buttons[name] != nil, "\(which): \(name) is there")
            if let can = buttons[name] { XCTAssertEqual(button.isEnabled, can, "\(which): \(name) can be pressed") }
        }
        // Trying again is offered only where it can be done.
        XCTAssertEqual(app.buttons["MV0.retry"].exists, buttons["MV0.retry"] == true, "\(which): MV0.retry is there")
        if let can = buttons["MV1.card"] { ways("MV1", can, app, which) }
        if let can = buttons["MV10.card"] {
            let earlier = app.buttons["MV.earlier"]
            reach(earlier, in: app)
            XCTAssertEqual(earlier.isEnabled, can, "\(which): an earlier key can be added")
            if can {
                press(earlier)
                ways("MV10", can, app, which)
                let back = app.buttons["MV.back"]
                reach(back, in: app)
                press(back)
            }
        } else {
            XCTAssertFalse(app.buttons["MV.earlier"].exists, "\(which): an earlier key can be added")
        }
        for device in example.devices {
            guard let id = (device["device"] as? [String: Any])?["id"] as? String, let bytes = Data(base64Encoded: id) else { continue }
            let row = app.descendants(matching: .any)["MV4." + bytes.map { String(format: "%02x", $0) }.joined()].firstMatch
            XCTAssertTrue(row.exists, "\(which): a device is missing")
            XCTAssertEqual(row.isEnabled, buttons["MV4"] == true && device["me"] as? Bool != true, "\(which): a device can be chosen")
        }
    }

    /// The sheet, and the YubiKey behind the switch between them. Nothing is
    /// typed, so neither goes on.
    private func ways(_ name: String, _ can: Bool, _ app: XCUIApplication, _ which: String) {
        let other = app.buttons["MV.other"]
        reach(other, in: app)
        XCTAssertTrue(app.buttons[name + ".sheet"].exists, "\(which): \(name).sheet is there")
        XCTAssertFalse(app.buttons[name + ".sheet"].isEnabled, "\(which): \(name).sheet goes on with nothing typed")
        XCTAssertEqual(other.isEnabled, can, "\(which): the other way can be chosen")
        guard can else { return }
        press(other)
        XCTAssertTrue(app.buttons[name + ".card"].waitForExistence(timeout: 5), "\(which): \(name).card is there")
    }

    /// A form makes only what is on the screen.
    private func reach(_ element: XCUIElement, in app: XCUIApplication) {
        #if !os(macOS)
        for _ in 0..<4 where !(element.exists && element.isHittable) { app.swipeUp() }
        #endif
        XCTAssertTrue(element.waitForExistence(timeout: 5), "\(element) is missing in \(app.debugDescription)")
    }

    private func press(_ element: XCUIElement) {
        #if os(macOS)
        element.click()
        #else
        element.tap()
        #endif
    }
}
