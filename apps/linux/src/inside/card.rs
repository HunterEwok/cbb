// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The YubiKey in this computer, through the smart card service of the system
//! (pcscd), whose socket a sandbox lets in. What the card knows, as the PIN
//! that the person gave, lives as long as the connection, so that stays open
//! between the calls of one piece of work.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use cbb_member::piv::{self, Card};

const IDLE: Duration = Duration::from_secs(30);

type Open = Option<(Box<dyn Card>, Instant)>;

#[derive(Default)]
pub struct Yubikey(Arc<Mutex<Open>>);

impl Yubikey {
    /// The answer of the card.
    pub fn transmit(&self, apdu: &[u8]) -> Result<Vec<u8>, String> {
        let mut open = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if open.is_none() {
            let card = piv::one_piv_card().map_err(|e| e.for_log())?;
            *open = Some((card, Instant::now()));
            let left = self.0.clone();
            std::thread::spawn(move || leaves(&left));
        }
        let (card, used) = open.as_mut().ok_or("no card")?;
        *used = Instant::now();
        let answer = card.transmit(apdu);
        if answer.is_err() {
            *open = None;
        }
        answer.map_err(|e| e.for_log())
    }
}

/// Lets the card go once nothing asked it for a while.
fn leaves(card: &Mutex<Open>) {
    loop {
        let waits = {
            let mut open = card.lock().unwrap_or_else(PoisonError::into_inner);
            let Some((_, used)) = open.as_ref() else { return };
            let waits = IDLE.saturating_sub(used.elapsed());
            if waits.is_zero() {
                *open = None;
                return;
            }
            waits
        };
        std::thread::sleep(waits);
    }
}

#[cfg(test)]
mod tests;
