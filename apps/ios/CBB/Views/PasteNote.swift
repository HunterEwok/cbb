// SPDX-License-Identifier: AGPL-3.0-only

import SwiftUI

/// Said once, on the first Home: what you copy goes out as the app opens,
/// once iOS lets the app read the clipboard without asking each time.
/// "Allow" asks iOS once, so that Settings, CBB lists "Paste from Other
/// Apps", and opens Settings there; "Later" leaves the system's paste
/// button on Home (docs/apps.md, Home).
struct PasteNote: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.palette) private var palette

    var body: some View {
        VStack(spacing: Tokens.spacingLarge) {
            Spacer()
            Image(systemName: "doc.on.clipboard")
                .font(.system(size: 56))
                .foregroundStyle(palette.accent)
                .accessibilityHidden(true)
            Text("Send what you copy by itself")
                .font(.title2.weight(.semibold))
                .multilineTextAlignment(.center)
            Text("Copy something, open CBB, and it goes to your other devices. In Settings, CBB, set Paste from Other Apps to Allow, so that iOS does not ask each time.")
                .multilineTextAlignment(.center)
                .foregroundStyle(palette.textDim)
            Spacer()
            Button { Task { await model.askForClipboard() } } label: { Text("Allow in Settings") }
                .buttonStyle(AccentButtonStyle())
            Button { model.declineClipboard() } label: { Text("Later") }
                .buttonStyle(GlassButtonStyle())
        }
        .padding(Tokens.spacingLarge)
        .sheetBackground()
        .interactiveDismissDisabled()
    }
}
