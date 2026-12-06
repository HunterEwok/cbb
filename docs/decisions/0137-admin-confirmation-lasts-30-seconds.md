<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-137: Admin confirmation lasts 30 seconds

- Status: accepted
- Decided: the owner, 2026-12-02

## Decision

One confirmation of an admin action lasts 30 seconds on every device (the owner, 2026-12-02, after
the external audit): the computers' service keeps a passed prompt for 30 seconds (on Linux polkit
asks each time, and the service keeps the 30 seconds), the iPhone keeps one Face ID for 30 seconds,
Android makes the admin key with a 30-second Keystore window, HarmonyOS's key has one, and the
Aurora app keeps its admin PIN's login for 30 seconds after its last use.

## Consequences

An Android admin key made before keeps the window it was made with. Amends
[D-97](0097-system-prompt-for-admin-actions.md) and [D-94](0094-aurora-app-admin-pin.md), which
said five minutes.
