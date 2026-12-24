<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-138: Root leaves after removing other devices

- Status: replaced by [D-163](0163-main-device-closes-the-group.md)
- Decided: the owner, 2026-12-04

## Decision

The group's root may leave while other devices remain, after a confirmation that names them (the
owner, 2026-12-04): it signs a removal of every other device, hands those removals to the devices
connected at that moment, which drop the group and show that they were removed, waits up to 10
seconds for them, then leaves; a device that was off keeps the group until it leaves, and may take
it with the recovery sheet.

## Consequences

`cbb leave -force`, the apps' second confirmation and `group.leave` with `remove_all` do it the
same way, from one rule in `member/src/leave.rs`.

## Ruled out

Ruled out: keeping the root in a group it cannot leave until each device is removed by hand, and
leaving without the removals, which left the other devices in a group whose root was gone.
