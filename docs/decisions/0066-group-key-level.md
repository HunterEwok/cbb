<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-66: Group key level

- Status: partly replaced by [D-151](0151-best-key-store-and-no-file-key-admins.md)

## Decision

Who may be the root, an admin or a hub follows the group's key level, which the user picks: proven
hardware only (attestation, asking Apple, Google's public lists and some TPM makers, which the
guide names; the one exception to [D-47](0047-optional-offline-key-attestation.md), by the user's
choice), hardware by the device's own word (the default, so no device is disclosed to anyone
outside the group), or files too, each time after a warning.
