// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! SLH-DSA-SHA2-128s against NIST's known answers
//! (testdata/slhdsa/acvp-sha2-128s.json): each signature verifies or not as
//! NIST says, and no changed input does.

use serde_json::Value;

fn vectors() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../testdata/slhdsa/acvp-sha2-128s.json");
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn unhex(v: &Value) -> Vec<u8> {
    let s = v.as_str().unwrap();
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

#[test]
fn verification_answers_as_nist_says() {
    let v = vectors();
    let cases = v["sigver"].as_array().unwrap();
    assert!(cases.iter().any(|t| t["valid"] == true) && cases.iter().any(|t| t["valid"] == false));
    for t in cases {
        let got = cbb_core::slhdsa::verify(
            &unhex(&t["pk"]),
            &unhex(&t["message"]),
            &unhex(&t["signature"]),
            &unhex(&t["context"]),
        );
        assert_eq!(got, t["valid"].as_bool().unwrap(), "tc {} {}", t["tc"], t["reason"]);
    }
}

/// A changed input: its name, key, message, signature and context.
type Changed = (String, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>);

/// The changed inputs: a bit flipped in the key (first and last byte), the
/// message (first and last byte), the signature (R, the first FORS byte, the
/// last byte); the signature a byte short and a byte long; the key a byte
/// short; the context a byte longer. Every one is refused, the unchanged one
/// taken.
fn changed(pk: &[u8], msg: &[u8], sig: &[u8], ctx: &[u8]) -> Vec<Changed> {
    let flip = |b: &[u8], i: usize, bit: u8| {
        let mut b = b.to_vec();
        b[i] ^= 1 << bit;
        b
    };
    let mut out = Vec::new();
    let mut push =
        |name: &str, p: Vec<u8>, m: Vec<u8>, s: Vec<u8>, c: Vec<u8>| out.push((name.to_string(), p, m, s, c));
    push("key first bit", flip(pk, 0, 0), msg.to_vec(), sig.to_vec(), ctx.to_vec());
    push("key last bit", flip(pk, pk.len() - 1, 7), msg.to_vec(), sig.to_vec(), ctx.to_vec());
    if !msg.is_empty() {
        push("message first bit", pk.to_vec(), flip(msg, 0, 0), sig.to_vec(), ctx.to_vec());
        push("message last bit", pk.to_vec(), flip(msg, msg.len() - 1, 7), sig.to_vec(), ctx.to_vec());
    }
    push("signature R", pk.to_vec(), msg.to_vec(), flip(sig, 0, 0), ctx.to_vec());
    push("signature FORS", pk.to_vec(), msg.to_vec(), flip(sig, 16, 3), ctx.to_vec());
    push("signature last bit", pk.to_vec(), msg.to_vec(), flip(sig, sig.len() - 1, 7), ctx.to_vec());
    push("signature a byte short", pk.to_vec(), msg.to_vec(), sig[..sig.len() - 1].to_vec(), ctx.to_vec());
    let mut long = sig.to_vec();
    long.push(0);
    push("signature a byte long", pk.to_vec(), msg.to_vec(), long, ctx.to_vec());
    push("key a byte short", pk[..pk.len() - 1].to_vec(), msg.to_vec(), sig.to_vec(), ctx.to_vec());
    let mut c = ctx.to_vec();
    c.push(0x5a);
    push("context a byte longer", pk.to_vec(), msg.to_vec(), sig.to_vec(), c);
    out
}

#[test]
fn every_changed_input_is_refused() {
    let v = vectors();
    let valid =
        v["sigver"].as_array().unwrap().iter().filter(|t| t["valid"] == true).chain(v["siggen"].as_array().unwrap());
    let mut n = 0;
    for t in valid {
        let (pk, msg, sig, ctx) = (unhex(&t["pk"]), unhex(&t["message"]), unhex(&t["signature"]), unhex(&t["context"]));
        assert!(cbb_core::slhdsa::verify(&pk, &msg, &sig, &ctx), "tc {}", t["tc"]);
        for (name, p, m, s, c) in changed(&pk, &msg, &sig, &ctx) {
            assert!(!cbb_core::slhdsa::verify(&p, &m, &s, &c), "tc {} {name}", t["tc"]);
            n += 1;
        }
    }
    assert!(n >= 90, "{n}");
}
