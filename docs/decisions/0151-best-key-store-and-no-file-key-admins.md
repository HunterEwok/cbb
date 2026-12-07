<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-151: Best key store and no file-key admins

- Status: accepted
- Decided: the owner, 2026-12-06

## Decision

The key store is not a choice, and a key in a file never makes an admin (the owner, 2026-12-06):
every device keeps its keys in the best store it has, so the group no longer picks a level for its
admins' keys; a device whose keys are in a file (store `file`, or `rootless` by
[D-79](0079-rootless-linux-install.md)) is never made an admin, whatever its user says, and can
still be a hub, which forwards only what is sealed ([D-84](0084-end-to-end-sealed-copies.md)). One
group setting remains, **Require attestation** (`key_level` proven; off is hardware): the root and
the admins must then be proven by attestation. `cbb admin -allow-file-key`, `cbb keys files`,
`AdminsMake.allow_file_key`, `GroupKeyLevelResult.below` and founding a group at the level `files`
are gone; a record that says `files` reads as hardware.

## Consequences

Partly replaces [D-66](0066-group-key-level.md) (the level `files` goes) and
[D-148](0148-no-role-in-invitations.md) (no file-key admins).

## Ruled out

Ruled out: an opt-in for file-key admins, which let one copied file remove every other admin.
