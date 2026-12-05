// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The phone's watch as an admin of the group (docs/protocol.md, section
//! 10, "Watches"; D-140): the watch's admin key signs on the watch, which
//! is shown each record's or command's message whole and reads it before
//! it signs (`describe_signed`), so the phone hands it the bytes, not a
//! digest. The app carries them over its link to the watch with the
//! callback here; the engine's process `watch_sign` does the same for the
//! apps of the API.

use cbb_core::error::{Error, Result};
use cbb_core::identity::ExternalKey;

/// The app's link to its watch: sends the message (len bytes) to sign to
/// the watch and writes its ECDSA P-256 signature over the message's
/// SHA-256, DER, to sig (72 bytes of room) with its length in sig_len; 0
/// when the watch signed, another value when it refused or went away.
pub type SignBodyFn = unsafe extern "C" fn(
    ctx: *mut core::ffi::c_void,
    body: *const u8,
    len: usize,
    sig: *mut u8,
    sig_len: *mut usize,
) -> i32;

/// The watch's admin key behind the app's link: it signs whole messages,
/// never a digest.
pub(crate) struct BodyKey {
    pub(crate) public: Vec<u8>,
    pub(crate) sign_body: SignBodyFn,
    pub(crate) ctx: usize,
}

impl ExternalKey for BodyKey {
    fn public(&self) -> Vec<u8> {
        self.public.clone()
    }

    fn sign_digest(&self, _: &[u8; 32]) -> Result<Vec<u8>> {
        Err(Error::msg("a watch's key signs the message itself, never a digest"))
    }

    fn sign_data(&self, data: &[u8]) -> Result<Vec<u8>> {
        let mut sig = [0u8; 72];
        let mut n = 0usize;
        // SAFETY: the app gave a callback for the call that reads len bytes
        // at body and writes at most 72 at sig.
        let rc = unsafe {
            (self.sign_body)(self.ctx as *mut core::ffi::c_void, data.as_ptr(), data.len(), sig.as_mut_ptr(), &mut n)
        };
        match sig.get(..n) {
            Some(s) if rc == 0 && n > 0 => Ok(s.to_vec()),
            _ => Err(Error::msg(format!("the watch did not sign (code {rc})"))),
        }
    }
}
