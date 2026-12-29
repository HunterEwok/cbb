// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! An owner key that is born in the security chip of the host and never leaves it
//! (docs/bus-owner.md, "An owner key born in the chip"). The program around the
//! engine has the chip ([`OwnerChip`]); it asks the person before a signature.
//!
//! The way is chosen when a group is made or moves here, and stays: a chip that
//! makes no such key, or whose signature does not hold, leaves the group with a
//! sealed key ([`super::owner`]).

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, Weak};

use cbb_api::v1 as api;
use cbb_core::bus::error::Error as BusError;
use cbb_core::bus::member::Member;
use cbb_core::bus::node::Signer;
use cbb_core::bus::owner::{InChip, OwnerKey};
use cbb_core::bus::sealed::StoreKey;
use zeroize::Zeroizing;

use super::disk::{Unopened, unopened};
use super::owner::{Lock, Open, Safe};
use super::{Inner, bus_error, lock, show};
use crate::error::{self, Details as _};

/// A new key of the chip.
pub struct ChipKey {
    /// What the chip knows its key by; nobody else has a use for it.
    pub reference: Vec<u8>,
    pub public: Vec<u8>,
}

/// What a signature is for, which the person reads with the question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// A group is made here. The person is asked anew, whatever they confirmed
    /// before.
    Create,
    /// A group moves here. The same.
    Move,
    /// The group changes. What the person confirmed less than 30 seconds ago may
    /// serve for this too.
    Change,
}

/// Why the chip gave nothing.
#[derive(Debug)]
pub enum ChipError {
    /// It makes no such keys or signatures, and never will.
    Unsupported(String),
    /// Everything else.
    Failed(api::Error),
}

impl ChipError {
    /// The person did not confirm it.
    pub fn declined() -> ChipError {
        ChipError::Failed(unopened("", Unopened::Declined))
    }

    /// The chip does not have this key any more.
    pub fn lost(why: impl Into<String>) -> ChipError {
        ChipError::Failed(unopened("", Unopened::Lost(why.into())))
    }

    /// It did not work this time.
    pub fn now(why: impl Into<String>) -> ChipError {
        ChipError::Failed(did_not_sign(why))
    }
}

fn did_not_sign(why: impl Into<String>) -> api::Error {
    let m = "This device's security chip did not do it. Nothing changed; try again.";
    error::failed("owner/chip", m).details(why)
}

impl From<ChipError> for api::Error {
    fn from(e: ChipError) -> api::Error {
        match e {
            ChipError::Unsupported(why) => did_not_sign(why),
            ChipError::Failed(e) => e,
        }
    }
}

/// The security chip of this device, which makes owner keys and signs with them.
/// None of it calls the engine.
pub trait OwnerChip: Send + Sync {
    /// Makes a key. The person is not asked.
    fn make(&self) -> Result<ChipKey, ChipError>;

    /// The signature of the key `reference` over `content`, once the person
    /// confirmed it. It waits for them; one signature is asked for at a time.
    fn sign(&self, reference: &[u8], content: &[u8], purpose: Purpose) -> Result<Vec<u8>, ChipError>;

    /// Takes the question from the screen, if there is one: [`OwnerChip::sign`]
    /// answers as if the person had not confirmed it.
    fn cancel(&self);

    /// Erases every owner key but those that `references` name.
    fn keep_only(&self, references: &[Vec<u8>]);
}

/// Which keys of the chip the engine needs.
#[derive(Default)]
pub(super) struct Needed {
    /// The one that the record of the group owner names, if any; None while
    /// nobody can tell, since the record does not read: then none is erased.
    kept: Option<Option<Vec<u8>>>,
    /// Those that no record names yet.
    new: Vec<Vec<u8>>,
}

/// A key that the chip just made. Unless a record names it by the end of this
/// value, the chip erases it.
pub(super) struct NewKey {
    chip: Arc<dyn OwnerChip>,
    key: ChipKey,
    engine: Weak<Inner>,
}

impl Drop for NewKey {
    fn drop(&mut self) {
        let Some(engine) = self.engine.upgrade() else { return };
        let mut needed = lock(&engine.chip_keys);
        needed.new.retain(|r| *r != self.key.reference);
        needed.tidy(&*self.chip);
    }
}

impl Needed {
    fn tidy(&self, chip: &dyn OwnerChip) {
        if let Some(kept) = &self.kept {
            let all: Vec<_> = kept.iter().chain(&self.new).cloned().collect();
            chip.keep_only(&all);
        }
    }
}

/// The owner key of a group that comes to this device.
pub(super) enum NewOwner {
    InChip(NewKey),
    Sealed(OwnerKey),
}

/// What the chip said to the first signature; None before that.
type Said = Arc<Mutex<Option<Result<(), ChipError>>>>;

/// Has the chip sign while whoever begins the group waits.
struct Asks {
    engine: Arc<Inner>,
    chip: Arc<dyn OwnerChip>,
    reference: Vec<u8>,
    public: Vec<u8>,
    purpose: Purpose,
    said: Said,
    ready: VecDeque<(u32, Option<Vec<u8>>)>,
}

impl Signer for Asks {
    fn public_key(&self) -> &[u8] {
        &self.public
    }

    fn begin(&mut self, request: u32, _: &'static str, content: &[u8]) {
        let signed = self.engine.open().map_err(ChipError::Failed);
        let signed = signed.and_then(|()| self.chip.sign(&self.reference, content, self.purpose));
        let (said, signature) = match signed {
            Ok(s) => (Ok(()), Some(s)),
            Err(e) => (Err(e), None),
        };
        *lock(&self.said) = Some(said);
        self.ready.push_back((request, signature));
    }

    fn ready(&mut self) -> Option<(u32, Option<Vec<u8>>)> {
        self.ready.pop_front()
    }
}

/// Why a group did not begin.
pub(super) enum Unmade {
    /// The chip makes no signature that holds: a sealed key can begin it.
    ChipCannot(String),
    Failed(api::Error),
}

impl From<api::Error> for Unmade {
    fn from(e: api::Error) -> Unmade {
        Unmade::Failed(e)
    }
}

impl From<Unmade> for api::Error {
    fn from(e: Unmade) -> api::Error {
        match e {
            Unmade::ChipCannot(why) => did_not_sign(why),
            Unmade::Failed(e) => e,
        }
    }
}

/// The signer of a new owner key, and why it gave no signature.
pub(super) struct Signing {
    pub signer: Box<dyn Signer>,
    pub why: Why,
}

pub(super) struct Why(Said);

impl Why {
    /// What the error `e` of the bus means.
    pub(super) fn unmade(&self, e: &BusError) -> Unmade {
        match (lock(&self.0).take(), e) {
            (Some(Err(ChipError::Unsupported(why))), _) => Unmade::ChipCannot(why),
            (Some(Err(ChipError::Failed(e))), _) => Unmade::Failed(e),
            (Some(Ok(())), BusError::Unsigned) => Unmade::ChipCannot("its signature does not hold".into()),
            _ => Unmade::Failed(bus_error(e)),
        }
    }
}

impl NewOwner {
    /// A key that is no chip's.
    pub(super) fn sealed() -> Result<NewOwner, api::Error> {
        OwnerKey::random().map(NewOwner::Sealed).map_err(|e| bus_error(&e))
    }

    pub(super) fn is_in_chip(&self) -> bool {
        matches!(self, NewOwner::InChip(_))
    }

    /// Signs the first state of the group.
    pub(super) fn begins(&self, engine: &Arc<Inner>, purpose: Purpose) -> Result<Signing, api::Error> {
        let said = Said::default();
        let signer: Box<dyn Signer> = match self {
            NewOwner::InChip(new) => Box::new(Asks {
                engine: engine.clone(),
                chip: new.chip.clone(),
                reference: new.key.reference.clone(),
                public: new.key.public.clone(),
                purpose,
                said: said.clone(),
                ready: VecDeque::new(),
            }),
            NewOwner::Sealed(key) => {
                let copy = OwnerKey::of(key.private(), key.public_key());
                Box::new(copy.ok_or_else(|| error::bug("group/owner", "a key"))?)
            }
        };
        Ok(Signing { signer, why: Why(said) })
    }

    /// The record of this key and of the closure, closed with `lock`.
    pub(super) fn close(&self, lock: Lock, closure: &[u8]) -> Result<Safe, api::Error> {
        match self {
            NewOwner::InChip(new) => lock.close_in_chip(&new.key, closure),
            NewOwner::Sealed(key) => lock.close(key.private(), key.public_key(), closure),
        }
    }
}

/// What signs a change of the group on this host.
pub(super) struct Hand {
    by: By,
    /// What opens a sealed owner key, and nothing else: an admin may get a lock of
    /// its own on it.
    pub inner: Option<StoreKey>,
}

enum By {
    Key(Box<OwnerKey>),
    Chip { reference: Vec<u8>, public: Vec<u8> },
}

/// How far a change came before the chip is asked.
enum First<T, E> {
    Done(T),
    /// The bytes to sign, and what comes after.
    Awaits(Zeroizing<Vec<u8>>, E),
}

impl Inner {
    /// The owner key of a group that comes to this device: born in its chip, or
    /// `sealed`, when the person wants that or the chip makes none.
    pub(super) fn new_owner(self: &Arc<Self>, sealed: bool) -> Result<NewOwner, api::Error> {
        let made = if sealed { Err("the person asked for that".to_owned()) } else { self.place.chip() };
        let made = made.map(|chip| self.new_key(chip));
        let why = match made {
            Ok(Ok(key)) => return Ok(NewOwner::InChip(key)),
            Ok(Err(ChipError::Failed(e))) => return Err(e),
            Ok(Err(ChipError::Unsupported(why))) | Err(why) => why,
        };
        self.without_chip(&why);
        NewOwner::sealed()
    }

    /// Says why the owner key of a new group is not in the chip.
    pub(super) fn without_chip(&self, why: &str) {
        (self.setup.log)(&cbb_core::said!("the owner key is sealed, and not in the security chip: {}", why));
    }

    fn new_key(self: &Arc<Self>, chip: Arc<dyn OwnerChip>) -> Result<NewKey, ChipError> {
        // Nothing is erased while the chip has a key that nobody named yet.
        let mut needed = lock(&self.chip_keys);
        let key = chip.make()?;
        needed.new.push(key.reference.clone());
        Ok(NewKey { chip, key, engine: Arc::downgrade(self) })
    }

    /// The record of the group owner names this key of the chip, or none; None:
    /// nobody can tell. What the chip has beside goes.
    pub(super) fn keeps_key(&self, kept: Option<Option<Vec<u8>>>) {
        let mut needed = lock(&self.chip_keys);
        needed.kept = kept;
        if let Ok(chip) = self.place.chip() {
            needed.tidy(&*chip);
        }
    }

    /// Takes the question of the chip from the screen.
    pub(super) fn unasks(&self) {
        if let Ok(chip) = self.place.chip() {
            chip.cancel();
        }
    }

    /// What signs a change here. A sealed key opens for it; the person may take a
    /// while to confirm that, and the app asks for other things meanwhile.
    pub(super) fn hand(&self) -> Result<Hand, api::Error> {
        let vault = self.place.owner()?;
        let safe = self.safe()?;
        if let Some((reference, public)) = safe.chip_key() {
            return Ok(Hand { by: By::Chip { reference: reference.to_vec(), public: public.to_vec() }, inner: None });
        }
        let Open { key, inner } = safe.open(&*vault)?;
        Ok(Hand { by: By::Key(Box::new(key)), inner: Some(inner) })
    }

    /// Has the owner key of `hand` sign what `begins` asks for, and does `ends`
    /// with what came of it, on the group's thread. While the chip asks the person
    /// the group goes on.
    pub(super) fn signed<T: Send + 'static>(
        self: &Arc<Self>,
        hand: Hand,
        begins: impl FnOnce(&mut Member<'_>, u64, Box<dyn Signer>) -> Result<(), BusError> + Send + 'static,
        ends: impl FnOnce(&mut Member<'_>, &show::Names, Result<(), api::Error>) -> Result<T, api::Error> + Send + 'static,
    ) -> Result<T, api::Error> {
        let (signer, chip): (Box<dyn Signer>, _) = match hand.by {
            By::Key(key) => (key, None),
            By::Chip { reference, public } => {
                let chip = self.place.chip().map_err(|why| api::Error::from(ChipError::lost(why)))?;
                (Box::new(InChip::new(&public)), Some((chip, reference)))
            }
        };
        let first = self.ask(move |m, now, names| match (begins(m, now, signer), m.to_sign()) {
            (Err(BusError::Awaits), Some(content)) => First::Awaits(Zeroizing::new(content.to_vec()), ends),
            (done, _) => First::Done(ends(m, names, done.map_err(|e| bus_error(&e)))),
        })?;
        let (content, ends) = match first {
            First::Done(done) => return done,
            First::Awaits(content, ends) => (content, ends),
        };
        let (chip, reference) = chip.ok_or_else(|| error::bug("owner/chip", "a key that is here waits"))?;
        let (signature, no) = match chip.sign(&reference, &content, Purpose::Change) {
            Ok(s) => (Some(s), None),
            Err(e) => (None, Some(api::Error::from(e))),
        };
        self.ask(move |m, now, names| {
            let done = m.owner_signs(now, signature.as_deref()).map_err(|e| bus_error(&e));
            ends(m, names, no.map_or(done, Err))
        })?
    }
}
