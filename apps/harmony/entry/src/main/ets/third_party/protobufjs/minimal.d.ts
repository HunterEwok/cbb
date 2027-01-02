// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// What the app uses of protobuf.js's minimal build (minimal.js): the writer
// and the reader that the messages' encode and decode take.
declare namespace protobuf {
  class Writer {
    static create(): Writer;
    finish(): Uint8Array;
  }

  class Reader {
    static create(buffer: Uint8Array): Reader;
  }
}

export default protobuf;
