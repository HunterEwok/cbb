// SPDX-License-Identifier: AGPL-3.0-only

import XCTest

/// Home on a phone with the debug build's made-up group (-showcase): the
/// devices as tiles in every language, and a device's card, each attached
/// as a picture. They are the App Store's iPhone screenshots. On an iPad,
/// PadUITests takes its own and this test is skipped.
final class PhoneHomeUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = true
    }

    private func launch(language: String, extra: [String] = []) throws -> XCUIApplication {
        try XCTSkipUnless(UIDevice.current.userInterfaceIdiom == .phone, "the phone's Home")
        let app = XCUIApplication()
        let locale = language == "zh-Hans" ? "zh_CN" : language == "en" ? "en_GB" : language
        app.launchArguments = ["-noEntry", "-showcase", "-PasteChoice", "button", "-deviceLayout", "tiles",
                               "-AppleLanguages", "(\(language))", "-AppleLocale", locale] + extra
        app.launch()
        return app
    }

    private func picture(_ name: String) {
        XCUIApplication().settle("the picture \(name)")
        let a = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        a.name = name
        a.lifetime = .keepAlways
        add(a)
    }

    /// Home lists the group's devices in every language; in English a
    /// tile opens the device's card.
    func testHome() throws {
        for language in ReadersUITests.languages {
            let app = try launch(language: language)
            let mac = app.buttons.containing(NSPredicate(format: "label CONTAINS 'studio-mac'")).firstMatch
            XCTAssertTrue(mac.waitForExistence(timeout: 30), "\(language): Home shows the group's devices")
            picture("phone-home-\(language)")
            if language == "en" {
                mac.tap()
                XCTAssertTrue(app.staticTexts["studio-mac"].waitForExistence(timeout: 10), "the tile opens the device's card")
                picture("phone-card-en")
            }
            app.terminate()
        }
    }

    /// Home's header keeps one layout at every text size: the count, then
    /// the two switches beside it, from the smallest size to the largest. A header that
    /// changes its layout between two sizes fails the accessibility audit at
    /// random, which steps through them (ReadersUITests, testGroupCards).
    func testHeaderKeepsItsLayout() throws {
        for size in ["XS", "M", "L", "XXXL", "AccessibilityXXXL"] {
            let app = try launch(language: "en", extra: ["-UIPreferredContentSizeCategoryName", "UICTContentSizeCategory\(size)"])
            let count = app.staticTexts.matching(NSPredicate(format: "label ENDSWITH ' online'")).firstMatch
            let power = app.switches["CBB"].firstMatch
            XCTAssertTrue(count.waitForExistence(timeout: 30), "\(size): no count of the devices online in \(app.debugDescription)")
            XCTAssertTrue(power.exists, "\(size): no CBB switch")
            app.settle("Home at the text size \(size)")
            XCTAssertLessThanOrEqual(count.frame.maxX, power.frame.minX, "\(size): the count \(count.frame) is not beside the switch \(power.frame)")
            XCTAssertGreaterThanOrEqual(power.frame.width, 44, "\(size): the switch \(power.frame) is small for a finger")
            XCTAssertEqual(count.frame.midY, power.frame.midY, accuracy: 2, "\(size): the count and the switch are not in one row")
            if size == "AccessibilityXXXL" { picture("phone-home-largest-text") }
            app.terminate()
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
                // It stands under the devices, at the bottom of Home.
                for _ in 0..<4 where !mark.isHittable { app.swipeUp() }
                XCTAssertTrue(mark.isHittable, "\(state): the mark is not in view at the bottom of Home")
                picture("phone-connection-\(state)-\(appearance)")
                app.terminate()
            }
        }
    }
}
