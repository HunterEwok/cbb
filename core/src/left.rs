// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A device's word that it left its group (D-153, format section 9.7,
//! label `cbb left v1`): signed with its own member key, the one thing a
//! device signs about the group that is not a record. Every member that
//! takes it keeps it beside the records (`RecordSet::take_left`), passes it
//! on to the peers it meets, and leaves the device out of the group from
//! then on: its device and keys count as removed, though no root or admin
//! signed a removal. A device may say it of itself only, and the group's
//! root device never does: it leaves only when no other device is left.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::error::Error;
use crate::format::cbor::{self, Value};
use crate::format::envelope::{self, Envelope};
use crate::format::{Rule, frame, sig};
use crate::identity::ExternalKey;
use crate::records::eval::State;
use crate::records::key::{self as rkey, DeviceId, GroupId, Key, KeyHash};

/// The message type of a device's word that it left.
pub const T_LEFT: u64 = crate::msg::member::T_LEFT;
/// A body's ceiling.
pub const MAX_LEFT: usize = 256;

pub const RULE_TYPE: Rule = Rule::field("left/type");
pub const RULE_GROUP: Rule = Rule::field("left/group");
pub const RULE_SIGNER: Rule = Rule::field("left/signer");
pub const RULE_TIME: Rule = Rule::field("left/time");

const FIELDS: [u16; 4] = [1, 2, 3, 6];

/// A device's word read and checked.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Left {
    pub group: GroupId,
    /// The key hash of the device's member key.
    pub signer: KeyHash,
    /// The device's clock when it left, for display.
    pub time_ms: u64,
}

impl Left {
    /// The ID of the device that left: the first 16 bytes of its member
    /// key's hash.
    pub fn device(&self) -> DeviceId {
        self.signer.id()
    }
}

/// Signs the word of the device whose member key is member.
pub fn sign(member: &dyn ExternalKey, group: &GroupId, time_ms: u64) -> Result<Vec<u8>, Error> {
    let signer = Key::es256(member.public()).hash();
    let m: Vec<(u16, Value<'_>)> = alloc::vec![
        (1, Value::Uint(1)),
        (2, Value::Bytes(&group.0)),
        (3, Value::Bytes(&signer.0)),
        (6, Value::Uint(time_ms.max(1))),
    ];
    let body = Value::Map(m).encode();
    let s = rkey::sign_es256(member, sig::LABEL_LEFT, &body)?;
    Ok(envelope::write(&body, &s, None))
}

fn fixed<const N: usize>(v: Option<&Value<'_>>, rule: Rule) -> Result<[u8; N], Rule> {
    v.and_then(Value::as_bytes).and_then(|b| b.try_into().ok()).ok_or(rule)
}

/// Reads a word's form: at most 256 bytes of body, no critical field this
/// version does not define (a word is never held), each field's row.
pub fn read(b: &[u8]) -> Result<(Left, Envelope<'_>), Rule> {
    let e = Envelope::parse_limited(b, MAX_LEFT)?;
    let m = &e.map;
    if m.as_map().unwrap_or(&[]).iter().any(|(k, _)| *k < 256 && !FIELDS.contains(k)) {
        return Err(Rule::FORM_CRITICAL);
    }
    if e.sig2.is_some() {
        return Err(Rule::field("env/shape"));
    }
    sig::check_form(e.sig)?;
    if m.get(1).and_then(Value::as_uint) != Some(1) {
        return Err(RULE_TYPE);
    }
    let group = DeviceId(fixed(m.get(2), RULE_GROUP)?);
    let signer = KeyHash(fixed(m.get(3), RULE_SIGNER)?);
    let time_ms = m.get(6).and_then(Value::as_uint).filter(|t| *t >= 1).ok_or(RULE_TIME)?;
    Ok((Left { group, signer, time_ms }, e))
}

/// Reads a word and checks it against the records' state before any word
/// is applied: of this group, signed by the member key of a device the
/// records list, which is not the root's device.
pub fn check(b: &[u8], state: &State) -> Result<Left, Rule> {
    let (left, e) = read(b)?;
    if left.group != state.group {
        return Err(RULE_GROUP);
    }
    let d = state.device_by_key(&left.signer).ok_or(RULE_SIGNER)?;
    if state.root_device == Some(d.id) {
        return Err(RULE_SIGNER);
    }
    e.verify(d.key.public(), sig::LABEL_LEFT)?;
    Ok(left)
}

/// Message `left` (t 32).
pub fn message(envelope: &[u8]) -> Result<Vec<u8>, Rule> {
    let v = cbor::decode(envelope)?;
    Ok(frame::write(&Value::Map(alloc::vec![(frame::FIELD_T, Value::Uint(T_LEFT)), (2, v)])))
}

/// The envelope a message `left` carries, read from the message's map (the
/// frame without its length).
pub fn of_message(msg: &[u8]) -> Result<Vec<u8>, Rule> {
    let (t, v, _) = crate::msg::read_noted(msg)?;
    if t != T_LEFT {
        return Err(Rule::field("left/shape"));
    }
    let env = v.as_map().and_then(|m| m.iter().find(|(k, _)| *k == 2)).map(|(_, v)| v.encode());
    env.ok_or(Rule::field("left/envelope"))
}

/// The words a member holds, by the device that left: each kept as it
/// came, to pass on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lefts(pub BTreeMap<DeviceId, (Left, Vec<u8>)>);

impl Lefts {
    /// Leaves out of state each device whose word it holds: its device
    /// goes, and its member and admin keys count as removed, so nothing is
    /// sealed to it, it is no hub, no admin of it commands, and no peer
    /// takes its connection. A word whose device the state no longer lists
    /// changes nothing.
    pub fn apply(&self, state: &mut State) {
        if self.0.is_empty() {
            return;
        }
        let mut gone: Vec<KeyHash> = Vec::new();
        state.devices.retain(|d| {
            if !self.0.contains_key(&d.id) || state.root_device == Some(d.id) {
                return true;
            }
            gone.push(d.key.hash());
            gone.extend(d.admin);
            false
        });
        if gone.is_empty() {
            return;
        }
        state.hubs.retain(|h| !self.0.contains_key(h));
        state.revoked.extend(gone);
        state.revoked.sort();
        state.revoked.dedup();
    }

    /// Keeps only the words whose device the state still lists or names:
    /// a device a root removed, whose records went, needs none.
    pub fn retain_named(&mut self, state: &State) {
        self.0.retain(|id, _| state.named.contains(id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::body::{RIGHT_READ, ROLE_MEMBER};
    use crate::testkit::{G, T0, k};

    /// D-153: a device's own word takes it out of the group for every
    /// member that holds it: its device goes, its keys count as removed,
    /// and an admin's key commands no more; the word survives a restart
    /// with the set, and comes back to nothing once the records lose the
    /// device.
    #[test]
    fn a_device_that_says_it_left_is_gone() {
        let mut g = G::new();
        g.device("laptop", ROLE_MEMBER, RIGHT_READ, |_| {});
        g.admin("mac", "mac admin");
        let word = sign(&k("laptop"), &g.gid, T0).unwrap();
        assert!(g.set.take_left(&word).unwrap());
        assert!(!g.set.take_left(&word).unwrap(), "held already");
        let st = g.state();
        assert!(st.device_by_key(&k("laptop").hash).is_none());
        assert!(st.revoked.contains(&k("laptop").hash));
        assert!(g.set.records_state().device_by_key(&k("laptop").hash).is_some(), "the records still list it");
        // An admin's device: its admin key commands no more.
        assert!(g.state().may_command(&k("mac admin").hash));
        let word = sign(&k("mac"), &g.gid, T0).unwrap();
        assert!(g.set.take_left(&word).unwrap());
        assert!(!g.state().may_command(&k("mac admin").hash));
        assert!(g.state().device_by_key(&k("mac").hash).is_none());
        // Kept with the set across a restart.
        let saved = crate::setfile::save(&g.set, None);
        let back = crate::setfile::load(&saved, None).unwrap();
        assert_eq!(back.state(), g.state());
        assert_eq!(back.lefts().count(), 2);
        let m = message(&word).unwrap();
        assert_eq!(of_message(&m[4..]).unwrap(), word);
    }

    /// Only a device the records list says it of itself: not one in no
    /// record, not the root's device, not a key in place of another's, not
    /// for another group.
    // refuses: left/signer, left/group
    #[test]
    fn only_a_listed_device_says_it_of_itself() {
        let mut g = G::new();
        g.device("laptop", ROLE_MEMBER, RIGHT_READ, |_| {});
        g.device("rootphone", ROLE_MEMBER, RIGHT_READ, |d| d.holds_root = true);
        let st = g.set.records_state();
        let stranger = sign(&k("stranger"), &g.gid, T0).unwrap();
        assert_eq!(check(&stranger, &st), Err(RULE_SIGNER));
        if st.root_device.is_some() {
            let root = sign(&k("rootphone"), &g.gid, T0).unwrap();
            assert_eq!(check(&root, &st), Err(RULE_SIGNER));
        }
        let other = sign(&k("laptop"), &k("x").key.device_id(), T0).unwrap();
        assert_eq!(check(&other, &st), Err(RULE_GROUP));
        // The laptop's body under another key's signature.
        let (left, _) = read(&sign(&k("laptop"), &g.gid, T0).unwrap()).unwrap();
        let body = Value::Map(alloc::vec![
            (1, Value::Uint(1)),
            (2, Value::Bytes(&left.group.0)),
            (3, Value::Bytes(&left.signer.0)),
            (6, Value::Uint(T0)),
        ])
        .encode();
        let forged = envelope::sign(&k("stranger").sk, sig::LABEL_LEFT, &body);
        assert!(check(&forged, &st).is_err());
        assert!(g.set.take_left(&forged).is_err());
        assert_eq!(g.set.lefts().count(), 0);
    }

    /// A message of another type carries no word of leaving.
    // refuses: left/shape
    #[test]
    fn another_message_is_no_left() {
        let other = Value::Map(alloc::vec![(frame::FIELD_T, Value::Uint(999))]).encode();
        assert_eq!(of_message(&other).err().map(|e| e.name()), Some("left/shape"));
    }

    // refuses: left/type, left/time, left/group
    #[test]
    fn left_rows() {
        let (gid, s) = ([1u8; 16], k("laptop").hash.0);
        let body = |extra: Vec<(u16, Value<'static>)>| {
            let mut f: Vec<(u16, Value<'_>)> =
                alloc::vec![(1, Value::Uint(1)), (2, Value::Bytes(&gid)), (3, Value::Bytes(&s)), (6, Value::Uint(T0))];
            for (n, v) in extra {
                f.retain(|(m, _)| *m != n);
                f.push((n, v));
            }
            f.sort_by_key(|(n, _)| *n);
            envelope::sign(&k("laptop").sk, sig::LABEL_LEFT, &Value::Map(f).encode())
        };
        assert!(read(&body(alloc::vec![])).is_ok());
        let pad: &'static [u8] = &[0; 300];
        for (name, extra, rule) in [
            ("type 2", alloc::vec![(1, Value::Uint(2))], RULE_TYPE),
            ("time 0", alloc::vec![(6, Value::Uint(0))], RULE_TIME),
            ("group of 15 bytes", alloc::vec![(2, Value::Bytes(&[0; 15]))], RULE_GROUP),
            ("a later critical field", alloc::vec![(10, Value::Uint(1))], Rule::FORM_CRITICAL),
            ("over 256 bytes", alloc::vec![(300, Value::Bytes(pad))], Rule::ENV_SIZE),
        ] {
            assert_eq!(read(&body(extra)).err().map(|e| e.name()), Some(rule.name()), "{name}");
        }
    }
}
