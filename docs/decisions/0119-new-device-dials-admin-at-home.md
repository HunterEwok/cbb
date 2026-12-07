<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-119: New device dials admin at home

- Status: accepted
- Decided: owner, 11-20

## Decision

At home a new device always dials the admin: the admin shows its window's QR code or announces the
window by mDNS (`p=1` with `f`, its key's hash), and the new device dials it.

## Consequences

A device that listens and waits for the group to dial it is gone everywhere in 0.6, so
`cbb pair -qr` (the control operation `pair` with a code, addresses or a fingerprint) answers an
explicit error that points to `cbb pair`, the window (owner, 11-20).
