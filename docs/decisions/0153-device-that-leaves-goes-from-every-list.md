<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-153: Device that leaves goes from every list

- Status: accepted
- Decided: the owner, 2026-12-06

## Decision

A device that leaves by itself goes from every list (the owner, 2026-12-06): before it deletes its
keys, a device other than the root's signs a word with its member key, "I left this group", sends it
to the devices connected then and waits up to 10 seconds for them to take it; each member keeps the
word, passes it on to the devices away when they connect, and leaves the device out of the group's
state as if it were removed, and the apps say once "X left the group". The word is no record: the
rule that only the root and admins sign about the group
([D-83](0083-device-leaves-group-by-itself.md)) gets this one exception, a member key that signs
only its own departure, which removes nothing but itself and so needs no rights. The root's device
never says it (it leaves alone or closes the group,
[D-163](0163-main-device-closes-the-group.md)), and a device that leaves with no peer
connected stays listed until an admin removes it.

## Consequences

Partly replaces [D-83](0083-device-leaves-group-by-itself.md), whose part
about the root [D-163](0163-main-device-closes-the-group.md) replaces.

## Ruled out

Ruled out: a dim tile for a device that left, which keeps showing a device that will never come
back, and a removal record signed by the member key, which would put member-signed records into the
rooms and the evaluation.
