<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-157: One app state from the scenario

- Status: accepted
- Decided: the owner, 2026-12-07

## Decision

Every app draws one snapshot of the app's state that the engine keeps, with a revision that grows
only when the snapshot changes, and computes nothing of its own: no polling, no waiting for things
to settle, no guesses (the owner, 2026-12-07). The state follows the
[app scenario](../scenario.md), which the owner checked: each field serves its rows, and what the
scenario lacks the API lacks. The Apple apps are its first implementation; another platform fits
into it, and extends it only by a request that names the scenario's row and the reason, written in
[parity](../parity.md).

The rules of settling are the engine's, one set for all: a device shows offline after 5 seconds
without a way to it (the owner, 2026-12-07), a hub that stops by itself after 2 seconds, a change of
the internet connection after a second; a change of the main device starts a new epoch, and every
client draws the whole state anew. An action that waits for another device is an intent in the
state; cancelling it sends the reverse once the device did it, and nothing when it did not, with no
change to the protocol between devices (the owner, 2026-12-07).

## Consequences

The engines tell the keeper of the state when something changed (the mesh's change hook, the
member's `live` event). The old reads stay until the last app has moved to the state.

## Ruled out

Ruled out: differences between snapshots (a group of 256 devices makes a small snapshot); a cancel
in the protocol; each app keeping its own waiting flags.
