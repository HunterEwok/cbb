<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# nanopb

The runtime of [nanopb](https://jpa.kapsi.fi/nanopb/), Protocol Buffers in C, which the Aurora app
uses to encode its requests to the app API's engine and decode its answers and events
(docs/api.md). The types themselves are generated from `api/proto` into `apps/silica/src/api`
by `apps/silica/api/gen.sh`, with the generator of the same version.

- Source: nanopb 0.4.9.3, from the release tarball on the project's site
  (`nanopb-0.4.9.3.tar.gz`, SHA-256
  `3dcfe9e47b7ae5f5e567ca8df7a5d1c8e43996898ad20c7ef9f61c4054b2d250`).
- Files: `pb.h`, `pb_common.c`, `pb_common.h`, `pb_decode.c`, `pb_decode.h`, `pb_encode.c`,
  `pb_encode.h`, and `LICENSE` (the zlib license, `LICENSE.txt` upstream).
- Changes: none. The app's build defines `PB_ENABLE_MALLOC`: strings, bytes and repeated fields
  are allocated, and freed with `pb_release`.
