// SPDX-License-Identifier: AGPL-3.0-only

import SwiftUI

/// Leaving the group (D-83, docs/design.md, "Leaving the group"): the
/// button and its question, in Settings and on the card of a removed phone.
/// The main device of a group with other devices names them in the same
/// question: it removes them all, then leaves. One dialog asks either way,
/// since a second one opened from the first never shows. What goes wrong
/// shows here, over Settings.
struct LeaveButton: View {
    @EnvironmentObject private var model: AppModel
    @State private var asking = false
    @State private var failed = false

    /// The other devices this leave removes first: the main device names
    /// them from its list, or the engine named them when it refused a
    /// leave without removingAll.
    private var removes: [String] {
        if !model.leaveRemoves.isEmpty { return model.leaveRemoves }
        return model.isRoot ? model.devices.filter { !$0.isSelf }.map(\.name) : []
    }

    var body: some View {
        let names = removes
        Button(role: .destructive) { asking = true } label: { Text("Leave the group") }
            .disabled(model.busy)
            .confirmationDialog(names.isEmpty ? Text("Leave the group?") : Text("Remove every device and leave?"), isPresented: shown, titleVisibility: .visible) {
                if names.isEmpty {
                    Button(role: .destructive) {
                        Task { await leave(removingAll: false) }
                    } label: {
                        Text("Leave the group")
                    }
                } else {
                    Button(role: .destructive) {
                        Task { await leave(removingAll: true) }
                    } label: {
                        Text("Remove all and leave")
                    }
                }
            } message: {
                if names.isEmpty {
                    Text("This phone's keys and the group's data here are deleted; the settings stay. It can then join this group again or another one. The group keeps listing it until an admin removes it.")
                } else {
                    Text(RemoveAllQuestion.text(names))
                }
            }
            .alert(Text("The phone did not leave the group"), isPresented: $failed) {
                Button(role: .cancel) {} label: { Text("OK") }
            } message: {
                Text(model.message ?? "")
            }
    }

    private var shown: Binding<Bool> {
        Binding(get: { asking || !model.leaveRemoves.isEmpty }, set: { if !$0 { asking = false; model.leaveRemoves = [] } })
    }

    private func leave(removingAll: Bool) async {
        if await model.leave(removingAll: removingAll) { return }
        if model.leaveRemoves.isEmpty { failed = true }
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
