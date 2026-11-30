<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# nanopb

The runtime of [nanopb](https://jpa.kapsi.fi/nanopb/), Protocol Buffers in C, which the Aurora app
uses to encode its requests to the app API's engine and decode its answers and events
(docs/api.md). The types themselves are generated from `api/proto` into `apps/silica/src/api`
by `apps/silica/api/gen.sh`, with the generator of the same version.

- Source: nanopb 0.4.8, from the release tarball as Ubuntu 24.04 ships it
  (`nanopb_0.4.8.orig.tar.gz`, SHA-256
  `3f78bf63722a810edb6da5ab5f0e76c7db13a961c2aad4ab49296e3095d0d830`).
- Files: `pb.h`, `pb_common.c`, `pb_common.h`, `pb_decode.c`, `pb_decode.h`, `pb_encode.c`,
  `pb_encode.h`, and `LICENSE` (the zlib license, `LICENSE.txt` upstream).
- Changes: none. The app's build defines `PB_ENABLE_MALLOC`: strings, bytes and repeated fields
  are allocated, and freed with `pb_release`.
