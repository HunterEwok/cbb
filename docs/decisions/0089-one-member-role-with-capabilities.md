<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-89: One member role with capabilities

- Status: accepted

## Decision

The roles `full` and `lite` are one role, `member`, with capabilities in its hello, its device
record and its pairing Info: `admin` (may hold an admin key, which gives no rights by itself),
`dials` (dials other members; of two that dial, the lower device ID does, the other after 30 s) and
`hub` (may be chosen as the hub). Computers, Raspberry Pis and routers have all three, the ZX
Next's Pi `admin` and `dials`, an ESP32 none; publishing on every network is a local setting. The
phone and watch roles stay.

## Consequences

Groups whose records name `full` or `lite`, none of them in a release, are set up again.

## Ruled out

Ruled out: a third role for each new kind of device, and keeping `full` and `lite` as aliases.
