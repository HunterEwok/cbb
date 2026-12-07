<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-55: Each device has one sync switch

- Status: accepted

## Decision

Each device has one switch, sync, on by default: off, its clipboard is its own, as without CBB; it
stays connected either way, its user turns it off for a while or until turned on, and any admin
turns it on or off on any member with a signed command.
