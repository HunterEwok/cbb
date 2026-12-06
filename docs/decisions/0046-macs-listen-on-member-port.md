<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-46: Macs listen on the member port

- Status: replaced by [D-50](0050-operating-system-apart-from-role.md)

## Decision

Macs listen on the member port and publish themselves with `r=mac`, so phones, other Macs and lite
members reach them without a Linux member; a Mac still dials the Linux and lite members, which
never dial it, so its firewall cannot cut it off from them.
