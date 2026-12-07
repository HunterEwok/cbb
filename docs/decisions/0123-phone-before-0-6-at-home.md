<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-123: Phone in pre-0.6 group syncs at home

- Status: accepted
- Decided: architecture, 2026-11-21

## Decision

A phone in a group made before 0.6 syncs at home only: the apps run no tunnel of their own for it,
no hub, no blind relay link and no invitation window of the phone as the hub, and offer their
tunnel key through no guest tunnel; an invitation from such a phone always goes through a hub of
the group (`CorePairing.Inviting`).

## Consequences

The phones' own tunnel in ffi (`cbb_tunnel*`, `ffi/src/tunnel.rs`, the example `tunnel-on-linux`)
and the kits' `RustTunnel`, `PhoneHub`, `InvitationWindow` and their `AwayFromHome`, `HubOnPhone`
and `RelayOnPhone` go with it, and with them the hub command a phone sent to move the hub to a
computer or make one a hub, and the `hubs` share; in a group of 0.6 the Live member runs sync away
from home, the hub and the relay ([D-122](0122-away-sync-in-0-6-groups.md), `AwayOn06`). Their
tests go with them, each with the test that keeps its coverage named in
`tools/repocheck/removed-tests.txt`. The 0.5 member wire the kits and ffi still carry (the tunnel
offer, the hello's tunnel key) goes with the old code's cleanup (architecture, 2026-11-21).
