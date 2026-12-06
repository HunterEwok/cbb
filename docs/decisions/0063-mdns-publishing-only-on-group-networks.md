<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-63: mDNS publishing only on group networks

- Status: accepted

## Decision

A full member publishes itself by mDNS and takes connections on the member port only on networks
where it met its group (by the interface's networks and its gateway's link-layer address);
elsewhere it only browses, so a laptop in a café is not tracked by its host label and group tag.
