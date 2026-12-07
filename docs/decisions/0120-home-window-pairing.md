<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-120: Home window pairing

- Status: accepted
- Decided: owner, 11-20

## Decision

At home a device joins by a home window (owner, 11-20): an invitation that lives only at the member
that opened it, with a random 16-byte ID and six random digits, its secret SHA-256 of
`cbb pair home code v1`, a zero byte and the digits. The member shows the digits and a QR code with
the ID and the digits; its mDNS announcement carries the ID, never the digits. The digits are
CPace's password: the joiner's `Ta` approves the Welcome and the member's `Tb` lets the joiner take
it, so no person compares codes and no pairing runs without a secret. Three failures close the
window, each attempt counting from its start until its Welcome, and one success closes it too. A
guarded leaf is bound to a new root only through such a window's session
(`join::invitation::Proven`).

## Consequences

The short code's commitment and nonces (message 64 field 4, 65 field 4, 66 field 3) are retired,
never given again, and refused.
