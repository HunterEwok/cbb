// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! How a store seals the records of a device. Every record is sealed, the
//! secret ones and the others, under one key of the store: so a record that
//! was damaged, or put in the place of another, does not open. The key itself
//! is for the store to keep: under a key of the system, where there is one.
//!
//! A sealed record is the letters `cbb`, the version, a random nonce and the
//! ChaCha20-Poly1305 box; the version and the record's name are its
//! associated data.

use alloc::vec::Vec;

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use zeroize::Zeroizing;

use crate::bus::error::Error;

/// The version of the format.
pub const VERSION: u8 = 1;
/// How long the key is.
pub const KEY: usize = 32;
/// What every version begins with: other bytes are damaged, not newer.
const MARK: [u8; 3] = *b"cbb";
const NONCE: usize = 12;
const HEAD: usize = MARK.len() + 1 + NONCE;
const TAG: usize = 16;
/// How much longer a sealed record is than what is in it.
pub const OVERHEAD: usize = HEAD + TAG;

/// Why a sealed record does not open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closed {
    /// A later CBB wrote it, in this version of the format.
    Newer(u8),
    /// It was changed, cut short, sealed with another key, or it is another
    /// record.
    Damaged,
}

/// The key the records of one store are sealed with.
pub struct StoreKey(Zeroizing<[u8; KEY]>);

fn associated(version: u8, name: &str) -> Vec<u8> {
    let mut a = b"cbb record ".to_vec();
    a.push(version);
    a.extend_from_slice(name.as_bytes());
    a
}

impl StoreKey {
    /// A new key.
    pub fn random() -> Result<StoreKey, Error> {
        let mut key = Zeroizing::new([0; KEY]);
        getrandom::fill(key.as_mut_slice()).map_err(|e| Error::Random(alloc::format!("{e}")))?;
        Ok(StoreKey(key))
    }

    /// The key as the store kept it; None for bytes of another length.
    pub fn from_bytes(bytes: &[u8]) -> Option<StoreKey> {
        bytes.try_into().ok().map(|k| StoreKey(Zeroizing::new(k)))
    }

    /// The key, for the store to keep.
    pub fn as_bytes(&self) -> &[u8; KEY] {
        &self.0
    }

    fn cipher(&self) -> ChaCha20Poly1305 {
        ChaCha20Poly1305::new(&Key::from(*self.0))
    }

    /// Seals the record `name`.
    pub fn seal(&self, name: &str, record: &[u8]) -> Result<Vec<u8>, Error> {
        let mut nonce = [0; NONCE];
        getrandom::fill(&mut nonce).map_err(|e| Error::Random(alloc::format!("{e}")))?;
        let payload = Payload { msg: record, aad: &associated(VERSION, name) };
        let sealed = self.cipher().encrypt(&Nonce::from(nonce), payload);
        // Only a record of more than 256 GiB does not seal.
        let sealed = sealed.map_err(|_| Error::Broken("records/seal"))?;
        Ok([&MARK[..], &[VERSION], &nonce, &sealed].concat())
    }

    /// Opens the record `name`.
    pub fn open(&self, name: &str, sealed: &[u8]) -> Result<Zeroizing<Vec<u8>>, Closed> {
        let (&version, rest) = sealed.strip_prefix(&MARK).and_then(<[u8]>::split_first).ok_or(Closed::Damaged)?;
        if version > VERSION {
            return Err(Closed::Newer(version));
        }
        let (nonce, sealed) = rest.split_first_chunk::<NONCE>().ok_or(Closed::Damaged)?;
        if sealed.len() < TAG {
            return Err(Closed::Damaged);
        }
        let payload = Payload { msg: sealed, aad: &associated(version, name) };
        let opened = self.cipher().decrypt(&Nonce::from(*nonce), payload);
        opened.map(Zeroizing::new).map_err(|_| Closed::Damaged)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_opens_under_its_name_and_key_alone() {
        let key = StoreKey::random().unwrap();
        for record in [&b""[..], b"a record", &[7; 20_000]] {
            let sealed = key.seal("bus-1-0", record).unwrap();
            assert_eq!(sealed.len(), record.len() + OVERHEAD);
            assert_eq!(key.open("bus-1-0", &sealed).unwrap().as_slice(), record);
            assert_eq!(key.open("bus-1-1", &sealed), Err(Closed::Damaged));
            assert_eq!(StoreKey::random().unwrap().open("bus-1-0", &sealed), Err(Closed::Damaged));
            let same = StoreKey::from_bytes(key.as_bytes()).unwrap();
            assert_eq!(same.open("bus-1-0", &sealed).unwrap().as_slice(), record);
        }
        assert!(StoreKey::from_bytes(&[1; 31]).is_none());
        let twice = [key.seal("copies", b"same").unwrap(), key.seal("copies", b"same").unwrap()];
        assert_ne!(twice[0], twice[1]);
    }

    #[test]
    fn a_changed_or_cut_record_does_not_open() {
        let key = StoreKey::random().unwrap();
        let sealed = key.seal("copies", b"a record").unwrap();
        for at in 0..sealed.len() {
            assert_eq!(key.open("copies", &sealed[..at]), Err(Closed::Damaged), "cut at {at}");
            let mut changed = sealed.clone();
            changed[at] ^= 1;
            assert_eq!(key.open("copies", &changed), Err(Closed::Damaged), "changed at {at}");
        }
        let mut newer = sealed;
        newer[MARK.len()] = VERSION + 1;
        assert_eq!(key.open("copies", &newer), Err(Closed::Newer(VERSION + 1)));
    }
}
