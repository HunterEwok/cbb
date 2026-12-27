// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The core of CBB, without the operating system (docs/design.md, section 5):
//! what stands on the Ciphered Private Bus ([`bus`]), the copy's kinds and the media manifest, device and file
//! names, the arrangement of screens, the recovery sheet and the YubiKey's
//! object, the release files' signatures, the attestation of builds, the bug
//! report, the keyboards' layouts, the CBOR reader and the sealed box. It
//! does no I/O and needs only an allocator and a source of randomness, so
//! the same code runs in cbb on computers, in the phones' apps and on a
//! microcontroller such as the ESP32. Who is in the group, what a device may
//! do and how a message is sealed are the bus's (docs/bus.md), not its.
//!
//! With the tls feature it has a TLS session as well (rustls without the
//! standard library, a RustCrypto provider and a session without I/O).
//!
//! Randomness comes from the getrandom crate: on Linux from the kernel, on a
//! microcontroller from the function the firmware registers as getrandom's
//! custom backend. Without the std feature the locks are spin locks.

#![cfg_attr(not(any(test, feature = "std")), no_std)]
// The core reads what peers send and runs inside the phones' apps and the
// Go service, so a panic there is a crash or a hang. It has no unsafe code,
// and outside its tests nothing may panic: no unwrap or expect, no indexing
// that can fail and no arithmetic that can overflow. The few places that
// cannot fail say why where they allow it.
#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented
    )
)]

extern crate alloc;

/// A message for a person, in English, as format! makes it: the core and
/// the service say every message in English, and cbb finds the text in its
/// translations by this template, `{}` for each value, when it shows it
/// (member/src/l10n.rs, "translate"). Only `{}` goes in a template; a value
/// that needs another form is formatted before.
#[macro_export]
macro_rules! en {
    ($s:literal) => {{
        const TEXT: &str = $crate::__en_plain($s);
        TEXT
    }};
    ($s:literal, $($a:expr),+ $(,)?) => {
        $crate::__en_format!($s, $($a),+)
    };
}

#[doc(hidden)]
pub use alloc::format as __en_format;

/// A line for the log, as format! makes it, whose template (the literal,
/// each value as `<...>`) goes to the bug report's recent lines
/// (bug::remember): a report takes the code's own words of a line, never
/// what was put into them (docs/core-api.md, "Bug reports"). Every line
/// the service and the engines log goes through it; tools/repocheck
/// refuses `format!` passed to a log.
#[cfg(feature = "std")]
#[macro_export]
macro_rules! said {
    ($s:literal $($a:tt)*) => {{
        $crate::bug::remember($s);
        $crate::__en_format!($s $($a)*)
    }};
}

/// The text of en! without values, refused at build time when it holds a
/// place for one.
#[doc(hidden)]
pub const fn __en_plain(text: &'static str) -> &'static str {
    let mut rest = text.as_bytes();
    while let [b, tail @ ..] = rest {
        assert!(*b != b'{' && *b != b'}', "en! without values takes a text without braces");
        rest = tail;
    }
    text
}

pub mod api;
pub mod arrange;
#[cfg(feature = "web")]
pub mod attest;
pub mod bug;
pub mod bus;
pub mod bytes;
pub mod cbor;
pub mod certs;
pub mod clip;
pub mod error;
#[cfg(feature = "fuzzing")]
#[allow(clippy::expect_used, clippy::panic, reason = "a fuzz target reports a broken promise by panicking")]
pub mod fuzzing;
pub mod http;
#[cfg(feature = "web")]
pub mod http2;
pub mod keyboard;
pub mod mailbox;
pub mod media;
pub mod names;
#[cfg(all(feature = "std", feature = "testkit"))]
pub mod random;
#[cfg(not(all(feature = "std", feature = "testkit")))]
mod random;
pub mod refusal;
pub mod release;
pub mod remotepaste;
pub mod seal;
pub mod secret;
pub mod sheet;
pub mod slhdsa;
pub mod store;
pub mod strict;
pub mod sync;
#[cfg(feature = "tls")]
pub mod tls;
#[cfg(test)]
mod vectors;
#[cfg(test)]
mod verdicts;
pub mod vless;
pub mod why;
