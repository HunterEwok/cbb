// SPDX-License-Identifier: AGPL-3.0-only

import SwiftUI

/// A device's card on the watch, which every device opens: what it is, its
/// role, and what the watch may do to it: near its phone, what the phone
/// may, which the phone signs with its own key that the watch opens
/// (D-145); otherwise, while the watch is an admin, what it signs with its
/// own key (D-140). Each asks for a tap first.
struct WatchDeviceView: View {
    let id: String
    @EnvironmentObject private var model: WatchModel
    @Environment(\.palette) private var palette
    /// The action waiting for the tap that confirms it.
    @State private var asking: String?

    /// The device as the phone last told it; nil once it left the group.
    private var device: WatchState.Device? { model.state.devices.first { $0.id == id } }

    var body: some View {
        List {
            if let device {
                card(device)
            } else {
                Text("It is no longer in the group.").foregroundStyle(palette.textDim)
            }
        }
        .navigationTitle(Text(verbatim: device?.name ?? ""))
        .disabled(model.acting)
        .confirmationDialog(Text(question), isPresented: Binding(get: { asking != nil }, set: { if !$0 { asking = nil } })) {
            Button(role: asking.map { Self.destructive.contains($0) } == true ? .destructive : nil) {
                guard let a = asking else { return }
                asking = nil
                Task { await model.run(a, on: id) }
            } label: {
                title(asking ?? "")
            }
        }
    }

    @ViewBuilder private func card(_ d: WatchState.Device) -> some View {
        Section {
            HStack {
                Image(systemName: d.symbol).foregroundStyle(palette.accent).accessibilityHidden(true)
                Text(verbatim: d.name).font(.headline).lineLimit(2)
            }
            if let line = Self.line(d) { line.font(.caption).foregroundStyle(palette.textDim) }
            HStack {
                Circle().fill(d.online ? palette.accent : palette.textDim.opacity(0.4)).frame(width: 8, height: 8)
                    .accessibilityHidden(true)
                d.online ? Text("Online") : Text("Offline")
            }
            .font(.caption)
        }
        let can = model.actions(d)
        if model.acting {
            ProgressView()
        } else if model.waits(d.id) {
            // The phone took the action; the buttons wait until the
            // group's state shows it, as on the iPhone.
            HStack {
                ProgressView().fixedSize()
                Text("Waiting for \(d.name) to confirm…").font(.caption2)
            }
            // On the watch's own engine the wait may be cancelled (DC20):
            // the engine sends the reverse once the outcome is known.
            if d.cancel != nil {
                Button { Task { await model.cancel(on: d.id) } } label: { Text("Cancel") }
            }
        } else if !can.isEmpty {
            Section {
                ForEach(can, id: \.self) { a in button(a) }
            }
        }
        if let note = model.actionNote {
            Text(verbatim: note).font(.caption2).foregroundStyle(model.actionDone ? palette.accent : palette.danger)
        }
    }

    /// What a device is, under its name: this watch's iPhone, the main
    /// device, an admin, a hub, frozen.
    static func line(_ d: WatchState.Device) -> Text? {
        var parts: [Text] = []
        if d.phone == true { parts.append(Text("This watch's iPhone")) }
        switch d.role {
        case "root": parts.append(Text("Main device"))
        case "admin": parts.append(Text("Admin"))
        default: break
        }
        if d.hub == true { parts.append(Text("Hub")) }
        if d.frozen == true { parts.append(Text("Frozen")) }
        guard let first = parts.first else { return nil }
        return parts.dropFirst().reduce(first) { $0 + Text(verbatim: " · ") + $1 }
    }

    /// The actions that take something away, in red.
    private static let destructive: Set<String> = ["freeze", "remove", "take_admin", "stop_hub"]

    private func button(_ action: String) -> some View {
        Button(role: Self.destructive.contains(action) ? .destructive : nil) {
            asking = action
        } label: {
            title(action)
        }
    }

    /// The names the watch gives the actions.
    private func title(_ action: String) -> Text {
        switch action {
        case "make_hub": Text("Make it a hub")
        case "stop_hub": Text("Stop being a hub")
        case "make_admin": Text("Make it an admin")
        case "take_admin": Text("Remove admin rights")
        case "thaw": Text("Unfreeze")
        case "mute": Text("Mute")
        case "unmute": Text("Unmute")
        case "freeze": Text("Freeze this admin")
        case "remove": Text("Remove from the group")
        default: Text(verbatim: action)
        }
    }

    private var question: String {
        guard let a = asking else { return "" }
        let name = device?.name ?? ""
        return switch a {
        case "make_hub": String(localized: "Make \(name) a hub?")
        case "stop_hub": String(localized: "Stop \(name) being a hub?")
        case "make_admin": String(localized: "Make \(name) an admin?")
        case "take_admin": String(localized: "Remove admin rights from \(name)?")
        case "thaw": String(localized: "Unfreeze \(name)?")
        case "mute": String(localized: "Mute \(name)?")
        case "unmute": String(localized: "Unmute \(name)?")
        case "freeze": String(localized: "Freeze \(name)? It stays an admin in name, but nothing it signs counts until an admin unfreezes it.")
        case "remove": String(localized: "Remove \(name) from the group?")
        default: ""
        }
    }
}
