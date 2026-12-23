<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-63: mDNS publishing only on group networks

- Status: accepted

## Decision

A computer looks for the devices of its group on every network, and connects to those it finds. Only on
the networks where it met its group (by the interface's networks and its gateway's link-layer
address) does it open its port and announce itself by mDNS.

- Nobody has to press anything on a new network: a device names itself only to an end that proved that
  it is of the group ([On the bus](../bus.md#the-local-secret)), so looking gives nothing away.
- A laptop in a café has no open port and answers nobody. That it asks for devices with CBB can be
  seen there; whose they are cannot.
- The cost: two computers on a network that neither knows do not meet until somebody says
  `cbb network` on one of them.
