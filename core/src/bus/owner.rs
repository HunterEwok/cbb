// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The keys of the group owner: the owner key signs every change of the
//! group, and the recovery key, which the bus calls the next owner key,
//! moves the group to another host. The bus holds neither; it asks for each
//! signature ([`crate::bus::node::Signer`]).

use alloc::collections::VecDeque;
use alloc::vec;
use alloc::vec::Vec;

use cpb::crypto::{Signer as Whose, suite_crypto};
use cpb::owner_key::{PRIVATE_KEY_FORM, make_owner_key_pair, owner_key_pair_lengths, sign_with_owner_key};
use cpb::status::Status;
use zeroize::Zeroizing;

use crate::bus::error::Error;
use crate::bus::memory::SUITE;
use crate::bus::node::{Signer, entropy};
pub use crate::sheet::Secret as Seed;
use crate::sheet::secret;

/// The seed of a key: all of its private part (FIPS 204).
pub const SEED: usize = 32;

fn suite() -> u32 {
    SUITE.value().into()
}

/// An owner key kept as bytes, which signs at once. Whoever loads it has the
/// person's confirmation for one change.
pub struct OwnerKey {
    private: Zeroizing<Vec<u8>>,
    public: Vec<u8>,
    signed: VecDeque<(u32, Option<Vec<u8>>)>,
}

impl OwnerKey {
    /// A new key.
    pub fn random() -> Result<OwnerKey, Error> {
        let make = |s| Error::bus("make an owner key", s, None);
        let lengths = owner_key_pair_lengths(suite()).map_err(make)?;
        let mut private = Zeroizing::new(vec![0; lengths.private_key]);
        let mut public = vec![0; lengths.public_key];
        make_owner_key_pair(suite(), entropy()?.as_slice(), &mut private, &mut public).map_err(make)?;
        Ok(OwnerKey { private, public, signed: VecDeque::new() })
    }

    /// The key that `seed` makes ([`OwnerKey::seed`]).
    pub fn of_seed(seed: &[u8; SEED]) -> Result<OwnerKey, Error> {
        let make = |s| Error::bus("make an owner key of its seed", s, None);
        let lengths = owner_key_pair_lengths(suite()).map_err(make)?;
        let crypto = suite_crypto(SUITE).ok_or_else(|| make(Status::UnsupportedCipherSuite))?;
        // As the bus writes it: the form, the cipher suite and the key itself.
        let mut private = Zeroizing::new(Vec::with_capacity(lengths.private_key));
        private.extend_from_slice(&PRIVATE_KEY_FORM.to_be_bytes());
        private.extend_from_slice(&SUITE.value().to_be_bytes());
        let head = private.len();
        private.resize(lengths.private_key, 0);
        let mut public = vec![0; lengths.public_key];
        let key = private.get_mut(head..).ok_or_else(|| make(Status::Internal))?;
        let made = crypto.signature_key_pair(Whose::Owner, seed, key, &mut public);
        made.map_err(|_| make(Status::Internal))?;
        Ok(OwnerKey { private, public, signed: VecDeque::new() })
    }

    /// The key of [`OwnerKey::private`] and its public key; None when the two
    /// do not have the length of a key.
    pub fn of(private: &[u8], public: &[u8]) -> Option<OwnerKey> {
        let lengths = owner_key_pair_lengths(suite()).ok()?;
        let whole = private.len() == lengths.private_key && public.len() == lengths.public_key;
        whole.then(|| OwnerKey {
            private: Zeroizing::new(private.to_vec()),
            public: public.to_vec(),
            signed: VecDeque::new(),
        })
    }

    /// The private key as the bus writes it.
    pub fn private(&self) -> &[u8] {
        &self.private
    }

    /// The seed, which the bus writes last.
    pub fn seed(&self) -> Option<Seed> {
        self.private.last_chunk().map(secret)
    }
}

impl Signer for OwnerKey {
    fn public_key(&self) -> &[u8] {
        &self.public
    }

    fn begin(&mut self, request: u32, _: &'static str, content: &[u8]) {
        let mut signature = vec![0; SUITE.lengths().owner_signature];
        let signed = entropy().ok().and_then(|random| {
            sign_with_owner_key(suite(), &self.private, random.as_slice(), content, &mut signature).ok()
        });
        self.signed.push_back((request, signed.map(|()| signature)));
    }

    fn ready(&mut self) -> Option<(u32, Option<Vec<u8>>)> {
        self.signed.pop_front()
    }
}
