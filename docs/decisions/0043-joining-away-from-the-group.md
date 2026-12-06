<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-43: Joining away from the group

- Status: accepted

## Decision

A device away from the group joins by SSH, by the user's own VPN, or by a remote invitation: a QR
code or a file, never typed, with a one-time guest WireGuard key that reaches only the pairing and
a 128-bit secret, and admitted only after the admin confirms the device. The six-digit code never
faces the open internet.
