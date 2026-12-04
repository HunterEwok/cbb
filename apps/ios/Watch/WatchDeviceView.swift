// SPDX-License-Identifier: AGPL-3.0-only

import SwiftUI

/// A device's card on the watch, which every device opens: what it is, its
/// role, and the buttons the phone's card has for it now (make or stop an
/// admin or a hub, unmute), which the watch asks the phone to do with its
/// own key; then the emergency actions a watch that is an admin signs
/// with its own key (docs/protocol.md, section 10, "Watches"). Each asks
/// for a tap first.
struct WatchDeviceView: View {
    let id: String
    @EnvironmentObject private var model: WatchModel
    @Environment(\.palette) private var palette
    /// The action waiting for the tap that confirms it, and its quick action.
    @State private var asking: (action: String, name: String?)?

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
            Button(role: asking.map { Self.destructive.contains($0.action) } == true ? .destructive : nil) {
                guard let a = asking else { return }
                asking = nil
                Task {
                    if WatchState.phoneActions.contains(a.action) {
                        await model.ask(phone: a.action, on: id)
                    } else {
                        await model.run(a.action, on: id, name: a.name)
                    }
                }
            } label: {
                WatchState.phoneActions.contains(asking?.action ?? "") ? Text("OK") : Text("Sign")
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
        let phone = d.may ?? []
        if !phone.isEmpty {
            Section {
                ForEach(phone, id: \.self) { a in button(a, name: nil) }
            } footer: {
                Text("The iPhone does it with its own key.")
            }
        }
        let own = model.admission != nil ? d.can ?? [] : []
        if !own.isEmpty {
            Section {
                ForEach(own, id: \.self) { a in
                    if a == "action" {
                        ForEach(d.actions ?? [], id: \.self) { n in button(a, name: n) }
                    } else {
                        button(a, name: nil)
                    }
                }
            } footer: {
                Text("This watch signs it with its own key.")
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
    private static let destructive: Set<String> = ["take_admin", "stop_hub", "freeze", "remove", "paste-off", "actions-off", "away-off"]

    private func button(_ action: String, name: String?) -> some View {
        Button(role: Self.destructive.contains(action) ? .destructive : nil) {
            asking = (action, name)
        } label: {
            title(action, name: name)
        }
    }

    private func title(_ action: String, name: String?) -> Text {
        switch action {
        case "make_admin": Text("Make it an admin")
        case "take_admin": Text("Remove admin rights")
        case "make_hub": Text("Make it a hub")
        case "stop_hub": Text("Stop being a hub")
        case "unmute": Text("Unmute")
        case "freeze": Text("Freeze this admin")
        case "remove": Text("Remove from the group")
        case "paste-off": Text("Turn remote paste off")
        case "actions-off": Text("Turn quick actions off")
        case "away-off": Text("Turn sync away from home off")
        default: Text(verbatim: name ?? action)
        }
    }

    private var question: String {
        guard let a = asking else { return "" }
        let name = device?.name ?? ""
        return switch a.action {
        case "make_admin": String(localized: "Make \(name) an admin?")
        case "take_admin": String(localized: "Remove admin rights from \(name)?")
        case "make_hub": String(localized: "Make \(name) a hub?")
        case "stop_hub": String(localized: "Stop \(name) being a hub?")
        case "unmute": String(localized: "Unmute \(name)?")
        case "freeze": String(localized: "Freeze \(name)? It stays an admin in name, but nothing it signs counts until the main device unfreezes it.")
        case "remove": String(localized: "Remove \(name) from the group?")
        case "paste-off": String(localized: "Turn remote paste off on \(name)?")
        case "actions-off": String(localized: "Turn every quick action off on \(name)?")
        case "away-off": String(localized: "Turn sync away from home off on \(name)?")
        default: String(localized: "Run \(a.name ?? "") on \(name)?")
        }
    }
}
