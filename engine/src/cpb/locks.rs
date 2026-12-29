// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The locks of the admins (docs/bus-owner.md, "The locks of the admins"): the
//! host takes in a new device whose code an admin brought, without asking its own
//! person, when the group owner allowed that.
//!
//! The keys of the group owner lie in a [`Safe`]. A lock is the key that opens the
//! owner key there, and not the closure, once more: sealed under the secret of one
//! admin and then under the hardware of the host. It takes both to open it. The secret comes with the code, and goes
//! from the host's memory once the device is in.
//!
//! [`ForAdmin`] is the one place that says what the host signs for an admin.
//! Everything else takes the person at the host.

use std::sync::Arc;

use cbb_api::v1 as api;
use cbb_core::bus::DeviceId;
use cbb_core::bus::locks::AdminSecret;
use cbb_core::bus::member::Member;
use cbb_core::bus::owner::OwnerKey;
use cbb_core::bus::sealed::StoreKey;
use cbb_core::bytes::b64;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use super::carried::Request;
use super::disk::{How, KEY_LOST, Vault, damaged, newer};
use super::owner::Safe;
use super::{Inner, bus_error, lock};
use crate::error;

/// What the host signs for an admin without its own person: no more than this.
/// [`Unlocked`] does nothing else with the owner key, and gives it to nobody.
enum ForAdmin {
    /// Takes in the device whose code the admin brought, under the name that the
    /// device says.
    Admit { device: DeviceId, name: String },
}

/// The version of [`Lock`] and of [`Kept`].
const VERSION: u32 = 1;
/// The name the key of the owner key is sealed under.
const LOCK: &str = "admin lock";
/// What the vault of the host gives back when the device is of an admin without a
/// lock.
const NO_KEY: &str = "it has no key";

/// The lock of one admin.
#[derive(Serialize, Deserialize)]
struct Lock {
    version: u32,
    /// The key of the host's hardware, which asks nobody.
    key: How,
    /// The key of the owner key under the admin's secret, and that under `key`.
    #[serde(with = "b64")]
    sealed: Vec<u8>,
}

/// The owner key, open by the lock of an admin.
struct Unlocked(OwnerKey);

/// The secret of this admin, as its hardware keeps it.
#[derive(Serialize, Deserialize)]
struct Kept {
    version: u32,
    secret: How,
}

/// Reads what [`written`] wrote, of the version that this CBB knows.
fn read<'a, T: Deserialize<'a>>(what: &str, record: &'a [u8]) -> Result<T, api::Error> {
    #[derive(Deserialize)]
    struct Version {
        version: u32,
    }
    let bad = |e: serde_json::Error| damaged(format!("{what}: {e}"));
    let Version { version } = serde_json::from_slice(record).map_err(bad)?;
    if version > VERSION {
        return Err(newer(format!("{what} is of version {version}")));
    }
    serde_json::from_slice(record).map_err(bad)
}

fn written(what: &impl Serialize) -> Result<Zeroizing<Vec<u8>>, api::Error> {
    serde_json::to_vec(what).map(Zeroizing::new).map_err(|e| error::bug("records/lock", e.to_string()))
}

fn store_key(secret: &AdminSecret) -> Result<StoreKey, api::Error> {
    StoreKey::from_bytes(secret.as_bytes()).ok_or_else(|| error::bug("records/lock", "the length of a secret"))
}

impl Lock {
    /// Seals `inner`, which opens the owner key, for the admin with `secret`;
    /// `vault` is the one of the host that asks nobody.
    fn of(inner: &StoreKey, secret: &AdminSecret, vault: &dyn Vault) -> Result<Lock, api::Error> {
        let key = StoreKey::random().map_err(|e| bus_error(&e))?;
        let inner = store_key(secret)?.seal(LOCK, inner.as_bytes()).map_err(|e| bus_error(&e))?;
        let sealed = key.seal(LOCK, &inner).map_err(|e| bus_error(&e))?;
        Ok(Lock { version: VERSION, key: How::of(&key, vault)?, sealed })
    }

    /// The key that opens the owner key.
    fn open(&self, secret: &AdminSecret, vault: &dyn Vault) -> Result<StoreKey, api::Error> {
        let bad = |what: &str| damaged(format!("the lock of an admin: {what}"));
        let (key, _) = self.key.key(vault)?.ok_or_else(|| bad(NO_KEY))?;
        let inner = key.open(LOCK, &self.sealed).map_err(|e| bad(&format!("{e:?}")))?;
        let inner = store_key(secret)?.open(LOCK, &inner).map_err(|_| bad("the admin has another secret now"))?;
        StoreKey::from_bytes(&inner).ok_or_else(|| bad("the length of its key"))
    }
}

impl Unlocked {
    /// Does the one thing that the lock is for. It runs on the group's thread.
    fn sign(self, m: &mut Member<'_>, now: u64, act: ForAdmin) -> Result<(), api::Error> {
        match act {
            ForAdmin::Admit { device, name } => {
                m.admit(now, Box::new(self.0), device, &name).map_err(|e| bus_error(&e))
            }
        }
    }
}

/// On the host.
impl Inner {
    /// The device of `request` comes in by the `lock` of the admin that brought
    /// it. When it does not, the person here is asked like about any other one. It
    /// runs on the group's thread, and goes on beside it: the hardware may take a
    /// while.
    pub(super) fn unlocks(self: &Arc<Self>, request: Request, lock: Zeroizing<Vec<u8>>) {
        let (me, asked) = (self.clone(), Arc::new(std::sync::Mutex::new(Some(request))));
        let of = asked.clone();
        let begun = std::thread::Builder::new().name("cbb-admin".into()).spawn(move || {
            let Some(mut request) = super::lock(&of).take() else { return };
            let Err(e) = me.admits_for(&mut request, &lock) else { return };
            (me.setup.log)(&cbb_core::said!(
                "the lock of {} did not let {} in, so the person here is asked: {}: {} ({})",
                request.by.name,
                request.name,
                e.code,
                e.message,
                e.details
            ));
            let device = request.device;
            let asks = me.clone();
            // Err: the group stopped, and says why.
            let _ = me.ask(move |m, _, _| {
                if m.still_asks(device) {
                    asks.asks(request);
                }
            });
        });
        if let Err(e) = begun {
            (self.setup.log)(&cbb_core::said!("the lock of an admin is not tried: {}", e));
            super::lock(&asked).take().into_iter().for_each(|r| self.asks(r));
        }
    }

    fn admits_for(self: &Arc<Self>, request: &mut Request, sealed: &[u8]) -> Result<(), api::Error> {
        let admin = request.admin;
        let secret = self.ask(move |m, _, _| m.take_secret(admin))?;
        let secret = secret.ok_or_else(|| error::refused("locks/secret", "The admin sent nothing that opens it."))?;
        // The person may have to let this admin in anew, with this secret.
        let secret = &*request.secret.insert(secret);
        let opened: Lock = read("the lock of an admin", sealed)?;
        let inner = opened.open(secret, &*self.place.home()?.vault)?;
        let key = self.safe()?.open_by(&inner)?;
        let act = ForAdmin::Admit { device: request.device, name: request.name.clone() };
        self.ask(move |m, now, _| {
            // The person may have taken it back while the hardware worked.
            if !m.trusts(admin) {
                return Err(error::not_admin());
            }
            Unlocked(key).sign(m, now, act)
        })??;
        (self.setup.log)(&cbb_core::said!(
            "{} brought {}, which is in the group; nobody was asked here",
            request.by.name,
            request.name
        ));
        Ok(())
    }

    /// The person let in what `admin` brought: with its `secret` it has a lock
    /// from now on: `inner` opens the owner key. The device is in without it too.
    pub(super) fn locks(self: &Arc<Self>, inner: &StoreKey, admin: DeviceId, secret: &AdminSecret) {
        let made = || {
            let sealed = written(&Lock::of(inner, secret, &*self.place.home()?.vault)?)?;
            self.ask(move |m, _, _| m.keep_lock(admin, sealed))?.map_err(|e| bus_error(&e))
        };
        if let Err(e) = made() {
            (self.setup.log)(&cbb_core::said!(
                "the admin has no lock, so the person here is asked again next time: {}: {} ({})",
                e.code,
                e.message,
                e.details
            ));
        }
    }

    pub(super) fn safe(&self) -> Result<Arc<Safe>, api::Error> {
        let safe = lock(&self.owner).clone();
        safe.ok_or_else(|| damaged("the keys of the group owner: there is no record of them"))
    }
}

/// On an admin.
impl Inner {
    /// The secret of this admin, which the person here confirms; None where the
    /// host asks its own person: the group owner did not allow the other way, or
    /// this device keeps its keys in a file. The first one is made here.
    pub(super) fn own_secret(self: &Arc<Self>) -> Result<Option<AdminSecret>, api::Error> {
        let kept = self.ask(|m, _, _| m.is_trusted().then(|| m.admin_secret().cloned()))?;
        let Some(kept) = kept else { return Ok(None) };
        let none = |e: &api::Error| {
            (self.setup.log)(&cbb_core::said!(
                "this admin sends no secret, so the main device asks its person: {}: {} ({})",
                e.code,
                e.message,
                e.details
            ));
        };
        let opened = self.place.owner().and_then(|vault| {
            let old = kept.map(|k| opens(&k, &*vault)).transpose();
            match old {
                Ok(Some(secret)) => Ok(secret),
                // What does not come back is made anew, and the host makes the
                // lock anew.
                Err(e) if e.code != KEY_LOST && e.code != "records/damaged" => Err(e),
                Ok(None) | Err(_) => self.new_secret(&*vault),
            }
        });
        match opened {
            Err(e) if e.code == "owner/declined" => Err(e),
            Err(e) => {
                none(&e);
                Ok(None)
            }
            Ok(secret) => Ok(Some(secret)),
        }
    }

    fn new_secret(self: &Arc<Self>, vault: &dyn Vault) -> Result<AdminSecret, api::Error> {
        let secret = StoreKey::random().map_err(|e| bus_error(&e))?;
        let kept = Kept { version: VERSION, secret: How::of(&secret, vault)? };
        if !matches!(kept.secret, How::Wrapped(_)) {
            return Err(error::refused("locks/in_file", "This device has no hardware for it."));
        }
        let sealed = written(&kept)?;
        self.ask(move |m, _, _| m.keep_admin_secret(sealed))?.map_err(|e| bus_error(&e))?;
        AdminSecret::from_bytes(secret.as_bytes()).ok_or_else(|| error::bug("records/lock", "the length of a secret"))
    }
}

/// The secret in the record `kept`, which the hardware of this admin gives back
/// once its person confirmed it.
fn opens(kept: &[u8], vault: &dyn Vault) -> Result<AdminSecret, api::Error> {
    let bad = || damaged("the secret of this admin");
    let kept: Kept = read("the secret of this admin", kept)?;
    let (key, _) = kept.secret.key(vault)?.ok_or_else(bad)?;
    AdminSecret::from_bytes(key.as_bytes()).ok_or_else(bad)
}

#[cfg(test)]
mod tests {
    use super::super::disk::{Unopened, Wrapped};
    use super::*;

    /// A chip of its own: what another one wrapped is nothing to it.
    struct Chip(u8);

    impl Vault for Chip {
        fn wrap(&self, key: &[u8]) -> Result<Option<Wrapped>, Unopened> {
            Ok(Some(Wrapped { by: "chip".into(), key: key.iter().map(|b| b ^ self.0).collect() }))
        }

        fn unwrap(&self, wrapped: &Wrapped) -> Result<Zeroizing<Vec<u8>>, Unopened> {
            Ok(Zeroizing::new(wrapped.key.iter().map(|b| b ^ self.0).collect()))
        }
    }

    fn secret(n: u8) -> AdminSecret {
        AdminSecret::from_bytes(&[n; 32]).unwrap()
    }

    #[test]
    fn a_lock_opens_by_its_secret_on_its_host_alone() {
        let safe = StoreKey::random().unwrap();
        let record = written(&Lock::of(&safe, &secret(1), &Chip(5)).unwrap()).unwrap();
        let lock: Lock = read("a lock", &record).unwrap();
        assert_eq!(lock.open(&secret(1), &Chip(5)).unwrap().as_bytes(), safe.as_bytes());
        // The secret of another admin, and the lock on another device.
        for (n, chip) in [(2, 5), (1, 6)] {
            assert_eq!(lock.open(&secret(n), &Chip(chip)).err().unwrap().code, "records/damaged");
        }
        // Neither of the keys lies open in it.
        for key in [&[1; 32][..], safe.as_bytes()] {
            assert!(!lock.sealed.windows(32).any(|w| w == key));
        }
    }

    #[test]
    fn a_lock_of_a_later_cbb_or_a_broken_one_is_told_apart() {
        let code = |record: &[u8]| read::<Lock>("a lock", record).err().unwrap().code;
        assert_eq!(code(br#"{"version":2}"#), "records/newer");
        assert_eq!(code(br#"{"version":1}"#), "records/damaged");
        assert_eq!(code(b"{"), "records/damaged");
    }

    #[test]
    fn an_admin_gets_its_secret_back() {
        let how = How::of(&StoreKey::from_bytes(&[7; 32]).unwrap(), &Chip(5)).unwrap();
        let record = written(&Kept { version: VERSION, secret: how }).unwrap();
        assert_eq!(opens(&record, &Chip(5)).unwrap(), secret(7));
    }
}
