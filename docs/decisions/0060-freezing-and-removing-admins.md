<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-60: Freezing and removing admins

- Status: replaced by [D-148](0148-no-role-in-invitations.md)

## Context

Freezing stops a stolen admin at once from any admin device, while the irreversible removal stays
with the keys hardest to steal.

## Decision

Only the root and the admin phones remove an admin; any admin, a computer included, freezes another
admin computer, which then counts for nothing until the root or an admin phone unfreezes or removes
it; nobody freezes the root or an admin phone.
