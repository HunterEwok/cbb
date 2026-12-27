# rustls

The crate rustls 0.23.49 as crates.io has it (the commit
`b2228364e2f5165f81be82d9d1e8f871a22cf190` of github.com/rustls/rustls), with one change: a client can
lay out its `ClientHello` itself. `core/src/tls/hello.rs` gives it the layout of a
browser; every other connection sends the bytes that rustls sends without the change, which
the test `every_other_connection_keeps_its_bytes` in `core/src/tls/tests.rs` holds.

rustls is under Apache-2.0, ISC or MIT; CBB takes it under MIT (`LICENSE`).
Cargo takes this directory in place of the crate (`[patch.crates-io]` in `Cargo.toml`,
`core/fuzz/Cargo.toml` and `member/fuzz/Cargo.toml`). The firmware in `esp32/` has no
browser's hello and takes the crate.

## The change

`cbb.patch` is the whole of it:

| File | Change |
|---|---|
| `src/client/layout.rs` | New: the trait `ClientHelloLayout`, what it gets and what it gives |
| `src/client/client_conn.rs`, `src/client/builder.rs` | `ClientConfig::hello_layout`, `None` by default |
| `src/client/hs.rs` | Sends the hello that the layout gives, and remembers which extensions the server may answer |
| `src/common_state.rs` | Holds those extensions |
| `src/conn.rs`, `src/client/tls13.rs`, `src/msgs/handshake.rs` | A certificate may come with an extension that the hello asked for (certificate transparency, trust anchors); any other ends the handshake as before |
| `src/msgs/handshake_test.rs` | A test names the new field |
| `src/lib.rs` | Names the module and its types |
| `Cargo.toml` | Allows one lint that cargo hides in a crate from the registry |

Left out are `Cargo.lock` and `.clippy.toml`, which serve rustls's own checks, and the
crate's `README.md`, whose place this file takes. `LICENSE` is `LICENSE-MIT` once more.

## A new version

`go run ./tools/pins` says each week when there is one, and compares this directory with the
crate and the patch. OSV-Scanner finds a known vulnerability of the version here as in any
other crate of `Cargo.lock`.

1. Unpack the new crate over this directory: `curl -L https://static.crates.io/crates/rustls/rustls-VERSION.crate | tar xz --strip-components=1 -C core/third_party/rustls`.
2. Bring back this file, write the version and the commit of `.cargo_vcs_info.json` above, and remove `.cargo_vcs_info.json`, `.clippy.toml`, `Cargo.lock` and `Cargo.toml.orig`.
3. Apply the change: `git apply --3way --directory=core/third_party/rustls core/third_party/rustls/cbb.patch`, and settle what does not fit by hand.
4. Write the patch again: `go run ./tools/pins -write-patch`.
5. Run rustls's tests on the copy and `cargo test -p cbb-core --features web --lib tls::`. If `every_other_connection_keeps_its_bytes` fails, take the new values from a build with the crate itself in place of this directory.
