<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-108: Signed commands with rights only

- Status: partly replaced by [D-112](0112-ordinary-and-guarded-small-devices.md)

## Decision

Running anything on a device, and controlling it, goes through signed commands with rights only,
never through a copy. A device names the class of each of its commands, and a dangerous one needs a
one-time number from the device and a person's consent on the sender.
