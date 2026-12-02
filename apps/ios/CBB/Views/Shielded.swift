// SPDX-License-Identifier: AGPL-3.0-only

import SwiftUI

/// Covers a screen that shows what lets a device join, or the group's key,
/// whenever the scene is not in front, so that the app switcher's snapshot
/// shows a blank page. iOS lets no app refuse a screenshot; the Android app
/// does (FLAG_SECURE).
struct Shielded: ViewModifier {
    @Environment(\.scenePhase) private var phase

    func body(content: Content) -> some View {
        content
            .privacySensitive()
            .overlay {
                if phase != .active { AppBackground().ignoresSafeArea() }
            }
    }
}

extension View {
    /// See ``Shielded``.
    func shielded() -> some View { modifier(Shielded()) }
}
