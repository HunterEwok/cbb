<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-31: mDNS responder does not probe names

- Status: partly replaced by [D-80](0080-every-phone-joins-through-its-app.md)

## Decision

The mDNS responder does not probe its names: device IDs are random, `cbb.local` is never renamed,
and the group's election decides who holds it; two holders for a moment are harmless, since any
Linux member can serve the iPhone.
