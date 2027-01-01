// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBModel
import CBBScreens
import SwiftUI
import XCTest
@testable import CBB

/// Every screen of the shared logic's examples (screens/examples) as the Mac
/// draws it, in a window that never shows, so that nothing takes the person's
/// screen, mouse or keyboard. Each fits its sheet and is not blank; the test
/// leaves a picture of each.
final class ScreenPicturesTests: XCTestCase {
    private static let width: CGFloat = 460

    @MainActor func testEnglish() throws { try draw("en") }
    @MainActor func testRussian() throws { try draw("ru") }

    @MainActor private func draw(_ language: String) throws {
        let folder = URL(fileURLWithPath: #filePath).deletingLastPathComponent().appendingPathComponent("../../../screens/examples").standardized
        let palette = Appearance.light.palette(Tokens.themes[0].name, for: .light)
        for name in ["mv", "ad", "jn", "ji", "in"] {
            let screens = try ExamplesView<EmptyView>.read(folder.appendingPathComponent(name + ".json").path)
            XCTAssertGreaterThan(screens.count, 5)
            for (i, screen) in screens.enumerated() where !screen.move.hasKey {
                let step = name == "mv" ? "\(screen.move.step)" : "\(screen.joining.step)"
                let problem = screen.hasProblem ? MacModel.summary(ApiFailure(screen.problem)).0 : nil
                let view = Group {
                    if name == "mv" {
                        MoveView(screen: screen, problem: problem) { _, _ in }.frame(height: 480)
                    } else {
                        JoiningView(screen: screen, problem: problem, describe: { String(reflecting: $0) }) { _, _ in }.padding(Tokens.spacingLarge)
                    }
                }
                .frame(width: Self.width)
                .background(palette.background)
                .foregroundStyle(palette.text)
                .environment(\.palette, palette)
                .environment(\.locale, Locale(identifier: language))
                .environment(\.colorScheme, .light)
                let which = String(format: "%@-%@-%02d-%@", name, language, i + 1, step)
                let picture = try picture(of: view, which)
                let attachment = XCTAttachment(image: picture.image)
                (attachment.name, attachment.lifetime) = (which, .keepAlways)
                add(attachment)
                // A screen that ended closes its sheet.
                if !["done", "closed"].contains(step) { XCTAssertGreaterThan(picture.colors, 2, "\(which) is blank") }
            }
        }
    }

    /// The view as it lies in a window, and how many colors its picture has.
    @MainActor private func picture(of view: some View, _ which: String) throws -> (image: NSImage, colors: Int) {
        let host = NSHostingView(rootView: view)
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: Self.width, height: 900), styleMask: [.titled], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        window.contentView = host
        defer {
            window.contentView = nil
            window.close()
        }
        host.frame = NSRect(origin: .zero, size: NSSize(width: Self.width, height: max(host.fittingSize.height, 1)))
        host.layoutSubtreeIfNeeded()
        // Lists lay their rows out a turn later.
        RunLoop.main.run(until: Date().addingTimeInterval(0.05))
        host.layoutSubtreeIfNeeded()
        XCTAssertLessThanOrEqual(host.fittingSize.width, Self.width + 0.5, "\(which) is wider than its sheet")
        XCTAssertLessThanOrEqual(host.fittingSize.height, 800, "\(which) is higher than a small screen")
        let bitmap = try XCTUnwrap(host.bitmapImageRepForCachingDisplay(in: host.bounds))
        host.cacheDisplay(in: host.bounds, to: bitmap)
        var colors: Set<NSColor> = []
        for x in stride(from: 0, to: bitmap.pixelsWide, by: 3) {
            for y in stride(from: 0, to: bitmap.pixelsHigh, by: 3) where colors.count < 4 {
                if let color = bitmap.colorAt(x: x, y: y) { colors.insert(color) }
            }
        }
        let image = NSImage(size: host.bounds.size)
        image.addRepresentation(bitmap)
        return (image, colors.count)
    }
}
