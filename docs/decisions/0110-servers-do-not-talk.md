<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-110: Servers do not talk to each other

- Status: accepted

## Decision

Servers do not talk to each other. A group keeps a list of forwarders and relays, the project's and
others', and each device goes to them itself; the group has a different pseudonym at each.
