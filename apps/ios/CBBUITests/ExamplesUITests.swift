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

    /// The elements of the screen as they stood at one moment. Each question to
    /// the app takes as long as all of them at once, and a screen has some twenty.
    private struct Look {
        private var all: [String: [any XCUIElementSnapshot]] = [:]

        init(_ app: XCUIApplication) throws {
            var rest: [any XCUIElementSnapshot] = [try app.snapshot()]
            while let element = rest.popLast() {
                if !element.identifier.isEmpty { all[element.identifier, default: []].append(element) }
                rest += element.children.reversed()
            }
        }

        func any(_ name: String) -> [any XCUIElementSnapshot] { all[name] ?? [] }
        func buttons(_ name: String) -> [any XCUIElementSnapshot] { any(name).filter { $0.elementType == .button } }
        /// Where the elements lie, to see whether a screen moved.
        var places: [String: [CGRect]] { all.mapValues { $0.map(\.frame) } }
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

    func testMoveEnglish() throws { try look(["mv"], "en", atLeast: 20) }
    func testMoveRussian() throws { try look(["mv"], "ru", atLeast: 20) }
    func testAddingEnglish() throws { try look(["ad"], "en", atLeast: 20) }
    func testAddingRussian() throws { try look(["ad"], "ru", atLeast: 20) }
    func testJoiningEnglish() throws { try look(["jn", "ji", "in"], "en", atLeast: 5) }
    func testJoiningRussian() throws { try look(["jn", "ji", "in"], "ru", atLeast: 5) }
    func testCreatingEnglish() throws { try look(["cr", "lv"], "en", atLeast: 8) }
    func testCreatingRussian() throws { try look(["cr", "lv"], "ru", atLeast: 8) }

    func testFilesEnglish() throws { try look(["fl", "sf"], "en", atLeast: 5) }
    func testFilesRussian() throws { try look(["fl", "sf"], "ru", atLeast: 5) }

    func testDeviceEnglish() throws { try look(Self.device, "en", atLeast: 9) }
    func testDeviceRussian() throws { try look(Self.device, "ru", atLeast: 9) }
    func testHomeEnglish() throws { try look(["nt", "hm", "wh", "sv"], "en", atLeast: 12) }
    func testHomeRussian() throws { try look(["nt", "hm", "wh", "sv"], "ru", atLeast: 12) }

    /// The Mac pastes on no device (docs/parity.md).
    #if os(macOS)
    private static let device = ["dc", "gc"]
    #else
    private static let device = ["dc", "ps", "gc"]
    #endif

    /// The app starts once for all the files: a start takes as long as many screens.
    private static func paths(_ files: [String]) -> String { files.map { file($0).path }.joined(separator: ":") }

    /// `atLeast`: the screens of each file.
    private func look(_ files: [String], _ language: String, atLeast: Int) throws {
        let app = XCUIApplication()
        app.launchArguments = ["-noEntry", "-AppleLanguages", "(\(language))", "-ShowErrorDetails", "NO", "-screenExamples", Self.paths(files)]
        #if os(macOS)
        app.launchArguments += ["-WindowAtLaunch", "YES"]
        app.launchEnvironment["CBB_SOCKET"] = "/tmp/cbb-ui-no-service-\(ProcessInfo.processInfo.processIdentifier).sock"
        #endif
        app.launch()
        XCTAssertTrue(app.descendants(matching: .any)["example.at"].waitForExistence(timeout: 30), "no example")
        for file in files {
            let examples = try examples(file)
            XCTAssertGreaterThanOrEqual(examples.count, atLeast)
            let names = Set(examples.flatMap(\.buttons.keys))
            for (i, example) in examples.enumerated() {
                begin(String(format: "%@-%@-%02d-%@", file, language, i + 1, example.step))
                let screen = try Look(app), which = "\(file) \(i + 1)"
                XCTAssertEqual(Self.at(screen), "\(which)/\(examples.count)")
                if let files = example.files { checkFiles(example, files, in: screen, which) }
                else if example.shared { checkShared(example, of: names, in: screen, which) }
                else if example.other != nil { checkOther(example, of: names, in: screen, which) }
                else if example.joining == nil { check(example, screen, in: app, which) }
                else { check(example, of: names, in: screen, which) }
                press(app.buttons["example.next"])
            }
        }
    }

    /// The file and the number of the screen that is shown: "mv 3/21".
    private static func at(_ screen: Look) -> String {
        guard let at = screen.any("example.at").first else { return "" }
        return at.label.isEmpty ? at.value as? String ?? "" : at.label
    }

    #if !os(macOS)
    /// The steps of every screen at the largest text, in Spanish, the longest of
    /// the eight languages, and in Hindi, the tallest script: once light, once
    /// dark. No text is cut from the start of a step to its end.
    func testLargestText() throws {
        let files = ["mv", "ad", "jn", "ji", "in", "cr", "lv", "fl", "sf", "dc", "ps", "gc", "nt", "hm", "wh", "sv"]
        for (language, appearance) in [("es", "light"), ("hi", "dark")] {
            let app = XCUIApplication()
            app.launchArguments = ["-noEntry", "-AppleLanguages", "(\(language))", "-ShowErrorDetails", "NO", "-appearance", appearance,
                                   "-UIPreferredContentSizeCategoryName", "UICTContentSizeCategoryAccessibilityXXXL",
                                   "-screenSteps", "YES", "-screenExamples", Self.paths(files)]
            app.launch()
            XCTAssertTrue(app.descendants(matching: .any)["example.at"].waitForExistence(timeout: 30), "no example")
            for file in files {
                var (i, count) = (1, 1)
                while i <= count {
                    let which = String(format: "large-%@-%@-%@-%02d", language, appearance, file, i)
                    let screen = try Look(app), at = Self.at(screen)
                    if i == 1 { count = try XCTUnwrap(Int(at.split(separator: "/").last ?? ""), at) }
                    XCTAssertEqual(at, "\(file) \(i)/\(count)")
                    var (page, pages) = (screen, 1)
                    audit(app, page, which)
                    // To the end: there the screen does not move any more.
                    while pages < 12 {
                        drag(app)
                        let next = try Look(app)
                        guard next.places != page.places else { break }
                        (page, pages) = (next, pages + 1)
                        audit(app, page, which + "-\(pages)")
                    }
                    press(app.buttons["example.next"])
                    i += 1
                }
            }
            app.terminate()
        }
    }

    /// Moves the screen up by most of its height. The finger stops before it
    /// leaves: after a swipe the screen rolls on, and the test waits seconds for it.
    private func drag(_ app: XCUIApplication) {
        let from = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.8))
        from.press(forDuration: 0, thenDragTo: app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.1)), withVelocity: .fast, thenHoldForDuration: 0.1)
    }

    private func audit(_ app: XCUIApplication, _ screen: Look, _ which: String) {
        begin(which)
        // The panel with "Next" lies under the screen and covers its end.
        var window = app.frame
        window.size.height = ["example.next", "example.at"].flatMap(screen.any).map(\.frame.minY).min() ?? window.height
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

    private func check(_ example: Example, _ screen: Look, in app: XCUIApplication, _ which: String) {
        let step = example.step
        XCTAssertEqual(!screen.any("MV.wait").isEmpty, example.json["wait"] != nil, "\(which): what it waits for")
        XCTAssertEqual(!screen.any("MV.problem").isEmpty, example.json["problem"] != nil, "\(which): why it did not work")
        guard step != "NEW_KEY" else {
            XCTAssertEqual(!screen.buttons("MV7").isEmpty, example.buttons["MV7"] == true, "\(which): MV7 is there")
            return checkNewKey(example, in: screen, which)
        }
        let buttons = example.buttons
        for name in ["MV0.file", "MV5", "MV6.again"] {
            let button = screen.buttons(name).first
            XCTAssertEqual(button != nil, buttons[name] != nil, "\(which): \(name) is there")
            if let can = buttons[name] { XCTAssertEqual(button?.isEnabled, can, "\(which): \(name) can be pressed") }
        }
        // Trying again is offered only where it can be done.
        XCTAssertEqual(!screen.buttons("MV0.retry").isEmpty, buttons["MV0.retry"] == true, "\(which): MV0.retry is there")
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
            XCTAssertTrue(screen.buttons("MV.earlier").isEmpty, "\(which): an earlier key can be added")
        }
        for device in example.devices {
            guard let id = (device["device"] as? [String: Any])?["id"] as? String, let bytes = Data(base64Encoded: id) else { continue }
            let row = screen.any("MV4." + bytes.map { String(format: "%02x", $0) }.joined()).first
            XCTAssertNotNil(row, "\(which): a device is missing")
            XCTAssertEqual(row?.isEnabled, buttons["MV4"] == true && device["me"] as? Bool != true, "\(which): a device can be chosen")
        }
    }

    /// A device that joins: every button of the file's screens is there just
    /// where the logic names it. `names` are those of the whole file.
    private func check(_ example: Example, of names: Set<String>, in look: Look, _ which: String) {
        let screen = example.json["name"] as? String ?? "", asks = example.joining?["asks"] as? [String: Any]
        for (part, there) in [("wait", example.json["wait"] != nil), ("problem", example.json["problem"] != nil),
                              ("fingerprint", asks?["fingerprint"] != nil || example.joining?["fingerprint"] != nil)] {
            XCTAssertEqual(!look.any(screen + "." + part).isEmpty, there, "\(which): \(part)")
        }
        let takes = ["AD2", "JN6.code", "JI1.code"]
        for name in names.sorted() {
            // The simulator has no camera.
            guard name != "AD1", !name.hasSuffix(".scan") else { continue }
            let button = look.buttons(name).first
            // Before a code is sent only a link may bring another.
            let there = example.buttons[name] != nil && !(takes.contains(name) && example.step == "SEND")
            XCTAssertEqual(button != nil, there, "\(which): \(name) is there")
            // Nothing is typed, so no code goes on.
            if there { XCTAssertEqual(button?.isEnabled, takes.contains(name) ? false : example.buttons[name] == true, "\(which): \(name) can be pressed") }
        }
    }

    /// Making a group and leaving one. The recovery key's view has its own
    /// buttons for its answers, and the sheet around CR the one to cancel.
    private func checkOther(_ example: Example, of names: Set<String>, in look: Look, _ which: String) {
        let screen = example.json["name"] as? String ?? "", key = screen == "CR" && example.step == "KEY"
        XCTAssertEqual(!look.any(screen + ".problem").isEmpty, example.json["problem"] != nil, "\(which): problem")
        let wait = (example.json["wait"] as? [String: Any])?["what"] as? String
        // LV waits under what covers the whole screen, which only its own two waits do.
        let waits = screen == "LV" ? wait == "LEAVES" || wait == "CLOSES" : wait != nil
        XCTAssertEqual(!look.any(screen + ".wait").isEmpty, waits, "\(which): wait")
        guard !key else { return checkNewKey(example, in: look, which) }
        guard !(screen == "LV" && waits) else { return }
        for name in names.sorted() where !["CR1.cancel", "CR3", "CR4", "CR5"].contains(name) {
            let button = look.buttons(name).first
            XCTAssertEqual(button != nil, example.buttons[name] != nil, "\(which): \(name) is there")
            if let can = example.buttons[name] { XCTAssertEqual(button?.isEnabled, can, "\(which): \(name) can be pressed") }
        }
    }

    /// The cards of FL, its open files, and the devices of SF. The sheet around
    /// the open files has the button that closes them, and a device's card the
    /// one that sends files.
    private func checkFiles(_ example: Example, _ files: [String: Any], in look: Look, _ which: String) {
        let opened = files["opened"] != nil, came = (files["came"] as? [Any] ?? []).count
        let failed = (files["going"] as? [[String: Any]] ?? []).filter { $0["problem"] != nil }.count
        XCTAssertEqual(!look.any("FL.problem").isEmpty, example.json["problem"] != nil, "\(which): problem")
        // A card stands for each of the files, also while none can be pressed.
        let cards = ["FL1": opened ? 0 : came, "FL9.again": opened ? 0 : failed, "FL9.drop": opened ? 0 : failed,
                     "SF2": (files["devices"] as? [Any] ?? []).count]
        for name in ["FL1", "FL2", "FL3", "FL4", "FL5", "FL9.again", "FL9.drop", "SF2"] {
            let buttons = look.buttons(name), there = cards[name] ?? (example.buttons[name] == nil ? 0 : 1)
            XCTAssertEqual(buttons.count, there, "\(which): \(name) is there")
            XCTAssertEqual(buttons.contains(where: \.isEnabled), there > 0 && example.buttons[name] == true, "\(which): \(name) can be pressed")
        }
    }

    /// The card of a device, a paste, and the screens of Home.
    private func checkShared(_ example: Example, of names: Set<String>, in look: Look, _ which: String) {
        let screen = example.json["name"] as? String ?? ""
        XCTAssertEqual(!look.any(screen + ".problem").isEmpty, example.json["problem"] != nil && !(screen == "PS" && example.json["wait"] != nil), "\(which): problem")
        for name in names.sorted() where !Self.elsewhere.contains(name) {
            // A notice, or a device that keeps a copy, has a button each.
            let there = look.any(name), can = example.buttons[name]
            // A paste on its way has a spinner in place of its button.
            let shown = can != nil && !(name == "PS1" && example.json["wait"] != nil)
            XCTAssertEqual(!there.isEmpty, shown, "\(which): \(name) is there")
            // Nothing is typed, so no link goes on.
            if shown { XCTAssertEqual(there.first?.isEnabled, name == "SV2" ? false : can == true, "\(which): \(name) can be pressed") }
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
    private func checkNewKey(_ example: Example, in look: Look, _ which: String) {
        for part in ["yubikey", "done"] {
            let button = look.buttons("\(example.json["name"] as? String ?? "").\(part)").first
            XCTAssertNotNil(button, "\(which): \(part) is there")
            XCTAssertEqual(button?.isEnabled, example.json["wait"] == nil, "\(which): \(part) can be pressed")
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
