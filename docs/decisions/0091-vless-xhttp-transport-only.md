<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-91: VLESS uses XHTTP transport only

- Status: accepted

## Context

Nobody used it once `cbb.tools` ran XHTTP, and one transport for every member and phone is one to
test and audit.

## Decision

VLESS has one transport, XHTTP behind the web server of the forwarder's own site: REALITY is gone
from the forwarder (`-vless-site`), the Go client and `cbb-helper`, rather than kept for computers
alone or written in Rust, which would need a browser's ClientHello that rustls does not make.

## Consequences

A client refuses an offer without `transport`, which an older forwarder's REALITY made. It replaces
the REALITY parts of [D-40](0040-blocked-networks-amneziawg-and-vless.md),
[D-87](0087-phones-run-rust-tunnel.md) and [D-88](0088-computers-run-rust-cbb-service.md).
