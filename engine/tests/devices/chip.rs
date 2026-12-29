// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A security chip in memory that makes owner keys: real ones, so that the bus
//! checks their signatures.

use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use cbb_core::bus::node::Signer as _;
use cbb_core::bus::owner::OwnerKey;
use cbb_engine::cpb::chip::{ChipError, ChipKey, OwnerChip, Purpose};

/// What comes of a signature.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Says {
    #[default]
    Yes,
    /// The person does not confirm it.
    No,
    /// The chip lost the key.
    Lost,
    /// It does not work now.
    Now,
    /// The chip cannot do it at all.
    Never,
    /// A signature over something else.
    Bad,
    /// The person thinks, until [`FakeChip::says`] says what they do.
    Waits,
}

#[derive(Default)]
struct Inside {
    keys: Vec<(Vec<u8>, OwnerKey)>,
    made: u8,
    makes: Says,
    says: Says,
    asked: Vec<Purpose>,
    cancelled: bool,
}

#[derive(Clone, Default)]
pub struct FakeChip(Arc<(Mutex<Inside>, Condvar)>);

impl FakeChip {
    /// What comes of the next keys.
    pub fn makes(&self, makes: Says) {
        self.0.0.lock().unwrap().makes = makes;
    }

    /// What comes of the signatures from now on, one that waits too.
    pub fn says(&self, says: Says) {
        self.0.0.lock().unwrap().says = says;
        self.0.1.notify_all();
    }

    /// What it was asked to sign for since the last time.
    pub fn asked(&self) -> Vec<Purpose> {
        std::mem::take(&mut self.0.0.lock().unwrap().asked)
    }

    /// Whether the person sees a question.
    pub fn waits(&self) -> bool {
        let inside = self.0.0.lock().unwrap();
        inside.says == Says::Waits && !inside.asked.is_empty()
    }

    /// How many keys it has.
    pub fn keys(&self) -> usize {
        self.0.0.lock().unwrap().keys.len()
    }

    /// The private parts, which are nowhere else.
    pub fn private(&self) -> Vec<Vec<u8>> {
        self.0.0.lock().unwrap().keys.iter().map(|(_, k)| k.private().to_vec()).collect()
    }
}

fn error(says: Says) -> Result<(), ChipError> {
    Err(match says {
        Says::Yes | Says::Bad | Says::Waits => return Ok(()),
        Says::No => ChipError::declined(),
        Says::Lost => ChipError::lost("no such key"),
        Says::Now => ChipError::now("the chip is busy"),
        Says::Never => ChipError::Unsupported("the chip is old".into()),
    })
}

impl OwnerChip for FakeChip {
    fn make(&self) -> Result<ChipKey, ChipError> {
        let mut inside = self.0.0.lock().unwrap();
        error(inside.makes)?;
        let key = OwnerKey::random().unwrap();
        inside.made += 1;
        let made = ChipKey { reference: vec![inside.made; 40], public: key.public_key().to_vec() };
        inside.keys.push((made.reference.clone(), key));
        Ok(made)
    }

    fn sign(&self, reference: &[u8], content: &[u8], purpose: Purpose) -> Result<Vec<u8>, ChipError> {
        let mut inside = self.0.0.lock().unwrap();
        inside.asked.push(purpose);
        inside.cancelled = false;
        while inside.says == Says::Waits && !inside.cancelled {
            let (lock, late) = self.0.1.wait_timeout(inside, Duration::from_secs(60)).unwrap();
            assert!(!late.timed_out(), "nobody answers");
            inside = lock;
        }
        if inside.cancelled {
            return Err(ChipError::declined());
        }
        let says = inside.says;
        error(says)?;
        let Some((_, key)) = inside.keys.iter_mut().find(|(r, _)| r == reference) else {
            return Err(ChipError::lost("no such key"));
        };
        let other = [content, b"!"].concat();
        key.begin(1, "a test", if says == Says::Bad { &other } else { content });
        Ok(key.ready().unwrap().1.unwrap())
    }

    fn cancel(&self) {
        self.0.0.lock().unwrap().cancelled = true;
        self.0.1.notify_all();
    }

    fn keep_only(&self, references: &[Vec<u8>]) {
        self.0.0.lock().unwrap().keys.retain(|(r, _)| references.contains(r));
    }
}
