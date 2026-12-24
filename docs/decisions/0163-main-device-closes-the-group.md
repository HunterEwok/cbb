<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-163: Main device closes the group and stays in it

- Status: accepted
- Decided: the owner, 2026-12-23

## Decision

The main device of a group with other devices does not leave it: it closes the group, after a question
that names them. What follows is the bus's own way: the main device stays in the closed group, also
after a restart, and tells each device that comes; a device that hears it erases the group. The person
leaves the closed group on the main device when they want, after a question that says what it means for
the devices that were off. Alone in its group the main device leaves at once.

## Consequences

Replaces [D-138](0138-root-leaves-removing-other-devices.md) and the part of
[D-83](0083-device-leaves-group-by-itself.md) about the group's root. How it works:
[Closing the group](../bus-group.md#closing-the-group).

- The bus does not say which devices know of the closure, so no screen and no command says it.
- CBB does not erase the closed group on the main device by itself.

## Ruled out

- Waiting a few seconds for the connected devices and leaving then: a device that was off would keep a
  group that nobody can change.
- A list of the devices that do not know yet: it would be a guess, or a protocol of our own beside the
  bus.
