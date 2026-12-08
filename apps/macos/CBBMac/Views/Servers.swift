// SPDX-License-Identifier: AGPL-3.0-only

import CBBModel
import SwiftUI

/// The servers on the internet in Settings, as the iPhone has them: this hub's
/// strict networks and its forwarder, and the group's blind relay, which
/// the main device sets. Each server is the project's (cbb.tools, filled in
/// and not to be edited) or the user's own (its address and key). The
/// forwarder is on from the start with the project's; the relay is off
/// until the main device picks one (docs/design.md, "Blind relay").
struct ServersSection: View {
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette
    @State private var tunnelTo: MacModel.HubTunnel?
    @State private var forwarderOwn = false
    @State private var forwarderAddress = ""
    @State private var forwarderKey = ""
    @State private var relayChoice: MacModel.RelayChoice?
    @State private var relayAddress = ""
    @State private var relayKey = ""
    @State private var askingRelay = false

    var body: some View {
        if let away = model.status?.away, away.hub {
            hub(away)
        }
        relay(model.status?.away?.relay)
    }

    /// This Mac as a hub: how its tunnel hides on strict networks, and
    /// where its clients find it from the internet.
    @ViewBuilder private func hub(_ away: Away) -> some View {
        Section {
            Toggle(isOn: Binding(get: { model.hubTunnel != .plain }, set: { tunnelTo = $0 ? .obfuscate : .plain })) {
                Text("Networks that block VPNs (AmneziaWG)")
            }
            Toggle(isOn: Binding(get: { model.hubTunnel == .vless }, set: { tunnelTo = $0 ? .vless : .obfuscate })) {
                Text("Networks that let only the web through (VLESS)")
            }
            .disabled(model.hubTunnel == .plain)
        } header: {
            Text("Strict networks")
        } footer: {
            Text("Off unless a network your devices use blocks VPNs. Making this Mac a hub again keeps what you chose.")
                .foregroundStyle(palette.textDim)
                .fixedSize(horizontal: false, vertical: true)
        }
        .disabled(model.busy)
        .confirmationDialog(Text("Change how the hub's tunnel hides?"), isPresented: Binding(get: { tunnelTo != nil }, set: { if !$0 { tunnelTo = nil } })) {
            Button {
                if let t = tunnelTo { Task { await model.setHub(t) } }
            } label: { Text("Change") }
        } message: {
            if tunnelTo == .vless {
                Text("Your devices then try AmneziaWG first and, where UDP does not pass, reach this hub over VLESS to its forwarder, which must take VLESS. They get the new settings on the local network.")
            } else {
                Text("Your devices get the new settings on the local network.")
            }
        }
        Section {
            Picker(selection: Binding(get: { forwarderOwn || away.forwarder?.project == false }, set: { own in
                forwarderOwn = own
                if !own, away.forwarder?.project != true { Task { await model.setHub(model.hubTunnel, forwarder: "default") } }
            })) {
                Text("Project server").tag(false)
                Text("Your own server").tag(true)
            } label: { Text("Forwarder") }
            if forwarderOwn || away.forwarder?.project == false {
                TextField(text: $forwarderAddress) { Text("Address") }
                    .textFieldStyle(.roundedBorder)
                TextField(text: $forwarderKey) { Text("The key cbb forward prints") }
                    .textFieldStyle(.roundedBorder)
                Button {
                    Task { await model.setHub(model.hubTunnel, forwarder: forwarderAddress.trimmingCharacters(in: .whitespaces), key: forwarderKey.trimmingCharacters(in: .whitespaces)) }
                } label: { Text("Save") }
                    .disabled(forwarderAddress.trimmingCharacters(in: .whitespaces).isEmpty || forwarderKey.trimmingCharacters(in: .whitespaces).isEmpty)
            } else {
                LabeledContent { Text(verbatim: "cbb.tools").monospaced() } label: { Text("Address") }
            }
            if away.forwarder?.entriesStale == true {
                Label {
                    Text("The list of the project's entry points is out of date, and the forwarder does not answer on the ways this Mac knows. Update CBB on a computer of the group, or import a new list there with cbb global entries import; the group passes it on.")
                } icon: { Image(systemName: "exclamationmark.triangle") }
                    .font(.footnote)
            }
        } header: {
            Text("Forwarder")
        } footer: {
            if away.forwarder?.project == true {
                Link(destination: URL(string: "https://cbb.tools/?p=terms.html")!) { Text("Terms of the project's servers") }
                    .font(.footnote)
            }
        }
        .disabled(model.busy)
        .onAppear {
            if let f = away.forwarder, !f.project { forwarderAddress = f.endpoint }
        }
    }

    /// The group's blind relay: off, the project's, or the user's own; the
    /// main device chooses, the others see which.
    @ViewBuilder private func relay(_ r: Relay?) -> some View {
        let current: MacModel.RelayChoice = r == nil ? .off : r?.project == true ? .project : .own
        let shown = relayChoice ?? current
        Section {
            Picker(selection: Binding(get: { shown }, set: { new in
                relayChoice = new
                switch new {
                case .off: if current != .off { Task { await model.setRelay(.off) } }
                case .project: if current != .project { askingRelay = true }
                case .own: break
                }
            })) {
                Text("Off").tag(MacModel.RelayChoice.off)
                Text("Project server").tag(MacModel.RelayChoice.project)
                Text("Your own server").tag(MacModel.RelayChoice.own)
            } label: { Text("Blind relay") }
                .disabled(!model.isRoot || model.busy)
            if shown == .own, model.isRoot {
                TextField(text: $relayAddress) { Text("Relay address, such as 198.51.100.9:8764") }
                    .textFieldStyle(.roundedBorder)
                TextField(text: $relayKey) { Text("Relay key, 44 characters") }
                    .textFieldStyle(.roundedBorder)
                Button { askingRelay = true } label: { Text("Meet at this relay") }
                    .disabled(relayAddress.trimmingCharacters(in: .whitespaces).isEmpty || relayKey.trimmingCharacters(in: .whitespaces).isEmpty)
            } else if shown == .project {
                LabeledContent { Text(verbatim: "cbb.tools").monospaced() } label: { Text("Address") }
            } else if shown == .own, let r {
                LabeledContent { Text(verbatim: r.endpoint).monospaced() } label: { Text("Address") }
            }
        } header: {
            Text("Blind relay")
        } footer: {
            Group {
                if model.isRoot {
                    Text("For a group without a hub: the devices meet at the relay from the internet. Off by default.")
                } else {
                    Text("The group's main device sets the relay for every device.")
                }
            }
            .foregroundStyle(palette.textDim)
            .fixedSize(horizontal: false, vertical: true)
        }
        .onAppear {
            if let r, !r.project { relayAddress = r.endpoint }
        }
        .alert(Text("Meet at this relay?"), isPresented: $askingRelay) {
            Button {
                Task {
                    if shown == .project { await model.setRelay(.project) } else { await model.setRelay(.own, address: relayAddress, key: relayKey) }
                    relayChoice = nil
                }
            } label: { Text("Meet at this relay") }
            Button(role: .cancel) { relayChoice = nil } label: { Text("Cancel") }
        } message: {
            Text("The clipboard stays encrypted end to end between the devices: the relay cannot read it or pose as a device. It does learn, while the devices use it, which devices of the group are online and their internet addresses, and which of them talk to each other, when and how much they send. A hub of the group's own lets none of this out. Use a relay you run yourself, or one whose operator you trust with this.")
        }
    }
}

/// The group's servers on the internet, small at the bottom of the main
/// screen, since they concern the whole group: this hub's forwarder and the
/// blind relay. The project's own (cbb.tools) carries its seal, another
/// shows its address and port; the symbol is in colour once it works, and
/// the pointer's help says where each stands. Nothing while there is
/// neither.
struct ServersLine: View {
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette

    var body: some View {
        let away = model.status?.away
        let forwarder = away?.hub == true ? away?.forwarder : nil
        if forwarder != nil || away?.relay != nil {
            HStack(spacing: Tokens.spacingMedium) {
                if let f = forwarder {
                    item("arrow.triangle.branch", Text("Forwarder"), project: f.project, endpoint: f.endpoint,
                         state: f.registered ? Text("This hub is registered there") : Text("Registering…"), ok: f.registered)
                }
                if let r = away?.relay {
                    item("point.3.connected.trianglepath.dotted", Text("Blind relay"), project: r.project, endpoint: r.endpoint,
                         state: r.connected ? Text("Connected, \(r.online) devices there") : Text("Connecting to the relay…"), ok: r.connected)
                }
            }
            .font(.caption)
            .accessibilityIdentifier("servers")
        }
    }

    private func item(_ symbol: String, _ title: Text, project: Bool, endpoint: String, state: Text, ok: Bool) -> some View {
        let name = project ? "cbb.tools" : endpoint
        return HStack(spacing: 4) {
            Image(systemName: symbol).foregroundStyle(ok ? palette.accent : palette.textDim)
            if project { Image(systemName: "checkmark.seal.fill").foregroundStyle(palette.accent) }
            Text(verbatim: name).font(.caption.monospaced()).foregroundStyle(palette.textDim).lineLimit(1).truncationMode(.middle)
        }
        .help(title + Text(verbatim: " \(name): ") + state)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(title + Text(verbatim: " \(name): ") + state)
    }
}
