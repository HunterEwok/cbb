<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-61: Service reaches only group servers

- Status: accepted

## Decision

With sync away from home on, a computer's service reaches beyond the home network only its group's
own servers (hub, forwarder, relay, from the group's settings: the relays from field 15 of the
root's `settings`, [D-121](0121-pinned-forwarders-server-faces-and-relays.md)), in the program on
every system and in the system's limit on Linux and Windows, which `cbb global` with root or an
administrator keeps in step; a hub reached at its own address answers authenticated clients
anywhere, which on Linux only the program can confine to its UDP port.
