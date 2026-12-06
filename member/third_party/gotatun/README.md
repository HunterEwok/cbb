# gotatun

Mullvad's userspace WireGuard, GotaTun 0.10.3 as published on crates.io
(github.com/mullvad/gotatun, tag v0.10.3), for `member/src/tunnel.rs`,
`member/src/hub.rs` and `member/src/forward.rs`. The workspace's `Cargo.toml`
puts it in place of the crates.io package (`[patch.crates-io]`). Its code is
under the Mozilla Public License 2.0 (`LICENSE`); the parts written before
March 5, 2026 also under Cloudflare's BSD 3-Clause license
(`LICENSE-CLOUDFLARE`), as the project's README says.

Kept: `src/` and `Cargo.toml`. Left out: the tests, the benchmarks and their
dev-dependencies.

Changes, so that it builds for watchOS (an Apple Watch's own network, D-146):

- `src/sleepyinstant/unix.rs`: watchOS reads `CLOCK_MONOTONIC`, as macOS, iOS
  and tvOS do; it has no `CLOCK_BOOTTIME`.
- `Cargo.toml`: `constant_time_eq` 0.6.2 instead of 0.4.2, whose NEON code does
  not build for `arm64_32-apple-watchos` (the 32-bit pointer watches); the two
  functions GotaTun calls are the same in both.
- `Cargo.toml`: the library builds as an `rlib` only, not also as a `cdylib`
  and a `staticlib`: `cbb` links it as a Rust crate, and a `cdylib` warns on the
  static Linux builds (`x86_64-unknown-linux-musl`), whose clippy fails on a
  warning, and left a `libgotatun.so` nobody loads in the Android app.

Drop the copy once a GotaTun release carries the first two.
