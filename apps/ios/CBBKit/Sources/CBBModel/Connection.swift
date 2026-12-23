// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

/// How this device's exchange with its group stands, in the one symbol that
/// the iPhone, the Mac and the watch show (docs/apps.md, "The reference
/// apps").
public enum Connection: String, CaseIterable, Sendable {
    /// Everything is on, and nothing stops the exchange.
    case good
    /// Internet is off: only the local network.
    case local
    /// CBB is off on this device.
    case off
    /// Something stops the exchange or a part of it; the reasons say what.
    case trouble

    /// `internet` is nil while it is not known, which is no reason for
    /// another symbol.
    public init(syncOff: Bool, reasons: [WhyReason], internet: Bool?) {
        if syncOff {
            self = .off
        } else if reasons.contains(where: { $0.level != "info" && $0.code != "sync_off" }) {
            self = .trouble
        } else {
            self = internet == false ? .local : .good
        }
    }

    /// Whether the reasons have something to say about it.
    public var explained: Bool { self == .off || self == .trouble }
}
