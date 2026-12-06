<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-32: Mac browses with own mDNS code

- Status: accepted

## Decision

The Mac browses with CBB's own mDNS code instead of the Bonjour API: it shares port 5353 with
mDNSResponder, and the service needs no cgo.

## Consequences

The cost is a socket of its own on UDP 5353, which the macOS firewall may treat differently (see
Open questions). [D-12](0012-own-mdns-responder-on-linux.md) still holds for Linux.
