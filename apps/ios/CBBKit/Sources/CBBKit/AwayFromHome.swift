// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

/// Sync over the internet (docs/design.md, "Sync over the internet"), as the
/// screens show it, which the Live member runs (AwayOn06).
public enum AwayFromHome {
    /// What the screens show.
    public enum Status: Sendable { case off, waitingForHub, atHome, connecting, connected }
}
