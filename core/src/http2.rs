// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! HTTP/2 ([RFC 9113]) for both sides of a connection, without I/O: the caller
//! feeds what TLS decrypted and sends what the connection queued
//! ([`Connection`]). docs/http2.md says what it does and which limits it keeps.
//!
//! [RFC 9113]: https://www.rfc-editor.org/rfc/rfc9113

mod connection;
mod frame;
mod head;
mod hpack;
mod huffman;
#[cfg(test)]
mod tests;

pub use connection::{Connection, Denied, Event, Limits};
pub use frame::{Code, Fault};
pub use head::{Request, Response};
pub use hpack::{Field, Text};

#[cfg(feature = "fuzzing")]
pub(crate) use hpack::{Decoder, Encoder, Kind};
