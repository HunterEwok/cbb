<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-40: Blocked networks with AmneziaWG and VLESS

- Status: partly replaced by [D-87](0087-phones-run-rust-tunnel.md)

## Decision

Blocked networks: AmneziaWG first, then WireGuard inside VLESS with REALITY to the forwarder, so
that traffic always stays inside the group's tunnel.
