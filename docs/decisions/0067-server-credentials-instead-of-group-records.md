<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-67: Server credentials instead of group records

- Status: accepted

## Decision

A forwarder and a relay see credentials made for them, not the group's records: the hubs' and the
members' key hashes with a version and an expiry, signed by the root or a listed admin, so no
device ID, name, system or date leaves the group.
