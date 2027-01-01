// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import AppKit
import CBBScreens
import SwiftUI

/// A newer release the group passed around, as a card over the devices.
struct UpdateCard: View {
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette

    var body: some View {
        if let version = model.status?.update, !version.isEmpty {
            HStack(spacing: Tokens.spacingMedium) {
                Image(systemName: "arrow.down.circle").font(.title2).foregroundStyle(palette.accent)
                if let command = model.status?.updateCommand, !command.isEmpty {
                    // A package manager installed CBB here and updates it:
                    // its command, to copy into Terminal.
                    VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
                        Text("CBB \(version) is out.")
                        Text("To install it, run in Terminal:").foregroundStyle(.secondary)
                        Text(verbatim: command)
                            .font(.system(.callout, design: .monospaced))
                            .textSelection(.enabled)
                    }
                    Spacer()
                    Button {
                        NSPasteboard.general.clearContents()
                        NSPasteboard.general.setString(command, forType: .string)
                    } label: { Text("Copy") }
                        .fixedSize()
                } else {
                    Text("CBB \(version) is out.")
                    Spacer()
                    Button { Task { await model.update() } } label: { Text("Update to \(version)") }
                        .buttonStyle(AccentButtonStyle())
                        .fixedSize()
                        .disabled(model.busy)
                }
            }
            .padding(Tokens.spacingMedium)
            .glassCard()
        }
    }
}

/// The start window out of a group: a group made here, one joined, or a
/// lost group claimed with its recovery key.
struct StartView: View {
    @Binding var recovering: Bool
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette
    /// The way in that waits for the notice of what this Mac allows.
    @State private var notice: Joins?
    @AppStorage(JoinNotice.key) private var noticeHidden = false

    /// Joins the way chosen, after the notice unless it was hidden.
    private func join(_ it: Joins) {
        if noticeHidden || model.joins != nil { enter(it) } else { notice = it }
    }

    private func enter(_ it: Joins) {
        // The notice's sheet goes first; the screen's opens after.
        DispatchQueue.main.async { model.joins = it }
    }

    private func note(_ text: Text) -> some View {
        text.foregroundStyle(palette.textDim).multilineTextAlignment(.center).textSelection(.enabled)
    }

    var body: some View {
        VStack(spacing: Tokens.spacingLarge) {
            Image(nsImage: NSApp.applicationIconImage)
                .resizable()
                .frame(width: 96, height: 96)
                .accessibilityHidden(true)
            Text(verbatim: "Connect Beyond Borders").font(.title.weight(.semibold))
            // Why the Mac is here again.
            switch model.status?.over {
            case "removed": note(Text("This device was removed from the group. It can join a group again."))
            case "group_closed": note(Text("The group was closed. This device can join a group again."))
            default: EmptyView()
            }
            VStack(spacing: Tokens.spacingMedium) {
                Button { model.createGroup() } label: { Text("Create a group").frame(maxWidth: .infinity) }
                    .buttonStyle(AccentButtonStyle())
                Button { join(.init(screen: Screens.JN.name)) } label: { Text("Join a group").frame(maxWidth: .infinity) }
                    .buttonStyle(GlassButtonStyle())
                Button { join(.init(screen: Screens.JI.name)) } label: { Text("Join with an invitation").frame(maxWidth: .infinity) }
                    .buttonStyle(GlassButtonStyle())
            }
            .frame(width: 260)
            .disabled(model.busy)
            Button { recovering = true } label: { Text("Restore a group") }
                .buttonStyle(.link)
                .font(.callout)
            // Out of a group the message says here why a step failed.
            if let message = model.message {
                note(Text(verbatim: message))
            }
        }
        .frame(maxWidth: 420)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        // A link of a main device or an invitation (MacModel.open).
        .onChange(of: model.linked, initial: true) { _, linked in
            guard let linked else { return }
            model.linked = nil
            join(linked)
        }
        .sheet(item: $notice) { it in
            JoinNotice(go: { notice = nil; enter(it) }, cancel: { notice = nil }).modifier(Themed())
        }
    }
}
