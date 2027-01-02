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
    /// Its icon, name and system with the spacing between them.
    var height: CGFloat { large ? 138 : 122 }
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
