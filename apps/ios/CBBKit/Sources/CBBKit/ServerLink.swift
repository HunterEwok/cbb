// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

/// How this device stands with the server of its group (docs/design.md, "Sync
/// over the internet"), as the screens show it.
public enum ServerLink {
    /// What the screens show.
    public enum Status: Sendable { case off, connecting, connected }

    /// Where it stands: off, on its way to the server, or connected to it. The
    /// server says nothing of the local network: a connected device syncs
    /// there directly with those that are on it.
    public static func status(_ a: Cbb_Api_V1_Away?) -> Status {
        guard let a, a.on else { return .off }
        return a.server.connected ? .connected : .connecting
    }

    /// The error with its underlying cause, for the log and for the error's details.
    public static func reason(_ error: String, _ detail: String) -> String {
        detail.isEmpty || detail == error ? error : "\(error) (\(detail))"
    }
}
