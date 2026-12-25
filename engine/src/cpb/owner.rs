// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The keys of the group owner on the host (docs/bus-owner.md): the owner
//! key, which signs every change of the group, and the message that ends the
//! group, signed when it was made.
//!
//! They lie in a record of the group, sealed once more under a key of their
//! own that the [`Vault`] keeps. The start of the group leaves them closed:
//! they open for one change, after the person confirmed it.

use cbb_api::v1 as api;
use cbb_core::bus::owner::OwnerKey;
use cbb_core::bus::sealed::StoreKey;
use cbb_core::bytes::b64;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use super::disk::{How, Vault, damaged, newer};
use super::{Inner, bus_error};
use crate::error;

impl Inner {
    /// What keeps the keys of the group owner of a group that comes to this
    /// device, whether it is made here or moves here. A device that has no
    /// hardware for them would keep them in a file, where whoever copies the
    /// file can act as the group owner: it does so only when the person agreed
    /// to that (`in_file`).
    pub(super) fn owner_vault(&self, in_file: bool) -> Result<Box<dyn Vault>, api::Error> {
        let owner = self.place.owner()?;
        if in_file || self.place.keys_in_file() {
            return Ok(owner);
        }
        // The vault of the group's records tells it without the person, whom a
        // phone asks each time it opens the other one.
        let tried = StoreKey::random().map_err(|e| bus_error(&e))?;
        match How::of(&tried, &*self.place.home()?.vault)? {
            How::Open(_) => Err(error::refused(
                "group/keys_in_file",
                "This device has no hardware for the keys of the group, so they would lie in a file. Whoever copies that file can act as the main device.",
            )),
            How::Wrapped(_) | How::Erased { .. } => Ok(owner),
        }
    }
}

/// The version of [`Safe`].
const VERSION: u32 = 1;
const PRIVATE: &str = "owner key";
const PUBLIC: &str = "owner public key";
const CLOSURE: &str = "closure";

/// The keys, sealed.
#[derive(Serialize, Deserialize)]
pub struct Safe {
    version: u32,
    /// The person kept no recovery key.
    unkept: bool,
    key: How,
    #[serde(with = "b64")]
    private: Vec<u8>,
    #[serde(with = "b64")]
    public: Vec<u8>,
    #[serde(with = "b64")]
    closure: Vec<u8>,
}

/// The keys, open for one change.
pub struct Open {
    /// Signs a change of the group.
    pub key: OwnerKey,
    /// Ends the group for every device, whoever gives it to one.
    pub closure: Zeroizing<Vec<u8>>,
    /// What the safe opened with: an admin may get a lock of its own on it.
    pub safe: StoreKey,
}

/// What a [`Safe`] closes with. The vault may ask the person for it, so it is
/// there before the keys are.
pub struct Lock {
    key: StoreKey,
    how: How,
}

impl Lock {
    pub fn new(vault: &dyn Vault) -> Result<Lock, api::Error> {
        let key = StoreKey::random().map_err(|e| bus_error(&e))?;
        let how = How::of(&key, vault)?;
        Ok(Lock { key, how })
    }

    /// Closes the keys of the group owner.
    pub fn close(self, private: &[u8], public: &[u8], closure: &[u8]) -> Result<Safe, api::Error> {
        let seal = |name, bytes: &[u8]| self.key.seal(name, bytes).map_err(|e| bus_error(&e));
        Ok(Safe {
            version: VERSION,
            unkept: false,
            private: seal(PRIVATE, private)?,
            public: seal(PUBLIC, public)?,
            closure: seal(CLOSURE, closure)?,
            key: self.how,
        })
    }
}

impl Safe {
    /// Closes the keys of a new group.
    pub fn new(vault: &dyn Vault, private: &[u8], public: &[u8], closure: &[u8]) -> Result<Safe, api::Error> {
        Lock::new(vault)?.close(private, public, closure)
    }

    /// What the record holds.
    pub fn read(record: &[u8]) -> Result<Safe, api::Error> {
        #[derive(Deserialize)]
        struct Version {
            version: u32,
        }
        let bad = |e: serde_json::Error| damaged(format!("the keys of the group owner: {e}"));
        let Version { version } = serde_json::from_slice(record).map_err(bad)?;
        if version > VERSION {
            return Err(newer(format!("the keys of the group owner are of version {version}")));
        }
        serde_json::from_slice(record).map_err(bad)
    }

    /// The record.
    pub fn record(&self) -> Result<Zeroizing<Vec<u8>>, api::Error> {
        serde_json::to_vec(self).map(Zeroizing::new).map_err(|e| error::bug("records/owner", e.to_string()))
    }

    /// Whether the person kept no recovery key.
    pub fn unkept(&self) -> bool {
        self.unkept
    }

    pub fn set_unkept(&mut self, unkept: bool) {
        self.unkept = unkept;
    }

    /// Opens the keys, for one change that the person confirmed.
    pub fn open(&self, vault: &dyn Vault) -> Result<Open, api::Error> {
        let bad = |what: &str| damaged(format!("the keys of the group owner: {what}"));
        let (key, _) = self.key.key(vault)?.ok_or_else(|| bad("they have no key"))?;
        self.open_by(&key)
    }

    /// Opens the keys with `key`, the one of this safe.
    pub(super) fn open_by(&self, key: &StoreKey) -> Result<Open, api::Error> {
        let bad = |what: &str| damaged(format!("the keys of the group owner: {what}"));
        let open = |name, sealed: &[u8]| key.open(name, sealed).map_err(|e| bad(&format!("the {name}: {e:?}")));
        let (private, public) = (open(PRIVATE, &self.private)?, open(PUBLIC, &self.public)?);
        Ok(Open {
            key: OwnerKey::of(&private, &public).ok_or_else(|| bad("the owner key is of another length"))?,
            closure: open(CLOSURE, &self.closure)?,
            safe: StoreKey::from_bytes(key.as_bytes()).ok_or_else(|| bad("the length of their key"))?,
        })
    }
}

#[cfg(test)]
mod tests {
    use cbb_core::bus::node::Signer as _;

    use super::super::disk::{Unopened, Wrapped};
    use super::*;

    /// A chip that has the key it is given, or says why it does not open.
    struct Chip(Option<Unopened>);

    impl Vault for Chip {
        fn wrap(&self, key: &[u8]) -> Result<Option<Wrapped>, Unopened> {
            Ok(Some(Wrapped { by: "chip".into(), key: key.to_vec() }))
        }

        fn unwrap(&self, wrapped: &Wrapped) -> Result<Zeroizing<Vec<u8>>, Unopened> {
            self.0.clone().map_or_else(|| Ok(Zeroizing::new(wrapped.key.clone())), Err)
        }
    }

    fn safe() -> (OwnerKey, Safe) {
        let key = OwnerKey::random().unwrap();
        let safe = Safe::new(&Chip(None), key.private(), key.public_key(), b"the closure").unwrap();
        (key, safe)
    }

    #[test]
    fn the_keys_open_as_they_were() {
        let (key, mut safe) = safe();
        safe.set_unkept(true);
        let record = safe.record().unwrap();
        for secret in [key.private(), &key.private()[4..], b"the closure"] {
            assert!(!record.windows(secret.len()).any(|w| w == secret));
        }
        let read = Safe::read(&record).unwrap();
        assert!(read.unkept());
        let open = read.open(&Chip(None)).unwrap();
        assert_eq!((open.key.private(), open.key.public_key()), (key.private(), key.public_key()));
        assert_eq!(open.closure.as_slice(), b"the closure");
    }

    #[test]
    fn keys_that_do_not_open_say_why() {
        let (_, mut safe) = safe();
        let code = |safe: &Safe, why| safe.open(&Chip(why)).err().unwrap().code;
        assert_eq!(code(&safe, Some(Unopened::Lost("another chip".into()))), "records/key_lost");
        assert_eq!(code(&safe, Some(Unopened::Now("busy".into()))), "records/key");
        assert_eq!(code(&safe, Some(Unopened::Declined)), "owner/declined");
        // One sealed text in the place of another.
        std::mem::swap(&mut safe.public, &mut safe.closure);
        assert_eq!(code(&safe, None), "records/damaged");
        safe.key = How::Erased { over: None };
        assert_eq!(code(&safe, None), "records/damaged");
    }

    #[test]
    fn a_record_of_a_later_cbb_or_a_broken_one_is_told_apart() {
        let code = |record: &[u8]| Safe::read(record).err().unwrap().code;
        assert_eq!(code(br#"{"version":2,"other":1}"#), "records/newer");
        assert_eq!(code(br#"{"version":1}"#), "records/damaged");
        assert_eq!(code(b"{"), "records/damaged");
    }
}
