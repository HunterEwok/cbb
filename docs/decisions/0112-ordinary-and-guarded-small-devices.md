<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-112: Ordinary and guarded small devices

- Status: accepted

## Decision

A small device is of one of two kinds, told by one mark. An ordinary one (the default) is admitted
by any admin with `admit`, like any device, obeys the group's admins and works at once; its grant
is signed by the root or by an admin, comes with the root's record of that admin, and has no end. A
guarded one (a lock, a door) is admitted by the root alone and obeys only the devices the root
names, one or several; each command needs a one-time number from the device and a person's consent
on the sender; its grant is signed by the root alone and lasts about 35 days of the device's own
running time, after which it runs no command. The firmware or the root sets the mark, and no record
takes it off: a device that was reset is a new device. An ordinary device takes copies from the
devices it seals to, a guarded one from those it obeys.

## Consequences

This replaces the classes of commands and the rights by class of
[D-107](0107-small-device-grants.md) and [D-108](0108-signed-commands-with-rights-only.md), a grant
from the root alone in [D-102](0102-admin-admission-never-widens-rights.md), and the one signature
over all grants: every grant is signed by itself.
