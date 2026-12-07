<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-102: Admin admission never widens rights

- Status: partly replaced by [D-112](0112-ordinary-and-guarded-small-devices.md)

## Decision

An admin with `admit` signs a device's records without ever widening its rights: the device it
admits reads and sends copies, and gets secrets only when the admin's own device has them.
Commands, the hub's role and a small device's grant come from the root alone. There is no new kind
of admin.
