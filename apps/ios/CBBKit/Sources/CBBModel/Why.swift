// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import Foundation

/// One reason why this device does not sync, as the engine gives it
/// (devices.why, docs/api.md; `cbb_core::why`, docs/apps.md "Why it does not
/// sync"): a stable code the app says in its own words, a level and the
/// parameters. The phone and the Mac app share it.
public struct WhyReason: Codable, Equatable, Hashable, Sendable {
    public var code: String
    /// stop (nothing syncs here), warn (some copies or devices do not) or
    /// info.
    public var level: String
    /// When sync turns on again, a mute ends or the certificate ends, in
    /// Unix milliseconds; nil when the reason has no time.
    public var untilMS: Int64?
    /// A device's name: the main device.
    public var device: String?
    /// The devices the reason is about, by name.
    public var devices: [String]?
    /// A version, or a count as text.
    public var value: String?
    /// The member's own words for what went wrong, for the error details.
    public var detail: String?

    public init(code: String, level: String, untilMS: Int64? = nil, device: String? = nil, devices: [String]? = nil,
                value: String? = nil, detail: String? = nil) {
        (self.code, self.level, self.untilMS, self.device, self.devices, self.value, self.detail) =
            (code, level, untilMS, device, devices, value, detail)
    }

    /// The engine's reason; an empty field is none.
    public init(_ w: Cbb_Api_V1_Why) {
        let level = switch w.level {
        case .stop: "stop"
        case .warn: "warn"
        default: "info"
        }
        self.init(code: w.code, level: level, untilMS: w.untilMs == 0 ? nil : Int64(clamping: w.untilMs),
                  device: w.hasDevice && !w.device.name.isEmpty ? w.device.name : nil,
                  devices: w.devices.isEmpty ? nil : w.devices.map(\.name),
                  value: w.value.isEmpty ? nil : w.value, detail: w.detail.isEmpty ? nil : w.detail)
    }

    /// When the reason's time is, nil without one.
    public var until: Date? { untilMS.flatMap { $0 > 0 ? Date(timeIntervalSince1970: Double($0) / 1000) : nil } }
}
