// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import XCTest

/// Every screen of the shared logic's examples (screens/examples) as the app
/// draws it (docs/screens.md): each button that the logic names is there, can
/// be pressed where the logic says so, and no other button is. The iPhone and
/// the Mac run it. A step that fails leaves a picture of its screen; with
/// CBB_PICTURES=1 each step does (docs/testing.md).
final class ExamplesUITests: XCTestCase {
    private struct Example {
        var json: [String: Any]
        var buttons: [String: Bool] {
            Dictionary((json["buttons"] as? [[String: Any]] ?? []).map { ($0["name"] as? String ?? "", $0["can"] as? Bool ?? false) },
                       uniquingKeysWith: { a, _ in a })
        }
        var move: [String: Any] { json["move"] as? [String: Any] ?? [:] }
        var joining: [String: Any]? { json["joining"] as? [String: Any] }
        /// What CR and LV have.
        var other: [String: Any]? { (json["create"] ?? json["leave"]) as? [String: Any] }
        /// What FL and SF have; FL has no steps.
        var files: [String: Any]? { json["files"] as? [String: Any] ?? json["send"] as? [String: Any] ?? (json["name"] as? String == "FL" ? [:] : nil) }
        var step: String { (joining ?? other ?? files ?? move)["step"] as? String ?? "" }
        /// A screen that is part of a window, or one sheet: it has no steps.
        var shared: Bool { ["DC", "PS", "GC", "NT", "HM", "WH", "SV"].contains(json["name"] as? String ?? "") }
        var devices: [[String: Any]] { move["devices"] as? [[String: Any]] ?? [] }
    }

    override func setUp() { continueAfterFailure = false }

    /// The step on the screen, and the steps that have their picture.
    private var step = ""
    private var pictured: Set<String> = []

    private func begin(_ name: String) {
        step = name
        if ProcessInfo.processInfo.environment["CBB_PICTURES"] == "1" { picture() }
    }

    private func picture() {
        let app = XCUIApplication()
        guard !step.isEmpty, app.state == .runningForeground, pictured.insert(step).inserted else { return }
        let picture = XCTAttachment(screenshot: app.screenshot())
        (picture.name, picture.lifetime) = (step, .keepAlways)
        add(picture)
    }

    /// The first failure of a step takes its picture: the test may end with it.
    override func record(_ issue: XCTIssue) {
        picture()
        super.record(issue)
    }

    private static func file(_ name: String) -> URL {
        URL(fileURLWithPath: #filePath).deletingLastPathComponent().appendingPathComponent("../../../screens/examples/\(name).json").standardized
    }

    /// Each screen once, in the file's order, as ExamplesView shows them.
    private func examples(_ name: String) throws -> [Example] {
        let file = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(contentsOf: Self.file(name))) as? [String: Any])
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

    func testMoveEnglish() throws { try look("mv", "en", atLeast: 20) }
    func testMoveRussian() throws { try look("mv", "ru", atLeast: 20) }
    func testAddingEnglish() throws { try look("ad", "en", atLeast: 20) }
    func testAddingRussian() throws { try look("ad", "ru", atLeast: 20) }
    func testJoiningEnglish() throws { for name in ["jn", "ji", "in"] { try look(name, "en", atLeast: 5) } }
    func testJoiningRussian() throws { for name in ["jn", "ji", "in"] { try look(name, "ru", atLeast: 5) } }
    func testCreatingEnglish() throws { for name in ["cr", "lv"] { try look(name, "en", atLeast: 8) } }
    func testCreatingRussian() throws { for name in ["cr", "lv"] { try look(name, "ru", atLeast: 8) } }

    func testFilesEnglish() throws { for name in ["fl", "sf"] { try look(name, "en", atLeast: 5) } }
    func testFilesRussian() throws { for name in ["fl", "sf"] { try look(name, "ru", atLeast: 5) } }

    func testDeviceEnglish() throws { for name in Self.device { try look(name, "en", atLeast: 9) } }
    func testDeviceRussian() throws { for name in Self.device { try look(name, "ru", atLeast: 9) } }
    func testHomeEnglish() throws { for name in ["nt", "hm", "wh", "sv"] { try look(name, "en", atLeast: 12) } }
    func testHomeRussian() throws { for name in ["nt", "hm", "wh", "sv"] { try look(name, "ru", atLeast: 12) } }

    /// The Mac pastes on no device (docs/parity.md).
    #if os(macOS)
    private static let device = ["dc", "gc"]
    #else
    private static let device = ["dc", "ps", "gc"]
    #endif

    private func look(_ file: String, _ language: String, atLeast: Int) throws {
        let examples = try examples(file)
        XCTAssertGreaterThanOrEqual(examples.count, atLeast)
        let names = Set(examples.flatMap(\.buttons.keys))
        let app = XCUIApplication()
        app.launchArguments = ["-noEntry", "-AppleLanguages", "(\(language))", "-ShowErrorDetails", "NO", "-screenExamples", Self.file(file).path]
        #if os(macOS)
        app.launchArguments += ["-WindowAtLaunch", "YES"]
        app.launchEnvironment["CBB_SOCKET"] = "/tmp/cbb-ui-no-service-\(ProcessInfo.processInfo.processIdentifier).sock"
        #endif
        app.launch()
        for (i, example) in examples.enumerated() {
            let at = app.descendants(matching: .any)["example.at"]
            XCTAssertTrue(at.waitForExistence(timeout: 30), "no example \(i + 1)")
            let number = at.label.isEmpty ? at.value as? String ?? "" : at.label
            begin(String(format: "%@-%@-%02d-%@", file, language, i + 1, example.step))
            XCTAssertEqual(number, "\(i + 1)/\(examples.count)")
            if let files = example.files { checkFiles(example, files, in: app, "\(file) \(i + 1)") }
            else if example.shared { checkShared(example, of: names, in: app, "\(file) \(i + 1)") }
            else if example.other != nil { checkOther(example, of: names, in: app, "\(file) \(i + 1)") }
            else if example.joining == nil { check(example, in: app, "\(i + 1)") }
            else { check(example, of: names, in: app, "\(file) \(i + 1)") }
            press(app.buttons["example.next"])
        }
    }

    #if !os(macOS)
    /// The steps of every screen at the largest text, in Spanish, the longest of
    /// the eight languages, and in Hindi, the tallest script: once light, once
    /// dark. No text is cut at the start of a step or at its end.
    func testLargestText() throws {
        for (language, appearance) in [("es", "light"), ("hi", "dark")] {
            for file in ["mv", "ad", "jn", "ji", "in", "cr", "lv", "fl", "sf", "dc", "ps", "gc", "nt", "hm", "wh", "sv"] {
                let app = XCUIApplication()
                app.launchArguments = ["-noEntry", "-AppleLanguages", "(\(language))", "-ShowErrorDetails", "NO", "-appearance", appearance,
                                       "-UIPreferredContentSizeCategoryName", "UICTContentSizeCategoryAccessibilityXXXL",
                                       "-screenSteps", "YES", "-screenExamples", Self.file(file).path]
                app.launch()
                let at = app.descendants(matching: .any)["example.at"]
                XCTAssertTrue(at.waitForExistence(timeout: 30), "no example in \(file)")
                let count = try XCTUnwrap(Int(at.label.split(separator: "/").last ?? ""), at.label)
                for i in 1...count {
                    let which = String(format: "large-%@-%@-%@-%02d", language, appearance, file, i)
                    XCTAssertEqual(at.label, "\(i)/\(count)")
                    look(at: app, which)
                    app.swipeUp()
                    look(at: app, which + "-end")
                    press(app.buttons["example.next"])
                }
                app.terminate()
            }
        }
    }

    private func look(at app: XCUIApplication, _ which: String) {
        begin(which)
        // The panel with "Next" lies under the screen and covers its end.
        var window = app.windows.firstMatch.frame
        window.size.height = min(app.buttons["example.next"].frame.minY, app.descendants(matching: .any)["example.at"].frame.minY) - window.minY
        do {
            try app.performAccessibilityAudit(for: .textClipped) { issue in
                // A row half out of view is looked at where it is in view.
                guard let element = issue.element, element.isHittable, window.contains(element.frame) else { return true }
                self.continueAfterFailure = true
                XCTFail("\(which): \(issue.compactDescription): \(element.label)")
                return true
            }
        } catch { XCTFail("\(which): \(error)") }
    }
    #endif

    private func check(_ example: Example, in app: XCUIApplication, _ which: String) {
        let step = example.step
        XCTAssertEqual(app.descendants(matching: .any)["MV.wait"].exists, example.json["wait"] != nil, "\(which): what it waits for")
        XCTAssertEqual(app.descendants(matching: .any)["MV.problem"].exists, example.json["problem"] != nil, "\(which): why it did not work")
        guard step != "NEW_KEY" else {
            XCTAssertEqual(app.buttons["MV7"].exists, example.buttons["MV7"] == true, "\(which): MV7 is there")
            return checkNewKey(example, in: app, which)
        }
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

    /// A device that joins: every button of the file's screens is there just
    /// where the logic names it. `names` are those of the whole file.
    private func check(_ example: Example, of names: Set<String>, in app: XCUIApplication, _ which: String) {
        let screen = example.json["name"] as? String ?? "", asks = example.joining?["asks"] as? [String: Any]
        for (part, there) in [("wait", example.json["wait"] != nil), ("problem", example.json["problem"] != nil),
                              ("fingerprint", asks?["fingerprint"] != nil || example.joining?["fingerprint"] != nil)] {
            XCTAssertEqual(app.descendants(matching: .any)[screen + "." + part].exists, there, "\(which): \(part)")
        }
        let takes = ["AD2", "JN6.code", "JI1.code"]
        for name in names.sorted() {
            // The simulator has no camera.
            guard name != "AD1", !name.hasSuffix(".scan") else { continue }
            let button = app.buttons[name]
            // Before a code is sent only a link may bring another.
            let there = example.buttons[name] != nil && !(takes.contains(name) && example.step == "SEND")
            XCTAssertEqual(button.exists, there, "\(which): \(name) is there")
            // Nothing is typed, so no code goes on.
            if there { XCTAssertEqual(button.isEnabled, takes.contains(name) ? false : example.buttons[name] == true, "\(which): \(name) can be pressed") }
        }
    }

    /// Making a group and leaving one. The recovery key's view has its own
    /// buttons for its answers, and the sheet around CR the one to cancel.
    private func checkOther(_ example: Example, of names: Set<String>, in app: XCUIApplication, _ which: String) {
        let screen = example.json["name"] as? String ?? "", key = screen == "CR" && example.step == "KEY"
        XCTAssertEqual(app.descendants(matching: .any)[screen + ".problem"].exists, example.json["problem"] != nil, "\(which): problem")
        let wait = (example.json["wait"] as? [String: Any])?["what"] as? String
        // LV waits under what covers the whole screen, which only its own two waits do.
        let waits = screen == "LV" ? wait == "LEAVES" || wait == "CLOSES" : wait != nil
        XCTAssertEqual(app.descendants(matching: .any)[screen + ".wait"].exists, waits, "\(which): wait")
        guard !key else { return checkNewKey(example, in: app, which) }
        guard !(screen == "LV" && waits) else { return }
        for name in names.sorted() where !["CR1.cancel", "CR3", "CR4", "CR5"].contains(name) {
            XCTAssertEqual(app.buttons[name].exists, example.buttons[name] != nil, "\(which): \(name) is there")
            if let can = example.buttons[name] { XCTAssertEqual(app.buttons[name].isEnabled, can, "\(which): \(name) can be pressed") }
        }
    }

    /// The cards of FL, its open files, and the devices of SF. The sheet around
    /// the open files has the button that closes them, and a device's card the
    /// one that sends files.
    private func checkFiles(_ example: Example, _ files: [String: Any], in app: XCUIApplication, _ which: String) {
        let opened = files["opened"] != nil, came = (files["came"] as? [Any] ?? []).count
        let failed = (files["going"] as? [[String: Any]] ?? []).filter { $0["problem"] != nil }.count
        XCTAssertEqual(app.descendants(matching: .any)["FL.problem"].exists, example.json["problem"] != nil, "\(which): problem")
        // A card stands for each of the files, also while none can be pressed.
        let cards = ["FL1": opened ? 0 : came, "FL9.again": opened ? 0 : failed, "FL9.drop": opened ? 0 : failed,
                     "SF2": (files["devices"] as? [Any] ?? []).count]
        for name in ["FL1", "FL2", "FL3", "FL4", "FL5", "FL9.again", "FL9.drop", "SF2"] {
            let buttons = app.buttons.matching(identifier: name), there = cards[name] ?? (example.buttons[name] == nil ? 0 : 1)
            XCTAssertEqual(buttons.count, there, "\(which): \(name) is there")
            let can = (0..<buttons.count).contains { buttons.element(boundBy: $0).isEnabled }
            XCTAssertEqual(can, there > 0 && example.buttons[name] == true, "\(which): \(name) can be pressed")
        }
    }

    /// The card of a device, a paste, and the screens of Home.
    private func checkShared(_ example: Example, of names: Set<String>, in app: XCUIApplication, _ which: String) {
        let screen = example.json["name"] as? String ?? "", all = app.descendants(matching: .any)
        XCTAssertEqual(all[screen + ".problem"].exists, example.json["problem"] != nil && !(screen == "PS" && example.json["wait"] != nil), "\(which): problem")
        for name in names.sorted() where !Self.elsewhere.contains(name) {
            // A notice, or a device that keeps a copy, has a button each.
            let there = all.matching(identifier: name), can = example.buttons[name]
            // A paste on its way has a spinner in place of its button.
            let shown = can != nil && !(name == "PS1" && example.json["wait"] != nil)
            XCTAssertEqual(there.count > 0, shown, "\(which): \(name) is there")
            // Nothing is typed, so no link goes on.
            if shown { XCTAssertEqual(there.firstMatch.isEnabled, name == "SV2" ? false : can == true, "\(which): \(name) can be pressed") }
        }
    }

    /// Buttons in a menu, on the devices' tiles, and on the phone the update,
    /// which the App Store does.
    #if os(macOS)
    private static let elsewhere = ["DC4", "DC5", "DC5.off", "HM11"]
    #else
    private static let elsewhere = ["DC5.off", "HM11", "WH7"]
    #endif

    /// The new key's view has its own buttons for its answers: none can be
    /// pressed while the screen waits.
    private func checkNewKey(_ example: Example, in app: XCUIApplication, _ which: String) {
        for part in ["yubikey", "done"] {
            let button = app.buttons["\(example.json["name"] as? String ?? "").\(part)"]
            XCTAssertTrue(button.exists, "\(which): \(part) is there")
            XCTAssertEqual(button.isEnabled, example.json["wait"] == nil, "\(which): \(part) can be pressed")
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
