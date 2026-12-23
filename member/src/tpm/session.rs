// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The protected session with the TPM (docs/tpm.md, "The session"): an HMAC
//! session with SHA-256, salted with the parent key (ECDH on P-256), that
//! authorizes one command and encrypts its first parameter, or the answer's,
//! with AES-128-CFB. The numbers are the clauses and equations of the TPM 2.0
//! Library Specification, version 185, Part 1.

use aes::Aes128;
use aes::cipher::{BlockCipherEncrypt as _, KeyInit as _};
use hmac::digest::FixedOutput as _;
use hmac::{Hmac, Mac as _};
use p256::elliptic_curve::Generate as _;
use p256::elliptic_curve::sec1::ToSec1Point as _;
use p256::{PublicKey, Sec1Point, SecretKey};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

/// The length of the nonces of both sides (16.6.3.2).
pub const NONCE: usize = 16;
pub type Key = Zeroizing<[u8; 32]>;

pub fn hash(parts: &[&[u8]]) -> [u8; 32] {
    let mut h = Sha256::new();
    parts.iter().for_each(|p| h.update(p));
    h.finalize().into()
}

fn mac(key: &[u8], parts: &[&[u8]]) -> Hmac<Sha256> {
    let mut m = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes a key of any length");
    parts.iter().for_each(|p| m.update(p));
    m
}

/// KDFa for 256 bits (8.4.10.2, equations 6 to 8): one round of HMAC.
fn kdfa(key: &[u8], label: &[u8], u: &[u8], v: &[u8]) -> Key {
    let parts = [&1u32.to_be_bytes(), label, &[0], u, v, &256u32.to_be_bytes()];
    let mut out = Key::default();
    mac(key, &parts).finalize_into((&mut *out).into());
    out
}

/// KDFe for 256 bits (8.4.10.3, equations 9 to 12): one round of SHA-256.
fn kdfe(z: &[u8], label: &[u8], u: &[u8], v: &[u8]) -> Key {
    let mut h = Sha256::new();
    [&1u32.to_be_bytes(), z, label, &[0], u, v].iter().for_each(|p| h.update(p));
    let mut out = Key::default();
    Digest::finalize_into(h, (&mut *out).into());
    out
}

/// The x-coordinate, 32 bytes.
fn x(point: &Sec1Point) -> &[u8] {
    &point.as_bytes()[1..33]
}

/// A new salt for the parent key `to` (16.6.13, 44.7 and equation 63): the
/// point to send, and the salt.
pub fn salt(to: &PublicKey) -> (Sec1Point, Key) {
    salt_with(&SecretKey::generate(), to)
}

fn salt_with(own: &SecretKey, to: &PublicKey) -> (Sec1Point, Key) {
    let point = own.public_key().to_sec1_point(false);
    let z = own.diffie_hellman(to);
    let salt = kdfe(z.raw_secret_bytes(), b"SECRET", x(&point), x(&to.to_sec1_point(false)));
    (point, salt)
}

/// A key of a parameter that the specification forbids (8.4.10.4).
#[derive(Debug, PartialEq)]
pub struct WeakKey;

pub struct Session {
    pub handle: u32,
    /// The sessionValue (16.6.5): the key of the session, then the password
    /// of the object that it authorizes.
    value: Zeroizing<Vec<u8>>,
    caller: [u8; NONCE],
    tpm: [u8; NONCE],
}

impl Session {
    /// The session that the TPM began with its first nonce `tpm` (16.6.11,
    /// equation 23), for an object with this password.
    pub fn new(handle: u32, salt: &Key, caller: [u8; NONCE], tpm: [u8; NONCE], password: &[u8]) -> Session {
        let key = kdfa(&salt[..], b"ATH", &tpm, &caller);
        let mut value = Zeroizing::new(Vec::with_capacity(key.len() + password.len()));
        value.extend_from_slice(&key[..]);
        value.extend_from_slice(password);
        Session { handle, value, caller, tpm }
    }

    /// Takes the next nonce of the caller, before each command.
    pub fn next(&mut self, nonce: [u8; NONCE]) {
        self.caller = nonce;
    }

    /// AES-128-CFB over a parameter's data (18.3, equation 32).
    fn crypt(&self, data: &mut [u8], newer: &[u8], older: &[u8], encrypt: bool) -> Result<(), WeakKey> {
        let k = kdfa(&self.value, b"CFB", newer, older);
        let (key, iv) = k.split_at(16);
        if key[..8] == [0; 8] {
            return Err(WeakKey);
        }
        let aes = Aes128::new_from_slice(key).expect("16 bytes");
        let mut feed = Zeroizing::new([0u8; 16]);
        feed.copy_from_slice(iv);
        for chunk in data.chunks_mut(16) {
            aes.encrypt_block((&mut *feed).into());
            for (d, f) in chunk.iter_mut().zip(feed.iter_mut()) {
                let was = *d;
                *d ^= *f;
                *f = if encrypt { *d } else { was };
            }
        }
        Ok(())
    }

    /// Encrypts the first parameter of a command.
    pub fn hide(&self, data: &mut [u8]) -> Result<(), WeakKey> {
        self.crypt(data, &self.caller, &self.tpm, true)
    }

    /// The HMAC of a command with this cpHash (16.6.5, equation 17).
    pub fn sign(&self, cp_hash: &[u8; 32], attributes: u8) -> [u8; 32] {
        mac(&self.value, &[cp_hash, &self.caller, &self.tpm, &[attributes]]).finalize().into_bytes().into()
    }

    /// Whether the HMAC of an answer with this rpHash is right, in a time
    /// that does not tell where it differs. It takes the TPM's new nonce.
    #[must_use]
    pub fn check(&mut self, rp_hash: &[u8; 32], nonce: [u8; NONCE], attributes: u8, tag: &[u8]) -> bool {
        self.tpm = nonce;
        mac(&self.value, &[rp_hash, &self.tpm, &self.caller, &[attributes]]).verify_slice(tag).is_ok()
    }

    /// Decrypts the first parameter of an answer that `check` accepted.
    pub fn show(&self, data: &mut [u8]) -> Result<(), WeakKey> {
        self.crypt(data, &self.tpm, &self.caller, false)
    }
}

#[cfg(test)]
mod tests;
