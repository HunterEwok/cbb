<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-118: Computer admin key offered at pairing

- Status: accepted

## Decision

In 0.6 a computer becomes an admin only with the admin key it offered, with its proof over the
pairing session (`admin_pop`), when it paired with the root: the root keeps that key by device in
its local state (`offered.json`) and `cbb admin` later writes it into the device's record, so the
device need not be connected and no admin CA travels.

## Consequences

A device another admin admitted offered the root nothing: `cbb admin` answers that it pairs with
the root to be made an admin. No format addition in 0.6; carrying the offered key in the records is
a 0.7 item.
