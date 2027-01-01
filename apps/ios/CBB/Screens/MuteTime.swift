// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation
import SwiftUI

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

    /// The same, from the engine's Unix milliseconds, 0 for until turned back
    /// on.
    static func until(ms: UInt64) -> String? {
        ms == 0 ? nil : until(Date(timeIntervalSince1970: Double(ms) / 1000))
    }
}
