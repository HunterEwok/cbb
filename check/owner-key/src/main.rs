// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! check-signature PUBLIC MESSAGE SIGNATURE: the bus's own check of a
//! signature of the group owner, suite 0x0003. With no arguments it checks
//! itself with a key kept as bytes.

use cpb::codec::CipherSuite;
use cpb::crypto::{Signer, suite_crypto};
use cpb::owner_key::{make_owner_key_pair, owner_key_pair_lengths, sign_with_owner_key};

fn takes(public: &[u8], message: &[u8], signature: &[u8]) -> bool {
    let suite = suite_crypto(CipherSuite::from_value(3).unwrap()).unwrap();
    suite.verify(Signer::Owner, public, &[message], signature).is_ok()
}

fn main() {
    let f: Vec<Vec<u8>> = std::env::args().skip(1).map(|p| std::fs::read(p).unwrap()).collect();
    let (public, message, signature) = if f.is_empty() {
        let lengths = owner_key_pair_lengths(3).unwrap();
        let (mut private, mut public) = (vec![0; lengths.private_key], vec![0; lengths.public_key]);
        make_owner_key_pair(3, &[7; 64], &mut private, &mut public).unwrap();
        let mut signature = vec![0; 4627];
        sign_with_owner_key(3, &private, &[9; 64], b"message", &mut signature).unwrap();
        (public, b"message".to_vec(), signature)
    } else {
        (f[0].clone(), f[1].clone(), f[2].clone())
    };
    let mut other = message.clone();
    other[0] ^= 1;
    let good = takes(&public, &message, &signature) && !takes(&public, &other, &signature);
    println!("{}", if good { "the bus takes the signature" } else { "THE BUS REFUSES THE SIGNATURE" });
    std::process::exit(i32::from(!good));
}
