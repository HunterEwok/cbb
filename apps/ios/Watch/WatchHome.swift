// SPDX-License-Identifier: AGPL-3.0-only

import SwiftUI

/// The one page: how many devices are online, the two switches of the
/// phone (on the local network, sync; the globe, over the internet), the devices, each
/// opening its card.
struct WatchHome: View {
    @EnvironmentObject private var model: WatchModel
    @Environment(\.palette) private var palette
    @State private var confirmLeave = false

    var body: some View {
        NavigationStack {
            List {
                // The watch's own place, not its phone's: a watch in no
                // group shows how to join, also while its phone is in one.
                if model.state.hasGroup, model.admission != nil {
                    group
                } else {
                    NavigationLink { WatchJoinView() } label: {
                        Label { Text("Join a group") } icon: { Image(systemName: "qrcode") }
                    }
                    Text("Or open CBB on the iPhone to make a group.")
                        .font(.caption2)
                        .foregroundStyle(palette.textDim)
                }
            }
            .navigationTitle(Text(verbatim: "CBB"))
        }
    }

    @ViewBuilder private var group: some View {
        let online = model.state.devices.filter(\.online).count
        Section {
            Text("\(online) of \(model.state.devices.count) online")
                .font(.headline)
            if let sync = model.state.sync {
                Toggle(isOn: Binding(get: { sync }, set: { model.setSync($0) })) {
                    Label { Text("Local network") } icon: { Image(systemName: "wifi") }
                }
                .disabled(model.switching)
            }
            if let away = model.state.away {
                // Off and greyed while On the local network is off, as on the iPhone.
                Toggle(isOn: Binding(get: { away != .off && model.state.sync != false }, set: { model.setAway($0) })) {
                    Label { Text("Internet") } icon: { Image(systemName: "globe") }
                }
                .disabled(model.switching || model.state.sync == false)
                awayLine(away).font(.caption2).foregroundStyle(away == .connected ? palette.accent : palette.textDim)
            }
            if let note = model.note {
                Text(verbatim: note).font(.caption2).foregroundStyle(palette.danger)
            }
            // What the watch's own engine could not do (U8), until closed.
            ForEach(model.state.outcomes ?? []) { o in
                HStack(alignment: .top) {
                    outcomeLine(o).font(.caption2).foregroundStyle(palette.danger)
                    Spacer()
                    Button { model.dismiss(o) } label: { Image(systemName: "xmark") }
                        .buttonStyle(.plain)
                        .accessibilityLabel(Text("Close"))
                }
            }
            // The phone near opens the window with its own key (D-155).
            if model.approves {
                NavigationLink { WatchAddView() } label: {
                    Label { Text("Add a device") } icon: { Image(systemName: "plus") }
                }
            }
        }
        // The devices in no collection, then each of the phone's collections.
        ForEach(Array(model.state.sections.enumerated()), id: \.offset) { _, section in
            if section.name == nil || !section.devices.isEmpty {
                Section {
                    ForEach(section.devices) { d in
                        NavigationLink { WatchDeviceView(id: d.id) } label: { row(d) }
                    }
                } header: {
                    if let name = section.name { Text(verbatim: name) } else { Text("Devices") }
                }
            }
        }
        // The watch syncs on its own now: how it reaches the group.
        if model.onOwn, let away = model.ownAway {
            awayLine(away).font(.caption2).foregroundStyle(away == .connected ? palette.accent : palette.textDim)
        }
        if model.isAdmin {
            Text("This watch is an admin of the group.").font(.caption2).foregroundStyle(palette.textDim)
        }
        Section {
            Button(role: .destructive) { confirmLeave = true } label: {
                if model.leaving { ProgressView() } else { Text("Leave the group") }
            }
            .disabled(model.leaving)
            if let note = model.leaveNote {
                Text(verbatim: note).font(.caption2).foregroundStyle(palette.danger)
            }
        }
        .confirmationDialog(Text("Leave the group?"), isPresented: $confirmLeave) {
            Button(String(localized: "Leave the group"), role: .destructive) { Task { await model.leave() } }
        } message: {
            if model.onOwn {
                Text("This watch leaves the group and deletes its keys.")
            } else {
                Text("The iPhone removes this watch from the group, and the watch deletes its keys.")
            }
        }
        if !model.reachable, !model.onOwn {
            Text("As the iPhone last said.").font(.caption2).foregroundStyle(palette.textDim)
        }
        // At the very bottom: the watch's own settings.
        Section {
            NavigationLink { WatchSettingsView() } label: {
                Label { Text("Settings") } icon: { Image(systemName: "gearshape") }
            }
        }
    }

    private func row(_ d: WatchState.Device) -> some View {
        HStack {
            Image(systemName: d.symbol).foregroundStyle(palette.accent).frame(width: 24).accessibilityHidden(true)
            VStack(alignment: .leading) {
                Text(verbatim: d.name).lineLimit(1)
                if let line = WatchDeviceView.line(d) {
                    line.font(.caption2).foregroundStyle(palette.textDim).lineLimit(1)
                }
            }
            Spacer()
            Circle().fill(d.online ? palette.accent : palette.textDim.opacity(0.4)).frame(width: 8, height: 8)
        }
        .accessibilityElement(children: .combine)
        .accessibilityValue(d.online ? Text("online") : Text("offline"))
    }

    private func outcomeLine(_ o: WatchState.Outcome) -> Text {
        switch o.kind {
        case "no_answer": Text("\(o.device) did not answer in time. Try again.")
        case "cancel_refused": Text("\(o.device) refused the cancel: the change stays.")
        default: Text("\(o.device) refused it.")
        }
    }

    private func awayLine(_ away: WatchState.Away) -> Text {
        switch away {
        case .off: Text("Off")
        case .atHome: Text("Local network: syncing directly.")
        case .connecting: Text("Connecting to the hub…")
        case .connected: Text("Through your hub.")
        case .waiting: Text("Waiting for the hub.")
        }
    }
}

/// The watch's own settings: the switch for its own network, on by
/// default and used only while the iPhone is out of reach, and later what
/// else concerns the watch alone.
struct WatchSettingsView: View {
    @EnvironmentObject private var model: WatchModel

    var body: some View {
        List {
            Section {
                Toggle(isOn: Binding(get: { model.ownNetwork }, set: { model.setOwnNetwork($0) })) {
                    Text("Sync without iPhone")
                }
            } footer: {
                Text("Over the watch's own Wi-Fi or cellular network, only while the iPhone is out of reach.")
            }
        }
        .navigationTitle(Text("Settings"))
    }
}

/// Join a group (D-155): the watch, which has no camera, shows its code;
/// the iPhone it is paired with scans it on its Add a device screen and adds
/// the watch over WatchConnectivity. The code stays the same until the
/// watch is in a group or 10 minutes pass.
struct WatchJoinView: View {
    @EnvironmentObject private var model: WatchModel
    @Environment(\.palette) private var palette

    var body: some View {
        ScrollView {
            VStack(spacing: 8) {
                if let code = model.joinCode, let rows = WatchCore.qr(code.text) {
                    QRModules(rows: rows)
                        .frame(maxWidth: .infinity)
                        .aspectRatio(1, contentMode: .fit)
                        .accessibilityLabel(Text("QR code to join the group"))
                    // Or typed on the iPhone (JN): the watch has no camera.
                    let digits = code.digits
                    Text(verbatim: "\(digits.prefix(3)) \(digits.suffix(3))")
                        .font(.system(.title3, design: .monospaced).weight(.bold))
                        .accessibilityLabel(Text(verbatim: digits.map(String.init).joined(separator: " ")))
                }
                Text("On the iPhone this watch is paired with, open CBB, tap Add a device and scan this code or type the six digits.")
                    .font(.caption2)
                    .multilineTextAlignment(.center)
                    .foregroundStyle(palette.textDim)
            }
        }
        .navigationTitle(Text("Join a group"))
        .onAppear { model.showJoinCode() }
        .task { await model.helloWhileShowing() }
    }
}

/// A QR code drawn from its modules, black on a white square with the quiet
/// zone around it.
struct QRModules: View {
    let rows: [String]

    var body: some View {
        Canvas { context, size in
            let n = rows.count + 8
            let cell = min(size.width, size.height) / CGFloat(n)
            context.fill(Path(CGRect(origin: .zero, size: CGSize(width: cell * CGFloat(n), height: cell * CGFloat(n)))), with: .color(.white))
            for (y, row) in rows.enumerated() {
                for (x, c) in row.enumerated() where c == "1" {
                    context.fill(Path(CGRect(x: CGFloat(x + 4) * cell, y: CGFloat(y + 4) * cell, width: cell, height: cell)), with: .color(.black))
                }
            }
        }
    }
}

/// Add a device (D-155): the watch, which has no camera, shows the code of a
/// window the iPhone near it opens with its own key after the watch's
/// passcode; the new device scans the QR code, or a computer asks for the
/// six digits. Leaving the screen closes the window.
struct WatchAddView: View {
    @EnvironmentObject private var model: WatchModel
    @Environment(\.palette) private var palette

    var body: some View {
        ScrollView {
            VStack(spacing: 8) {
                if let w = model.window {
                    if let rows = WatchCore.qr(w.qr) {
                        QRModules(rows: rows)
                            .frame(maxWidth: .infinity)
                            .aspectRatio(1, contentMode: .fit)
                            .accessibilityLabel(Text("QR code to join the group"))
                    }
                    if w.digits.count == 6 {
                        Text(verbatim: "\(w.digits.prefix(3)) \(w.digits.suffix(3))")
                            .font(.system(.title3, design: .monospaced).weight(.bold))
                            .accessibilityLabel(Text(verbatim: w.digits.map(String.init).joined(separator: " ")))
                    }
                    Text("On the new device, choose Join a group and scan this code, or type these digits. Keep this screen open.")
                        .font(.caption2)
                        .multilineTextAlignment(.center)
                        .foregroundStyle(palette.textDim)
                } else if model.opening {
                    ProgressView()
                }
                if let note = model.windowNote {
                    Text(verbatim: note)
                        .font(.caption2)
                        .multilineTextAlignment(.center)
                        .foregroundStyle(model.windowJoined ? palette.accent : palette.danger)
                }
            }
        }
        .navigationTitle(Text("Add a device"))
        .task { await model.openWindow() }
        .onDisappear { model.closeWindow() }
    }
}
