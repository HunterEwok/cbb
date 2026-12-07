<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-73: No iPhone hub as Network Extension

- Status: accepted

## Decision

The iPhone is not the hub in the background as a Network Extension: App Review allows VPN apps only
from organizations, iOS runs one VPN at a time, Apple advises against a listener in a packet
tunnel, and the extension has 50 MiB.

## Consequences

The phone stays the hub only while its app is open ([D-64](0064-phone-as-hub-while-app-open.md)).
