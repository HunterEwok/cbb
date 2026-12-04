// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import SwiftUI

/// One device beside the devices: a summary of what it is and where it
/// stands, then the actions this Mac may take on it now, as the service
/// lists them (Device.actions), each confirmed with macOS's prompt; a
/// paired action turns into its opposite once taken, and an action that
/// can never be taken is not shown (docs/apps.md, "The reference apps").
struct DeviceDetail: View {
    let id: String
    let close: () -> Void
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette
    @State private var removing = false
    @State private var promoting = false
    @State private var demoting = false
    @State private var freezing = false
    @State private var thawing = false
    @State private var hubbing = false
    @State private var unhubbing = false
    @State private var leaving = false
    @State private var renaming = false
    @State private var newName = ""
    @State private var tunnelTo: MacModel.HubTunnel?
    /// The hub and its tunnel are chosen by themselves; making a device the
    /// hub and the tunnel's settings show only in the advanced settings.
    @AppStorage("AdvancedSettings") private var advanced = false
    @State private var changingForwarder = false
    @State private var forwarderAddress = ""
    @State private var forwarderKey = ""
    @State private var more = false
    @State private var copied = false

    private var device: Device? { model.devices.first { $0.id == id } }

    var body: some View {
        ScrollView {
            if let d = device {
                VStack(alignment: .leading, spacing: Tokens.spacingLarge) {
                    header(d)
                    muteCard(d)
                    DisclosureGroup(isExpanded: $more) { summary(d) } label: { Text("More") }
                    actions(d)
                    if advanced { hubSettings(d) }
                }
                .padding(Tokens.spacingLarge)
            }
        }
        .background(palette.glass.opacity(0.6))
        .onChange(of: device == nil) { _, gone in
            // Removed here or by another admin.
            if gone { close() }
        }
        .confirmationDialog(Text("Remove \(device?.name ?? "")?"), isPresented: $removing) {
            Button(role: .destructive) { Task { await model.remove(id) } } label: { Text("Remove") }
        } message: {
            Text("It will no longer sync with your devices. To add it again, pair it again.")
        }
        .confirmationDialog(Text("Make \(device?.name ?? "") an admin?"), isPresented: $promoting) {
            Button { Task { await model.makeAdmin(id) } } label: { Text("Make it an admin") }
        } message: {
            if device?.role == .phone {
                Text("It can then add and remove devices. Its keys are in the phone's hardware, which never lets them out.")
            } else {
                Text("It can then add and remove devices with cbb pair and cbb remove. Its key is a file on the computer, so do this only for a computer you keep safe.")
            }
        }
        .confirmationDialog(Text("Remove admin rights from \(device?.name ?? "")?"), isPresented: $demoting) {
            Button(role: .destructive) { Task { await model.takeAdmin(id) } } label: { Text("Remove admin rights") }
        } message: {
            Text("It stays in the group and syncs as before, but no longer adds or removes devices. To make it an admin again later, pair it again.")
        }
        .confirmationDialog(Text("Make \(device?.name ?? "") a hub?"), isPresented: $hubbing) {
            // A hub that reads the copies is an admin, whose keys the
            // group's key level checks; one that only passes them on is no
            // admin and needs no such keys.
            if let d = device, d.mayHub, !d.forwardOnly {
                Button { Task { await model.makeHub(d) } } label: { Text("A hub that reads the copies") }
            }
            if let d = device, mayPassOn(d) {
                Button { Task { await model.makeHub(d, forwardOnly: true) } } label: { Text("A hub that only passes them on") }
            }
        } message: {
            if device?.isSelf == true, !model.awayOn {
                Text("A hub needs sync away from home, which is off on this Mac, so this turns it on first. Your devices then reach the group through this Mac when they are away from home, through the project's forwarder at cbb.tools.")
            } else if device?.isSelf == true {
                Text("Your devices then reach the group through it when they are away from home, through the project's forwarder at cbb.tools.")
            } else {
                Text("Your devices then reach the group through it when they are away from home, through the project's forwarder at cbb.tools. Sync away from home must be on there already; only its own user turns it on.")
                    + Text(verbatim: " ")
                    + Text("A hub that reads the copies is an admin. A hub that only passes them on cannot read them: they are sealed to your other devices only, so its keys need no hardware.")
            }
        }
        .confirmationDialog(Text("Stop \(device?.name ?? "") being a hub?"), isPresented: $unhubbing) {
            Button(role: .destructive) { if let d = device { Task { await model.stopHub(d) } } } label: { Text("Stop being a hub") }
        } message: {
            if let d = device, model.otherHub(than: d) {
                Text("Your devices away from home then go through the group's next hub.")
            } else {
                Text("The group has no other hub: your devices away from home stop syncing until a device is a hub again. To keep them syncing, make another computer a hub first.")
            }
        }
        .confirmationDialog(Text("Freeze \(device?.name ?? "")?"), isPresented: $freezing) {
            Button(role: .destructive) { Task { await model.freeze(id) } } label: { Text("Freeze") }
        } message: {
            Text("For a stolen admin computer: it changes nothing more and the others refuse it until the main device unfreezes or removes it.")
        }
        .confirmationDialog(Text("Unfreeze \(device?.name ?? "")?"), isPresented: $thawing) {
            Button { Task { await model.unfreeze(id) } } label: { Text("Unfreeze") }
        } message: {
            Text("Unfreeze it only if it is in safe hands; otherwise remove it.")
        }
        .alert(Text("Rename \(device?.name ?? "")"), isPresented: $renaming) {
            TextField(text: $newName) { Text("Name") }
            Button { Task { await model.rename(id, to: newName) } } label: { Text("Rename") }
            Button(role: .cancel) {} label: { Text("Cancel") }
        } message: {
            Text("Every device of the group shows the new name.")
        }
    }

    /// Its icon, name and whether it is online, its marks and, in one
    /// line, its system and CBB's version.
    private func header(_ d: Device) -> some View {
        HStack(alignment: .top, spacing: Tokens.spacingMedium) {
            DeviceIcon(device: d, size: 56)
            VStack(alignment: .leading, spacing: 4) {
                HStack(spacing: 6) {
                    Text(verbatim: d.name).font(.system(.title2, design: .monospaced).weight(.bold)).lineLimit(2)
                    OnlineDot(online: d.online || d.isSelf)
                        .accessibilityLabel(d.online || d.isSelf ? Text("online") : Text("offline"))
                }
                DeviceChips(device: d)
                let line = [d.systemWithVersion, d.version.map { "CBB " + $0 }, Self.keys(d)].compactMap { $0 }
                    .joined(separator: " · ")
                if !line.isEmpty {
                    Text(verbatim: line).font(.caption).foregroundStyle(palette.textDim).lineLimit(2)
                }
            }
            .accessibilityElement(children: .combine)
            Spacer()
            Button(action: close) { Image(systemName: "xmark").font(.body.weight(.semibold)) }
                .buttonStyle(.borderless)
                .keyboardShortcut(.cancelAction)
                .accessibilityLabel(Text("Close"))
        }
    }

    /// Where the device's keys are, as the group's records say.
    static func keys(_ d: Device) -> String? {
        switch d.key {
        case .keyFiles: String(localized: "Keys in a file")
        case .keyHardware: String(localized: "Keys in hardware")
        case .keyProven: String(localized: "Keys in proven hardware")
        default: nil
        }
    }

    /// The mute, on an admin, for another device: muted, until when and
    /// the way back; otherwise how long to mute it for, as Slack pauses
    /// its notifications. This Mac's own sync is the window's At home
    /// switch, not a mute.
    @ViewBuilder private func muteCard(_ d: Device) -> some View {
        if !d.isSelf, d.may("mute") || d.may("unmute") {
            Group {
                if model.shownMuted(d) {
                    HStack(spacing: Tokens.spacingSmall) {
                        Label {
                            if let until = MuteTime.until(MacModel.date(ms: d.mutedUntilMS)) {
                                Text("Muted until \(until)")
                            } else {
                                Text("Muted")
                            }
                        } icon: { Image(systemName: "speaker.slash.fill") }
                            .foregroundStyle(palette.danger)
                            .lineLimit(1)
                        Spacer(minLength: Tokens.spacingSmall)
                        Button { Task { await model.unmute(d.id) } } label: { Text("Unmute") }
                            .fixedSize()
                    }
                } else if d.online {
                    Menu {
                        ForEach(MuteTime.allCases) { t in
                            Button { Task { await model.mute(d.id, forMS: t.ms()) } } label: { Text(t.title) }
                        }
                    } label: {
                        Label { Text("Mute") } icon: { Image(systemName: "speaker.slash") }
                    }
                    .menuStyle(.borderlessButton)
                    .fixedSize()
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .help(Text("Its copies then reach no device of the group; it still takes theirs."))
                } else {
                    // Temporarily out of reach: grey, with why.
                    VStack(alignment: .leading, spacing: 2) {
                        Label { Text("Mute") } icon: { Image(systemName: "speaker.slash") }
                        Text("It is offline: mute it once it is online.").font(.footnote)
                    }
                    .foregroundStyle(palette.textDim)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .accessibilityElement(children: .combine)
                }
            }
            .padding(Tokens.spacingMedium)
            .glassTile(.card)
            .disabled(model.busy)
        }
    }

    /// What the group knows of it, a row each, one fact a row, on one
    /// line: a long value is cut in the middle and shown whole on the
    /// pointer's help.
    private func summary(_ d: Device) -> some View {
        VStack(spacing: 0) {
            row(Text("Type"), Text(d.kind.title))
            line
            row(Text("Role"), Text(d.roleTitle))
            if let mac = d.mac {
                line
                row(Text("MAC address"), Text(verbatim: mac).monospaced(), help: mac)
            } else if d.kind == .phone || d.kind == .tablet {
                line
                row(Text("MAC address"), Text("hidden by the system").foregroundStyle(palette.textDim))
            }
            if d.forwardOnly {
                line
                row(Text("Copies"), Text("Passes them on, reads none"))
            }
            if d.hub {
                line
                row(Text("Away from home"), model.status?.away?.hubDevice == d.id ? Text("The group's hub, in use now") : Text("The group's hub"))
            }
            if !d.online, !d.isSelf, d.lastSeenMS > 0 {
                line
                row(Text("Last seen"), Text(Date(timeIntervalSince1970: Double(d.lastSeenMS) / 1000), style: .relative))
            }
            line
            deviceID(d)
        }
        .glassTile(.card)
    }

    /// The device ID on one line, cut in the middle: the pointer shows it
    /// whole, a click copies it.
    private func deviceID(_ d: Device) -> some View {
        Button {
            NSPasteboard.general.clearContents()
            NSPasteboard.general.setString(d.id, forType: .string)
            copied = true
            Task {
                try? await Task.sleep(for: .seconds(1.5))
                copied = false
            }
        } label: {
            HStack(spacing: Tokens.spacingSmall) {
                Text("Device ID").foregroundStyle(palette.textDim).fixedSize()
                Spacer(minLength: Tokens.spacingSmall)
                if copied {
                    Label { Text("Copied") } icon: { Image(systemName: "checkmark") }.foregroundStyle(palette.accent).fixedSize()
                } else {
                    Text(verbatim: d.id).monospaced().lineLimit(1).truncationMode(.middle)
                    Image(systemName: "doc.on.doc").foregroundStyle(palette.textDim).accessibilityHidden(true)
                }
            }
            .padding(.horizontal, Tokens.spacingMedium)
            .frame(minHeight: 36)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .help(Text(verbatim: d.id))
        .accessibilityLabel(Text("Device ID"))
        .accessibilityValue(Text(verbatim: d.id))
        .accessibilityHint(Text("Copies it"))
    }

    private var line: some View { Divider().overlay(palette.line) }

    /// This Mac's own settings as a hub: strict networks and its
    /// forwarder, kept apart from its addresses and port (cbb global hub
    /// -keep).
    @ViewBuilder private func hubSettings(_ d: Device) -> some View {
        if d.isSelf, let away = model.status?.away, away.hub == true {
            VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
                // Strict networks: AmneziaWG for networks that block VPNs,
                // and VLESS over it for those that let only the web through.
                Text("Strict networks").font(.footnote).foregroundStyle(palette.textDim)
                Toggle(isOn: Binding(get: { model.hubTunnel != .plain }, set: { tunnelTo = $0 ? .obfuscate : .plain })) {
                    Text("Networks that block VPNs (AmneziaWG)")
                }
                Toggle(isOn: Binding(get: { model.hubTunnel == .vless }, set: { tunnelTo = $0 ? .vless : .obfuscate })) {
                    Text("Networks that let only the web through (VLESS)")
                }
                .disabled(model.hubTunnel == .plain)
                line
                if let f = away.forwarder, f.project {
                    ProjectServer(title: Text("Forwarder"), address: f.endpoint)
                } else {
                    // Another forwarder, by the address it was set with.
                    row(Text("Forwarder"), away.forwarder.map { Text(verbatim: $0.endpoint).monospaced() } ?? Text("none"))
                }
                if away.forwarder?.entriesStale == true {
                    Label {
                        Text("The list of the project's entry points is out of date, and the forwarder does not answer on the ways this Mac knows. Update CBB on a computer of the group, or import a new list there with cbb global entries import; the group passes it on.")
                    } icon: { Image(systemName: "exclamationmark.triangle") }
                        .font(.footnote)
                }
                if away.forwarder?.project == true {
                    Link(destination: URL(string: "https://cbb.tools/?p=terms.html")!) { Text("Terms of the project's servers") }
                        .font(.footnote)
                }
                action("arrow.triangle.swap", "Change the forwarder…") {
                    (forwarderAddress, forwarderKey) = ("", "")
                    changingForwarder = true
                }
            }
            .padding(Tokens.spacingMedium)
            .glassTile(.card)
            .disabled(model.busy)
            .confirmationDialog(Text("Change how the hub's tunnel hides?"), isPresented: Binding(get: { tunnelTo != nil }, set: { if !$0 { tunnelTo = nil } })) {
                Button {
                    if let t = tunnelTo { Task { await model.setHub(t) } }
                } label: { Text("Change") }
            } message: {
                if tunnelTo == .vless {
                    Text("Your devices then try AmneziaWG first and, where UDP does not pass, reach this hub over VLESS to its forwarder, which must take VLESS. They get the new settings the next time they meet this hub at home; until then they do not reach it away from home.")
                } else {
                    Text("Your devices get the new settings the next time they meet this hub at home; until then they do not reach it away from home.")
                }
            }
            .alert(Text("Change the forwarder"), isPresented: $changingForwarder) {
                TextField(text: $forwarderAddress) { Text(verbatim: "203.0.113.9:8764") }
                TextField(text: $forwarderKey) { Text("The key cbb forward prints") }
                Button {
                    Task { await model.setHub(model.hubTunnel, forwarder: forwarderAddress.trimmingCharacters(in: .whitespaces), key: forwarderKey.trimmingCharacters(in: .whitespaces)) }
                } label: { Text("Save") }
                    .disabled(forwarderAddress.trimmingCharacters(in: .whitespaces).isEmpty || forwarderKey.trimmingCharacters(in: .whitespaces).isEmpty)
                Button {
                    Task { await model.setHub(model.hubTunnel, forwarder: "default") }
                } label: { Text("The project's forwarder") }
                Button(role: .cancel) {} label: { Text("Cancel") }
            } message: {
                Text("Your own forwarder's address and key, as cbb forward prints them, or the project's forwarder at cbb.tools.")
            }
        }
    }

    /// Whether this Mac, an admin, can make d a hub that only passes the
    /// copies on: another member that may be a hub, is no admin and not rootless.
    private func mayPassOn(_ d: Device) -> Bool {
        !d.isSelf && !d.admin && !d.root && !d.frozen && d.can("hub") && !d.rootless
    }

    private func row(_ label: Text, _ value: Text, help: String? = nil) -> some View {
        HStack(spacing: Tokens.spacingSmall) {
            label.foregroundStyle(palette.textDim).fixedSize()
            Spacer(minLength: Tokens.spacingSmall)
            value.lineLimit(1).truncationMode(.middle)
        }
        .padding(.horizontal, Tokens.spacingMedium)
        .frame(minHeight: 36)
        .help(help.map { Text(verbatim: $0) } ?? Text(verbatim: ""))
        .accessibilityElement(children: .combine)
    }

    /// The actions this Mac may take on it now, as the service lists them:
    /// a paired action shows its opposite once taken (Make it an admin and
    /// Remove admin rights, Make it a hub and Stop being a hub), the
    /// dangerous ones last and red. A device that is temporarily out of
    /// reach shows its action grey, with why.
    @ViewBuilder private func actions(_ d: Device) -> some View {
        let rows = actionRows(d)
        if !model.isAdmin, !d.isSelf {
            Text("This device is no admin of the group: the main device or an admin adds and removes devices.")
                .font(.footnote).foregroundStyle(palette.textDim)
        }
        if !rows.isEmpty {
            VStack(alignment: .leading, spacing: 0) {
                ForEach(Array(rows.enumerated()), id: \.offset) { i, r in
                    if i > 0 { line }
                    r
                }
            }
            .glassTile(.card)
            .disabled(model.busy)
        }
        if model.isAdmin, let message = model.message {
            Text(verbatim: message).font(.callout).foregroundStyle(palette.textDim).textSelection(.enabled)
        }
    }

    private func actionRows(_ d: Device) -> [AnyView] {
        var rows: [AnyView] = []
        if d.may("rename") {
            rows.append(AnyView(action("pencil", "Rename") {
                newName = d.name
                renaming = true
            }))
        }
        if d.may("make_admin") {
            rows.append(AnyView(action("star", "Make it an admin") { promoting = true }))
        } else if d.may("take_admin") {
            rows.append(AnyView(action("star.slash", "Remove admin rights", danger: true) { demoting = true }))
        }
        if d.may("stop_hub") {
            rows.append(AnyView(action("antenna.radiowaves.left.and.right.slash", "Stop being a hub", danger: true) { unhubbing = true }))
        } else if d.may("make_hub") {
            rows.append(AnyView(action("antenna.radiowaves.left.and.right", "Make it a hub") { hubbing = true }))
        } else if d.isMember, d.frozen, model.isAdmin, d.can("hub") {
            rows.append(AnyView(unavailable("antenna.radiowaves.left.and.right", "Make it a hub", why: "It is frozen: the main device unfreezes it first.")))
        }
        if d.may("thaw") {
            rows.append(AnyView(action("snowflake", "Unfreeze") { thawing = true }))
        } else if d.may("freeze") {
            rows.append(AnyView(action("snowflake", "Freeze", danger: true) { freezing = true }))
        }
        if d.isSelf {
            rows.append(AnyView(leaveAction))
        } else if d.may("remove") {
            rows.append(AnyView(action("xmark.circle", "Remove", danger: true) { removing = true }))
        }
        return rows
    }

    /// An action that cannot be taken now, grey, with why.
    private func unavailable(_ symbol: String, _ title: LocalizedStringKey, why: LocalizedStringKey) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            Label(title, systemImage: symbol)
            Text(why).font(.footnote)
        }
        .foregroundStyle(palette.textDim)
        .frame(maxWidth: .infinity, minHeight: 36, alignment: .leading)
        .padding(.horizontal, Tokens.spacingMedium)
        .padding(.vertical, 6)
        .accessibilityElement(children: .combine)
    }

    /// This Mac leaves its group; the root only when it is alone, which
    /// the service checks.
    private var leaveAction: some View {
        action("rectangle.portrait.and.arrow.right", "Leave the group", danger: true) { leaving = true }
            .leaveDialog(isPresented: $leaving)
    }

    private func action(_ symbol: String, _ title: LocalizedStringKey, danger: Bool = false, perform: @escaping () -> Void) -> some View {
        Button(action: perform) {
            Label(title, systemImage: symbol)
                .foregroundStyle(danger ? palette.danger : palette.accent)
                .frame(maxWidth: .infinity, minHeight: 36, alignment: .leading)
                .padding(.horizontal, Tokens.spacingMedium)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
    }
}

/// One of the project's own servers, named rather than shown by its
/// address: a seal, its name and a line on what it does with the traffic.
/// The address stays in the pointer's help.
struct ProjectServer: View {
    let title: Text
    let address: String
    @Environment(\.palette) private var palette

    var body: some View {
        HStack(alignment: .top, spacing: Tokens.spacingSmall) {
            Image(systemName: "checkmark.seal.fill")
                .font(.title2)
                .foregroundStyle(palette.accent)
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 2) {
                title.font(.footnote).foregroundStyle(palette.textDim)
                Text(verbatim: "cbb.tools").font(.headline)
                Text("The project's own server. We are glad to carry your devices' traffic: it stays sealed end to end, and the server cannot read your copies.")
                    .font(.footnote)
                    .foregroundStyle(palette.textDim)
                    .fixedSize(horizontal: false, vertical: true)
            }
            Spacer(minLength: 0)
        }
        .padding(Tokens.spacingSmall)
        .background(palette.soft, in: RoundedRectangle(cornerRadius: 10, style: .continuous))
        .help(Text(verbatim: address))
        .accessibilityElement(children: .combine)
    }
}
