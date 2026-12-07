<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-83: Device leaves its group by itself

- Status: partly replaced by [D-153](0153-device-that-leaves-goes-from-every-list.md)

## Decision

A device leaves its group by itself: `cbb leave` on a computer and on the lite member, "Leave the
group" in the apps. It deletes the device's keys and the group's files there (the records, the
tunnel's keys, the known networks, the cache of images and files, the logs that name the group's
devices), keeps the program and its own settings, and turns remote paste and the quick actions off,
since they were allowed to the old group's admins; the device then joins this group or another one,
with new keys. The group's root leaves only when no other device is left, after handing the group
over (`cbb handover`) otherwise. A device that learns it was removed, or whose group file is
damaged, offers to leave.

## Consequences

The group lists the device until an admin removes it: a member cannot sign its own removal.

## Ruled out

Ruled out: uninstalling with `--purge` and installing again, which was the only way before.
