// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Restoring a group with its recovery key on a device that is in no group
//! (docs/protocol.md, section 6, "Restoring with the recovery key"; format
//! section 11.5). The device dials any member of the group on the member
//! port with a fresh member key, which no record names, and sends `ask`
//! first in place of an intro: the recovery key's first half, K1, and its
//! signature over both TLS keys' hashes. A member whose group has that K1
//! answers with the whole set in a Welcome (`set`, then its parts as
//! `records` messages, as a joiner's); the device checks it against both
//! halves of its recovery key ([`Welcome::check_restore`]), writes the
//! change of root to a new root key of its own, with its own device record
//! signed by that key (rule 33), and sends it in a `records` message. The
//! member keeps it as it keeps any change of root, answers `done`, and the
//! device starts as the group's root. Nothing but the recovery key admits
//! the device: the member gives the records only to a key that proves K1,
//! and the change counts only with both halves' signatures.

use alloc::vec::Vec;

use crate::error::Error;
use crate::format::{Rule, Value, cbor, frame, sig};
use crate::identity::ExternalKey;
use crate::records::key::{self as rkey, Key, KeyHash, Recovery};

use super::welcome::Welcome;

/// The device asks a member for the group's set (t 33).
pub const T_ASK: u64 = 33;
/// The member's Welcome with the set (t 34); its parts follow as t 5.
pub const T_SET: u64 = 34;
/// The member kept the change of root (t 35).
pub const T_DONE: u64 = 35;

pub const RULE_SHAPE: Rule = Rule::field("restore/shape");
pub const RULE_KEY: Rule = Rule::field("restore/ask/k1");
pub const RULE_SIG: Rule = Rule::field("restore/ask/sig");
pub const RULE_WELCOME: Rule = Rule::field("restore/set/welcome");

/// The signed data of `ask`: the asker's member key hash, then the
/// member's, both from the TLS handshake, so the proof is of this
/// connection's two ends and no other.
fn ask_data(asker: &KeyHash, member: &KeyHash) -> [u8; 64] {
    let mut d = [0u8; 64];
    d[..32].copy_from_slice(&asker.0);
    d[32..].copy_from_slice(&member.0);
    d
}

/// Message `ask` as a frame: field 2 K1, field 3 K1's signature (`cbb
/// restore ask v1`) over the asker's and the member's key hashes.
pub fn ask(k1: &dyn ExternalKey, asker: &KeyHash, member: &KeyHash) -> Result<Vec<u8>, Error> {
    let s = rkey::sign_es256(k1, sig::LABEL_RESTORE, &ask_data(asker, member))?;
    let point = k1.public();
    let m = Value::Map(alloc::vec![
        (frame::FIELD_T, Value::Uint(T_ASK)),
        (2, Value::Array(alloc::vec![Value::Uint(crate::format::Alg::Es256.number()), Value::Bytes(&point)])),
        (3, Value::Bytes(&s)),
    ]);
    Ok(frame::write(&m))
}

/// The type of a message (the frame without its length), if it reads.
pub fn type_of(msg: &[u8]) -> Option<u64> {
    cbor::decode(msg).ok()?.get(frame::FIELD_T).and_then(Value::as_uint)
}

/// Checks message `ask` on the member's side: K1 must be the group's
/// (`recovery`), and its signature over the two TLS keys' hashes must hold.
pub fn check_ask(msg: &[u8], recovery: &Recovery, asker: &KeyHash, member: &KeyHash) -> Result<(), Rule> {
    let (t, v) = crate::msg::read(msg)?;
    if t != T_ASK {
        return Err(RULE_SHAPE);
    }
    let k1 = crate::format::Key::from_value(v.get(2).ok_or(RULE_KEY)?).map_err(|_| RULE_KEY)?;
    let s = v.get(3).and_then(Value::as_bytes).ok_or(RULE_SIG)?;
    if !crate::secret::ct_eq(k1.public, recovery.k1.public()) {
        return Err(RULE_KEY);
    }
    rkey::verify_es256(&Key::es256(k1.public.to_vec()), sig::LABEL_RESTORE, &ask_data(asker, member), s)
        .map_err(|_| RULE_SIG)
}

/// Message `set` as a frame: field 2 the Welcome.
pub fn set_message(w: &Welcome) -> Vec<u8> {
    let enc = w.encode();
    let welcome = cbor::decode(&enc).unwrap_or(Value::Map(Vec::new()));
    frame::write(&Value::Map(alloc::vec![(frame::FIELD_T, Value::Uint(T_SET)), (2, welcome)]))
}

/// The Welcome of message `set` (the frame without its length).
pub fn read_set(msg: &[u8]) -> Result<Welcome, Rule> {
    let (t, v) = crate::msg::read(msg)?;
    if t != T_SET {
        return Err(RULE_SHAPE);
    }
    let w = v.get(2).ok_or(RULE_WELCOME)?;
    Welcome::decode(&w.encode())
}

/// Message `done` as a frame.
pub fn done_message() -> Vec<u8> {
    frame::write(&Value::Map(alloc::vec![(frame::FIELD_T, Value::Uint(T_DONE))]))
}

/// Whether a message (the frame without its length) is `done`.
pub fn is_done(msg: &[u8]) -> bool {
    matches!(crate::msg::read(msg), Ok((T_DONE, _)))
}

#[cfg(test)]
mod tests;
