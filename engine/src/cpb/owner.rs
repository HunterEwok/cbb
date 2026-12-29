// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The keys of the group owner on the host (docs/bus-owner.md): the owner
//! key, which signs every change of the group, and the message that ends the
//! group, signed when it was made.
//!
//! They lie in a record of the group, sealed once more under a key of their
//! own that the [`Vault`] keeps. The start of the group leaves them closed:
//! they open for one change, after the person confirmed it.
//!
//! The vault's key opens the closure and one key more, and only that one opens
//! the owner key. An admin's lock (`locks.rs`) holds this inner key: with it the
//! host signs a change, and the message that ends the group stays closed.
//!
//! An owner key that was born in the chip (`chip.rs`) is not here: the record names
//! it, and has the closure alone.

use cbb_api::v1 as api;
use cbb_core::bus::owner::OwnerKey;
use cbb_core::bus::sealed::StoreKey;
use cbb_core::bytes::b64;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use super::chip::ChipKey;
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
const INNER: &str = "key of the owner key";

/// The keys, sealed.
#[derive(Serialize, Deserialize)]
pub struct Safe {
    version: u32,
    /// The person kept no recovery key.
    unkept: bool,
    /// What opens the closure and the inner key.
    key: How,
    owner: Owner,
    #[serde(with = "b64")]
    closure: Vec<u8>,
}

/// Where the owner key is.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Owner {
    /// Here.
    Sealed {
        /// The key that opens the two parts of the owner key, and nothing else.
        #[serde(with = "b64")]
        inner: Vec<u8>,
        #[serde(with = "b64")]
        private: Vec<u8>,
        #[serde(with = "b64")]
        public: Vec<u8>,
    },
    /// In the chip, which knows it by `reference`.
    Chip {
        #[serde(with = "b64")]
        reference: Vec<u8>,
        #[serde(with = "b64")]
        public: Vec<u8>,
    },
}

/// Where the owner key of this host is, in a word for the person and the apps.
pub const IN_CHIP: &str = "chip";
pub const SEALED: &str = "sealed";
pub const IN_FILE: &str = "file";

/// The owner key, open for one change.
pub struct Open {
    /// Signs a change of the group.
    pub key: OwnerKey,
    /// What opens the owner key alone: an admin may get a lock of its own on it.
    pub inner: StoreKey,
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
        let inner = StoreKey::random().map_err(|e| bus_error(&e))?;
        let owner = Owner::Sealed {
            inner: seal(&self.key, INNER, inner.as_bytes())?,
            private: seal(&inner, PRIVATE, private)?,
            public: seal(&inner, PUBLIC, public)?,
        };
        self.around(owner, closure)
    }

    /// Closes the closure alone: the chip has the owner key.
    pub(super) fn close_in_chip(self, key: &ChipKey, closure: &[u8]) -> Result<Safe, api::Error> {
        self.around(Owner::Chip { reference: key.reference.clone(), public: key.public.clone() }, closure)
    }

    fn around(self, owner: Owner, closure: &[u8]) -> Result<Safe, api::Error> {
        let closure = seal(&self.key, CLOSURE, closure)?;
        Ok(Safe { version: VERSION, unkept: false, owner, closure, key: self.how })
    }
}

fn seal(key: &StoreKey, name: &str, bytes: &[u8]) -> Result<Vec<u8>, api::Error> {
    key.seal(name, bytes).map_err(|e| bus_error(&e))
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

    /// Where the owner key is: [`IN_CHIP`], [`SEALED`] or [`IN_FILE`].
    pub fn place(&self) -> &'static str {
        match (&self.owner, &self.key) {
            (Owner::Chip { .. }, _) => IN_CHIP,
            (Owner::Sealed { .. }, How::Open(_)) => IN_FILE,
            (Owner::Sealed { .. }, _) => SEALED,
        }
    }

    /// The reference and the public key of an owner key in the chip.
    pub(super) fn chip_key(&self) -> Option<(&[u8], &[u8])> {
        match &self.owner {
            Owner::Chip { reference, public } => Some((reference, public)),
            Owner::Sealed { .. } => None,
        }
    }

    /// Whether the host can take in what an admin brings without its person. An
    /// owner key in the chip asks the person each time, so no lock opens it. This
    /// is the one place that decides it, whatever the settings of the group say.
    pub(super) fn opens_for_admins(&self) -> bool {
        self.chip_key().is_none()
    }

    /// Opens the owner key, for one change that the person confirmed.
    pub fn open(&self, vault: &dyn Vault) -> Result<Open, api::Error> {
        let Owner::Sealed { inner, .. } = &self.owner else { return Err(not_here()) };
        let inner = part(&self.closes_with(vault)?, INNER, inner)?;
        let inner = StoreKey::from_bytes(&inner).ok_or_else(|| bad("the length of a key"))?;
        Ok(Open { key: self.open_by(&inner)?, inner })
    }

    /// Opens the message that ends the group for every device, whoever gives it to
    /// one. The person confirmed that.
    pub fn closure(&self, vault: &dyn Vault) -> Result<Zeroizing<Vec<u8>>, api::Error> {
        part(&self.closes_with(vault)?, CLOSURE, &self.closure)
    }

    fn closes_with(&self, vault: &dyn Vault) -> Result<StoreKey, api::Error> {
        Ok(self.key.key(vault)?.ok_or_else(|| bad("they have no key"))?.0)
    }

    /// Opens the owner key with `inner`, the key of it that this safe holds.
    pub(super) fn open_by(&self, inner: &StoreKey) -> Result<OwnerKey, api::Error> {
        let Owner::Sealed { private, public, .. } = &self.owner else { return Err(not_here()) };
        let (private, public) = (part(inner, PRIVATE, private)?, part(inner, PUBLIC, public)?);
        OwnerKey::of(&private, &public).ok_or_else(|| bad("the owner key is of another length"))
    }
}

fn not_here() -> api::Error {
    error::bug("group/owner", "the owner key is in the chip")
}

fn bad(what: &str) -> api::Error {
    damaged(format!("the keys of the group owner: {what}"))
}

/// What `key` sealed as `name`.
fn part(key: &StoreKey, name: &str, sealed: &[u8]) -> Result<Zeroizing<Vec<u8>>, api::Error> {
    key.open(name, sealed).map_err(|e| bad(&format!("the {name}: {e:?}")))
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
        assert_eq!(read.closure(&Chip(None)).unwrap().as_slice(), b"the closure");
        assert_eq!(read.place(), SEALED);
    }

    /// What an admin's lock holds signs a change, and never ends the group.
    #[test]
    fn the_key_of_a_lock_opens_the_owner_key_alone() {
        let ((key, safe), (_, other)) = (safe(), safe());
        let inner = safe.open(&Chip(None)).unwrap().inner;
        assert_eq!(safe.open_by(&inner).unwrap().private(), key.private());
        let Owner::Sealed { inner: closed, .. } = &safe.owner else { panic!("the key is here") };
        for (name, sealed) in [(CLOSURE, &safe.closure), (INNER, closed)] {
            assert_eq!(part(&inner, name, sealed).err().unwrap().code, "records/damaged");
        }
        // Nor does the key of one safe open another.
        assert_eq!(other.open_by(&inner).err().unwrap().code, "records/damaged");
    }

    /// The record of a key in the chip has the closure, and only names the key.
    #[test]
    fn a_key_in_the_chip_is_only_named() {
        let key = OwnerKey::random().unwrap();
        let named = ChipKey { reference: b"the third one".to_vec(), public: key.public_key().to_vec() };
        let safe = Lock::new(&Chip(None)).unwrap().close_in_chip(&named, b"the closure").unwrap();
        let read = Safe::read(&safe.record().unwrap()).unwrap();
        assert_eq!(read.chip_key(), Some((&b"the third one"[..], key.public_key())));
        assert_eq!((read.place(), read.opens_for_admins()), (IN_CHIP, false));
        assert_eq!(read.closure(&Chip(None)).unwrap().as_slice(), b"the closure");
        assert_eq!(read.open(&Chip(None)).err().unwrap().code, "group/owner");
        assert_eq!(read.open_by(&StoreKey::random().unwrap()).err().unwrap().code, "group/owner");
    }

    #[test]
    fn keys_that_do_not_open_say_why() {
        let (_, mut safe) = safe();
        let code = |safe: &Safe, why| safe.open(&Chip(why)).err().unwrap().code;
        assert_eq!(code(&safe, Some(Unopened::Lost("another chip".into()))), "records/key_lost");
        assert_eq!(code(&safe, Some(Unopened::Now("busy".into()))), "records/key");
        assert_eq!(code(&safe, Some(Unopened::Declined)), "owner/declined");
        // One sealed text in the place of another.
        let Owner::Sealed { public, .. } = &mut safe.owner else { panic!("the key is here") };
        std::mem::swap(public, &mut safe.closure);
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
