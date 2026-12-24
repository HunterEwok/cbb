// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import SwiftUI

/// Leaving the group (docs/scenario.md, LV): the button and its question, in
/// Settings and beside the reason that the group is closed.
/// The main device of a group with other devices closes the group instead:
/// the question names them. Once the group is closed, the question says what
/// leaving means for those that were off. A main device whose key for closing
/// is gone is asked whether to leave the group to the others. One dialog asks
/// in every case, since a second one opened from the first never shows. What goes wrong
/// shows here, and the button may be pressed again.
struct LeaveButton: View {
    @EnvironmentObject private var model: AppModel
    @State private var asking = false
    @State private var failed = false

    /// The other devices for which the group ends: the main device names
    /// them from its list, or the engine named them when it refused to leave.
    /// Empty where this phone only leaves.
    private var others: [String] {
        if !model.closesFor.isEmpty { return model.closesFor }
        return model.closes ? model.devices.filter { !$0.isSelf }.map(\.name) : []
    }

    var body: some View {
        let names = others
        let closes = !names.isEmpty
        let behind = model.keysGone
        let action = closes ? Text("Close the group") : Text("Leave the group")
        let title = behind ? Text("Leave the group without closing it?") : closes ? Text("Close the group?") : Text("Leave the group?")
        Button(role: .destructive) { asking = true } label: { action }
            .disabled(model.busy)
            .confirmationDialog(title, isPresented: shown, titleVisibility: .visible) {
                Button(role: .destructive) {
                    Task { await leave(behind ? .withoutClosing : closes ? .close : .leave) }
                } label: { behind ? Text("Leave without closing") : action }
            } message: {
                if behind {
                    CloseQuestion.leavesBehind(names, recovery: !model.notices.contains { $0.kind == "recovery_not_saved" })
                } else if closes {
                    CloseQuestion.closes(for: names)
                } else if model.groupClosed {
                    CloseQuestion.leavesClosed
                } else {
                    Text("This phone's keys and the group's data here are deleted; the settings stay. It can then join this group again or another one. The group keeps listing it until an admin removes it.")
                }
            }
            .alert(closes ? Text("The group is not closed yet") : Text("The phone did not leave the group"), isPresented: $failed) {
                Button(role: .cancel) {} label: { Text("OK") }
            } message: {
                Text(model.message ?? "")
            }
    }

    private var shown: Binding<Bool> {
        Binding(get: { asking || !model.closesFor.isEmpty || model.keysGone },
                set: { if !$0 { asking = false; model.closesFor = []; model.keysGone = false } })
    }

    private func leave(_ how: Leaving) async {
        if await model.leave(how) { return }
        if model.closesFor.isEmpty, !model.keysGone { failed = true }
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

/// The questions of the main device before it closes the group, before it
/// leaves the closed group and before it leaves one that it cannot close.
enum CloseQuestion {
    static func closes(for others: [String]) -> Text {
        let names = others.formatted(.list(type: .and))
        return Text("This is the group's main device, so the group ends for every device: \(names). Devices that are on erase it now, those that are off when they next reach this device. Nothing undoes this. This device stays in the closed group until you leave it.")
    }

    /// The recovery key comes first, unless nobody kept one.
    static func leavesBehind(_ others: [String], recovery: Bool) -> Text {
        let names = others.formatted(.list(type: .and))
        var parts = [String(localized: "The key that closes the group is gone from this device for good, so the group cannot be closed.", bundle: .app)]
        if recovery {
            parts.append(String(localized: "If you have the group's recovery key, use it first: with it, another device of the group becomes the main one, and the group goes on.", bundle: .app))
        }
        parts.append(String(localized: "If this device leaves now, the others do not hear of it. They keep the group, without a main device, until you leave it on each of them: \(names).", bundle: .app))
        return Text(verbatim: parts.joined(separator: "\n\n"))
    }

    static var leavesClosed: Text {
        Text("The group is closed. Devices that were off learn it only from this device: once it leaves, they do not. The keys and the group's data on this device are deleted; the settings stay.")
    }
}
