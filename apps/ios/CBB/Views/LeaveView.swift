// SPDX-License-Identifier: AGPL-3.0-only

import SwiftUI

/// Leaving the group (D-83, docs/design.md, "Leaving the group"): the
/// button and its question, in Settings and on the card of a removed phone.
/// The main device of a group with other devices asks once more, naming
/// them: it removes them all, then leaves. What goes wrong shows here, over
/// Settings.
struct LeaveButton: View {
    @EnvironmentObject private var model: AppModel
    @State private var asking = false
    @State private var removing = false
    @State private var failed = false

    var body: some View {
        Button(role: .destructive) { asking = true } label: { Text("Leave the group") }
            .disabled(model.busy)
            .confirmationDialog(Text("Leave the group?"), isPresented: $asking, titleVisibility: .visible) {
                Button(role: .destructive) {
                    Task { await leave(removingAll: false) }
                } label: {
                    Text("Leave the group")
                }
            } message: {
                Text("This phone's keys and the group's data here are deleted; the settings stay. It can then join this group again or another one. The group keeps listing it until an admin removes it.")
            }
            .confirmationDialog(Text("Remove every device and leave?"), isPresented: $removing, titleVisibility: .visible) {
                Button(role: .destructive) {
                    Task { await leave(removingAll: true) }
                } label: {
                    Text("Remove all and leave")
                }
            } message: {
                Text(RemoveAllQuestion.text(model.leaveRemoves))
            }
            .alert(Text("The phone did not leave the group"), isPresented: $failed) {
                Button(role: .cancel) {} label: { Text("OK") }
            } message: {
                Text(model.message ?? "")
            }
    }

    private func leave(removingAll: Bool) async {
        if await model.leave(removingAll: removingAll) { return }
        if !removingAll, !model.leaveRemoves.isEmpty {
            removing = true
        } else {
            failed = true
        }
    }
}

/// The question before the main device removes every other device and
/// leaves, the same on the iPhone and the Mac.
enum RemoveAllQuestion {
    static func text(_ others: [String]) -> String {
        let names = others.formatted(.list(type: .and))
        return String(localized: "This device is the group's main device, so leaving removes every other device first: \(names). Devices that are on and connected learn it now and stop syncing. Devices that are off keep the group until each one leaves it. Nothing undoes this.", bundle: .app)
    }
}

/// On Home, when the group removed this phone: it syncs with nobody, so
/// the card offers to leave and join again.
struct RemovedCard: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.palette) private var palette

    var body: some View {
        VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
            Text("This phone was removed from the group")
                .font(.headline)
                .foregroundStyle(palette.danger)
            Text("The group's devices refuse it now. Leave the group to delete its keys here; then it can join a group again.")
                .font(.subheadline)
                .foregroundStyle(palette.textDim)
            LeaveButton()
                .buttonStyle(GlassButtonStyle())
        }
        .padding(Tokens.spacingMedium)
        .frame(maxWidth: .infinity, alignment: .leading)
        .glassCard()
    }
}
