// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import SwiftUI

/// What a device is, for its icon: the iPhone app's kinds, with SF Symbols.
enum DeviceKind: String, CaseIterable {
    case laptop, desktop, phone, tablet, tv, board, server, router, console, watch, retro, other

    var symbol: String {
        switch self {
        case .laptop: "laptopcomputer"
        case .desktop: "desktopcomputer"
        case .phone: "iphone"
        case .tablet: "ipad"
        case .tv: "tv"
        case .board: "cpu"
        case .server: "server.rack"
        case .router: "wifi.router"
        case .console: "gamecontroller"
        case .watch: "applewatch"
        case .retro: "keyboard"
        case .other: "shippingbox"
        }
    }

    var title: LocalizedStringKey {
        switch self {
        case .laptop: "Laptop"
        case .desktop: "Computer"
        case .phone: "Phone"
        case .tablet: "Tablet"
        case .tv: "TV"
        case .board: "Board"
        case .server: "Server"
        case .router: "Router"
        case .console: "Game console"
        case .watch: "Watch"
        case .retro: "Retro computer"
        case .other: "Device"
        }
    }
}

extension Device {
    /// Its kind as its hello says, or else as the group's list and its
    /// system tell: a Mac is taken for a laptop, another computer for a
    /// desktop.
    var kind: DeviceKind {
        if let form, let k = DeviceKind(rawValue: form) { return k }
        return switch (role, os) {
        case (.phone, _): .phone
        case (.watch, _): .watch
        case (_, "none"): .board
        case (.small, _): .board
        case (_, "macos"): .laptop
        case (_, "ios"), (_, "android"), (_, "aurora"), (_, "sailfish"), (_, "harmonyos"): .phone
        default: .desktop
        }
    }

    /// The name of its operating system, the same in every language.
    var system: String? {
        switch os {
        case "linux": "Linux"
        case "windows": "Windows"
        case "macos": "macOS"
        case "ios": "iOS"
        case "android": "Android"
        case "aurora": "Aurora OS"
        case "sailfish": "Sailfish OS"
        case "harmonyos": "HarmonyOS"
        case "watchos": "watchOS"
        case "wearos": "Wear OS"
        default: nil
        }
    }

    /// Its system with the version its hello gives; Linux names its
    /// distribution, which says more than "Linux".
    var systemWithVersion: String? {
        guard let system else { return osVersion }
        guard let v = osVersion else { return system }
        return os == "linux" ? v : "\(system) \(v)"
    }

    /// Its role in the group, in a word: the main device, an admin or a
    /// member (docs/apps.md, "The reference apps").
    var roleTitle: LocalizedStringKey {
        if root { return "Main device" }
        if admin { return "Admin" }
        return "Member"
    }
}

/// A device's marks in a row, the same on its tile and its card: This
/// device for the one the app runs on, its role when it is above a plain
/// member, a hub, frozen. Where the row does not fit, the marks keep only
/// their symbols, and the words go to VoiceOver and the pointer's help.
struct DeviceChips: View {
    let device: Device
    var large = false
    @Environment(\.palette) private var palette

    private struct Mark: Identifiable {
        let id: String
        let symbol: String
        let title: LocalizedStringKey
        var danger = false
    }

    private var marks: [Mark] {
        var out: [Mark] = []
        if device.isSelf { out.append(Mark(id: "self", symbol: "location.fill", title: "This device")) }
        if device.root {
            out.append(Mark(id: "root", symbol: "star.fill", title: "Main device"))
        } else if device.admin {
            out.append(Mark(id: "admin", symbol: "star", title: "Admin"))
        }
        if device.hub { out.append(Mark(id: "hub", symbol: "antenna.radiowaves.left.and.right", title: "Hub")) }
        if device.frozen { out.append(Mark(id: "frozen", symbol: "snowflake", title: "Frozen", danger: true)) }
        return out
    }

    var body: some View {
        let marks = marks
        if !marks.isEmpty {
            // They wrap to the next line when the tile is narrow, and the
            // tile grows with them.
            ChipFlow { chips(marks) }
                .accessibilityElement(children: .combine)
        }
    }

    private func chips(_ marks: [Mark]) -> some View {
        ForEach(marks) { m in
            Label { Text(m.title) } icon: { Image(systemName: m.symbol) }
                .labelStyle(.titleAndIcon)
                .font(large ? .callout.weight(.medium) : .caption.weight(.medium))
                .lineLimit(1)
                .fixedSize()
                .foregroundStyle(m.danger ? palette.danger : palette.text)
                .padding(.horizontal, 6).padding(.vertical, 2)
                .background(m.danger ? palette.danger.opacity(0.15) : palette.soft, in: Capsule())
                .help(Text(m.title))
        }
    }
}

/// Lays its chips out in rows, left to right, starting a new row when the
/// next one does not fit: a tile's marks wrap and the tile grows with
/// them, instead of running past its edge.
struct ChipFlow: Layout {
    var spacing: CGFloat = 4

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let rows = rows(subviews, width: proposal.width ?? .infinity)
        let height = rows.reduce(0) { $0 + $1.height } + spacing * CGFloat(max(rows.count - 1, 0))
        let width = rows.map(\.width).max() ?? 0
        return CGSize(width: proposal.width ?? width, height: height)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        var y = bounds.minY
        for row in rows(subviews, width: bounds.width) {
            var x = bounds.minX
            for i in row.items {
                let size = subviews[i].sizeThatFits(.unspecified)
                subviews[i].place(at: CGPoint(x: x, y: y), proposal: ProposedViewSize(size))
                x += size.width + spacing
            }
            y += row.height + spacing
        }
    }

    private struct Row {
        var items: [Int] = []
        var width: CGFloat = 0
        var height: CGFloat = 0
    }

    private func rows(_ subviews: Subviews, width: CGFloat) -> [Row] {
        var out: [Row] = []
        var row = Row()
        for i in subviews.indices {
            let size = subviews[i].sizeThatFits(.unspecified)
            let needed = row.items.isEmpty ? size.width : row.width + spacing + size.width
            if !row.items.isEmpty, needed > width {
                out.append(row)
                row = Row()
            }
            row.width = row.items.isEmpty ? size.width : row.width + spacing + size.width
            row.height = max(row.height, size.height)
            row.items.append(i)
        }
        if !row.items.isEmpty { out.append(row) }
        return out
    }
}

/// A device's icon on a soft square, bright while it is online.
struct DeviceIcon: View {
    let device: Device
    var size: CGFloat = 44
    @Environment(\.palette) private var palette

    var body: some View {
        Image(systemName: device.kind.symbol)
            .font(.system(size: size * 0.48, weight: .medium))
            .frame(width: size, height: size)
            .foregroundStyle(device.online || device.isSelf ? palette.accent : palette.textDim)
            .background(device.online || device.isSelf ? palette.soft : palette.line, in: RoundedRectangle(cornerRadius: size * 0.3, style: .continuous))
            .accessibilityHidden(true)
    }
}

/// The live dot: the accent while online, dim while not.
struct OnlineDot: View {
    let online: Bool
    @Environment(\.palette) private var palette

    var body: some View {
        Circle().fill(online ? palette.accent : palette.textDim).frame(width: 8, height: 8)
            .accessibilityHidden(true)
    }
}

/// The chosen theme and appearance on a window's views.
struct Themed: ViewModifier {
    @AppStorage(ThemeChoice.key) private var theme = Tokens.themes[0].name
    @AppStorage(Appearance.key) private var appearance = Appearance.system.rawValue
    @Environment(\.colorScheme) private var scheme

    func body(content: Content) -> some View {
        let a = Appearance(rawValue: appearance) ?? .system
        content
            .environment(\.palette, a.palette(theme, for: scheme))
            .environment(\.themeStyle, ThemeChoice.theme(theme).style)
            .tint(a.palette(theme, for: scheme).accent)
            .preferredColorScheme(a.scheme)
    }
}
