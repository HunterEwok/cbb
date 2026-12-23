// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The TLS exporter (RFC 8446, section 7.5): a value both ends of one
//! connection have and nobody else, which ties a proof to the connection.
//! rustls offers it only on its buffered connections, which need the standard
//! library; the unbuffered ones a microcontroller uses do not have it. So the
//! key log of the connection hands this crate the exporter master secret, and
//! the exporter is derived here from it.
//!
//! The key log takes that one secret, writes nothing anywhere, gives it out
//! once and wipes it.

use core::fmt;

use hmac::{KeyInit, Mac};
use rustls::KeyLog;
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::sync::Mutex;

type Secret = Zeroizing<[u8; 32]>;

/// The key log of one connection.
#[derive(Default)]
pub(super) struct Exporter(Mutex<Option<Secret>>);

impl fmt::Debug for Exporter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Exporter")
    }
}

/// What rustls calls the exporter master secret.
const LABEL: &str = "EXPORTER_SECRET";

impl KeyLog for Exporter {
    fn log(&self, label: &str, _client_random: &[u8], secret: &[u8]) {
        if label == LABEL {
            *self.0.lock() = secret.try_into().ok().map(Zeroizing::new);
        }
    }

    fn will_log(&self, label: &str) -> bool {
        label == LABEL
    }
}

impl Exporter {
    /// 32 bytes for `label` without a context; None before the handshake made
    /// the secret, and after the first time.
    pub(super) fn take(&self, label: &[u8]) -> Option<Secret> {
        let secret = self.0.lock().take()?;
        let nothing: [u8; 32] = Sha256::digest([]).into();
        // Derive-Secret(Secret, label, ""), then the exporter for no context.
        let derived = expand_label(&secret, label, &nothing)?;
        expand_label(&derived, b"exporter", &nothing)
    }
}

/// HKDF-Expand-Label with SHA-256 for 32 bytes (RFC 8446, section 7.1), which
/// is one block of HKDF-Expand (RFC 5869, section 2.3).
fn expand_label(secret: &Secret, label: &[u8], context: &[u8; 32]) -> Option<Secret> {
    let length = u8::try_from(label.len().checked_add(6)?).ok()?;
    let mut mac = <hmac::Hmac<Sha256> as KeyInit>::new_from_slice(secret.as_slice()).ok()?;
    for part in [&[0, 32, length][..], b"tls13 ", label, &[32], context, &[1]] {
        mac.update(part);
    }
    Some(Zeroizing::new(mac.finalize().into_bytes().into()))
}
