// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What keeps the keys of the group owner on a phone (docs/bus-owner.md): a
//! key of the system's hardware that serves only after the person confirms.
//! The app has it and asks the person; here is its way there.

use cbb_engine::cpb::disk::{Unopened, Vault, Wrapped};
use zeroize::Zeroizing;

use super::Host;

/// The word for it in [`Wrapped::by`].
const PERSON: &str = "person";
/// Room for what the app answers.
const ROOM: usize = 512;

pub struct Person(pub Host);

impl Person {
    fn ask(&self, open: bool, bytes: &[u8]) -> Result<Zeroizing<Vec<u8>>, Unopened> {
        let ask = self.0.owner.ok_or("the app keeps no key for the group owner")?;
        let mut out = Zeroizing::new([0; ROOM]);
        let mut len = 0;
        // SAFETY: the host's contract: it reads bytes.len() bytes, writes at
        // most ROOM bytes to out and their number to len, with its ctx.
        let did = unsafe { ask(self.0.ctx, i32::from(open), bytes.as_ptr(), bytes.len(), out.as_mut_ptr(), &mut len) };
        match did {
            0 => match out.get(..len).filter(|b| !b.is_empty()) {
                Some(b) => Ok(Zeroizing::new(b.to_vec())),
                None => Err(Unopened::Now(format!("the app answered {len} bytes"))),
            },
            1 => Err(Unopened::Declined),
            2 => Err(Unopened::Lost("the system has no such key".into())),
            e => Err(Unopened::Now(format!("the app answered {e}"))),
        }
    }
}

impl Vault for Person {
    /// Seals `key` and opens it once: a key that the hardware would not give
    /// back later must not come to own a group.
    fn wrap(&self, key: &[u8]) -> Result<Option<Wrapped>, Unopened> {
        let sealed = self.ask(false, key)?;
        if sealed.windows(key.len()).any(|w| w == key) {
            return Err("the app did not seal the key".into());
        }
        if self.ask(true, &sealed)?.as_slice() != key {
            return Err("the key does not open again as it was".into());
        }
        Ok(Some(Wrapped { by: PERSON.into(), key: sealed.to_vec() }))
    }

    fn unwrap(&self, wrapped: &Wrapped) -> Result<Zeroizing<Vec<u8>>, Unopened> {
        self.ask(true, &wrapped.key)
    }
}
