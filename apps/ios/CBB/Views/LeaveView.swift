// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import SwiftUI

/// Leaving the group (docs/scenario.md, LV): the button and its questions, in
/// Settings and beside the reason that the group is closed. The main device of
/// a group with other devices closes the group instead.
struct LeaveButton: View {
    @EnvironmentObject private var model: AppModel
    @State private var asks = false

    var body: some View {
        Button(role: .destructive) { asks = true } label: { model.closes ? Text("Close the group") : Text("Leave the group") }
            .disabled(model.busy)
            .leaveDialog(model, asks: $asks)
    }
}

extension View {
    /// Asks before this phone leaves its group, then leaves.
    func leaveDialog(_ model: AppModel, asks: Binding<Bool>) -> some View {
        modifier(LeaveDialog(screens: model.screens, asks: asks, bundle: .app, problem: { model.problem(of: $0) }, press: { await model.leave($0) }))
    }
}

/// The group is closed and this phone still in it: what that means, on Home,
/// and the button to leave (LV3).
struct ClosedCard: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.palette) private var palette

    var body: some View {
        if model.groupClosed {
            VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
                Text("The group was closed.")
                    .font(.headline)
                    .foregroundStyle(palette.text)
                Text("Devices that were off learn it from this device. When they have all been on, leave the group here.")
                    .font(.subheadline)
                    .foregroundStyle(palette.textDim)
                LeaveButton().buttonStyle(GlassButtonStyle())
            }
            .padding(Tokens.spacingMedium)
            .frame(maxWidth: .infinity, alignment: .leading)
            .glassCard()
        }
    }
}
