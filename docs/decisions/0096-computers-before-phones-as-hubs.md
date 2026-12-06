<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-96: Computers before phones as hubs

- Status: accepted

## Decision

Of a group's hubs outside the user's table, the computers that are the root or admins come first,
then the phones, then the devices that only pass copies on: a computer stays on and keeps one place
for every client, while a phone is a hub only while its app is open and leaves the network when it
sleeps, so the clients and the other hubs reached a phone that was often gone (the protocol's
"Several hubs").

## Ruled out

Ruled out: phones first, the order since [D-65](0065-several-hubs-in-user-order.md).
