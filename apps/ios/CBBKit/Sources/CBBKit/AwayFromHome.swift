// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

/// Sync over the internet (docs/design.md, "Sync over the internet"), as the
/// screens show it, from where the engine says it stands. A phone is no hub
/// (D-134).
public enum AwayFromHome {
    /// What the screens show.
    public enum Status: Sendable { case off, waitingForHub, atHome, connecting, connected }

    /// Where it stands: off; waiting until the group has a hub; through the
    /// hub; on the local network, where the member reaches the hub directly;
    /// or on its way to the hub.
    public static func status(_ a: Cbb_Api_V1_Away?, reached: (String) -> Bool) -> Status {
        guard let a, a.on else { return .off }
        if a.hasThrough { return .connected }
        let hub = a.hub.id.hex
        if hub.isEmpty { return .waitingForHub }
        return reached(hub) ? .atHome : .connecting
    }

    /// The error with its underlying cause, for the log and for the error's details.
    public static func reason(_ error: String, _ detail: String) -> String {
        detail.isEmpty || detail == error ? error : "\(error) (\(detail))"
    }
}
