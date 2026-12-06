<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-95: Phone joins as member first

- Status: accepted

## Decision

A phone joins a group with one button and always as a member; the root makes it an admin later from
its device page, as it does a computer, with the admin key the phone's hellos offer once it is in
the group (made without a prompt; each signature asks). The root refuses a key the records already
name for another device or a root.

## Ruled out

Ruled out: a second button to join as an admin, which made the user decide at the wrong moment, and
asking the user to make an admin key on the phone before the root can promote it.
