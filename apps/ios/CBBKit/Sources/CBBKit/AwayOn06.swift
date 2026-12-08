// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation

/// Sync over the internet and the group's relay on a group of 0.6 (docs/apps.md,
/// "Internet"). The Live member runs the tunnel and the link to the
/// relay in the app's process, in user space, and keeps their keys itself;
/// the app maps where the engine says they stand (away.status) onto its
/// cards. The relay is the group's setting, which the root writes;
/// every device meets the others there. A phone is no hub (D-134).
public enum AwayOn06 {
    /// Where sync over the internet stands, as Settings shows it: off;
    /// waiting until a hub offered its tunnel; through it; or on the local network,
    /// where the member reaches the hub without it.
    public static func awayStatus(_ a: Cbb_Api_V1_Away?, reached: (String) -> Bool) -> AwayFromHome.Status {
        guard let a, a.on else { return .off }
        if a.hasThrough { return .connected }
        let hub = a.hub.id.hex
        if hub.isEmpty { return .waitingForHub }
        return reached(hub) ? .atHome : .connecting
    }

    /// Where the link to the group's relay stands, with the reason it
    /// failed; off while the group has no relay or sync over the internet is off.
    public static func relayStatus(_ a: Cbb_Api_V1_Away?) -> (RelayOnPhone.Status, String?) {
        guard let a, a.on, a.hasRelay else { return (.off, nil) }
        let r = a.relay
        if r.connected { return (.connected, nil) }
        if !r.error.isEmpty { return (.failed, reason(r.error, r.detail)) }
        return (.connecting, nil)
    }

    /// The error with its underlying cause, for the log and for the error's details.
    public static func reason(_ error: String, _ detail: String) -> String {
        detail.isEmpty || detail == error ? error : "\(error) (\(detail))"
    }
}
