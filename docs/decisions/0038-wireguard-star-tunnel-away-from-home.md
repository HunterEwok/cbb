<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-38: WireGuard star tunnel away from home

- Status: accepted

## Decision

Away from home: a star of WireGuard tunnels to a hub, a member at home, with WireGuard in user
space inside `cbb` and the apps and the member TLS inside; no third-party services; a feature that
cannot keep the data fully protected is not built.
