<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-97: System prompt for admin actions

- Status: accepted

## Decision

An admin action is confirmed by the user at the screen with the system's own prompt instead of
running `cbb` as the administrator each time: Touch ID or the password on a Mac (authorization
rights), polkit on Linux, Windows Hello on Windows, checked by the service itself; one confirmation
lasts five minutes for the group's everyday changes, what cannot be undone asks each time, and the
device's own mute needs none.

## Consequences

Amends [D-62](0062-separate-control-and-admin-sockets.md).

## Ruled out

"Always allow" was ruled out: any program of the user could then add its own device.
