// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBKit
import CBBScreens
import SwiftUI

/// The member's notices about the group, on Home (docs/apps.md, "Notices"):
/// each in a sentence. Those that stay until their cause is gone show
/// together and have no button; of the others one shows at a time, with a
/// close button, and once closed never shows again on this device.
struct NoticesCard: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.palette) private var palette
    @AppStorage(NoticesClosed.key) private var closed = ""

    var body: some View {
        let known = model.notices.filter { Self.text($0, names: names) != nil }
        let shown = NoticesClosed.shown(known, closed: closed, id: \.id, dismissable: \.dismissable)
        if !shown.isEmpty {
            VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
                ForEach(shown) { n in
                    HStack(alignment: .firstTextBaseline) {
                        Label {
                            Text(verbatim: Self.text(n, names: names) ?? "")
                                // Wraps to its full height instead of being clipped.
                                .fixedSize(horizontal: false, vertical: true)
                        } icon: {
                            Image(systemName: "info.circle")
                        }
                        .foregroundStyle(palette.text)
                        Spacer()
                        // A new device that an admin brought: it goes only by
                        // the person's answer, or once its time is over.
                        if n.kind == "asks_to_join" {
                            Button { model.joins = .init(screen: Screens.AD.name, request: n.args["request"] ?? "") } label: { Text("Answer") }
                                .buttonStyle(GlassButtonStyle())
                                .accessibilityIdentifier("answer-notice")
                        }
                        if n.dismissable {
                            Button {
                                closed = NoticesClosed.adding(n.id, to: closed)
                                Task { await model.dismiss(notice: n) }
                            } label: {
                                Image(systemName: "xmark")
                                    // A target a finger hits: 44 points square.
                                    .frame(minWidth: 44, minHeight: 44)
                                    .contentShape(Rectangle())
                                    .accessibilityLabel(Text("Close"))
                            }
                            .buttonStyle(.plain)
                            .foregroundStyle(palette.textDim)
                            .accessibilityIdentifier("close-notice")
                        }
                    }
                }
            }
            .padding(Tokens.spacingMedium)
            .frame(maxWidth: .infinity, alignment: .leading)
            .glassCard()
        }
    }

    /// The devices' names by ID.
    private var names: [String: String] { Dictionary(model.devices.map { ($0.id, $0.name) }, uniquingKeysWith: { a, _ in a }) }

    /// The notice in a sentence; nil for a kind this app does not show.
    static func text(_ n: Notice, names: [String: String]) -> String? {
        let device = n.args["device"].map { names[$0] ?? $0 } ?? ""
        switch n.kind {
        case "change_arriving":
            return String(localized: "A change of the group's main device is on its way.", bundle: .app)
        case "asks_to_join":
            return String(localized: "\(n.args["name"] ?? "") asks to join the group. Forwarded by \(n.args["by"] ?? "").", bundle: .app)
        case "device_left":
            // The device is gone from the list: its name comes with the notice.
            let name = n.args["name"] ?? device
            return String(localized: "\(name) left the group.", bundle: .app)
        case "action_refused":
            // From the app's state: an action whose card is closed now.
            return String(localized: "\(device) refused it.", bundle: .app)
        case "action_no_answer":
            return String(localized: "\(device) did not answer in time. Try again.", bundle: .app)
        case "cancel_refused":
            return String(localized: "\(device) refused the cancel: the change stays.", bundle: .app)
        case "admins_chip_key":
            // The group moved here, and its admins added devices alone before.
            return String(localized: "The owner key is in the security chip of this device, so you confirm each device yourself.", bundle: .app)
        case "recovery_not_saved":
            return String(localized: "The group's recovery key is not saved yet: without it, losing this phone means making the group again.", bundle: .app)
        default:
            return usedKeyText(n.kind, n.args, .app)
        }
    }
}

/// The group's root changed, on every device, until the person has seen it
/// (docs/apps.md, "Changing the main device"): who is the main device now,
/// and "This wasn't me", which explains what to do.
struct RootChangedCard: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.palette) private var palette
    @State private var notMe = false

    var body: some View {
        if let c = model.rootChanged {
            VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
                Text("The group's main device changed")
                    .font(.headline)
                    .foregroundStyle(palette.text)
                Text("\(c.to) is now the group's main device, in place of \(c.from).")
                    .font(.subheadline)
                    .foregroundStyle(palette.textDim)
                HStack {
                    Button { model.rootChangeSeen() } label: { Text("OK") }
                        .buttonStyle(GlassButtonStyle())
                    Button(role: .destructive) { notMe = true } label: { Text("This wasn't me") }
                        .buttonStyle(GlassButtonStyle())
                }
            }
            .padding(Tokens.spacingMedium)
            .frame(maxWidth: .infinity, alignment: .leading)
            .glassCard()
            .alert(Text("Someone has the group's recovery key"), isPresented: $notMe) {
                Button(role: .destructive) {
                    Task {
                        await model.leaveAtOnce()
                        model.rootChangeSeen()
                    }
                } label: { Text("Leave the group") }
                Button(role: .cancel) {} label: { Text("Cancel") }
            } message: {
                Text("Only the recovery key changes the main device, and nothing undoes it. Leave the group on each of your devices, then make a new group and join them to it.")
            }
        }
    }
}
