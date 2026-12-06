<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-88: Computers run the Rust cbb service

- Status: accepted

## Decision

The computers run the Rust `cbb` (member/) as their service and command line, on every member; Go
stays only in `cbb-helper`, the child it starts over inherited pipes for what needs Go (keys in the
TPM, the agent, the peripherals), and in the forwarder's server until it moves (the relay's server
is the Rust `cbb-relay`).

## Consequences

Go code that moves into the helper's packages takes its tests with it, and what the Rust service
does itself is tested there. It replaces [D-2](0002-go-language.md) for the service;
[D-12](0012-own-mdns-responder-on-linux.md) and [D-32](0032-mac-browses-with-own-mdns-code.md)
hold, with the Rust `cbb`'s own mDNS code in place of Go's, and
[D-38](0038-wireguard-star-tunnel-away-from-home.md) and
[D-40](0040-blocked-networks-amneziawg-and-vless.md) too, WireGuard and AmneziaWG inside the Rust
`cbb` and VLESS with REALITY in `cbb-helper`.
