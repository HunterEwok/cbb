// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import SwiftUI

/// How the window shows the devices; the toolbar switches.
enum DeviceLayout: String, CaseIterable, Identifiable {
    case tiles, list, orbit

    var id: String { rawValue }

    var symbol: String {
        switch self {
        case .tiles: "square.grid.2x2"
        case .list: "list.bullet"
        case .orbit: "circle.circle"
        }
    }

    var title: LocalizedStringKey {
        switch self {
        case .tiles: "Tiles"
        case .list: "List"
        case .orbit: "Orbit"
        }
    }
}

/// The one window: the group's devices as tiles, a list or orbits around
/// this Mac, a device's details beside them, and in the header where the
/// group stands with the two switches, sync (the house) and Everywhere (the
/// globe; docs/apps.md, The Mac app).
struct MainView: View {
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette
    @AppStorage("deviceLayout") private var layout = DeviceLayout.tiles.rawValue
    @State private var selected: String?
    @State private var adding = false
    @State private var leaving = false
    @State private var recovering = false
    @State private var joining = false
    @State private var joiningByInvite = false
    @StateObject private var arrange = ArrangeState()
    @State private var query = ""
    @State private var filter: DeviceFilter?

    /// With more devices than fit the window, it offers a search and filters.
    private var many: Bool { model.others.count > 12 }
    private var searching: Bool { many && (!query.isEmpty || filter != nil) }

    var body: some View {
        HStack(spacing: 0) {
            VStack(spacing: Tokens.spacingMedium) {
                if let problem = model.problem {
                    Notice(symbol: "exclamationmark.triangle", title: "The service does not answer", text: Text(verbatim: problem))
                } else if model.status == nil {
                    ProgressView().frame(maxWidth: .infinity, maxHeight: .infinity)
                } else if model.status?.removed == true {
                    // The service keeps a removed Mac's group: joining again needs it to leave first.
                    Notice(symbol: "person.3", title: "This Mac was removed from the group", text: Text("Its members refuse it. Leave the group here to join this group again or another one.")) {
                        Button(role: .destructive) { leaving = true } label: { Text("Leave the group") }
                            .buttonStyle(.borderedProminent)
                            .disabled(model.busy)
                            .leaveDialog(isPresented: $leaving)
                        if let message = model.message {
                            Text(verbatim: message).foregroundStyle(palette.textDim).multilineTextAlignment(.center).textSelection(.enabled)
                        }
                    }
                } else if !model.inGroup {
                    StartView(recovering: $recovering, joining: $joining, joiningByInvite: $joiningByInvite)
                } else {
                    header
                    UpdateCard()
                    GroupAlerts()
                    GroupNotices()
                    devices
                    if let message = model.message {
                        Text(verbatim: message).font(.callout).foregroundStyle(palette.textDim).textSelection(.enabled)
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                }
            }
            .padding(Tokens.spacingLarge)
            .frame(minWidth: 460, maxWidth: .infinity, maxHeight: .infinity)
            if let id = selected {
                DeviceDetail(id: id) { selected = nil }
                    .frame(width: 340)
                    .transition(.move(edge: .trailing))
            }
        }
        .background(AppBackground())
        .animation(.snappy, value: selected)
        .toolbar {
            if model.inGroup {
                ToolbarItem {
                    Picker(selection: $layout) {
                        ForEach(DeviceLayout.allCases) { l in
                            Label(l.title, systemImage: l.symbol).tag(l.rawValue)
                        }
                    } label: { Text("Layout") }
                    .pickerStyle(.segmented)
                }
                ToolbarItem {
                    Menu {
                        Button { arrange.on.toggle() } label: { arrange.on ? Text("Done arranging") : Text("Arrange devices") }
                            .disabled(searching)
                        if model.customOrder {
                            Button { model.arrange(.reset) } label: { Text("Back to the group's order") }
                        }
                    } label: { Label("Arrange devices", systemImage: "square.grid.3x3.square") }
                    .disabled(!model.inGroup)
                }
                ToolbarItem {
                    Button { adding = true } label: { Label("Add a device", systemImage: "plus") }
                }
            }
            ToolbarItem {
                Button { model.settingsShown = true } label: { Label("Settings", systemImage: "gearshape") }
            }
        }
        .sheet(isPresented: $adding) { AddDeviceSheet().modifier(Themed()) }
        .sheet(isPresented: Binding(get: { model.inviting }, set: { if !$0 { model.cancelInvite() } })) { InviteSheet().modifier(Themed()) }
        .sheet(isPresented: $recovering) { RecoverySheet().modifier(Themed()) }
        .sheet(isPresented: $joining) { JoinSheet().modifier(Themed()) }
        .sheet(isPresented: $joiningByInvite) { JoinInviteSheet().modifier(Themed()) }
        .sheet(isPresented: $model.settingsShown) { SettingsView().environmentObject(model).modifier(Themed()) }
        // The recovery sheet goes only with the user's word that it is kept.
        .sheet(item: Binding(get: { model.newSheet }, set: { _ in })) { NewGroupSheet(sheet: $0).modifier(Themed()) }
        .sheet(item: Binding(get: { model.bug }, set: { if $0 == nil, model.bug != nil { Task { await model.cancelBug() } } })) {
            BugSheet(offer: $0).modifier(Themed())
        }
        .modifier(ArrangePrompts())
        .environmentObject(arrange)
        // Arrange mode is off while a search or a filter is on.
        .onChange(of: searching) { _, on in if on { arrange.on = false } }
        .task { model.start() }
    }

    /// The group in a line, how many devices are online, with the two
    /// switches.
    private var header: some View {
        // This Mac counts too, online as it is the one in front of the user.
        let online = model.devices.filter { $0.online || $0.isSelf }.count
        return HStack(spacing: Tokens.spacingMedium) {
            VStack(alignment: .leading, spacing: 2) {
                Text("\(online) of \(model.devices.count) online").font(.title2.weight(.semibold))
                Text(verbatim: model.status?.group ?? "").font(.system(.caption, design: .monospaced)).foregroundStyle(palette.textDim)
            }
            Spacer()
            SyncSwitches()
        }
    }

    @ViewBuilder private var devices: some View {
        let others = model.others
        let shown = DeviceLayout(rawValue: layout) ?? .tiles
        if others.isEmpty {
            Notice(symbol: "plus.circle", title: "No other devices yet", text: Text("Add one with the + button."))
        } else if let id = arrange.opened {
            CollectionPage(id: id, layout: shown == .list ? .list : .tiles, selected: selected) { selected = $0 }
        } else if !searching && (shown != .orbit || arrange.on) {
            if many { DeviceSearchBar(query: $query, filter: $filter) }
            ArrangedDevices(layout: shown == .list ? .list : .tiles, selected: selected) { selected = $0 }
        } else if searching && found.isEmpty {
            DeviceSearchBar(query: $query, filter: $filter)
            Text("No devices match.").foregroundStyle(palette.textDim).frame(maxWidth: .infinity, maxHeight: .infinity)
        } else {
            if many { DeviceSearchBar(query: $query, filter: $filter) }
            // A search shows the devices it finds, flat; the orbit keeps the
            // group's order around this Mac in the middle.
            let list = searching ? found : shown == .orbit ? others : model.devices
            switch searching && shown == .orbit ? DeviceLayout.tiles : shown {
            case .tiles:
                ScrollView {
                    LazyVGrid(columns: [GridItem(.adaptive(minimum: 150), spacing: Tokens.spacingMedium)], spacing: Tokens.spacingMedium) {
                        ForEach(list) { d in
                            Button { selected = d.id } label: { DeviceTile(device: d, selected: d.id == selected) }
                                .buttonStyle(.plain)
                        }
                    }
                }
            case .list:
                ScrollView {
                    VStack(spacing: 0) {
                        ForEach(Array(list.enumerated()), id: \.element.id) { i, d in
                            if i > 0 { Divider().overlay(palette.line) }
                            Button { selected = d.id } label: { DeviceRow(device: d, selected: d.id == selected) }
                                .buttonStyle(.plain)
                        }
                    }
                    .glassTile(.card)
                }
            case .orbit:
                OrbitView(devices: list, me: model.this, selected: selected) { selected = $0 }
            }
        }
    }

    /// The devices the search and the filter leave.
    private var found: [Device] {
        model.devices.filter { d in
            (query.isEmpty || d.name.localizedCaseInsensitiveContains(query) || (d.system?.localizedCaseInsensitiveContains(query) ?? false))
                && (filter != .online || d.online) && (filter != .attention || d.frozen)
        }
    }
}

/// How long the house keeps sync off, and a mute lasts.
enum PauseTime: Int64, CaseIterable, Identifiable {
    case quarter = 900_000
    case hour = 3_600_000
    case eight = 28_800_000
    case ever = 0

    var id: Int64 { rawValue }
    var ms: Int64 { rawValue }
    var title: LocalizedStringKey {
        switch self {
        case .quarter: "For 15 minutes"
        case .hour: "For an hour"
        case .eight: "For 8 hours"
        case .ever: "Until I turn it on"
        }
    }
}

/// A tile: the icon, the name, the system and whether it is online.
struct DeviceTile: View {
    let device: Device
    let selected: Bool
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette
    @Environment(\.themeStyle) private var style

    var body: some View {
        let muted = model.shownMuted(device)
        VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
            HStack(spacing: 6) {
                DeviceIcon(device: device)
                OnlineDot(online: device.online)
                Spacer(minLength: 0)
            }
            .padding(.trailing, model.mayMute(device) ? 28 : 0)
            Text(verbatim: device.name).font(.system(.headline, design: .monospaced)).lineLimit(1)
            if device.isSelf && muted {
                Text(verbatim: SyncSwitches.syncOffTitle(until: model.syncOffUntil)).font(.caption).foregroundStyle(palette.danger)
            } else if muted || device.muted {
                Label("muted", systemImage: "speaker.slash").font(.caption).foregroundStyle(palette.danger)
            } else {
                Text(verbatim: device.system ?? "").font(.caption).foregroundStyle(palette.textDim)
            }
            if device.isSelf {
                Text("This Mac").font(.caption).foregroundStyle(palette.textDim)
            }
        }
        .padding(Tokens.spacingMedium)
        .frame(maxWidth: .infinity, alignment: .leading)
        .glassTile()
        // Muted, the tile's line turns dashed in the warning colour.
        .overlay {
            if muted && !selected {
                RoundedRectangle(cornerRadius: style.radiusTile, style: .continuous)
                    .strokeBorder(palette.danger, style: StrokeStyle(lineWidth: max(style.stroke, 1), dash: [5, 4]))
            }
        }
        .overlay(RoundedRectangle(cornerRadius: style.radiusTile, style: .continuous).stroke(selected ? palette.accent : .clear, lineWidth: 2))
        .contentShape(Rectangle())
        .accessibilityElement(children: .combine)
        .overlay(alignment: .topTrailing) {
            if model.mayMute(device) { MuteCorner(device: device) }
        }
    }
}

/// The small button in a tile's corner (docs/apps.md, "Muting from the
/// tile"): on this Mac's own tile it turns sync off or on, on another
/// device's an admin mutes it for the group or unmutes it. A click holds
/// until undone; a right click or a hold picks a time. The tile shows the
/// new state at once.
struct MuteCorner: View {
    let device: Device
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette
    @Environment(\.themeStyle) private var style

    var body: some View {
        let muted = model.shownMuted(device)
        Menu {
            if !muted {
                ForEach(PauseTime.allCases) { t in
                    Button { set(true, forMS: t.ms) } label: {
                        t == .ever && !device.isSelf ? Text("Until an admin unmutes it") : Text(t.title)
                    }
                }
            }
        } label: {
            Image(systemName: muted ? "speaker.slash.fill" : "speaker.wave.2")
                .font(.system(size: 12, weight: .semibold))
                .foregroundStyle(muted ? palette.onAccent : palette.textDim)
                .frame(width: 24, height: 24)
                .background(muted ? palette.danger : Color.clear, in: RoundedRectangle(cornerRadius: style.radiusChip, style: .continuous))
                .overlay(RoundedRectangle(cornerRadius: style.radiusChip, style: .continuous)
                    .strokeBorder(muted ? palette.danger : palette.line, lineWidth: max(style.stroke, 1)))
                .frame(width: 36, height: 36)
                .contentShape(Rectangle())
        } primaryAction: {
            set(!muted, forMS: 0)
        }
        .menuStyle(.button)
        .menuIndicator(.hidden)
        .buttonStyle(.plain)
        .fixedSize()
        .help(label(muted))
        .accessibilityLabel(label(muted))
        .accessibilityHint(Text(verbatim: device.name))
        .accessibilityAddTraits(muted ? .isSelected : [])
        .contextMenu {
            if !muted {
                ForEach(PauseTime.allCases) { t in
                    Button { set(true, forMS: t.ms) } label: {
                        t == .ever && !device.isSelf ? Text("Until an admin unmutes it") : Text(t.title)
                    }
                }
            }
        }
    }

    private func label(_ muted: Bool) -> Text {
        if device.isSelf {
            return muted ? Text(verbatim: SyncSwitches.syncOffTitle(until: model.syncOffUntil)) : Text("Sync is on")
        }
        return muted ? Text("Unmute") : Text("Mute")
    }

    private func set(_ on: Bool, forMS: Int64) {
        Task {
            if device.isSelf {
                await model.turnSyncFromTile(device.id, on: !on, forMS: forMS)
            } else if on {
                await model.mute(device.id, forMS: forMS)
            } else {
                await model.unmute(device.id)
            }
        }
    }
}

/// A row of the list.
struct DeviceRow: View {
    let device: Device
    let selected: Bool
    @Environment(\.palette) private var palette

    var body: some View {
        HStack(spacing: Tokens.spacingMedium) {
            DeviceIcon(device: device, size: 32)
            Text(verbatim: device.name).font(.system(.body, design: .monospaced))
            Spacer()
            if device.muted {
                Image(systemName: "speaker.slash").foregroundStyle(palette.danger).accessibilityLabel(Text("muted"))
            }
            Text(verbatim: device.system ?? "").foregroundStyle(palette.textDim)
            OnlineDot(online: device.online)
        }
        .padding(.horizontal, Tokens.spacingMedium)
        .frame(minHeight: 44)
        .background(selected ? palette.soft : .clear)
        .contentShape(Rectangle())
        .accessibilityElement(children: .combine)
    }
}

/// Where sync away from home stands, in a word.
struct AwayBadge: View {
    let away: Away?
    @Environment(\.palette) private var palette

    var body: some View {
        if let away {
            let text: Text = away.hub == true ? Text("hub") : away.through == true ? Text("through the tunnel") : away.error != nil ? Text("hub unreachable") : Text("at home")
            Label { text } icon: { Image(systemName: "network.badge.shield.half.filled") }
                .font(.caption.weight(.medium))
                .foregroundStyle(away.error != nil && away.hub != true ? palette.danger : palette.accent)
                .help(away.error ?? "")
        }
    }
}

/// A page-filling note with an icon, for an empty or a failed state.
struct Notice<Actions: View>: View {
    let symbol: String
    let title: LocalizedStringKey
    let text: Text
    /// What the user can do about it, under the text.
    @ViewBuilder var actions: Actions
    @Environment(\.palette) private var palette

    var body: some View {
        VStack(spacing: Tokens.spacingMedium) {
            Image(systemName: symbol).font(.system(size: 40)).foregroundStyle(palette.accent)
                .accessibilityHidden(true)
            // The theme's own text colour, not the system's or the dim one:
            // the audit's contrast holds on every theme's background.
            Text(title).font(.title3.weight(.semibold)).foregroundStyle(palette.text)
            text.foregroundStyle(palette.text).multilineTextAlignment(.center).textSelection(.enabled)
            actions
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Text(title))
        .frame(maxWidth: 420)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

extension Notice where Actions == EmptyView {
    init(symbol: String, title: LocalizedStringKey, text: Text) {
        self.init(symbol: symbol, title: title, text: text) { EmptyView() }
    }
}

extension View {
    /// Asks before this Mac leaves its group (D-83), then leaves.
    func leaveDialog(isPresented: Binding<Bool>) -> some View {
        modifier(LeaveDialog(isPresented: isPresented))
    }
}

private struct LeaveDialog: ViewModifier {
    @Binding var isPresented: Bool
    @EnvironmentObject private var model: MacModel

    func body(content: Content) -> some View {
        content.confirmationDialog(Text("Leave the group?"), isPresented: $isPresented) {
            Button(role: .destructive) { Task { await model.leave() } } label: { Text("Leave") }
        } message: {
            Text("This Mac's keys and the group's files here are deleted, and remote paste and the quick actions are turned off; the rest of the settings stay. It can then join this group or another one. The group lists it until an admin removes it.")
        }
    }
}
