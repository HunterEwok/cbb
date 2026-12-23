<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-158: Restore a group with its recovery key without joining

- Status: accepted
- Decided: the owner, 2026-12-07

## Decision

The group's recovery key takes the group over from any device, also one in no group: the device
does not join first (the owner, 2026-12-07). A device in no group finds a member of the group at
home, proves the recovery key's first half over the connection, takes the whole set, and writes
the change of root to a new root key of its own with its own device record in it
([protocol](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 6, "Restoring with the recovery key"). Every device stays; a
lost one is removed as usual. The computers (`cbb recovery` in no group) and the apps ("Restore a
group" on the start screen) do it the same way.

## Consequences

Three messages join the member connection (t 33 to 35, [format of 0.6](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/format.md), section 11.5). A
member gives the set only to a key that proves K1, and the change counts only with both halves'
signatures, as any change of root. The restore needs a device of the group on the home network;
over the internet it comes later.

## Ruled out

Joining first and then moving the group (the step the apps asked for until now); a restore that
sends the recovery key or its secret to a member.
