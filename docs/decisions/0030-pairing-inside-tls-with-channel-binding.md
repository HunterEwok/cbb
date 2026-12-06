<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-30: Pairing inside TLS with channel binding

- Status: accepted

## Decision

Pairing runs inside TLS with self-signed certificates on the new device's side and channel binding
(an exporter and both certificates) instead of a separate encryption layer: CPace authenticates the
TLS session, and everything after it travels in that session.
