// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import CBBScreens
import SwiftUI

/// Two pages, turned with the crown: how the phone's exchange stands, with
/// its two switches, then the devices, each opening its card, and what else
/// the watch does. A watch in no group shows how to join instead.
struct WatchHome: View {
    @EnvironmentObject private var model: WatchModel
    @Environment(\.palette) private var palette
    @State private var confirmLeave = false

    var body: some View {
        NavigationStack {
            Group {
                // The watch's own place, not its phone's: a watch in no
                // group shows how to join, also while its phone is in one.
                if model.me != nil {
                    TabView {
                        WatchStatus()
                        List { group }.modifier(WatchThemed())
                    }
                    .tabViewStyle(.verticalPage)
                } else {
                    List {
                        NavigationLink { WatchJoinView() } label: {
                            Label { Text("Join a group") } icon: { Image(systemName: "qrcode") }
                        }
                        Text("Or open CBB on the iPhone to make a group.")
                            .font(.caption2)
                            .foregroundStyle(palette.textDim)
                    }
                    .modifier(WatchThemed())
                    .navigationTitle(Text(verbatim: "CBB"))
                }
            }
            .background(palette.background.ignoresSafeArea())
            .toolbarColorScheme(palette.dark ? .dark : .light, for: .navigationBar)
        }
    }

    @ViewBuilder private var group: some View {
        // What the watch's own engine could not do (U8), until closed.
        if let outcomes = model.state.outcomes, !outcomes.isEmpty {
            Section {
                ForEach(outcomes) { o in
                    HStack(alignment: .top) {
                        outcomeLine(o).font(.caption2).foregroundStyle(palette.danger)
                        Spacer()
                        Button { model.dismiss(o) } label: {
                            Image(systemName: "xmark")
                                // A target a finger hits: 44 points square.
                                .frame(minWidth: 44, minHeight: 44)
                                .contentShape(Rectangle())
                        }
                        .buttonStyle(.plain)
                        .accessibilityLabel(Text("Close"))
                    }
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
        // The phone near opens the window with its own key.
        if model.approves {
            NavigationLink { WatchAddView() } label: {
                Label { Text("Add a device") } icon: { Image(systemName: "plus") }
            }
        }
        // The watch syncs on its own now: how it reaches the group.
        if model.onOwn, let away = model.ownAway {
            awayLine(away).font(.caption2).foregroundStyle(away == .connected ? palette.accent : palette.textDim)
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
        if model.phoneAway, !model.onOwn {
            Text("As the iPhone last said.").font(.caption2).foregroundStyle(palette.textDim)
        }
        // At the very bottom: the watch's own settings.
        Section {
            NavigationLink { WatchSettingsView() } label: {
                Label { Text("Settings") } icon: { Image(systemName: "gearshape") }
            }
        }
    }

    /// A device: its icon bright while it is online, clearly dim while it is
    /// not, as on the iPhone's tiles.
    private func row(_ d: WatchState.Device) -> some View {
        HStack {
            Image(systemName: d.symbol).foregroundStyle(palette.accent).opacity(d.online ? 1 : 0.5)
                .frame(width: 24).accessibilityHidden(true)
            VStack(alignment: .leading) {
                Text(verbatim: d.name).lineLimit(1)
                if let line = WatchDeviceView.line(d) {
                    line.font(.caption2).foregroundStyle(palette.textDim).lineLimit(1)
                }
            }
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
        case .connecting: Text("Connecting to the server…")
        case .connected: Text("Connected to the server.")
        }
    }
}

/// A list in the colours the iPhone shows.
struct WatchThemed: ViewModifier {
    @Environment(\.palette) private var palette

    func body(content: Self.Content) -> some View {
        content
            .scrollContentBackground(.hidden)
            .listItemTint(.fixed(palette.surface))
            .foregroundStyle(palette.text)
            .background(palette.background.ignoresSafeArea())
    }
}

/// The first page: the connection symbol, how many devices are online, and
/// the phone's two switches as round buttons, CBB and Internet. While
/// something is wrong the reason stands there instead of the count, and a
/// tap opens it whole, with what to do (docs/apps.md, "Why it does not
/// sync").
struct WatchStatus: View {
    @EnvironmentObject private var model: WatchModel
    @Environment(\.palette) private var palette
    @State private var explaining = false

    /// The iPhone does not answer, and the watch has nothing newer.
    private var lost: Bool { model.phoneAway && !model.onOwn }
    private var connection: Connection { lost ? .trouble : model.state.connection }
    private var reasons: [WhyReason] { model.state.why ?? [] }

    var body: some View {
        GeometryReader { area in
            // As drawn for a watch of 45 mm; a smaller one shrinks them.
            let button = min(72, (area.size.width - 16) / 2, area.size.height * 0.42)
            VStack(spacing: 0) {
                VStack(spacing: 4) {
                    ConnectionMark(state: connection, size: min(52, area.size.height * 0.28))
                    words
                }
                .frame(maxHeight: .infinity)
                .contentShape(Rectangle())
                .onTapGesture { if connection.explained { explaining = true } }
                .accessibilityElement(children: .combine)
                .accessibilityAddTraits(connection.explained ? .isButton : [])
                .accessibilityAction { if connection.explained { explaining = true } }
                if model.state.sync != nil || model.state.away != nil {
                    HStack(spacing: 12) {
                        if let sync = model.state.sync {
                            turn(.power, sync, waits: false, button) { model.setSync($0) }
                        }
                        if let away = model.state.away {
                            // Waits, and keeps its position, while CBB is
                            // off, as on the iPhone.
                            turn(.internet, away != .off, waits: model.state.sync == false, button) { model.setAway($0) }
                        }
                    }
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .background(palette.background.ignoresSafeArea())
        .sheet(isPresented: $explaining) {
            List {
                if lost {
                    Section {
                        Label { Text("iPhone unavailable") } icon: { Image(systemName: "iphone.slash") }
                    } footer: { Text("As the iPhone last said.") }
                }
                if !lost || !reasons.isEmpty {
                    WhyList(reasons: reasons, details: model.state.details == true)
                }
            }
            .modifier(WatchThemed())
        }
    }

    @ViewBuilder private var words: some View {
        if let note = model.note {
            small(Text(verbatim: note), palette.danger, lines: 4)
        } else if lost {
            small(Text("iPhone unavailable"), palette.text, lines: 5)
        } else {
            switch connection {
            case .good:
                count
                small(Text("online"), palette.textDim)
            case .local:
                count
                small(Text("on the local network"), palette.textDim)
            case .off:
                big(Text("Off"))
                small(Text("CBB is not running"), palette.textDim)
            case .trouble:
                if let first = reasons.first { small(WhyList.title(first), palette.text, lines: 5) }
            }
        }
    }

    private var count: some View {
        big(Text("\(model.state.devices.filter(\.online).count) of \(model.state.devices.count)"))
    }

    private func big(_ text: Text) -> some View {
        text.font(.system(size: 18, weight: .bold)).foregroundStyle(palette.text).lineLimit(1).minimumScaleFactor(0.7)
    }

    private func small(_ text: Text, _ color: Color, lines: Int = 2) -> some View {
        text.font(.system(size: 13, weight: .medium)).foregroundStyle(color)
            .multilineTextAlignment(.center).lineLimit(lines).minimumScaleFactor(0.8)
    }

    private func turn(_ kind: RoundSwitch.Kind, _ on: Bool, waits: Bool, _ size: CGFloat, _ set: @escaping (Bool) -> Void) -> some View {
        RoundSwitch(kind: kind, on: on, size: size, symbol: size * 32 / 72,
                    ink: waits ? palette.textDim.opacity(0.4) : palette.onAccent,
                    ground: waits ? palette.surface : palette.accent, disabled: 1, set: set)
            .disabled(waits || model.switching)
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
        .modifier(WatchThemed())
        .navigationTitle(Text("Settings"))
    }
}

/// Join a group: the watch, which has no camera, shows its code; the iPhone
/// it is paired with scans it on its Add a device screen and lets the watch
/// in over the connection that the two apps carry. A code is good for five
/// minutes, then the next one shows. Into the group of another main device it
/// comes by an invitation, which the person opens on the iPhone and answers
/// here.
struct WatchJoinView: View {
    @EnvironmentObject private var model: WatchModel
    @Environment(\.palette) private var palette

    var body: some View {
        ScrollView {
            if let invitation = model.invitation { WatchInvitation(screen: invitation) } else { code }
        }
        .foregroundStyle(palette.text)
        .background(palette.background.ignoresSafeArea())
        .navigationTitle(Text("Join a group"))
        .task { await model.helloWhileShowing() }
        .onDisappear { model.leaveJoinCode() }
    }

    private var code: some View {
        VStack(spacing: 8) {
            if let code = model.joinCode, let rows = WatchCore.qr(code.text) {
                QRModules(rows: rows)
                    .frame(maxWidth: .infinity)
                    .aspectRatio(1, contentMode: .fit)
                    .accessibilityLabel(Text("QR code to join the group"))
                // Or typed on the iPhone (JN): the watch has no camera.
                let digits = code.digits
                Text(verbatim: "\(digits.prefix(4)) \(digits.suffix(4))")
                    .font(.system(.title3, design: .monospaced).weight(.bold))
                    .accessibilityLabel(Text(verbatim: digits.map(String.init).joined(separator: " ")))
            }
            Text("On the iPhone this watch is paired with, open CBB, tap Add a device and scan this code or type the eight digits.")
                .font(.caption2)
                .multilineTextAlignment(.center)
                .foregroundStyle(palette.textDim)
            Text("If the main device is another one, make an invitation on it and open that on this iPhone.")
                .font(.caption2)
                .multilineTextAlignment(.center)
                .foregroundStyle(palette.textDim)
            if let note = model.joinNote {
                Text(verbatim: note).font(.caption2).multilineTextAlignment(.center).foregroundStyle(palette.danger)
            }
        }
    }
}

/// An invitation that the iPhone handed over, as JoiningView shows it there
/// (docs/scenario.md, JI).
struct WatchInvitation: View {
    let screen: SharedScreen
    @EnvironmentObject private var model: WatchModel
    @Environment(\.palette) private var palette

    private typealias JI = Screens.JI

    var body: some View {
        VStack(spacing: 8) {
            switch screen.joining.step {
            case .invitation:
                Text("You are invited to a group").multilineTextAlignment(.center)
                hint(Text("Join only if you asked for this invitation. Whoever made it accepts this device once they have compared its fingerprint."))
                hint(Text("The device syncs through the group's server, so sync over the internet is turned on here."))
                button(JI.join, Text("Join"))
                button(JI.decline, Text("Decline"))
            case .fingerprint:
                Text("Key fingerprint").multilineTextAlignment(.center)
                Text(verbatim: screen.joining.fingerprint)
                    .font(.system(.body, design: .monospaced).weight(.bold))
                    .multilineTextAlignment(.center)
                hint(Text("Whoever invited you sees the same fingerprint on their device. Read it to them, so that they accept this device. Keep this screen open."))
            default: EmptyView()
            }
            if let note = model.invitationNote {
                Text(verbatim: note).font(.caption2).multilineTextAlignment(.center).foregroundStyle(palette.danger)
            }
            if let what = screen.waits {
                ProgressView()
                if what == .server { hint(Text("Connecting to the group's server…")) }
            }
            if screen.button(JI.again) != nil { button(JI.again, Text("Try again")) }
        }
    }

    private func hint(_ text: Text) -> some View {
        text.font(.caption2).multilineTextAlignment(.center).foregroundStyle(palette.textDim)
    }

    private func button(_ name: String, _ label: Text) -> some View {
        Button { model.press(name) } label: { label }.disabled(!screen.can(name))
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

/// Add a device: the watch, which has no camera, shows the code of
/// the iPhone near it, which adds the device with its own key after the
/// watch's passcode and the person's yes here. Leaving the screen gives it up.
struct WatchAddView: View {
    @EnvironmentObject private var model: WatchModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.palette) private var palette

    var body: some View {
        ScrollView {
            VStack(spacing: 8) {
                if let name = model.windowAsks {
                    Text("Add \(name)?").multilineTextAlignment(.center)
                    model.windowSays
                        .font(.caption2)
                        .multilineTextAlignment(.center)
                        .foregroundStyle(palette.textDim)
                    Button { model.letIn() } label: { Text("Add") }
                    Button(role: .cancel) { dismiss() } label: { Text("Cancel") }
                } else if let w = model.window, !model.opening {
                    if let rows = WatchCore.qr(w.qr) {
                        QRModules(rows: rows)
                            .frame(maxWidth: .infinity)
                            .aspectRatio(1, contentMode: .fit)
                            .accessibilityLabel(Text("QR code to join the group"))
                    }
                    Text("On the new device, choose Join a group and scan this code. Keep this screen open.")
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
        .foregroundStyle(palette.text)
        .background(palette.background.ignoresSafeArea())
        .navigationTitle(Text("Add a device"))
        .task { await model.openWindow() }
        .onDisappear { model.closeWindow() }
    }
}
