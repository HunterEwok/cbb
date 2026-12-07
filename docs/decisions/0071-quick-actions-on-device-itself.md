<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-71: Quick actions turned on on device itself

- Status: partly replaced by [D-152](0152-everything-on-when-a-device-joins.md)

## Decision

Quick actions and remote paste are turned on only on the device itself, never by a command from the
network; the device may ask its user at the first request, and grants a right (a polkit rule, a
sudoers line) only then, after a prompt that lists it. Turning either off remotely always works.
Reboot and shut down are allowed by default only to admins whose key is in hardware, a choice the
device's user can change per action.
