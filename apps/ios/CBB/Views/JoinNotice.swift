// SPDX-License-Identifier: AGPL-3.0-only

import SwiftUI

/// What a device allows once it joins, shown when Join a group or
/// Join with an invitation is tapped, before the QR code and the digits:
/// a notice, not a list of consents, with Don't show again (docs/apps.md,
/// "Before you join").
struct JoinNotice: View {
    static let key = "JoinNoticeHidden"
    @Environment(\.palette) private var palette
    @State private var hide = false
    let go: () -> Void
    let cancel: () -> Void

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: Tokens.spacingLarge) {
                    Text("All devices in your group are yours, so this one allows everything from the start: sync over the internet is on, and your other devices can manage it. You can turn any of this off in Settings.")
                        .foregroundStyle(palette.text)
                        .fixedSize(horizontal: false, vertical: true)
                    Toggle("Don't show again", isOn: $hide)
                    Button {
                        if hide { UserDefaults.standard.set(true, forKey: Self.key) }
                        go()
                    } label: { Text("Continue") }
                        .buttonStyle(AccentButtonStyle())
                }
                .frame(maxWidth: Tokens.readableWidth)
                .padding(Tokens.spacingLarge)
            }
            .navigationTitle(Text("Before you join"))
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { cancel() } }
            }
        }
        .presentationDetents([.medium, .large])
    }
}
