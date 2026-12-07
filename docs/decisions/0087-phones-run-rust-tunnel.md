<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-87: Phones run the Rust tunnel

- Status: accepted

## Decision

The phones run one tunnel, the lite member's in Rust (`ffi/src/tunnel.rs`), for the client, the
phone as the hub with its forwarder and invitations, and the blind relay, in place of a Go tunnel
bound by gomobile: one WireGuard, AmneziaWG and VLESS for the lite member and every phone, and app
builds without Go.

## Consequences

The phones reach a forwarder over VLESS with XHTTP behind a web server only; REALITY stays on the
Go servers, whose ClientHello rustls cannot hide.
