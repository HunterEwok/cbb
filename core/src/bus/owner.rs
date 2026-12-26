// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The keys of the group owner: the owner key signs every change of the
//! group while it has its host, and the recovery key moves the group to
//! another host, where a new owner key takes over. The bus holds neither; it
//! asks for each signature ([`crate::bus::node::Signer`]).

use alloc::collections::VecDeque;
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use cpb::owner_key::{make_owner_key_pair_from_seed, owner_key_pair_lengths, sign_with_owner_key};
use zeroize::Zeroizing;

use crate::bus::error::Error;
use crate::bus::memory::SUITE;
use crate::bus::node::{Signer, entropy};
pub use crate::sheet::Secret as Seed;
use crate::sheet::secret;

/// The seed of a key: all of its private part (FIPS 204).
pub const SEED: usize = 32;

/// A new seed.
pub fn new_seed() -> Result<Seed, Error> {
    let mut seed = Zeroizing::new([0; SEED]);
    crate::random::fill(seed.as_mut_slice()).map_err(|e| Error::Random(format!("{e}")))?;
    Ok(secret(&seed))
}

fn suite() -> u32 {
    SUITE.value().into()
}

/// A key of the group owner kept as bytes, which signs at once. Whoever loads it
/// has the person's confirmation for one change.
pub struct OwnerKey {
    private: Zeroizing<Vec<u8>>,
    public: Vec<u8>,
    signed: VecDeque<(u32, Option<Vec<u8>>)>,
}

impl OwnerKey {
    /// A new key.
    pub fn random() -> Result<OwnerKey, Error> {
        OwnerKey::of_seed(&*new_seed()?)
    }

    /// The key that `seed` makes, always the same one.
    pub fn of_seed(seed: &[u8; SEED]) -> Result<OwnerKey, Error> {
        let make = |s| Error::bus("make a key of the group owner", s, None);
        let lengths = owner_key_pair_lengths(suite()).map_err(make)?;
        let mut private = Zeroizing::new(vec![0; lengths.private_key]);
        let mut public = vec![0; lengths.public_key];
        make_owner_key_pair_from_seed(suite(), seed, &mut private, &mut public).map_err(make)?;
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

/// The owner key of a chip that asks a person: only its public part is here, and
/// the signature comes by [`Member::owner_signs`](crate::bus::member::Member::owner_signs).
pub struct InChip {
    public: Vec<u8>,
}

impl InChip {
    pub fn new(public: &[u8]) -> InChip {
        InChip { public: public.to_vec() }
    }
}

impl Signer for InChip {
    fn public_key(&self) -> &[u8] {
        &self.public
    }

    fn begin(&mut self, _: u32, _: &'static str, _: &[u8]) {}

    fn ready(&mut self) -> Option<(u32, Option<Vec<u8>>)> {
        None
    }

    fn is_away(&self) -> bool {
        true
    }
}
