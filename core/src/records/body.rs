// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The bodies of records v3 (format section 4): their fields as Rust
//! types, the checks of each field's row, and their encoding and reading
//! on the format's codec.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::key::{DeviceId, GroupId, Key, KeyCheck, KeyHash, RecordId};
use super::{LIST_MAX, MAX_SEQ, Rule};
use crate::format::cbor::{MAX_INT, Value};

/// Record types (section 4).
pub const TYPE_DEVICE: u64 = 1;
pub const TYPE_REVOKE: u64 = 2;
pub const TYPE_FREEZE: u64 = 3;
pub const TYPE_THAW: u64 = 4;
pub const TYPE_RESOLVE: u64 = 6;
pub const TYPE_SETTINGS: u64 = 7;
pub const TYPE_COPIES: u64 = 8;
pub const TYPE_CHECKPOINT: u64 = 9;
pub const TYPE_HUBS: u64 = 10;
/// A change of root, signed by the group's recovery key (rule 33).
pub const TYPE_RECOVERY: u64 = 13;
/// An admin key's acknowledgement of what it holds of other keys: `seen`
/// (field 10), the heads it has; the root's checkpoint lets a removal go
/// only once every live admin key has acknowledged it (section 10).
pub const TYPE_ACK: u64 = 14;

/// Types of earlier drafts that 0.6 refuses (`records/retired`): 5, the
/// claim that waited a delay; 11, a root's record naming a recovery admin
/// key; 12, the root's handover to an admin. The root changes only by the
/// recovery key (rule 33).
pub const RETIRED_TYPES: &[u64] = &[5, 11, 12];

/// The most recovery records a group ever has: a 65th is refused (the
/// owner, 2026-11-12).
pub const MAX_RECOVERY: u64 = 64;

/// What kind of device a record names: a computer (or a router, a board
/// with a full member), a phone, a watch, or a light device (a leaf: a small
/// device without a screen that keeps no records, only its grant). The kind
/// describes the device; what it may do comes from its rights, its
/// capabilities and its key's store, except a light device's own rules.
pub const ROLE_MEMBER: u64 = 1;
pub const ROLE_PHONE: u64 = 2;
pub const ROLE_WATCH: u64 = 3;
pub const ROLE_LEAF: u64 = 4;

/// Rights bits: copies are sealed to it, it makes copies, it is a hub, and
/// secrets are sealed to it. Bits a version does not know grant nothing.
pub const RIGHT_READ: u64 = 1;
pub const RIGHT_SEND: u64 = 2;
pub const RIGHT_HUB: u64 = 4;
pub const RIGHT_SECRETS: u64 = 8;

/// Caps bits, facts a device's build gives of itself as it joins and in
/// its hellos (never on a light device), set by no person (D-148): it
/// dials other members, and it may serve as a hub (a build outside a
/// sandbox: a computer, a router or a board, never a phone, a tablet or a
/// watch). CAP_ADMIN is what 0.6.3 and earlier said of a device that may
/// hold an admin key; this version reads it, needs it nowhere and writes
/// it no more: the admin key a device offers says so.
pub const CAP_ADMIN: u64 = 1;
pub const CAP_DIALS: u64 = 2;
pub const CAP_HUB: u64 = 4;
/// Every capability bit this version knows.
pub const CAPS_ALL: u64 = CAP_ADMIN | CAP_DIALS | CAP_HUB;

/// Powers of an admin key.
pub const POWER_ADMIT: u64 = 1;
pub const POWER_MANAGE: u64 = 2;
pub const POWER_REMOVE: u64 = 4;
pub const POWER_REMOVE_ADMINS: u64 = 8;
pub const POWER_FREEZE: u64 = 16;
pub const POWER_THAW: u64 = 32;
/// Bit 64 was the takeover power of earlier drafts: refused.
pub const POWER_RETIRED: u64 = 64;
pub const POWER_HUB: u64 = 128;
pub const POWER_PERIODS: u64 = 256;
const POWERS_ALL: u64 = 511 & !POWER_RETIRED;

/// Command types (format section 6); a device record's `commands` has bit
/// (type − 1) for each type the admin may sign.
pub const COMMAND_MODE: u64 = 1;
pub const COMMAND_HUB: u64 = 2;
pub const COMMAND_PASTE: u64 = 3;
pub const COMMAND_PASTE_OFF: u64 = 4;
pub const COMMAND_ACTION: u64 = 5;
pub const COMMAND_ACTIONS_OFF: u64 = 6;
pub const COMMAND_AWAY_OFF: u64 = 7;
pub const COMMAND_MUTE: u64 = 8;
pub const COMMAND_UNMUTE: u64 = 9;
pub const COMMAND_DEVICE: u64 = 10;

/// The `commands` bit of a command type.
pub const fn command_bit(t: u64) -> u64 {
    match 1u64.checked_shl(t.saturating_sub(1) as u32) {
        Some(b) if t != 0 => b,
        _ => 0,
    }
}

/// The powers and the commands of an admin's device record: one set for
/// every admin key, whatever protects it (D-148): admits, manages, removes,
/// freezes, sets the hubs, removes admins and thaws; all commands. The
/// rules evaluate any powers and commands; the writers only ever give this
/// set, so that every client gives the same. No admin takes the group over
/// (rule 33).
pub const fn admin_grants() -> (u64, u64) {
    const ALL_COMMANDS: u64 = (1 << COMMAND_DEVICE) - 1;
    (
        POWER_ADMIT | POWER_MANAGE | POWER_REMOVE | POWER_FREEZE | POWER_HUB | POWER_REMOVE_ADMINS | POWER_THAW,
        ALL_COMMANDS,
    )
}

/// Store kinds; `proof` only with STORE_PROVEN.
pub const STORE_FILE: u64 = 1;
pub const STORE_HARDWARE: u64 = 2;
pub const STORE_ROOTLESS: u64 = 3;
pub const STORE_PROVEN: u64 = 4;

/// Key levels of `settings`; LEVEL_FILES is only read, as hardware (D-151).
pub const LEVEL_PROVEN: u64 = 1;
pub const LEVEL_HARDWARE: u64 = 2;
pub const LEVEL_FILES: u64 = 3;

/// The lifetimes a copies record sets, which every sender puts in its
/// copies' `ttl`: an ordinary copy's from a minute to an hour, 5 minutes
/// by default; a secret's from 5 seconds to a minute, a minute by default.
pub const MIN_COPY_TTL_MS: u64 = 60_000;
pub const MAX_COPY_TTL_MS: u64 = 3_600_000;
pub const DEFAULT_COPY_TTL_MS: u64 = 300_000;
pub const MIN_SECRET_TTL_MS: u64 = 5_000;
pub const MAX_SECRET_TTL_MS: u64 = 60_000;
pub const DEFAULT_SECRET_TTL_MS: u64 = 60_000;
pub const MAX_KEYS: usize = 256;
pub const MAX_HUBS: usize = MAX_KEYS;
pub const MAX_SERVERS: usize = 16;

/// A record's body.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Body {
    pub group: GroupId,
    pub signer: KeyHash,
    pub seq: u64,
    /// The ID of the signer's record with seq − 1; none when seq is 1.
    pub prev: Option<RecordId>,
    /// The signer's clock, for display; 0 when not written.
    pub time_ms: u64,
    pub kind: Kind,
    /// The body has a field of the critical zone (or a second signer) this
    /// version does not know: it is kept and passed on, never applied
    /// (section 3.3). The reader sets it; the writer refuses to sign it.
    pub held: bool,
}

/// A record's type with its own fields.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Boxed, as Settings, so that a record of any type stays small.
    Device(Box<Device>),
    Revoke(Removal),
    Freeze(Removal),
    /// A thaw lists what it saw of the frozen keys: only that comes back.
    Thaw {
        ids: Vec<RecordId>,
        seen: Vec<Seen>,
    },
    Resolve(Vec<RecordId>),
    Settings(Box<Settings>),
    Copies {
        /// An ordinary copy's lifetime (field 10).
        ttl_ms: u64,
        /// A secret's lifetime (field 12); 0 when absent, for
        /// [`DEFAULT_SECRET_TTL_MS`].
        secret_ttl_ms: u64,
        seen: Vec<Seen>,
    },
    Checkpoint {
        heads: Vec<Head>,
        keep: Vec<RecordId>,
    },
    Hubs {
        hubs: Vec<DeviceId>,
        seen: Vec<Seen>,
    },
    /// An admin key's acknowledgement: the heads it holds (`TYPE_ACK`),
    /// and optionally a spare admin key its device made and signs nothing
    /// with (field 11; read, checked and kept, used by no rule yet).
    Ack {
        seen: Vec<Seen>,
        spare: Option<Key>,
    },
    /// A change of root, signed by the group's recovery key (rule 33):
    /// the new root, the hash of the list of earlier roots' records that
    /// stay (`List`), which rides beside the record, and `from`, the seq at
    /// which the new root's own records start: 0 (absent) for a fresh key;
    /// for a key that signed before (an admin's), its records below `from`
    /// count only if the list names them. `first` (field 13) names the
    /// new root's first checkpoint: the head applies only once the device
    /// holds its list and that checkpoint, verified with `root`, so the
    /// new root never shows without its phone and the owner's choice.
    /// `signer2` (the common field 8) is the hash of the recovery key's
    /// second half, K2 (E-6): every head carries both signatures.
    Recovery {
        root: Key,
        list: [u8; 32],
        from: u64,
        first: RecordId,
        signer2: KeyHash,
    },
    /// A type of a later version: held.
    Unknown(u64),
}

/// `[key hash, seq ≥ 1, record ID]` of a revoke or freeze, and others: the
/// head of each signer's chain the author held. A record of that signer
/// at or below seq is seen only when it is on the chain ending at id; a
/// signer not listed was seen at 0.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Seen {
    pub key: KeyHash,
    pub seq: u64,
    pub id: RecordId,
}

/// `[key hash, seq, record ID]` of a checkpoint.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Head {
    pub key: KeyHash,
    pub seq: u64,
    pub id: RecordId,
}

/// The fields of a revoke or a freeze.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Removal {
    pub keys: Vec<KeyHash>,
    pub seen: Vec<Seen>,
}

impl Removal {
    /// The seq the author held of signer.
    pub fn seen_of(&self, signer: &KeyHash) -> u64 {
        seen_of(&self.seen, signer)
    }

    /// The removal signed again (after a root voided its signer's two
    /// histories): the keys it names keep what the first one saw of them,
    /// or less, so that nothing they signed in between counts; the other
    /// entries are the signer's current ones.
    pub fn signed_again(&self, current: &[Seen]) -> Removal {
        let mut seen: Vec<Seen> = current
            .iter()
            .filter(|c| self.keys.binary_search(&c.key).is_err())
            .copied()
            .chain(self.keys.iter().filter_map(|k| match (seen_entry(&self.seen, k), seen_entry(current, k)) {
                (Some(a), Some(b)) => Some(if a.seq <= b.seq { a } else { b }),
                _ => None,
            }))
            .collect();
        seen.sort_by_key(|s| s.key);
        Removal { keys: self.keys.clone(), seen }
    }
}

pub fn seen_of(seen: &[Seen], signer: &KeyHash) -> u64 {
    seen_entry(seen, signer).map_or(0, |s| s.seq)
}

/// The entry of seen for signer.
pub fn seen_entry(seen: &[Seen], signer: &KeyHash) -> Option<Seen> {
    seen.binary_search_by(|s| s.key.cmp(signer)).ok().and_then(|i| seen.get(i)).copied()
}

/// The fields of a device record (section 4.1).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Device {
    pub key: Key,
    pub name: String,
    pub role: u64,
    pub rights: u64,
    pub skip: u64,
    pub caps: u64,
    /// The device's system; numbers of later versions are kept as they
    /// are.
    pub os: u64,
    pub store: u64,
    pub proof: u64,
    pub admin: Option<Key>,
    pub powers: u64,
    pub commands: u64,
    pub holds_root: bool,
    pub replaces: Option<KeyHash>,
    /// A guarded leaf (a lock, a door), field 25: only a root's record for
    /// it counts, and once a root set it, it stays for the device's ID (a
    /// reset leaf has a new key).
    pub guarded: bool,
    /// Field 26: when a root's record takes the admin key away or names
    /// another, what the old key signed up to these heads still counts.
    pub seen: Vec<Seen>,
}

impl Device {
    /// A member with no rights and the defaults, for building records.
    pub fn new(key: Key, name: &str, role: u64) -> Device {
        Device {
            key,
            name: String::from(name),
            role,
            rights: 0,
            skip: 0,
            caps: 0,
            os: 0,
            store: STORE_FILE,
            proof: 0,
            admin: None,
            powers: 0,
            commands: 0,
            holds_root: false,
            replaces: None,
            guarded: false,
            seen: Vec::new(),
        }
    }

    /// The device's ID: the first 16 bytes of its member key's hash.
    pub fn id(&self) -> DeviceId {
        self.key.device_id()
    }
}

/// The fields of settings (section 4.4); a field at its default is 0 here
/// and left out of the encoding.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Settings {
    pub key_level: u64,
    pub min_rules: u64,
    pub shared: bool,
    pub servers: Vec<Server>,
}

/// A server of the group's list, which the root signs (D-61, D-121): its
/// kind, its address and the pin of its TLS key (SHA-256 of the key's
/// SubjectPublicKeyInfo), each kind and address once.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Server {
    pub kind: u64,
    pub endpoint: String,
    pub pin: [u8; 32],
}

/// The kinds of a server. 0.6 writes relays alone: the forwarders come
/// in the hub order (D-121), and the push service is reserved (format
/// 20.4). A reader keeps a kind it does not know and passes over it.
pub const SERVER_FORWARDER: u64 = 1;
pub const SERVER_RELAY: u64 = 2;
pub const SERVER_PUSH: u64 = 3;

impl Kind {
    /// A device record's kind.
    pub fn device(d: Device) -> Kind {
        Kind::Device(Box::new(d))
    }

    /// A settings record's kind.
    pub fn settings(s: Settings) -> Kind {
        Kind::Settings(Box::new(s))
    }

    pub fn type_number(&self) -> u64 {
        match self {
            Kind::Device(_) => TYPE_DEVICE,
            Kind::Revoke(_) => TYPE_REVOKE,
            Kind::Freeze(_) => TYPE_FREEZE,
            Kind::Thaw { .. } => TYPE_THAW,
            Kind::Resolve(_) => TYPE_RESOLVE,
            Kind::Settings(_) => TYPE_SETTINGS,
            Kind::Copies { .. } => TYPE_COPIES,
            Kind::Checkpoint { .. } => TYPE_CHECKPOINT,
            Kind::Hubs { .. } => TYPE_HUBS,
            Kind::Ack { .. } => TYPE_ACK,
            Kind::Recovery { .. } => TYPE_RECOVERY,
            Kind::Unknown(t) => *t,
        }
    }

    /// The types every version from 0.6 on must apply: they are written
    /// with the fields of 0.6 only (section 3.3).
    pub fn frozen_form(&self) -> bool {
        matches!(self, Kind::Revoke(_) | Kind::Freeze(_) | Kind::Recovery { .. } | Kind::Resolve(_))
    }
}

fn field(t: &'static str, f: &'static str) -> Rule {
    Rule::field(t, f)
}

pub(crate) fn type_name(t: u64) -> &'static str {
    match t {
        TYPE_DEVICE => "device",
        TYPE_REVOKE => "revoke",
        TYPE_FREEZE => "freeze",
        TYPE_THAW => "thaw",
        TYPE_RESOLVE => "resolve",
        TYPE_SETTINGS => "settings",
        TYPE_COPIES => "copies",
        TYPE_CHECKPOINT => "checkpoint",
        TYPE_HUBS => "hubs",
        TYPE_ACK => "ack",
        TYPE_RECOVERY => "recovery",
        _ => "unknown",
    }
}

/// Reports whether v is sorted strictly increasing (so each value once).
fn strictly_sorted<T: Ord>(v: &[T]) -> bool {
    v.windows(2).all(|w| matches!(w, [a, b] if a < b))
}

/// Reports whether a `seen` list is a set: sorted by key hash, each key
/// once.
fn seen_set(seen: &[Seen]) -> bool {
    seen.windows(2).all(|w| matches!(w, [a, b] if a.key < b.key))
}

/// Checks a `seen` list: a set by key hash, at most MAX_SEEN entries,
/// each seq ≥ 1.
fn check_seen(seen: &[Seen], t: &'static str) -> Result<(), Rule> {
    if !seen_set(seen) || seen.len() > super::MAX_SEEN || seen.iter().any(|s| s.seq == 0 || s.seq > MAX_SEQ) {
        return Err(field(t, "seen"));
    }
    Ok(())
}

/// A device name or an endpoint: no control character.
fn plain_text(s: &str) -> bool {
    !s.chars().any(|c| matches!(c, '\u{0}'..='\u{1f}' | '\u{7f}'..='\u{9f}'))
}

/// Checks a key and reports whether it is of an algorithm this version
/// does not know; such a key where a signature key is wanted holds the
/// record.
fn signer_key(k: &Key, t: &'static str, f: &'static str) -> Result<bool, Rule> {
    match k.check_signer() {
        Ok(KeyCheck::Good) => Ok(false),
        Ok(KeyCheck::Unknown) => Ok(true),
        // A key of the wrong size or off the curve is the key's own rule
        // (`keys/es256`); a key of another algorithm breaks the field's.
        Err(r) if !r.is("keys/alg") => Err(r),
        Err(_) => Err(field(t, f)),
    }
}

impl Body {
    /// Checks each field against its row (section 4) and returns whether
    /// the record is held: a key of an unknown algorithm where a signature
    /// key is wanted, besides what the reader found (`held`).
    pub fn check(&self) -> Result<bool, Rule> {
        let t = type_name(self.kind.type_number());
        if self.time_ms > MAX_INT {
            return Err(Rule::new("records/time_ms"));
        }
        let mut held = self.held;
        match &self.kind {
            Kind::Device(d) => held |= check_device(d)?,
            Kind::Revoke(r) | Kind::Freeze(r) => {
                if r.keys.is_empty() || r.keys.len() > MAX_KEYS || !strictly_sorted(&r.keys) {
                    return Err(field(t, "keys"));
                }
                check_seen(&r.seen, t)?;
            }
            Kind::Thaw { ids, .. } | Kind::Resolve(ids) => {
                if ids.is_empty() || ids.len() > MAX_KEYS || !strictly_sorted(ids) {
                    return Err(field(t, "records"));
                }
                if let Kind::Thaw { seen, .. } = &self.kind {
                    check_seen(seen, t)?;
                }
            }
            Kind::Settings(s) => held |= check_settings(s)?,
            Kind::Copies { ttl_ms, secret_ttl_ms, seen } => {
                if !(MIN_COPY_TTL_MS..=MAX_COPY_TTL_MS).contains(ttl_ms) {
                    return Err(field(t, "ttl_ms"));
                }
                if *secret_ttl_ms != 0 && !(MIN_SECRET_TTL_MS..=MAX_SECRET_TTL_MS).contains(secret_ttl_ms) {
                    return Err(field(t, "secret_ttl_ms"));
                }
                check_seen(seen, t)?;
            }
            Kind::Checkpoint { heads, keep } => {
                let keys: Vec<KeyHash> = heads.iter().map(|h| h.key).collect();
                if heads.is_empty() || !strictly_sorted(&keys) || heads.iter().any(|h| h.seq == 0 || h.seq > MAX_SEQ) {
                    return Err(field(t, "heads"));
                }
                // A head of its own key is below the checkpoint itself.
                if heads.iter().any(|h| h.key == self.signer && h.seq >= self.seq) {
                    return Err(field(t, "own-head"));
                }
                if !strictly_sorted(keep) {
                    return Err(field(t, "keep"));
                }
                // Its own key's head is the record just below it, its prev:
                // present exactly when seq > 1, so a checkpoint always
                // settles its own key's records below it, and no newer one
                // takes back what an older one settled of it.
                let own = heads.iter().find(|h| h.key == self.signer);
                let follows = match (own, self.prev) {
                    (Some(h), Some(prev)) => h.seq.checked_add(1) == Some(self.seq) && h.id == prev,
                    (None, None) => self.seq == 1,
                    _ => false,
                };
                if !follows {
                    return Err(field(t, "own-prev"));
                }
            }
            Kind::Hubs { hubs, seen } => {
                let mut sorted = hubs.clone();
                sorted.sort();
                sorted.dedup();
                if hubs.is_empty() || hubs.len() > MAX_HUBS || sorted.len() != hubs.len() {
                    return Err(field(t, "hubs"));
                }
                check_seen(seen, t)?;
            }
            Kind::Ack { seen, spare } => {
                if seen.is_empty() {
                    return Err(field(t, "seen"));
                }
                check_seen(seen, t)?;
                if let Some(sp) = spare {
                    held |= signer_key(sp, t, "spare")?;
                }
            }
            Kind::Recovery { root, from, signer2, .. } => {
                held |= signer_key(root, t, "root")?;
                // A root that is the recovery key ends the ranks.
                if root.hash() == self.signer || root.hash() == *signer2 {
                    return Err(field(t, "root"));
                }
                if *signer2 == self.signer {
                    return Err(field(t, "signer2"));
                }
                if self.seq > MAX_RECOVERY {
                    return Err(field(t, "seq"));
                }
                if *from > MAX_SEQ {
                    return Err(field(t, "from"));
                }
            }
            Kind::Unknown(n) => {
                if *n == 0 {
                    return Err(Rule::new("records/type"));
                }
                held = true;
            }
        }
        // The fields between them last: a field's own row names its fault
        // first.
        if self.seq == 0 || self.seq > MAX_SEQ {
            return Err(Rule::new("records/seq"));
        }
        if (self.seq == 1) != self.prev.is_none() {
            return Err(Rule::new("records/prev"));
        }
        Ok(held)
    }

    /// The body's bytes in the profile. A held body has a critical field
    /// this version does not write; the writer here marks it with field 250
    /// so that the tests can make one.
    pub fn encode(&self) -> Vec<u8> {
        let mut m: Vec<(u16, Value<'_>)> = vec![
            (1, Value::Uint(self.kind.type_number())),
            (2, Value::Bytes(&self.group.0)),
            (3, Value::Bytes(&self.signer.0)),
            (4, Value::Uint(self.seq)),
        ];
        if let Some(p) = &self.prev {
            m.push((5, Value::Bytes(&p.0)));
        }
        if self.time_ms != 0 {
            m.push((6, Value::Uint(self.time_ms)));
        }
        match &self.kind {
            Kind::Device(d) => encode_device(&mut m, d),
            Kind::Revoke(r) | Kind::Freeze(r) => {
                m.push((10, Value::Array(r.keys.iter().map(|k| Value::Bytes(&k.0)).collect())));
                m.push((11, seen(&r.seen)));
            }
            Kind::Thaw { ids: v, seen: s } => {
                m.push((10, ids(v)));
                m.push((11, seen(s)));
            }
            Kind::Resolve(v) => m.push((10, ids(v))),
            Kind::Settings(s) => encode_settings(&mut m, s),
            Kind::Copies { ttl_ms, secret_ttl_ms, seen: s } => {
                m.push((10, Value::Uint(*ttl_ms)));
                m.push((11, seen(s)));
                if *secret_ttl_ms != 0 {
                    m.push((12, Value::Uint(*secret_ttl_ms)));
                }
            }
            Kind::Checkpoint { heads, keep } => {
                let heads = heads
                    .iter()
                    .map(|h| Value::Array(vec![Value::Bytes(&h.key.0), Value::Uint(h.seq), Value::Bytes(&h.id.0)]));
                m.push((10, Value::Array(heads.collect())));
                if !keep.is_empty() {
                    m.push((11, ids(keep)));
                }
            }
            Kind::Hubs { hubs, seen: s } => {
                m.push((10, Value::Array(hubs.iter().map(|d| Value::Bytes(&d.0)).collect())));
                m.push((11, seen(s)));
            }
            Kind::Ack { seen: s, spare } => {
                m.push((10, seen(s)));
                if let Some(sp) = spare {
                    m.push((11, sp.to_value()));
                }
            }
            Kind::Recovery { root, list, from, first, signer2 } => {
                m.push((8, Value::Bytes(&signer2.0)));
                m.push((10, root.to_value()));
                m.push((11, Value::Bytes(list)));
                if *from != 0 {
                    m.push((12, Value::Uint(*from)));
                }
                m.push((13, Value::Bytes(&first.0)));
            }
            Kind::Unknown(_) => {}
        }
        if self.held {
            m.push((250, Value::Uint(1)));
        }
        m.sort_by_key(|(k, _)| *k);
        Value::Map(m).encode()
    }

    /// Reads a body from the map its envelope holds, field by field against
    /// the rows (sections 1, 3.2, 3.3 and 4): a field of the wrong type or
    /// out of its row's range breaks the row; a default written out breaks
    /// `form/default`; a removed field breaks `form/critical`. A critical
    /// field this version does not know, or a type it does not know, holds
    /// the record; an unknown optional field is skipped. The values' own
    /// rules (sorted sets, counts, keys) are `check`'s.
    pub fn from_value(v: &Value<'_>) -> Result<Body, Rule> {
        let map = v.as_map().ok_or(Rule::new("env/shape"))?;
        let r = Read { map };
        let type_number = r.need_uint(1, Rule::new("records/type"))?;
        let t = type_name(type_number);
        let group = r.need(2, Rule::new("records/group"))?;
        let group = group.as_bytes().and_then(DeviceId::from_slice).ok_or(Rule::new("records/group"))?;
        let signer = r.need(3, Rule::new("records/signer"))?;
        let signer = signer.as_bytes().and_then(KeyHash::from_slice).ok_or(Rule::new("records/signer"))?;
        let seq = r.need_uint(4, Rule::new("records/seq"))?;
        let prev = match r.get(5) {
            Some(p) => Some(p.as_bytes().and_then(RecordId::from_slice).ok_or(Rule::new("records/prev"))?),
            None => None,
        };
        let time_ms = r.opt_uint(6, 0, Rule::new("records/time_ms"))?;
        let f = |name: &'static str| field(t, name);
        let (kind, own, gone): (Kind, &[u16], &[u16]) = match type_number {
            TYPE_DEVICE => (Kind::device(read_device(&r)?), DEVICE_OWN, &[15]),
            TYPE_REVOKE | TYPE_FREEZE => {
                let keys = r.need_list(10, f("keys"), |v| v.as_bytes().and_then(KeyHash::from_slice))?;
                let seen = read_seen(&r, f("seen"))?;
                let rm = Removal { keys, seen };
                (if type_number == TYPE_REVOKE { Kind::Revoke(rm) } else { Kind::Freeze(rm) }, &[10, 11], &[])
            }
            TYPE_THAW | TYPE_RESOLVE => {
                let ids = r.need_list(10, f("records"), |v| v.as_bytes().and_then(RecordId::from_slice))?;
                if type_number == TYPE_THAW {
                    (Kind::Thaw { ids, seen: read_seen(&r, f("seen"))? }, &[10, 11], &[])
                } else {
                    (Kind::Resolve(ids), &[10], &[])
                }
            }
            TYPE_SETTINGS => (Kind::settings(read_settings(&r)?), &[11, 12, 14, 15], &[10, 13]),
            TYPE_COPIES => {
                let ttl_ms = r.need_uint(10, f("ttl_ms"))?;
                let secret_ttl_ms = r.opt_uint(12, 0, f("secret_ttl_ms"))?;
                (Kind::Copies { ttl_ms, secret_ttl_ms, seen: read_seen(&r, f("seen"))? }, &[10, 11, 12], &[])
            }
            TYPE_CHECKPOINT => {
                let heads = r.need_list(10, f("heads"), |v| match v.as_array() {
                    Some([Value::Bytes(k), Value::Uint(seq), Value::Bytes(id)]) => {
                        Some(Head { key: KeyHash::from_slice(k)?, seq: *seq, id: RecordId::from_slice(id)? })
                    }
                    _ => None,
                })?;
                let keep = r.opt_list(11, f("keep"), |v| v.as_bytes().and_then(RecordId::from_slice))?;
                (Kind::Checkpoint { heads, keep }, &[10, 11], &[])
            }
            TYPE_HUBS => {
                let hubs = r.need_list(10, f("hubs"), |v| v.as_bytes().and_then(DeviceId::from_slice))?;
                (Kind::Hubs { hubs, seen: read_seen(&r, f("seen"))? }, &[10, 11], &[])
            }
            TYPE_ACK => {
                let seen = r.need_list(10, f("seen"), seen_entry_of)?;
                let spare = match r.get(11) {
                    Some(v) => Some(Key::read(v)?),
                    None => None,
                };
                (Kind::Ack { seen, spare }, &[10, 11], &[])
            }
            TYPE_RECOVERY => {
                let root = Key::read(r.need(10, f("root"))?)?;
                let list = r.need(11, f("list"))?.as_bytes().and_then(|b| <[u8; 32]>::try_from(b).ok());
                let from = r.opt_uint(12, 0, f("from"))?;
                let first = r.need(13, f("first"))?.as_bytes().and_then(RecordId::from_slice).ok_or(f("first"))?;
                let signer2 = r.need(8, f("signer2"))?.as_bytes().and_then(KeyHash::from_slice).ok_or(f("signer2"))?;
                (Kind::Recovery { root, list: list.ok_or(f("list"))?, from, first, signer2 }, &[8, 10, 11, 12, 13], &[])
            }
            n if RETIRED_TYPES.contains(&n) => return Err(Rule::new("records/retired")),
            n => (Kind::Unknown(n), &[], &[]),
        };
        // The common fields of a record: type, group, signer, seq, prev,
        // time.
        const COMMON: [u16; 6] = COMMON_FIELDS;
        let mut held = false;
        for (k, _) in map {
            if COMMON.contains(k) || own.contains(k) {
                continue;
            }
            if gone.contains(k) {
                return Err(Rule::new("form/critical"));
            }
            if *k < 256 {
                held = true;
            }
        }
        Ok(Body { group, signer, seq, prev, time_ms, kind, held })
    }
}

fn seen(s: &[Seen]) -> Value<'_> {
    Value::Array(
        s.iter()
            .map(|s| Value::Array(vec![Value::Bytes(&s.key.0), Value::Uint(s.seq), Value::Bytes(&s.id.0)]))
            .collect(),
    )
}

fn ids(v: &[RecordId]) -> Value<'_> {
    Value::Array(v.iter().map(|i| Value::Bytes(&i.0)).collect())
}

/// The fields of a body's map, read against their rows.
struct Read<'v, 'a> {
    map: &'v [(u16, Value<'a>)],
}

impl<'v, 'a> Read<'v, 'a> {
    fn get(&self, k: u16) -> Option<&'v Value<'a>> {
        self.map.binary_search_by_key(&k, |(key, _)| *key).ok().and_then(|i| self.map.get(i)).map(|(_, v)| v)
    }

    fn need(&self, k: u16, rule: Rule) -> Result<&'v Value<'a>, Rule> {
        self.get(k).ok_or(rule)
    }

    fn need_uint(&self, k: u16, rule: Rule) -> Result<u64, Rule> {
        self.need(k, rule)?.as_uint().ok_or(rule)
    }

    /// An optional unsigned integer: its default when absent, refused when
    /// written as its default.
    fn opt_uint(&self, k: u16, default: u64, rule: Rule) -> Result<u64, Rule> {
        match self.get(k) {
            None => Ok(default),
            Some(v) => match v.as_uint() {
                Some(n) if n == default => Err(Rule::new("form/default")),
                Some(n) => Ok(n),
                None => Err(rule),
            },
        }
    }

    /// A flag: the integer 1, present only when set.
    fn flag(&self, k: u16, rule: Rule) -> Result<bool, Rule> {
        match self.get(k).map(|v| v.as_uint()) {
            None => Ok(false),
            Some(Some(1)) => Ok(true),
            Some(Some(0)) => Err(Rule::new("form/default")),
            Some(_) => Err(rule),
        }
    }

    fn list<T>(v: &Value<'a>, rule: Rule, item: impl Fn(&Value<'a>) -> Option<T>) -> Result<Vec<T>, Rule> {
        v.as_array().ok_or(rule)?.iter().map(|e| item(e).ok_or(rule)).collect()
    }

    fn need_list<T>(&self, k: u16, rule: Rule, item: impl Fn(&Value<'a>) -> Option<T>) -> Result<Vec<T>, Rule> {
        Self::list(self.need(k, rule)?, rule, item)
    }

    /// An optional array: empty when absent, refused when written empty.
    fn opt_list<T>(&self, k: u16, rule: Rule, item: impl Fn(&Value<'a>) -> Option<T>) -> Result<Vec<T>, Rule> {
        match self.get(k) {
            None => Ok(Vec::new()),
            Some(v) => {
                let l = Self::list(v, rule, item)?;
                if l.is_empty() {
                    return Err(Rule::new("form/default"));
                }
                Ok(l)
            }
        }
    }
}

fn seen_entry_of(v: &Value<'_>) -> Option<Seen> {
    match v.as_array() {
        Some([Value::Bytes(k), Value::Uint(seq), Value::Bytes(id)]) => {
            Some(Seen { key: KeyHash::from_slice(k)?, seq: *seq, id: RecordId::from_slice(id)? })
        }
        _ => None,
    }
}

fn read_seen(r: &Read<'_, '_>, rule: Rule) -> Result<Vec<Seen>, Rule> {
    r.need_list(11, rule, seen_entry_of)
}

fn read_device(r: &Read<'_, '_>) -> Result<Device, Rule> {
    let f = |name: &'static str| field("device", name);
    let key = Key::read(r.need(10, f("key"))?)?;
    let name = r.need(11, f("name"))?.as_text().ok_or(f("name"))?;
    let role = r.need_uint(12, f("role"))?;
    let admin = match r.get(20) {
        Some(v) => Some(Key::read(v)?),
        None => None,
    };
    let replaces = match r.get(24) {
        Some(v) => Some(v.as_bytes().and_then(KeyHash::from_slice).ok_or(f("replaces"))?),
        None => None,
    };
    Ok(Device {
        key,
        name: String::from(name),
        role,
        rights: r.opt_uint(13, 0, f("rights"))?,
        skip: r.opt_uint(14, 0, f("skip"))?,
        caps: r.opt_uint(16, 0, f("caps"))?,
        os: r.opt_uint(17, 0, f("os"))?,
        store: r.opt_uint(18, STORE_FILE, f("store"))?,
        proof: r.opt_uint(19, 0, f("proof"))?,
        admin,
        powers: r.opt_uint(21, 0, f("powers"))?,
        commands: r.opt_uint(22, 0, f("commands"))?,
        holds_root: r.flag(23, f("holds_root"))?,
        replaces,
        guarded: r.flag(25, f("guarded"))?,
        seen: r.opt_list(26, f("seen"), seen_entry_of)?,
    })
}

fn read_settings(r: &Read<'_, '_>) -> Result<Settings, Rule> {
    let f = |name: &'static str| field("settings", name);
    // Absent is the default, which the type keeps as 0; a written 0 is
    // outside both rows.
    let key_level = match (r.get(11), r.opt_uint(11, LEVEL_HARDWARE, f("key_level"))?) {
        (Some(_), 0) => return Err(f("key_level")),
        (_, LEVEL_HARDWARE) => 0,
        (_, n) => n,
    };
    let min_rules = match (r.get(12), r.opt_uint(12, 1, f("min_rules"))?) {
        (Some(_), 0) => return Err(f("min_rules")),
        (_, 1) => 0,
        (_, n) => n,
    };
    let servers = r.opt_list(15, f("servers"), |v| match v.as_array() {
        Some([Value::Uint(kind), Value::Text(endpoint), Value::Bytes(pin)]) => {
            Some(Server { kind: *kind, endpoint: String::from(*endpoint), pin: (*pin).try_into().ok()? })
        }
        _ => None,
    })?;
    Ok(Settings { key_level, min_rules, shared: r.flag(14, f("shared"))?, servers })
}

/// The fields every record has.
pub(crate) const COMMON_FIELDS: [u16; 6] = [1, 2, 3, 4, 5, 6];

/// A device record's own fields; with COMMON_FIELDS they are the format's
/// `DEVICE_FIELDS` (a test holds the two lists equal).
pub(crate) const DEVICE_OWN: &[u16] = &[10, 11, 12, 13, 14, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26];

fn check_device(d: &Device) -> Result<bool, Rule> {
    let t = "device";
    let mut held = signer_key(&d.key, t, "key")?;
    if !crate::format::name_ok(&d.name) {
        return Err(field(t, "name"));
    }
    if !(ROLE_MEMBER..=ROLE_LEAF).contains(&d.role) {
        return Err(field(t, "role"));
    }
    if d.caps != 0 && d.role == ROLE_LEAF || d.caps & !CAPS_ALL != 0 {
        return Err(field(t, "caps"));
    }
    // os: any number is taken as it is; one this version does not name
    // is shown as unknown. Every integer stays within the profile's range.
    for (v, name) in [(d.rights, "rights"), (d.skip, "skip"), (d.os, "os"), (d.commands, "commands")] {
        if v > MAX_INT {
            return Err(field(t, name));
        }
    }
    if !(STORE_FILE..=STORE_PROVEN).contains(&d.store) {
        return Err(field(t, "store"));
    }
    if d.proof > 3 || d.proof != 0 && d.store != STORE_PROVEN {
        return Err(field(t, "proof"));
    }
    match &d.admin {
        Some(a) => {
            held |= signer_key(a, t, "admin")?;
            if d.powers & !POWERS_ALL != 0 {
                return Err(field(t, "powers"));
            }
        }
        None if d.powers != 0 => return Err(field(t, "powers")),
        None if d.commands != 0 => return Err(field(t, "commands")),
        None => {}
    }
    if d.replaces == Some(d.key.hash()) {
        return Err(field(t, "replaces"));
    }
    if d.guarded && d.role != ROLE_LEAF {
        return Err(field(t, "guarded"));
    }
    check_seen(&d.seen, t)?;
    Ok(held)
}

fn encode_device<'a>(m: &mut Vec<(u16, Value<'a>)>, d: &'a Device) {
    m.push((10, d.key.to_value()));
    m.push((11, Value::Text(&d.name)));
    m.push((12, Value::Uint(d.role)));
    let mut opt = |k: u16, v: u64, default: u64| {
        if v != default {
            m.push((k, Value::Uint(v)));
        }
    };
    opt(13, d.rights, 0);
    opt(14, d.skip, 0);
    opt(16, d.caps, 0);
    opt(17, d.os, 0);
    opt(18, d.store, STORE_FILE);
    opt(19, d.proof, 0);
    if let Some(a) = &d.admin {
        m.push((20, a.to_value()));
    }
    let mut opt = |k: u16, v: u64| {
        if v != 0 {
            m.push((k, Value::Uint(v)));
        }
    };
    opt(21, d.powers);
    opt(22, d.commands);
    opt(23, u64::from(d.holds_root));
    if let Some(r) = &d.replaces {
        m.push((24, Value::Bytes(&r.0)));
    }
    if d.guarded {
        m.push((25, Value::Uint(1)));
    }
    if !d.seen.is_empty() {
        m.push((26, seen(&d.seen)));
    }
}

fn check_settings(s: &Settings) -> Result<bool, Rule> {
    let t = "settings";
    if s.key_level > LEVEL_FILES || s.key_level == LEVEL_HARDWARE {
        return Err(field(t, "key_level"));
    }
    if s.min_rules == 1 {
        return Err(field(t, "min_rules"));
    }
    if s.servers.len() > MAX_SERVERS
        || s.servers.iter().enumerate().any(|(i, v)| {
            v.kind == 0
                || v.kind > MAX_INT
                || v.endpoint.is_empty()
                || v.endpoint.len() > 255
                || !plain_text(&v.endpoint)
                || s.servers.iter().take(i).any(|o| o.kind == v.kind && o.endpoint == v.endpoint)
        })
    {
        return Err(field(t, "servers"));
    }
    Ok(false)
}

fn encode_settings<'a>(m: &mut Vec<(u16, Value<'a>)>, s: &'a Settings) {
    if s.key_level != 0 {
        m.push((11, Value::Uint(s.key_level)));
    }
    if s.min_rules != 0 {
        m.push((12, Value::Uint(s.min_rules)));
    }
    if s.shared {
        m.push((14, Value::Uint(1)));
    }
    if !s.servers.is_empty() {
        let servers = s
            .servers
            .iter()
            .map(|v| Value::Array(vec![Value::Uint(v.kind), Value::Text(&v.endpoint), Value::Bytes(&v.pin)]));
        m.push((15, Value::Array(servers.collect())));
    }
}

impl Settings {
    /// The group's key level: proven when it requires attestation, else
    /// hardware. The level files that 0.6 wrote counts as hardware: a key
    /// in a file is never an admin's (D-151).
    pub fn level(&self) -> u64 {
        if self.key_level == LEVEL_PROVEN { LEVEL_PROVEN } else { LEVEL_HARDWARE }
    }
    /// Whether the group requires attestation of its root and admins.
    pub fn proven(&self) -> bool {
        self.key_level == LEVEL_PROVEN
    }
    pub fn rules(&self) -> u64 {
        if self.min_rules == 0 { 1 } else { self.min_rules }
    }
}

/// The label of a recovery list's hash.
pub const LABEL_LIST: &str = "cbb recovery list v3";

/// The hash a recovery record names its list by: SHA-256 over the label,
/// a zero byte and the list's bytes as they travel.
pub fn list_hash(bytes: &[u8]) -> [u8; 32] {
    let mut m = Vec::new();
    m.extend_from_slice(LABEL_LIST.as_bytes());
    m.push(0);
    m.extend_from_slice(bytes);
    crate::bytes::sha256(&m)
}

/// The list a recovery record names by its hash (rule 33): the IDs of the
/// records of earlier roots that stay, sorted, each once. It rides beside
/// the record, so that the record stays small; a list is taken only when
/// a held recovery record names the hash of its bytes, and bytes with the
/// right hash that do not read are the empty list on every member. The
/// newest effective record's list is the whole truth about every earlier
/// root.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct List(pub Vec<RecordId>);

impl List {
    /// The list's bytes: an array of the IDs as byte strings.
    pub fn encode(&self) -> Vec<u8> {
        ids(&self.0).encode()
    }

    /// Reads a list from its bytes: the profile's encoding, at most
    /// LIST_MAX IDs, sorted strictly (`records/list`).
    pub fn decode(b: &[u8]) -> Result<List, Rule> {
        let bad = Rule::new("records/list");
        let v = crate::format::cbor::decode(b).map_err(|_| bad)?;
        let items = v.as_array().ok_or(bad)?;
        let list: Vec<RecordId> =
            items.iter().map(|i| i.as_bytes().and_then(RecordId::from_slice)).collect::<Option<_>>().ok_or(bad)?;
        if list.len() > LIST_MAX || !strictly_sorted(&list) {
            return Err(bad);
        }
        Ok(List(list))
    }

    /// The list a recovery record naming hash gives for bytes: the list
    /// they hold, or the empty list when they do not read. None when they
    /// do not have that hash.
    pub fn of(bytes: &[u8], hash: &[u8; 32]) -> Option<List> {
        (list_hash(bytes) == *hash).then(|| List::decode(bytes).unwrap_or_default())
    }

    /// The hash of the list's bytes.
    pub fn hash(&self) -> [u8; 32] {
        list_hash(&self.encode())
    }
}
