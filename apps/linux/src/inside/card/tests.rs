// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use cbb_member::piv::Card;

use super::*;

/// A card that gives back what it got, until it breaks.
struct Echo(u32);

impl Card for Echo {
    fn transmit(&mut self, apdu: &[u8]) -> cbb_member::error::Result<Vec<u8>> {
        self.0 -= 1;
        if self.0 == 0 { Err(cbb_member::error::Error::msg("the reader went")) } else { Ok(apdu.to_vec()) }
    }
}

fn open(card: Echo, used: Instant) -> Yubikey {
    Yubikey(Arc::new(Mutex::new(Some((Box::new(card), used)))))
}

#[test]
fn a_card_that_broke_is_opened_anew() {
    let yubikey = open(Echo(3), Instant::now());
    assert_eq!(yubikey.transmit(&[1]).unwrap(), [1]);
    assert_eq!(yubikey.transmit(&[2]).unwrap(), [2]);
    assert!(yubikey.transmit(&[3]).unwrap_err().contains("the reader went"));
    assert!(yubikey.0.lock().unwrap().is_none());
    // Nobody waits for one that is gone.
    leaves(&yubikey.0);
}

#[test]
fn a_card_that_nobody_asks_is_let_go() {
    let long_ago = Instant::now().checked_sub(IDLE).expect("the computer runs that long");
    let yubikey = open(Echo(9), long_ago);
    leaves(&yubikey.0);
    assert!(yubikey.0.lock().unwrap().is_none());
}
