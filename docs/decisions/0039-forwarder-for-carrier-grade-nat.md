<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-39: Forwarder for carrier-grade NAT

- Status: partly replaced by [D-75](0075-servers-hold-almost-nothing.md)

## Decision

Homes behind carrier-grade NAT use a forwarder run by the project that holds no keys and routes
each packet to its own group's hub only (by WireGuard's `mac1`, so nothing on the wire tells groups
apart; if that fails, by a port the group computes from its secret and the hour, never by a fixed
port or a request naming the group), with limits per group. On disk it keeps only each group's
roots, removals and freezes (so a removed device cannot register as its hub again), never a
device's name. The hub registers with its member certificate; changing the hub's WireGuard key on a
schedule and cover traffic are options, off by default.

## Consequences

The part on disk is replaced by [D-75](0075-servers-hold-almost-nothing.md): the hubs register with
a credential ([D-67](0067-server-credentials-instead-of-group-records.md)).
