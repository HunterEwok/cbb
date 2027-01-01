// SPDX-License-Identifier: AGPL-3.0-only

import SwiftUI

/// The Apple Watch app: how the paired iPhone's exchange stands with its two
/// switches, and the group's devices as the phone sees them (docs/apps.md,
/// Apple Watch), in the colours the iPhone shows.
@main
struct WatchApp: App {
    @StateObject private var model = WatchModel()

    @Environment(\.scenePhase) private var phase

    var body: some Scene {
        let theme = ThemeChoice.theme(model.state.theme)
        let palette = model.state.dark == false ? theme.light : theme.dark
        WindowGroup {
            WatchHome()
                .environmentObject(model)
                .environment(\.palette, palette)
                .environment(\.colorScheme, palette.dark ? .dark : .light)
                .tint(palette.accent)
        }
        .onChange(of: phase) { _, now in
            if now != .inactive { model.onScreen(now == .active) }
        }
    }
}
