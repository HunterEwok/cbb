<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-93: Go programs carry no Rust core

- Status: accepted

## Context

Every member's protocol runs in the Rust `cbb` and the phones' core since
[D-86](0086-phones-run-rust-core-member.md) and [D-88](0088-computers-run-rust-cbb-service.md), so
the core as WebAssembly under wazero (and through cgo in tests) only cost two builds of every Go
program, a code generator at run time and an entitlement on the Mac for it.

## Decision

The Go programs (`cbb-helper`, `cbb-forward`) carry none of the Rust core: they run Go's own rules
(`internal/authority`, `internal/clip`, `internal/group`), which the interop vectors and the
differential run keep byte for byte the same as the core's.

## Ruled out

Ruled out: keeping the WebAssembly core in the helper as a second reading of the records.
