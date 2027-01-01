// SPDX-License-Identifier: AGPL-3.0-only

import XCTest

/// Home on a big screen (docs/apps.md, "Big screens"), with the debug
/// build's made-up group (-showcase): the sidebar with its sections, a
/// tile that opens its card beside the tiles, the keyboard's arrows and
/// Escape, the settings in the sidebar, and Arabic laid out from right to
/// left. Each screen's picture is attached, for a person to look over. On
/// a phone the test has nothing to check and is skipped.
final class PadUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = true
    }

    /// The simulator keeps the orientation for the tests after these: the
    /// readers' contrast check maps frames onto a portrait screenshot.
    override func tearDown() {
        XCUIDevice.shared.orientation = .portrait
    }

    private func launch(language: String = "en", extra: [String] = []) throws -> XCUIApplication {
        try XCTSkipUnless(UIDevice.current.userInterfaceIdiom == .pad, "Home's big screen is an iPad's")
        let app = XCUIApplication()
        let locale = language == "en" ? "en_GB" : language
        app.launchArguments = ["-noEntry", "-showcase", "-PasteChoice", "button", "-deviceLayoutWide", "tiles",
                               "-AppleLanguages", "(\(language))", "-AppleLocale", locale] + extra
        app.launch()
        XCUIDevice.shared.orientation = .landscapeLeft
        return app
    }

    private func picture(_ name: String) {
        XCUIApplication().settle("the picture \(name)")
        let a = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        a.name = name
        a.lifetime = .keepAlways
        add(a)
    }

    /// The sidebar lists the devices' sections and the settings' parts; a
    /// tile opens its card beside the tiles and Escape closes it; the arrow
    /// keys choose the next device; a settings part opens beside the sidebar.
    func testSidebarAndCard() throws {
        let app = try launch()
        XCTAssertTrue(app.staticTexts["All devices"].waitForExistence(timeout: 30))
        XCTAssertFalse(app.staticTexts["Recovery key"].exists, "the root's settings have no recovery key part")
        picture("pad-home")

        let mac = app.buttons.containing(NSPredicate(format: "label CONTAINS 'studio-mac'")).firstMatch
        XCTAssertTrue(mac.waitForExistence(timeout: 10))
        mac.tap()
        XCTAssertTrue(app.buttons["padCardClose"].waitForExistence(timeout: 10), "the card opens beside the tiles")
        XCTAssertTrue(mac.becomesSelected(timeout: 20), "the chosen tile is marked")
        picture("pad-home-card")

        // The next tile is found by its own label before the key: found for
        // the first time after it, the query searched the whole tree again
        // on each check, 4 to 12 seconds each on CI's small machine, and ran
        // out of time while the tile already stood chosen (CI's video,
        // 2026-11-23).
        let thinkpad = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'thinkpad,'")).firstMatch
        XCTAssertTrue(thinkpad.waitForExistence(timeout: 10))
        XCTAssertFalse(thinkpad.isSelected, "only the tapped tile is chosen")
        // A key pressed while the card still slides in can land before the
        // devices have the keyboard's focus back: each key waits for the
        // screen to stand still, as a person sees it before pressing.
        app.settle("the card")
        app.typeKey(.rightArrow, modifierFlags: [])
        // One snapshot of the accessibility tree takes 4 to 12 seconds on
        // CI's small machine, so the wait ends at the change, not at 5
        // seconds (CI's video, 2026-11-24: the tile stood chosen 2 seconds
        // after the key, and the first snapshot came back after the limit).
        XCTAssertTrue(thinkpad.becomesSelected(timeout: 20), "the right arrow chooses the next device")

        // And back: a press that moved the choice twice would leave it on
        // another tile in one of the two.
        app.settle("the next device's card")
        app.typeKey(.leftArrow, modifierFlags: [])
        XCTAssertTrue(mac.becomesSelected(timeout: 20), "the left arrow chooses the device before it")

        app.settle("the next device's card")
        app.typeKey(.simulatorEscape, modifierFlags: [])
        XCTAssertTrue(app.buttons["padCardClose"].waitForNonExistence(timeout: 5), "Escape closes the card")

        // The sidebar's row; the same words also stand on a button outside it.
        app.collectionViews["Sidebar"].staticTexts["Appearance"].tap()
        XCTAssertTrue(app.buttons["Blueprint"].waitForExistence(timeout: 10), "the look opens beside the sidebar")
        // The picture's wait for a still screen goes before the key too.
        picture("pad-settings")
        app.typeKey("1", modifierFlags: .command)
        XCTAssertTrue(mac.waitForExistence(timeout: 5), "Command-1 goes back to all devices")
    }

    /// In portrait the sidebar folds away and the card still opens beside
    /// the tiles.
    func testPortrait() throws {
        let app = try launch()
        XCUIDevice.shared.orientation = .portrait
        let mac = app.buttons.containing(NSPredicate(format: "label CONTAINS 'studio-mac'")).firstMatch
        XCTAssertTrue(mac.waitForExistence(timeout: 30))
        mac.tap()
        XCTAssertTrue(app.buttons["padCardClose"].waitForExistence(timeout: 10))
        picture("pad-portrait-card")
    }

    /// In Arabic the sidebar stands at the right edge and the card at the
    /// left one.
    func testRightToLeft() throws {
        let app = try launch(language: "ar")
        let mac = app.buttons.containing(NSPredicate(format: "label CONTAINS 'studio-mac'")).firstMatch
        XCTAssertTrue(mac.waitForExistence(timeout: 30))
        mac.tap()
        let close = app.buttons.matching(identifier: "padCardClose").firstMatch
        XCTAssertTrue(close.waitForExistence(timeout: 10))
        XCTAssertLessThan(close.frame.midX, mac.frame.midX, "the card stands left of the tiles")
        picture("pad-home-card-ar")
    }

    /// At the largest text size the sidebar's rows and the tiles keep
    /// their text whole.
    func testLargestText() throws {
        let app = try launch(extra: ["-UIPreferredContentSizeCategoryName", "UICTContentSizeCategoryAccessibilityXXXL"])
        XCTAssertTrue(app.staticTexts["All devices"].waitForExistence(timeout: 30))
        // The picture waited for the screen to stand still.
        picture("pad-home-largest-text")
        try app.performAccessibilityAudit(for: [.textClipped]) { issue in
            // The system's own bars are not the app's to fix.
            guard let e = issue.element, e.isHittable else { return true }
            if app.navigationBars.allElementsBoundByIndex.contains(where: { $0.frame.contains(e.frame) }) { return true }
            // Every other issue fails, named with its element, frame and
            // the audit's words, and with the element's picture.
            XCTFail("\(issue.compactDescription) on \(e.elementType.rawValue) '\(e.label)' at \(e.frame): \(issue.detailedDescription)")
            let a = XCTAttachment(screenshot: e.screenshot())
            a.name = "failed-pad-largest-text-\(e.label)"
            a.lifetime = .keepAlways
            self.add(a)
            return true
        }
    }

    /// The connection mark says each of its states, in the light and in the
    /// dark; the reasons open only from a state that has some.
    func testConnection() throws {
        for (state, title, explained) in [("good", "Connected", false), ("local", "Local network only", false),
                                          ("off", "CBB is off", true), ("trouble", "Connection problem", true)] {
            for appearance in ["light", "dark"] {
                let app = try launch(language: "en", extra: ["-showcaseConnection", state, "-appearance", appearance])
                let mark = app.descendants(matching: .any).matching(NSPredicate(format: "label == %@", title)).firstMatch
                XCTAssertTrue(mark.waitForExistence(timeout: 30), "\(state): no mark '\(title)' in \(app.debugDescription)")
                XCTAssertEqual(app.buttons["why"].exists, explained, "\(state): whether the mark opens the reasons")
                picture("pad-connection-\(state)-\(appearance)")
                app.terminate()
            }
        }
    }
}

extension XCUIKeyboardKey {
    /// Escape as the iOS simulator's hardware keyboard knows it. `.escape`
    /// is "\u{1B}", which the simulator's table of keys does not hold: it
    /// files Escape (HID usage 0x29) under U+241B, SYMBOL FOR ESCAPE, so
    /// `.escape` sends no key at all (Xcode 27.2, iPadOS 27.2; a template
    /// app shows the same, and U+241B closes its card, 2026-11-13).
    static let simulatorEscape = XCUIKeyboardKey(rawValue: "\u{241B}")
}
