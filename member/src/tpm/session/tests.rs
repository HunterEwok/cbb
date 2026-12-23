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

const PASSWORD: &[u8] = b"a password";
const CALLER: u8 = 0x10;
const TPM: u8 = 0x30;

fn begun() -> Session {
    let own = SecretKey::from_slice(&seq::<32>(1)).unwrap();
    let parent = SecretKey::from_slice(&seq::<32>(0x41)).unwrap();
    let (point, salt) = salt_with(&own, &parent.public_key());
    assert_eq!(point, own.public_key().to_sec1_point(false));
    assert_eq!(hex(&salt[..]), "980a9d4927e37dbf80fb9b59cabd3c523cb5c169cd7981652f7fbd8664ac0661");
    Session::new(0x0200_0000, &salt, seq(CALLER), seq(TPM), PASSWORD)
}

#[test]
fn the_session_has_the_key_that_another_program_computes() {
    let s = begun();
    let (key, password) = s.value.split_at(32);
    assert_eq!(hex(key), "1b8bd39ad517f1403341132f0fbce552e8bf0571964056698ad7f41f1a793b95");
    assert_eq!(password, PASSWORD);
}

#[test]
fn a_command_is_encrypted_and_signed() {
    let mut s = begun();
    s.next(seq(0x50));
    // Two blocks and a part of the third.
    let mut data = seq::<40>(0x80);
    s.hide(&mut data).unwrap();
    assert_eq!(hex(&data), "aa64b5a89ad1920ac6e623b823f9df0a57a0643d0cb9aa07ed80e8662b69c6fb860fd24c214825f4");
    let mac = s.sign(&seq(0xA0), 0x21);
    assert_eq!(hex(&mac), "83162470409e4894b13aa866bd89f414fd889a016c2f8bf672e301f5b2f0dcee");
}

/// The answer to the command above, from the chip's nonce 0x70.
const ANSWER: &str = "3c2aa96fa30c8cba5772d4400f49abb5c1c805eb5661f4aefd8e44bd017e555750d910a7e6fbe1a4";
const ANSWER_MAC: &str = "876858dd1773932a659cd902b549d0634bcc63f0da6397a9963f218ed478cacc";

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
