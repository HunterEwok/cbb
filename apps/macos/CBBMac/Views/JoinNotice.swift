// SPDX-License-Identifier: AGPL-3.0-only

import SwiftUI

/// What this Mac allows once it joins, shown when Join a group or
/// Join with an invitation is clicked, before the digits or the
/// invitation: a notice, not a list of consents, with Don't show again
/// (docs/apps.md, "Before you join").
struct JoinNotice: View {
    static let key = "JoinNoticeHidden"
    @Environment(\.palette) private var palette
    @State private var hide = false
    let go: () -> Void
    let cancel: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: Tokens.spacingLarge) {
            Text("Before you join").font(.title2.weight(.semibold))
            Text("All devices in your group are yours, so this one allows everything from the start: your other devices can paste here and press Enter, run quick actions such as restart and shut down, and make it a hub. Sync over the internet is on too. You can turn any of this off in Settings.")
                .foregroundStyle(palette.textDim)
                .fixedSize(horizontal: false, vertical: true)
            Toggle("Don't show again", isOn: $hide)
            HStack {
                Spacer()
                Button(role: .cancel) { cancel() } label: { Text("Cancel") }.keyboardShortcut(.cancelAction)
                Button {
                    if hide { UserDefaults.standard.set(true, forKey: Self.key) }
                    go()
                } label: { Text("Continue") }
                    .keyboardShortcut(.defaultAction)
            }
        }
        .padding(Tokens.spacingLarge)
        .frame(width: 420)
        .background(AppBackground())
    }
}
