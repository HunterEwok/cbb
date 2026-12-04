// SPDX-License-Identifier: AGPL-3.0-only

import CBBModel
import SwiftUI

/// The tiles' size, as the View menu sets it: two sizes, as Apple's Home
/// has them, chosen by the room the window gives unless the user fixed one
/// (docs/apps.md, "The reference apps").
enum TileSize: String, CaseIterable, Identifiable {
    case automatic, large, normal

    static let key = "TileSize"

    var id: String { rawValue }

    var title: LocalizedStringKey {
        switch self {
        case .automatic: "Tile size to fit"
        case .large: "Large tiles"
        case .normal: "Normal tiles"
        }
    }
}

/// How large the tiles are: a large tile has a larger icon and text. A
/// tile is never wider than maxWidth, so a few devices never fill a wide
/// window with one tile.
struct TileMetrics: Equatable {
    var large = false

    static let maxWidth: CGFloat = 320

    var minWidth: CGFloat { large ? 220 : 150 }
    /// High enough for every line a tile holds: its icon, name, system
    /// and the row of its marks, with the spacing between them.
    var height: CGFloat { large ? 180 : 158 }
    var icon: CGFloat { large ? 56 : 44 }
    var name: Font { large ? .system(.title3, design: .monospaced).weight(.semibold) : .system(.headline, design: .monospaced) }
    var detail: Font { large ? .callout : .caption }

    var columns: [GridItem] {
        [GridItem(.adaptive(minimum: minWidth, maximum: Self.maxWidth), spacing: Tokens.spacingMedium, alignment: .top)]
    }

    /// The widest the grid goes, centred in the window.
    var gridWidth: CGFloat { 6 * Self.maxWidth + 5 * Tokens.spacingMedium }

    /// The size fixed in the View menu, or else large while count tiles fit
    /// the space as large ones, normal when they do not.
    static func choose(_ size: TileSize, count: Int, in space: CGSize) -> TileMetrics {
        switch size {
        case .large: return TileMetrics(large: true)
        case .normal: return TileMetrics(large: false)
        case .automatic:
            let big = TileMetrics(large: true)
            let gap = Tokens.spacingMedium
            guard count > 0, space.width > 0, space.height > 0 else { return TileMetrics(large: false) }
            let columns = max(1, Int((min(space.width, big.gridWidth) + gap) / (big.minWidth + gap)))
            let rows = (count + columns - 1) / columns
            let needed = CGFloat(rows) * (big.height + gap) - gap
            return TileMetrics(large: needed <= space.height)
        }
    }
}

private struct TileMetricsKey: EnvironmentKey {
    static let defaultValue = TileMetrics()
}

extension EnvironmentValues {
    /// The tiles' size where they are drawn.
    var tileMetrics: TileMetrics {
        get { self[TileMetricsKey.self] }
        set { self[TileMetricsKey.self] = newValue }
    }
}

/// How long a mute lasts, or sync stays off on this device: the times
/// Slack offers to pause its notifications, and until turned back on.
enum MuteTime: CaseIterable, Identifiable {
    case hour, eight, tomorrow, ever

    var id: Self { self }

    var title: LocalizedStringKey {
        switch self {
        case .hour: "For an hour"
        case .eight: "For 8 hours"
        case .tomorrow: "Until tomorrow"
        case .ever: "Until I turn it back on"
        }
    }

    /// Milliseconds from now, 0 for until turned back on; until tomorrow
    /// lasts to 8 in the morning.
    func ms(from now: Date = Date(), calendar: Calendar = .current) -> Int64 {
        switch self {
        case .hour: return 3_600_000
        case .eight: return 28_800_000
        case .ever: return 0
        case .tomorrow:
            let start = calendar.startOfDay(for: now)
            let next = calendar.date(byAdding: DateComponents(day: 1, hour: 8), to: start) ?? now.addingTimeInterval(86_400)
            return max(60_000, Int64(next.timeIntervalSince(now) * 1000))
        }
    }

    /// Until when a mute or a pause lasts, in a few words: the time today,
    /// the day and the time later; nil for until turned back on.
    static func until(_ date: Date?, now: Date = Date(), calendar: Calendar = .current) -> String? {
        guard let date else { return nil }
        return calendar.isDate(date, inSameDayAs: now)
            ? date.formatted(date: .omitted, time: .shortened)
            : date.formatted(.dateTime.weekday(.abbreviated).hour().minute())
    }
}
