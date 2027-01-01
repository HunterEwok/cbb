// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import SwiftUI

/// How the window shows the devices; the View menu switches
/// (Command-1 to 3, as Finder's views).
enum DeviceLayout: String, CaseIterable, Identifiable {
    case tiles, list, orbit

    static let key = "deviceLayout"

    var id: String { rawValue }

    var shortcut: KeyEquivalent {
        switch self {
        case .tiles: "1"
        case .list: "2"
        case .orbit: "3"
        }
    }

    var symbol: String {
        switch self {
        case .tiles: "square.grid.2x2"
        case .list: "list.bullet"
        case .orbit: "circle.circle"
        }
    }

    var title: LocalizedStringKey {
        switch self {
        case .tiles: "as Tiles"
        case .list: "as List"
        case .orbit: "as Orbit"
        }
    }
}

/// The one window: the group's devices as tiles, a list or orbits around
/// this Mac, a device's card beside them, and over them where the group
/// stands with the two switches, Internet and CBB (docs/apps.md, "The
/// reference apps"). While it is open the app is an ordinary one, in
/// the Dock, Command-Tab and Stage Manager; closed, it is the menu bar's
/// only.
struct MainView: View {
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette
    @AppStorage(DeviceLayout.key) private var layout = DeviceLayout.tiles.rawValue
    @AppStorage(TileSize.key) private var tileSize = TileSize.automatic.rawValue
    /// The room the devices have, for the tiles' size.
    @State private var space = CGSize.zero
    /// The window's height, which the settings sheet never outgrows.
    @State private var windowHeight: CGFloat = 0
    @FocusState private var findFocused: Bool
    @State private var removingSelected = false
    /// The device the person chose last; its details stand beside the
    /// devices for as long as it is in the group.
    @State private var chosen: String?
    /// The device whose details show: the one chosen, else this Mac, so
    /// one is always chosen (docs/apps.md, "The reference apps").
    private var selected: String? {
        if let id = chosen, model.devices.contains(where: { $0.id == id }) { return id }
        return model.this?.id
    }
    @State private var recovering = false
    @State private var joiningByInvite = false
    @StateObject private var arrange = ArrangeState()
    @State private var query = ""
    @State private var filter: DeviceFilter?

    /// With more devices than fit the window, it offers a search and filters;
    /// Edit, Find (Command-F) offers the search with fewer too.
    @State private var findShown = false
    private var many: Bool { model.others.count > 12 || findShown }
    private var searching: Bool { many && (!query.isEmpty || filter != nil) }

    var body: some View {
        HStack(spacing: 0) {
            VStack(spacing: Tokens.spacingMedium) {
                if let problem = model.problem {
                    Notice(symbol: "exclamationmark.triangle", title: "The service does not answer", text: Text(verbatim: problem))
                } else if model.status == nil {
                    ProgressView().frame(maxWidth: .infinity, maxHeight: .infinity)
                } else if !model.inGroup {
                    StartView(recovering: $recovering, joining: $model.joiningShown, joiningByInvite: $joiningByInvite)
                } else {
                    header
                    UpdateCard()
                    GroupAlerts()
                    ClosedCard()
                    GroupNotices()
                    LostPhoneCard()
                    VStack(spacing: Tokens.spacingMedium) { devices }
                        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
                        .onGeometryChange(for: CGSize.self) { $0.size } action: { space = $0 }
                        .environment(\.tileMetrics, metrics)
                    if let message = model.message {
                        Text(verbatim: message).font(.callout).foregroundStyle(palette.textDim).textSelection(.enabled)
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                    // Small at the bottom: how the exchange stands and what
                    // the tiles' symbols mean.
                    HStack(spacing: Tokens.spacingMedium) {
                        ConnectionButton()
                        DeviceLegend(devices: model.devices)
                        Spacer(minLength: 0)
                    }
                }
            }
            .padding(Tokens.spacingLarge)
            .frame(minWidth: 460, maxWidth: .infinity, maxHeight: .infinity)
            if model.inGroup, let id = selected {
                DeviceDetail(id: id)
                    .frame(width: 360)
            }
        }
        .background(AppBackground())
        // While a change of the whole window runs, such as leaving, the
        // old screen goes at once: the step and a spinner cover it.
        .overlay {
            if let cover = model.covering {
                VStack(spacing: Tokens.spacingMedium) {
                    ProgressView()
                    Text(verbatim: cover).font(.title3.weight(.semibold)).foregroundStyle(palette.text)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .background(AppBackground())
                .accessibilityElement(children: .combine)
            }
        }
        .onGeometryChange(for: CGFloat.self) { $0.size.height } action: { windowHeight = $0 }
        .toolbar {
            if model.inGroup {
                ToolbarItem {
                    Button {
                        model.highlightAdd = false
                        model.addingShown = true
                    } label: {
                        Label { Text("Add a device") } icon: {
                            // Once, right after the group was made (CR6).
                            Image(systemName: "plus").symbolEffect(.pulse, options: .repeating, isActive: model.highlightAdd)
                        }
                    }
                    .help(Text("Add a device (Command-N)"))
                }
            }
            ToolbarItem {
                Button { model.settingsShown = true } label: { Label("Settings", systemImage: "gearshape") }
            }
        }
        // Delete (Command-Delete in Finder's way) removes the selected
        // device, after the same question as its card's Remove.
        .onDeleteCommand {
            if let id = selected, model.devices.first(where: { $0.id == id })?.may("remove") == true { removingSelected = true }
        }
        .confirmationDialog(Text("Remove \(model.devices.first { $0.id == selected }?.name ?? "")?"), isPresented: $removingSelected) {
            Button(role: .destructive) { if let id = selected { Task { await model.remove(id) } } } label: { Text("Remove") }
        } message: {
            Text("It will no longer sync with your devices. To add it again, pair it again.")
        }
        .onChange(of: model.findAsked) { _, asked in
            guard asked else { return }
            model.findAsked = false
            findShown = true
            findFocused = true
        }
        .onAppear {
            NSApp.setActivationPolicy(.regular)
            NSApp.activate(ignoringOtherApps: true)
        }
        .onDisappear {
            // The UI tests keep the Dock icon (-WindowAtLaunch YES).
            if !UserDefaults.standard.bool(forKey: "WindowAtLaunch") { NSApp.setActivationPolicy(.accessory) }
        }
        .sheet(isPresented: $model.addingShown) { JoiningSheet(adds: true).modifier(Themed()) }
        .sheet(isPresented: Binding(get: { model.inviting }, set: { if !$0 { model.cancelInvite() } })) { InviteSheet().modifier(Themed()) }
        .sheet(isPresented: $recovering) { MoveSheet(screens: model.screens).modifier(Themed()) }
        .sheet(isPresented: $model.joiningShown) { JoiningSheet(adds: false).modifier(Themed()) }
        .sheet(isPresented: $joiningByInvite) { JoinInviteSheet().modifier(Themed()) }
        .sheet(isPresented: $model.settingsShown) { SettingsView(maxHeight: windowHeight).environmentObject(model).modifier(Themed()) }
        // The recovery sheet goes only with the user's word that it is kept.
        .sheet(item: Binding(get: { model.newSheet }, set: { _ in })) { NewGroupSheet(sheet: $0) { await model.sheetKept($0) }.modifier(Themed()) }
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
    /// switches in the window's body, as Apple's guidelines put switches.
    private var header: some View {
        let online = model.devices.filter(\.online).count
        return HStack(alignment: .center, spacing: Tokens.spacingLarge) {
            VStack(alignment: .leading, spacing: 2) {
                Text("\(online) of \(model.devices.count) online").font(.title2.weight(.semibold))
                Text(verbatim: model.status?.group ?? "").font(.system(.caption, design: .monospaced)).foregroundStyle(palette.textDim)
                    .lineLimit(1).truncationMode(.middle)
            }
            Spacer(minLength: Tokens.spacingMedium)
            SyncSwitches()
        }
    }

    @ViewBuilder private var devices: some View {
        let others = model.others
        let shown = DeviceLayout(rawValue: layout) ?? .tiles
        if others.isEmpty {
            Notice(symbol: "plus.circle", title: "No other devices yet", text: Text("Add one with the + button."))
        } else if let id = arrange.opened {
            CollectionPage(id: id, layout: shown == .list ? .list : .tiles, selected: selected) { chosen = $0 }
        } else if !searching && (shown != .orbit || arrange.on) {
            if many { DeviceSearchBar(query: $query, filter: $filter, focused: $findFocused) }
            ArrangedDevices(layout: shown == .list ? .list : .tiles, selected: selected) { chosen = $0 }
        } else if searching && found.isEmpty {
            DeviceSearchBar(query: $query, filter: $filter, focused: $findFocused)
            Text("No devices match.").foregroundStyle(palette.textDim).frame(maxWidth: .infinity, maxHeight: .infinity)
        } else {
            if many { DeviceSearchBar(query: $query, filter: $filter, focused: $findFocused) }
            // A search shows the devices it finds, flat; the orbit keeps the
            // group's order around this Mac in the middle.
            let list = searching ? found : shown == .orbit ? others : model.devices
            switch searching && shown == .orbit ? DeviceLayout.tiles : shown {
            case .tiles:
                ScrollView {
                    LazyVGrid(columns: metrics.columns, spacing: Tokens.spacingMedium) {
                        ForEach(list) { d in
                            Button { chosen = d.id } label: { DeviceTile(device: d, selected: d.id == selected) }
                                .buttonStyle(.plain)
                        }
                    }
                    .frame(maxWidth: metrics.gridWidth)
                    .frame(maxWidth: .infinity)
                }
            case .list:
                ScrollView {
                    VStack(spacing: 0) {
                        ForEach(Array(list.enumerated()), id: \.element.id) { i, d in
                            if i > 0 { Divider().overlay(palette.line) }
                            Button { chosen = d.id } label: { DeviceRow(device: d, selected: d.id == selected) }
                                .buttonStyle(.plain)
                        }
                    }
                    .glassTile(.card)
                }
            case .orbit:
                OrbitView(devices: list, me: model.this, selected: selected) { chosen = $0 }
            }
        }
    }

    /// The tiles' size: as the View menu fixed it, or by the room the
    /// window gives for every tile.
    private var metrics: TileMetrics {
        TileMetrics.choose(TileSize(rawValue: tileSize) ?? .automatic, count: max(model.arranged.count, 1), in: space)
    }

    /// The devices the search and the filter leave.
    private var found: [Device] {
        model.devices.filter { d in
            (query.isEmpty || d.name.localizedCaseInsensitiveContains(query) || (d.system?.localizedCaseInsensitiveContains(query) ?? false))
                && (filter != .online || d.online)
        }
    }
}

/// A tile: the icon, bright while the device is online, the name, the
/// system or the mute, and at the end of that line the device's marks as
/// symbols (This device, its role), which the legend names. Every
/// tile is as high as the others, its content at the top (docs/apps.md, "The
/// reference apps").
struct DeviceTile: View {
    let device: Device
    let selected: Bool
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette
    @Environment(\.themeStyle) private var style
    @Environment(\.tileMetrics) private var metrics

    var body: some View {
        let muted = model.shownMuted(device)
        VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
            DeviceIcon(device: device, size: metrics.icon)
            Text(verbatim: device.name).font(metrics.name).lineLimit(1)
            HStack(alignment: .firstTextBaseline, spacing: Tokens.spacingSmall) {
                Group {
                    if device.isSelf && muted {
                        Text(verbatim: SyncSwitches.syncOffTitle(until: model.syncOffUntil)).foregroundStyle(palette.danger)
                    } else if muted || device.muted {
                        Label("muted", systemImage: "speaker.slash").foregroundStyle(palette.danger)
                    } else {
                        Text(verbatim: device.system ?? "").foregroundStyle(palette.textDim)
                    }
                }
                .font(metrics.detail)
                .lineLimit(1)
                .frame(maxWidth: .infinity, alignment: .leading)
                DeviceChips(device: device, words: false)
            }
        }
        .padding(Tokens.spacingMedium)
        // Every tile as high as the others: each has the same rows.
        .frame(maxWidth: .infinity, minHeight: metrics.height, maxHeight: .infinity, alignment: .topLeading)
        .fixedSize(horizontal: false, vertical: true)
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
        .accessibilityValue(device.online ? Text("online") : Text("offline"))
        .overlay(alignment: .topTrailing) {
            if model.mayMute(device) { MuteCorner(device: device) }
        }
    }
}

/// The small button in a tile's corner (docs/apps.md, "Muting from the
/// tile"): on another device's tile it mutes that one for the group or
/// unmutes it; this Mac's own tile has none (HM12 is gone). A click holds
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
                ForEach(MuteTime.allCases) { t in
                    Button { set(true, forMS: t.ms()) } label: { Text(t.title) }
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
                ForEach(MuteTime.allCases) { t in
                    Button { set(true, forMS: t.ms()) } label: { Text(t.title) }
                }
            }
        }
    }

    private func label(_ muted: Bool) -> Text {
        muted ? Text("Unmute") : Text("Mute")
    }

    private func set(_ on: Bool, forMS: Int64) {
        Task {
            if on {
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
            DeviceChips(device: device, words: false)
        }
        .padding(.horizontal, Tokens.spacingMedium)
        .frame(minHeight: 44)
        .background(selected ? palette.soft : .clear)
        .contentShape(Rectangle())
        .accessibilityElement(children: .combine)
        .accessibilityValue(device.online ? Text("online") : Text("offline"))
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
    /// Asks before this Mac leaves its group, then leaves.
    func leaveDialog(isPresented: Binding<Bool>) -> some View {
        modifier(LeaveDialog(isPresented: isPresented))
    }
}

private struct LeaveDialog: ViewModifier {
    @Binding var isPresented: Bool
    @EnvironmentObject private var model: MacModel

    /// The other devices for which the group ends: the main device closes it
    /// instead of leaving, and names them from its list, or the service named
    /// them when it refused to leave. One dialog asks in every case, also when
    /// the key for closing is gone (model.keysGone): a second dialog opened from the first never shows.
    private var others: [String] {
        if !model.closesFor.isEmpty { return model.closesFor }
        return model.closes ? model.others.map(\.name) : []
    }

    func body(content: Content) -> some View {
        let names = others
        let closes = !names.isEmpty
        let behind = model.keysGone
        let title = behind ? Text("Leave the group without closing it?") : closes ? Text("Close the group?") : Text("Leave the group?")
        return content.confirmationDialog(title, isPresented: shown) {
            Button(role: .destructive) {
                Task { await model.leave(behind ? .withoutClosing : closes ? .close : .leave) }
            } label: { behind ? Text("Leave without closing") : closes ? Text("Close the group") : Text("Leave") }
        } message: {
            if behind {
                Text(verbatim: leavesBehind(names))
            } else if closes {
                Text("This is the group's main device, so the group ends for every device: \(names.formatted(.list(type: .and))). Devices that are on erase it now, those that are off when they next reach this device. Nothing undoes this. This device stays in the closed group until you leave it.")
            } else if model.groupClosed {
                Text("The group is closed. Devices that were off learn it only from this device: once it leaves, they do not. The keys and the group's data on this device are deleted; the settings stay.")
            } else {
                Text("This device's keys and the group's files here are deleted, and remote paste and the quick actions are turned off; the rest of the settings stay. It can then join this group or another one. The group lists it until an admin removes it.")
            }
        }
    }

    private var shown: Binding<Bool> {
        Binding(get: { isPresented || !model.closesFor.isEmpty || model.keysGone },
                set: { if !$0 { isPresented = false; model.closesFor = []; model.keysGone = false } })
    }

    /// What leaving without closing means. The recovery key comes first,
    /// unless the group says that nobody kept one.
    private func leavesBehind(_ names: [String]) -> String {
        var parts = [String(localized: "The key that closes the group is gone from this device for good, so the group cannot be closed.")]
        if model.status?.notices.contains(where: { $0.kind == "recovery_not_saved" }) != true {
            parts.append(String(localized: "If you have the group's recovery key, use it first: with it, another device of the group becomes the main one, and the group goes on."))
        }
        parts.append(String(localized: "If this device leaves now, the others do not hear of it. They keep the group, without a main device, until you leave it on each of them: \(names.formatted(.list(type: .and)))."))
        return parts.joined(separator: "\n\n")
    }
}

/// The button that leaves the group, or on the main device of a group with
/// other devices closes it, and its question.
struct LeaveButton: View {
    @EnvironmentObject private var model: MacModel
    @State private var asking = false

    var body: some View {
        Button(role: .destructive) { asking = true } label: { model.closes ? Text("Close the group") : Text("Leave the group") }
            .disabled(model.busy)
            .leaveDialog(isPresented: $asking)
    }
}

/// The group is closed and this Mac still in it: what that means, and the
/// button to leave (LV3).
private struct ClosedCard: View {
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette

    var body: some View {
        if model.groupClosed {
            VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
                Text("The group was closed.").font(.headline).foregroundStyle(palette.text)
                Text("Devices that were off learn it from this device. When they have all been on, leave the group here.")
                    .foregroundStyle(palette.textDim)
                    .fixedSize(horizontal: false, vertical: true)
                LeaveButton()
            }
            .padding(Tokens.spacingMedium)
            .frame(maxWidth: .infinity, alignment: .leading)
            .glassCard()
        }
    }
}

/// How this Mac's exchange stands, always at the bottom of the window. While
/// CBB is off or something is wrong, hovering shows the first reason and a
/// click opens them all (docs/apps.md, "Why it does not sync").
struct ConnectionButton: View {
    @EnvironmentObject private var model: MacModel
    @State private var shown = false

    var body: some View {
        let mark = ConnectionMark(state: model.connection)
        if mark.state.explained {
            let first = model.status?.why.first { $0.level != "info" }
            Button { shown = true } label: { mark }
                .buttonStyle(.plain)
                .help(first.map { WhyList.title($0) } ?? mark.title)
                .accessibilityLabel(mark.title)
                .accessibilityHint(Text("Why it does not sync"))
                .accessibilityIdentifier("why")
                .sheet(isPresented: $shown) { WhySheet().environmentObject(model).modifier(Themed()) }
        } else {
            mark.help(mark.title).accessibilityIdentifier("connection")
        }
    }
}

/// The person at the main device is told, once, how not to lose the group
/// with this Mac, with the guide (NT7): a card they close for good.
struct LostPhoneCard: View {
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette
    @AppStorage("LostPhoneCardClosed") private var closed = false

    var body: some View {
        if model.isRoot, !closed {
            HStack(alignment: .top, spacing: Tokens.spacingSmall) {
                VStack(alignment: .leading, spacing: 4) {
                    Text("Lost a phone?").font(.headline)
                    Text("Keep the recovery key apart from this device: if the device is lost, only that key moves the group to another one.")
                        .foregroundStyle(palette.textDim)
                        .fixedSize(horizontal: false, vertical: true)
                    Link(destination: Self.guide) { Text("If a device is lost or stolen") }
                }
                Spacer()
                Button { closed = true } label: { Image(systemName: "xmark").clickTarget() }
                    .buttonStyle(.plain)
                    .foregroundStyle(palette.textDim)
                    .help(Text("Close"))
                    .accessibilityLabel(Text("Close"))
            }
            .padding(Tokens.spacingMedium)
            .frame(maxWidth: .infinity, alignment: .leading)
            .glassCard()
        }
    }

    /// The guide on cbb.tools, in the app's language, or in English where
    /// the site has none.
    static var guide: URL {
        let site = ["en", "ar", "es", "he", "hi", "ru", "sw", "zh"]
        let app = String((Bundle.main.preferredLocalizations.first ?? "en").prefix(2))
        return URL(string: "https://cbb.tools/\(site.contains(app) ? app : "en")/docs/guide/lost-device.html")!
    }
}
