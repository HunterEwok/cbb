// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import SwiftUI

/// Adds the app's own shortcut (Shortcuts/CBB.plist, signed into
/// Resources/CBB.shortcut) for Back Tap: it runs Get Clipboard, then the
/// Sync clipboard action with what it got, so a double tap on the back of
/// the phone sends what it copied or fetches what a computer copied,
/// without opening the app. The share sheet hands the file to the
/// Shortcuts app; iOS offers no way to open the Back Tap settings, so the
/// footer names the way there. iOS lets no app see the shortcuts or what
/// Back Tap and the Action button run, so the section goes for good once
/// the app's action ran from a shortcut.
struct BackTapSection: View {
    @Environment(\.palette) private var palette
    /// Set the first time Sync clipboard runs from a shortcut.
    static let ranKey = "ShortcutRan"
    @AppStorage(Self.ranKey) private var ran = false

    /// The signed shortcut in the app; nil in a build without it.
    static let file = Bundle.main.url(forResource: "CBB", withExtension: "shortcut")

    var body: some View {
        if let file = Self.file, !ran {
            Section {
                ShareLink(item: file, preview: SharePreview(Text(verbatim: "CBB"))) {
                    Label {
                        // The Hindi and the Chinese draw past their width; it
                        // wraps in a long language at a large text size.
                        Text.hairSpaced(Text("Add the Back Tap shortcut"))
                            .fixedSize(horizontal: false, vertical: true)
                    } icon: {
                        Image(systemName: "hand.tap")
                    }
                }
                .accessibilityIdentifier("back-tap")
            } header: {
                Text("Back Tap")
            } footer: {
                Text("Choose Shortcuts and add it. Then in Settings, Accessibility, Touch, Back Tap, choose CBB for Double Tap: tapping the back of the phone twice then sends what it copied or fetches what a computer copied.")
            }
            .listRowBackground(palette.surface)
        }
    }
}
