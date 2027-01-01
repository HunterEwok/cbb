// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import AppKit
import SwiftUI

/// The two switches over the devices (docs/apps.md, "The reference apps"):
/// the globe turns sync over the internet on or off, the power symbol CBB on
/// this Mac. While CBB is off the globe waits, pale, and keeps its position.
/// The menu bar turns CBB off for a time; this Mac's tile says until when.
struct SyncSwitches: View {
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette

    var body: some View {
        // A closed group syncs nothing, whatever the switch was.
        let off = model.syncOff || model.groupClosed
        HStack(spacing: 10) {
            RoundSwitch(kind: .internet, on: model.awayOn, ink: palette.accent, ground: palette.soft) { on in
                // The question only the first time (HM8).
                if on, !model.internetConsented {
                    model.askingAway = true
                } else {
                    Task { await model.setAway(on) }
                }
            }
            .disabled(model.busy || off)
            .help(Text("Sync with your devices over the internet when they are not on the local network"))
            RoundSwitch(kind: .power, on: !off, ink: palette.accent, ground: palette.soft) { on in
                Task { await model.turnSync(on) }
            }
            .disabled(model.busy || model.groupClosed)
            .help(Text(verbatim: "CBB"))
        }
        .fixedSize()
        .alert(Text("Turn sync over the internet on?"), isPresented: $model.askingAway) {
            Button {
                model.internetConsented = true
                Task { await model.setAway(true) }
            } label: { Text("Turn on") }
            Button(role: .cancel) {} label: { Text("Cancel") }
        } message: {
            Text("When this device is not on the local network, it syncs through the group's server, encrypted end to end.")
        }
    }

    static func syncOffTitle(until: Date?) -> String {
        guard let until = MuteTime.until(until) else { return String(localized: "Sync off") }
        return String(localized: "Sync off until \(until)")
    }
}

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
    @Binding var joining: Bool
    @Binding var joiningByInvite: Bool
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette
    /// The way in that waits for the notice of what this Mac allows.
    @State private var notice: Way?
    @AppStorage(JoinNotice.key) private var noticeHidden = false

    private enum Way: Identifiable {
        case code, invitation
        var id: Self { self }
    }

    /// Joins the way chosen, after the notice unless it was hidden.
    private func join(_ way: Way) {
        if noticeHidden { enter(way) } else { notice = way }
    }

    private func enter(_ way: Way) {
        // The notice's sheet goes first; the next one opens after.
        DispatchQueue.main.async {
            switch way {
            case .code: joining = true
            case .invitation: joiningByInvite = true
            }
        }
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
                Button { Task { await model.createGroup() } } label: { Text("Create a group").frame(maxWidth: .infinity) }
                    .buttonStyle(AccentButtonStyle())
                Button { join(.code) } label: { Text("Join a group").frame(maxWidth: .infinity) }
                    .buttonStyle(GlassButtonStyle())
                Button { join(.invitation) } label: { Text("Join with an invitation").frame(maxWidth: .infinity) }
                    .buttonStyle(GlassButtonStyle())
            }
            .frame(width: 260)
            .disabled(model.busy)
            .alert(Text("Keep the group's keys in a file?"), isPresented: $model.askingKeysInFile) {
                Button { Task { await model.createGroup(keysInFile: true) } } label: { Text("Create a group") }
                Button(role: .cancel) {} label: { Text("Cancel") }
            } message: {
                Text("This computer has no hardware that keeps them. Whoever copies that file can act as the group's main device. A group made on a phone keeps its keys in the phone's hardware.")
            }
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
        .sheet(item: $notice) { way in
            JoinNotice(go: { notice = nil; enter(way) }, cancel: { notice = nil }).modifier(Themed())
        }
    }
}
