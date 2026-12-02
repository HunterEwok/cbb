// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The intro (format 11.4, design-no-certificates section 3): the first
//! message of a member whose key the peer does not know yet, such as a
//! device admitted a minute ago by an admin the peer has not heard from.
//! It carries the sender's own record and the records that prove it up to
//! the group's first root: the root changes, and for each signer on the way
//! the record that gave it its admin key. At most 32 records and 16 KiB,
//! and apart from them at most 64 recovery heads (format 11.4): a head's
//! second signature alone may pass 16 KiB.
//!
//! Sender and reader count one way, [`fits`]: by the bytes of each
//! record's envelope.
//!
//! The receiver checks every signature up to the root it holds, on a copy
//! of its set; only when the sender's key then stands as a member does it
//! keep them. Anything else closes the connection and keeps nothing.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use crate::format::{Rule, Value, cbor};
use crate::peer::{Standing, standing};
use crate::records::body::Kind;
use crate::records::set::{Added, RecordSet};
use crate::records::{KeyHash, Record, RecordId, State};

/// The most records an intro carries.
pub const MAX_RECORDS: usize = 32;
/// The most bytes its records take together.
pub const MAX_BYTES: usize = 16 * 1024;
/// The most recovery heads an intro carries, counted apart from
/// [`MAX_RECORDS`] and [`MAX_BYTES`]: one for each seq of the group's life
/// and one more, for the second head of a fork at one seq. At the widest
/// head the intro stays near 3.1 MiB, under the member frame.
pub const MAX_HEADS: usize = crate::records::body::MAX_RECOVERY as usize + 1;
/// The most bytes one head's envelope can take: its body, the envelope's
/// heads and signature, and K2's second signature.
pub(crate) const HEAD_BYTES: usize = crate::records::MAX_BODY
    .saturating_add(crate::records::ENVELOPE_ALLOWANCE)
    .saturating_add(crate::records::HEAD_SIG2_ALLOWANCE);
/// The largest frame an intro takes: every head at its widest and the
/// other records full, with room for the keys statement and the map. A
/// member reads a key it does not know yet to this bound, not to the
/// member frame.
pub const MAX_FRAME: usize = MAX_HEADS * HEAD_BYTES + MAX_BYTES + 64 * 1024;
// The widest intro fits the member frame.
const _: () = assert!(MAX_FRAME <= crate::format::frame::LIMIT_MEMBER);

pub const RULE_SHAPE: Rule = Rule::field("intro/shape");
pub const RULE_SIZE: Rule = Rule::field("intro/size");
/// A record of the intro that does not read (`Record::decode`).
pub const RULE_RECORD: Rule = Rule::field("intro/record");

/// Why an intro is refused; the connection closes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    /// More than 32 records or 16 KiB besides the heads, or more than 64
    /// heads.
    TooBig,
    /// A record that does not verify, of another group, or whose signer
    /// leads nowhere.
    Broken,
    /// With its records the sender's key is still not a member of the group.
    NotMember,
}

/// Whether records fit an intro, counted the one way sender and reader
/// share: the recovery heads apart, at most [`MAX_HEADS`]; the others at
/// most [`MAX_RECORDS`] and [`MAX_BYTES`] by the bytes of their envelopes.
pub fn fits(records: &[Record]) -> bool {
    let (mut heads, mut others, mut bytes) = (0usize, 0usize, 0usize);
    for r in records {
        if matches!(r.body().kind, Kind::Recovery { .. }) {
            heads = heads.saturating_add(1);
        } else {
            others = others.saturating_add(1);
            bytes = bytes.saturating_add(r.envelope().len());
        }
    }
    heads <= MAX_HEADS && others <= MAX_RECORDS && bytes <= MAX_BYTES
}

/// The records that lead from the group's first root to the device with
/// member key `device`: every recovery record the set holds (the root
/// changes), the device's counting records, and for each admin key that
/// signed one of them the counting record that named that key, up to the
/// roots.
pub fn chain(set: &RecordSet, state: &State, device: &KeyHash) -> BTreeSet<RecordId> {
    let order = set.in_dependency_order();
    // Every recovery record the set holds goes, a fork's two heads too: they
    // live outside the rooms, and a newcomer sees the fork its admitter saw.
    let mut out: BTreeSet<RecordId> =
        order.iter().filter(|r| matches!(r.body().kind, Kind::Recovery { .. })).map(|r| r.id()).collect();
    let records: Vec<&Record> = order.into_iter().filter(|r| state.counting.contains(&r.id())).collect();
    let mut signers: Vec<KeyHash> = Vec::new();
    for r in records.iter() {
        match &r.body().kind {
            Kind::Device(d) if &d.key.hash() == device => {
                out.insert(r.id());
                signers.push(r.body().signer);
            }
            _ => {}
        }
    }
    let mut seen: BTreeSet<KeyHash> = BTreeSet::new();
    while let Some(s) = signers.pop() {
        if !seen.insert(s) || state.roots.contains(&s) || set.root().hash() == s {
            continue;
        }
        for r in records.iter() {
            if let Kind::Device(d) = &r.body().kind
                && d.admin.as_ref().is_some_and(|a| a.hash() == s)
                && out.insert(r.id())
            {
                signers.push(r.body().signer);
            }
        }
    }
    out
}

/// The intro a member sends: its chain in dependency order, and its keys
/// statement.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Intro {
    pub records: Vec<Record>,
    pub keys: Option<Vec<u8>>,
}

impl Intro {
    /// The intro for the device with member key `own`.
    pub fn of(set: &RecordSet, state: &State, own: &KeyHash, keys: Option<Vec<u8>>) -> Result<Intro, Refusal> {
        let ids = chain(set, state, own);
        let records: Vec<Record> =
            set.in_dependency_order().into_iter().filter(|r| ids.contains(&r.id())).cloned().collect();
        let intro = Intro { records, keys };
        intro.check_size()?;
        Ok(intro)
    }

    fn check_size(&self) -> Result<(), Refusal> {
        if fits(&self.records) { Ok(()) } else { Err(Refusal::TooBig) }
    }

    /// The message (t = 8), unpadded: field 2 the record envelopes, field 3
    /// the statement.
    pub fn message(&self) -> Vec<u8> {
        let envs: Vec<Vec<u8>> = self.records.iter().map(Record::envelope).collect();
        let decoded: Vec<Value<'_>> = envs.iter().filter_map(|e| cbor::decode(e).ok()).collect();
        let keys = self.keys.as_ref().and_then(|k| cbor::decode(k).ok());
        let mut m = alloc::vec![(0u16, Value::Uint(super::T_INTRO)), (2, Value::Array(decoded))];
        if let Some(k) = keys {
            m.push((3, k));
        }
        Value::Map(m).encode()
    }

    /// The record envelopes and the statement of an intro message, before
    /// each record is read (`Record::decode`, the records' reader). Before
    /// the kinds are known it bounds the widest intro: every head and the
    /// others' 16 KiB; [`Intro::read`] then counts as the sender did.
    #[allow(clippy::type_complexity, reason = "the parts as they come")]
    pub fn envelopes(msg: &[u8]) -> Result<(Vec<Vec<u8>>, Option<Vec<u8>>), Rule> {
        let v = cbor::decode(msg)?;
        if v.get(0).and_then(Value::as_uint) != Some(super::T_INTRO) {
            return Err(RULE_SHAPE);
        }
        let arr = v.get(2).and_then(Value::as_array).ok_or(RULE_SHAPE)?;
        if arr.len() > MAX_RECORDS.saturating_add(MAX_HEADS) {
            return Err(RULE_SIZE);
        }
        let envs: Vec<Vec<u8>> = arr.iter().map(Value::encode).collect();
        let widest = MAX_HEADS.saturating_mul(HEAD_BYTES).saturating_add(MAX_BYTES);
        if envs.iter().map(Vec::len).fold(0, usize::saturating_add) > widest {
            return Err(RULE_SIZE);
        }
        Ok((envs, v.get(3).map(Value::encode)))
    }

    /// Reads an intro message: its envelopes, each record read with the
    /// records' reader (the signatures are checked by [`Intro::check`]).
    pub fn read(msg: &[u8]) -> Result<Intro, Rule> {
        let (envs, keys) = Intro::envelopes(msg)?;
        let records = envs.iter().map(|e| Record::decode(e).map_err(|_| RULE_RECORD)).collect::<Result<Vec<_>, _>>()?;
        if !fits(&records) {
            return Err(RULE_SIZE);
        }
        Ok(Intro { records, keys })
    }

    /// Checks an intro from the peer with key `peer` against the set the
    /// receiver holds: every record verifies up to the receiver's root, and
    /// with them the peer is a member. Returns the records to keep (those
    /// the set did not hold); the caller inserts them into its set.
    pub fn check(
        &self,
        set: &RecordSet,
        own: &crate::format::KeyHash,
        peer: &[u8; 65],
    ) -> Result<Vec<Record>, Refusal> {
        self.check_size()?;
        // Before any work on the set: the records end in the record of the
        // sender's key.
        let ends_in_peer =
            matches!(self.records.last().map(|r| &r.body().kind), Some(Kind::Device(d)) if d.key.public() == peer);
        if !ends_in_peer {
            return Err(Refusal::NotMember);
        }
        // The set's records are verified already: a copy, not a new set.
        let mut trial = set.clone();
        let mut new = Vec::new();
        for r in &self.records {
            match trial.insert(r.clone()) {
                Ok(Added::Stored) => new.push(r.clone()),
                Ok(Added::Known) => {}
                Ok(Added::NoRoom | Added::Waiting | Added::Halted | Added::Settled { .. }) | Err(_) => {
                    return Err(Refusal::Broken);
                }
            }
        }
        let state = trial.state();
        match standing(&state, own, peer) {
            Standing::Member(_) => Ok(new),
            _ => Err(Refusal::NotMember),
        }
    }
}

/// The most intros one address may send in a window.
pub const MAX_PER_WINDOW: u32 = 4;
/// The most intros one network (an IPv6 /64, an IPv4 /24, a home's whole
/// network) may send in a window: higher, so that one host cannot spend it
/// for the others.
pub const MAX_PER_NETWORK: u32 = 256;
/// The window.
pub const WINDOW_MS: u64 = 60_000;
/// The most addresses, and the most networks, a [`Limiter`] tracks at
/// once. When full, nobody counted gives way: the newcomers share one
/// count of their own, up to [`MAX_PER_NETWORK`] a window.
pub const MAX_ADDRESSES: usize = 256;

/// Counts intros per address and per network (an IPv6 /64, an IPv4 /24),
/// so that one host cannot make a member check intro after intro, nor fill
/// the table and keep everybody else out.
#[derive(Clone, Default, Debug)]
pub struct Limiter {
    addresses: BTreeMap<Vec<u8>, (u64, u32)>,
    networks: BTreeMap<Vec<u8>, (u64, u32)>,
}

/// Counts one more in `table` under `key` within the window, up to `max`;
/// whether it was allowed.
/// The key the newcomers past a full table share: no address is empty.
const OVERFLOW: &[u8] = &[];

/// Counts one more in `table` under `key` within the window, up to `max`;
/// the key it is counted under, or none when it is not allowed. A key new
/// to a full table counts under [`OVERFLOW`].
fn count(table: &mut BTreeMap<Vec<u8>, (u64, u32)>, key: &[u8], max: u32, now_ms: u64) -> Option<Vec<u8>> {
    table.retain(|_, (start, _)| now_ms.saturating_sub(*start) < WINDOW_MS);
    let (key, max) =
        if table.contains_key(key) || table.len() < MAX_ADDRESSES { (key, max) } else { (OVERFLOW, MAX_PER_NETWORK) };
    match table.get(key) {
        Some((_, n)) if *n >= max => None,
        _ => Some(key.to_vec()),
    }
}

fn add(table: &mut BTreeMap<Vec<u8>, (u64, u32)>, key: &[u8], now_ms: u64) {
    let e = table.entry(key.to_vec()).or_insert((now_ms, 0));
    e.1 = e.1.saturating_add(1);
}

impl Limiter {
    /// Whether an intro from `addr` at `now_ms` may be checked; it counts it.
    pub fn allow(&mut self, addr: core::net::IpAddr, now_ms: u64) -> bool {
        let (whole, net): (Vec<u8>, Vec<u8>) = match addr.to_canonical() {
            core::net::IpAddr::V4(a) => (a.octets().to_vec(), a.octets().get(..3).unwrap_or_default().to_vec()),
            core::net::IpAddr::V6(a) => (a.octets().to_vec(), a.octets().get(..8).unwrap_or_default().to_vec()),
        };
        let (Some(whole), Some(net)) = (
            count(&mut self.addresses, &whole, MAX_PER_WINDOW, now_ms),
            count(&mut self.networks, &net, MAX_PER_NETWORK, now_ms),
        ) else {
            return false;
        };
        add(&mut self.addresses, &whole, now_ms);
        add(&mut self.networks, &net, now_ms);
        true
    }
}
