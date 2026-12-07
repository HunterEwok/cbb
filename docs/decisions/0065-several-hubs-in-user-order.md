<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-65: Several hubs in user order

- Status: partly replaced by [D-96](0096-computers-before-phones-as-hubs.md)

## Decision

A group may have several hubs in an order the user sets; clients keep every hub's offer and use the
first that answers, the hubs share the clients' keys, and a lower hub yields to a higher one, so
there is one star at a time. Every capable device with sync away from home on is a hub, in a table
signed by the root or an admin that all devices share: the user's main hubs first, then devices
with keys in hardware, then devices with keys in files where the key level allows them
([D-66](0066-group-key-level.md)); the first one online serves.
