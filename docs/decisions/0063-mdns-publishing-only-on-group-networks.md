<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-63: mDNS publishing only on group networks

- Status: accepted

## Decision

A computer publishes itself by mDNS, looks for the others and takes connections only on networks
where it met its group (by the interface's networks and its gateway's link-layer address).
Elsewhere it is silent: the device that connects says its public key first, so whoever publishes a
place of its own in a café would know the laptop again anywhere.
