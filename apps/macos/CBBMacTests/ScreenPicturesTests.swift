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
    @MainActor func testEnglish() throws { try draw("en") }
    @MainActor func testRussian() throws { try draw("ru") }

    @MainActor private func draw(_ language: String) throws {
        let folder = URL(fileURLWithPath: #filePath).deletingLastPathComponent().appendingPathComponent("../../../screens/examples").standardized
        // The model's texts follow the system's language, not the view's. English
        // is the source: a bundle without strings gives it.
        let bundle = try XCTUnwrap(Bundle.main.path(forResource: language, ofType: "lproj").flatMap(Bundle.init(path:))
            ?? Bundle(path: NSTemporaryDirectory()))
        let model = MacModel()
        let palette = Appearance.light.palette(Tokens.themes[0].name, for: .light)
        for name in ["mv", "ad", "jn", "ji", "in", "cr", "lv", "fl", "sf", "dc", "gc", "nt", "hm", "wh", "sv"] {
            let screens = try ExamplesView<EmptyView>.read(folder.appendingPathComponent(name + ".json").path)
            XCTAssertGreaterThan(screens.count, 4)
            for (i, screen) in screens.enumerated() {
                // The sheets of the steps and of the recovery key.
                let step = Self.step(of: screen)
                let width: CGFloat = switch name {
                case "mv", "cr", "gc", "wh", "sv": 480
                // The panel beside the devices.
                case "dc": 360
                default: 460
                }
                let problem = screen.hasProblem ? screen.deviceText(bundle) ?? Self.text(screen.failure, bundle) : nil
                let view = Group {
                    if let key = ExamplesView<EmptyView>.key(of: screen) {
                        NewGroupSheet(sheet: .init(lines: key.text, qr: key.qr), moves: screen.move.hasKey, problem: problem, waits: screen.waits, name: screen.name,
                                      seal: { _ in false }, cancel: screen.can("MV7") ? {} : nil, done: { _ in })
                            .environmentObject(model)
                    } else if case .joining = screen.content {
                        // Its scroll view would take all the height there is.
                        JoiningView(screen: screen, problem: problem, describe: { String(reflecting: $0) }) { _, _ in }.padding(Tokens.spacingLarge)
                    } else {
                        ExampleScreen(screen: screen, problem: problem) { MacModel().problem(of: $0, on: $1) }.frame(height: ["mv", "fl", "dc", "gc", "nt", "wh", "sv"].contains(name) ? 480 : 300)
                    }
                }
                .frame(width: width)
                .background(palette.background)
                .foregroundStyle(palette.text)
                .environment(\.palette, palette)
                .environment(\.locale, Locale(identifier: language))
                .environment(\.colorScheme, .light)
                let which = String(format: "%@-%@-%02d-%@", name, language, i + 1, step)
                let picture = try picture(of: view, width, which)
                let attachment = XCTAttachment(image: picture.image)
                (attachment.name, attachment.lifetime) = (which, .keepAlways)
                add(attachment)
                // A screen that ended closes its sheet.
                if !["done", "closed", "left", "goes", "empty", "over"].contains(step) { XCTAssertGreaterThan(picture.colors, 2, "\(which) is blank") }
            }
        }
    }

    private static func text(_ why: ApiFailure, _ bundle: Bundle) -> String {
        moveText(why, bundle) ?? filesText(why, bundle) ?? serverText(why, bundle) ?? joiningText(why, bundle) ?? MacModel.summary(why).0
    }

    private static func step(of screen: SharedScreen) -> String {
        switch screen.content {
        case let .move(s): "\(s.step)"
        case let .joining(s): "\(s.step)"
        case let .create(s): "\(s.step)"
        case let .leave(s): "\(s.step)"
        case let .send(s): "\(s.step)"
        case let .files(s): s.hasOpened ? "opened" : s.came.isEmpty && s.coming.isEmpty && s.going.isEmpty ? "empty" : "cards"
        case let .device(s):
            // A card without buttons has nothing to show on this device and on one whom an admin may do nothing to.
            s.left ? "left" : s.hasWaits ? "waits" : screen.buttons.isEmpty && (s.manages || s.device.self_p) && !s.device.standing.muted ? "empty" : "card"
        case let .copies(s): s.alone ? "alone" : "copies"
        case let .notices(s): s.notices.isEmpty ? "empty" : s.notices.map(\.notice.kind).joined(separator: "+")
        case let .home(s): "\(s.mark)"
        case let .why(s): s.over ? "over" : s.reasons.map(\.why.code).joined(separator: "+")
        case let .server(s): s.hasNext ? "next" : s.main ? "main" : "other"
        case .paste: "paste"
        case nil: "none"
        }
    }

    /// The view as it lies in a window, and how many colors its picture has.
    @MainActor private func picture(of view: some View, _ width: CGFloat, _ which: String) throws -> (image: NSImage, colors: Int) {
        let host = NSHostingView(rootView: view)
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: width, height: 900), styleMask: [.titled], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        window.contentView = host
        defer {
            window.contentView = nil
            window.close()
        }
        host.frame = NSRect(origin: .zero, size: NSSize(width: width, height: max(host.fittingSize.height, 1)))
        host.layoutSubtreeIfNeeded()
        // Lists lay their rows out a turn later.
        RunLoop.main.run(until: Date().addingTimeInterval(0.05))
        host.layoutSubtreeIfNeeded()
        XCTAssertLessThanOrEqual(host.fittingSize.width, width + 0.5, "\(which) is wider than its sheet")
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
