// SPDX-License-Identifier: AGPL-3.0-only

import XCTest

/// Home on a phone with the debug build's made-up group (-showcase): the
/// devices as tiles in every language, and a device's card, each attached
/// as a picture. They are the App Store's iPhone screenshots
/// (docs/maintainers/signing-macos.md, "iPhone app to TestFlight"). On an
/// iPad, PadUITests takes its own and this test is skipped.
final class PhoneHomeUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = true
    }

    private func launch(language: String) throws -> XCUIApplication {
        try XCTSkipUnless(UIDevice.current.userInterfaceIdiom == .phone, "the phone's Home")
        let app = XCUIApplication()
        let locale = language == "zh-Hans" ? "zh_CN" : language == "en" ? "en_GB" : language
        app.launchArguments = ["-noEntry", "-showcase", "-PasteChoice", "button", "-deviceLayout", "tiles",
                               "-AppleLanguages", "(\(language))", "-AppleLocale", locale]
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
}
