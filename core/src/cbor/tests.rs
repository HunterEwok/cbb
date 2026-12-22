// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The vectors in testdata/cbor, and that everything a reader takes has
//! exactly one form.

use std::path::PathBuf;
use std::string::String;
use std::vec::Vec;

use serde_json::Value as Json;

use super::*;

fn vectors() -> Vec<Json> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../testdata/cbor/vectors.json");
    serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap()
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

fn s<'a>(v: &'a Json, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_else(|| panic!("no {k} in {v}"))
}

/// Whatever `decode` takes, `encode` gives back to the byte.
fn one_form(b: &[u8]) {
    if let Ok(v) = decode(b) {
        assert_eq!(v.encode(), b);
    }
}

/// The value in diagnostic notation: integers in decimal, bytes as
/// `h'…'`, text as a JSON string, `[…]` and `{k: v, …}`.
fn diag(v: &Value<'_>) -> String {
    let mut s = String::new();
    write_diag(&mut s, v);
    s
}

fn write_diag(s: &mut String, v: &Value<'_>) {
    match v {
        Value::Uint(n) => s.push_str(&format!("{n}")),
        Value::Bytes(b) => {
            s.push_str("h'");
            hex(s, b);
            s.push('\'');
        }
        Value::Text(t) => json_string(s, t),
        Value::Array(a) => {
            s.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                write_diag(s, x);
            }
            s.push(']');
        }
        Value::Map(m) => {
            s.push('{');
            for (i, (k, x)) in m.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                s.push_str(&format!("{k}: "));
                write_diag(s, x);
            }
            s.push('}');
        }
    }
}

fn hex(s: &mut String, b: &[u8]) {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    for c in b {
        for d in [c >> 4, c & 15] {
            s.push(char::from(DIGITS.get(usize::from(d)).copied().unwrap_or(b'0')));
        }
    }
}

fn json_string(s: &mut String, t: &str) {
    s.push('"');
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            '\u{8}' => s.push_str("\\b"),
            '\u{c}' => s.push_str("\\f"),
            c if crate::names::is_hidden(c) => s.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => s.push(c),
        }
    }
    s.push('"');
}

#[test]
fn the_vectors() {
    for t in &vectors() {
        let b = unhex(s(t, "hex"));
        let got = decode(&b);
        if t["valid"].as_bool().unwrap() {
            let v = got.unwrap_or_else(|r| panic!("{}: refused by {r}", s(t, "name")));
            assert_eq!(v.encode(), b, "{}: one encoding", s(t, "name"));
            assert_eq!(diag(&v), s(t, "diag"), "{}", s(t, "name"));
        } else {
            assert_eq!(got.err().map(Rule::name), Some(s(t, "rule")), "{}", s(t, "name"));
        }
    }
}

#[test]
fn deep_and_wide_inputs_are_refused_quickly() {
    // A count over the limit is refused before any element is read.
    assert_eq!(decode(&[0x9a, 0, 1, 0, 0]), Err(Rule::COUNT));
    assert_eq!(decode(&[0xba, 0, 1, 0, 0]), Err(Rule::COUNT));
    assert_eq!(decode(&[0x5b, 0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]), Err(Rule::TRUNCATED));
    // Map key 65535 is the last one allowed.
    assert!(decode(&[0xa1, 0x19, 0xff, 0xff, 0x00]).is_ok());
    // 4096 elements are allowed, and 65 535, the profile's count.
    let mut a = vec![0x99, 0x10, 0x00];
    a.extend(std::iter::repeat_n(0u8, 4096));
    assert!(decode(&a).is_ok());
    let mut a = vec![0x99, 0xff, 0xff];
    a.extend(std::iter::repeat_n(0u8, 65_535));
    assert!(decode(&a).is_ok());
}

/// A document holds at most `MAX_ITEMS` items in all, however they are
/// spread over its containers, so what a reader holds of it is bounded by
/// that count and not by its bytes: two arrays of 40 000 one-byte items
/// each, within every container's own count, are refused.
#[test]
fn a_document_holds_a_bounded_number_of_items() {
    let mut a = vec![0x82];
    for _ in 0..2 {
        a.extend([0x99, 0x9c, 0x40]);
        a.extend(std::iter::repeat_n(0u8, 40_000));
    }
    assert_eq!(decode(&a), Err(Rule::COUNT));
    // The same items in one container of the profile's count still read.
    let mut a = vec![0x82, 0x99, 0x9c, 0x40];
    a.extend(std::iter::repeat_n(0u8, 40_000));
    a.extend([0x99, 0x61, 0xa8]);
    a.extend(std::iter::repeat_n(0u8, 25_000));
    assert!(decode(&a).is_ok(), "65 003 items in all");
}

/// An owned value for the property tests.
#[derive(Clone, Debug)]
enum Tree {
    Uint(u64),
    Bytes(Vec<u8>),
    Text(String),
    Array(Vec<Tree>),
    Map(std::collections::BTreeMap<u16, Tree>),
}

impl Tree {
    fn value(&self) -> Value<'_> {
        match self {
            Tree::Uint(n) => Value::Uint(*n),
            Tree::Bytes(b) => Value::Bytes(b),
            Tree::Text(t) => Value::Text(t),
            Tree::Array(a) => Value::Array(a.iter().map(Tree::value).collect()),
            Tree::Map(m) => Value::Map(m.iter().map(|(k, v)| (*k, v.value())).collect()),
        }
    }
}

fn tree() -> impl proptest::strategy::Strategy<Value = Tree> {
    use proptest::prelude::*;
    let leaf = prop_oneof![
        prop_oneof![0..30u64, 0..70_000u64, 0..=MAX_INT].prop_map(Tree::Uint),
        proptest::collection::vec(any::<u8>(), 0..300).prop_map(Tree::Bytes),
        ".{0,40}".prop_map(Tree::Text),
    ];
    leaf.prop_recursive(7, 64, 8, |inner| {
        prop_oneof![
            proptest::collection::vec(inner.clone(), 0..30).prop_map(Tree::Array),
            proptest::collection::btree_map(prop_oneof![0..30u16, any::<u16>()], inner, 0..30).prop_map(Tree::Map),
        ]
    })
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(2000))]

    /// Any value of the profile written and read back is itself, and its
    /// encoding is the only one taken.
    #[test]
    fn values_round_trip(t in tree()) {
        let v = t.value();
        let b = v.encode();
        let back = decode(&b).unwrap();
        proptest::prop_assert_eq!(&back, &v);
        one_form(&b);
    }

    /// Random bytes never panic a reader, and whatever is taken has one form.
    #[test]
    fn random_bytes(b in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..512)) {
        one_form(&b);
    }

    /// The vectors with a byte changed, cut or added: whatever a reader
    /// still takes has one form.
    #[test]
    fn mutated_vectors(i in 0usize..1000, at in 0usize..100_000, byte in proptest::prelude::any::<u8>(), how in 0u8..4) {
        let c = vectors();
        let mut b = unhex(s(&c[i % c.len()], "hex"));
        if b.is_empty() { return Ok(()); }
        let at = at % b.len();
        match how {
            0 => b[at] = byte,
            1 => b[at] ^= 1 << (byte % 8),
            2 => b.truncate(at),
            _ => b.insert(at, byte),
        }
        one_form(&b);
    }
}
