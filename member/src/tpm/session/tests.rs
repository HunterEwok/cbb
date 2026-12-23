// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Known answers, computed with go-tpm's KDFa and KDFe and with the HMAC,
//! AES and P-256 of Go's standard library.

use super::*;

/// The bytes from `first` on.
fn seq<const N: usize>(first: u8) -> [u8; N] {
    std::array::from_fn(|i| first + i as u8)
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}

const CALLER: u8 = 0x10;
const TPM: u8 = 0x30;

/// The password of the object that the session authorizes.
fn password() -> [u8; 32] {
    seq(0x90)
}

fn begun() -> Session {
    let own = SecretKey::from_slice(&seq::<32>(1)).unwrap();
    let parent = SecretKey::from_slice(&seq::<32>(0x41)).unwrap();
    let (point, salt) = salt_with(&own, &parent.public_key());
    assert_eq!(point, own.public_key().to_sec1_point(false));
    assert_eq!(hex(&salt[..]), "980a9d4927e37dbf80fb9b59cabd3c523cb5c169cd7981652f7fbd8664ac0661");
    Session::new(0x0200_0000, &salt, seq(CALLER), seq(TPM), &password())
}

#[test]
fn the_session_has_the_key_that_another_program_computes() {
    let s = begun();
    let (key, after) = s.value.split_at(32);
    assert_eq!(hex(key), "1b8bd39ad517f1403341132f0fbce552e8bf0571964056698ad7f41f1a793b95");
    assert_eq!(after, password());
}

#[test]
fn a_command_is_encrypted_and_signed() {
    let mut s = begun();
    s.next(seq(0x50));
    // Two blocks and a part of the third.
    let mut data = seq::<40>(0x80);
    s.hide(&mut data).unwrap();
    assert_eq!(hex(&data), "bcbec868b7bf13844d57d073764b77c505cb328d54a181ebc8f89e2503df99ccd81efabc138ee1c0");
    let mac = s.sign(&seq(0xA0), 0x21);
    assert_eq!(hex(&mac), "36dd5e5a442b48981f13c9b55bbe0c404e2af1fd4366a0e900f00ed8ca365d47");
}

/// The answer to the command above, from the chip's nonce 0x70.
const ANSWER: &str = "338f9dfca364e1e2ffc188c6f8060ac940146e0822f42f6c60a0216e3d3e03774420f196d55c472c";
const ANSWER_MAC: &str = "6dc39543d793ceb1b53b10072eb244f5bfe52f8d220c4998ea770786a417b5f9";

fn bytes(hex: &str) -> Vec<u8> {
    (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect()
}

#[test]
fn an_answer_is_checked_and_decrypted() {
    let mut s = begun();
    s.next(seq(0x50));
    assert!(s.check(&seq(0xC0), seq(0x70), 0x41, &bytes(ANSWER_MAC)));
    let mut data = bytes(ANSWER);
    s.show(&mut data).unwrap();
    assert_eq!(data, seq::<40>(0x80));
}

#[test]
fn whatever_differs_in_an_answer_is_refused() {
    let mac = bytes(ANSWER_MAC);
    let refused = |rp: [u8; 32], nonce, attributes, mac: &[u8]| {
        let mut s = begun();
        s.next(seq(0x50));
        !s.check(&rp, nonce, attributes, mac)
    };
    assert!(refused(seq(0xC1), seq(0x70), 0x41, &mac));
    assert!(refused(seq(0xC0), seq(0x71), 0x41, &mac));
    assert!(refused(seq(0xC0), seq(0x70), 0x01, &mac));
    assert!(refused(seq(0xC0), seq(0x70), 0x41, &mac[..31]));
    assert!(refused(seq(0xC0), seq(0x70), 0x41, &[]));
    for i in 0..mac.len() {
        let mut mac = mac.clone();
        mac[i] ^= 1;
        assert!(refused(seq(0xC0), seq(0x70), 0x41, &mac));
    }
    // An answer to an earlier command, which had another nonce.
    let mut s = begun();
    s.next(seq(0x51));
    assert!(!s.check(&seq(0xC0), seq(0x70), 0x41, &mac));
}

#[test]
fn each_salt_is_new() {
    let to = SecretKey::from_slice(&seq::<32>(0x41)).unwrap().public_key();
    let ((p, s), (q, t)) = (salt(&to), salt(&to));
    assert!(p != q && s != t);
}
