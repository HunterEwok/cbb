// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The settings of the group the bus has no place for: how long a copy and a
//! secret live, and a [mark](crate::bus::mark) for each device. The person
//! changes them on the host, and the group owner signs them: each group state has
//! the hash of the settings that belong to it. The host gives them to every
//! device, which takes no others (docs/bus-group.md, "The settings of the group").

use alloc::vec::Vec;

use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::bus::mark::{KeyPlace, MARK, Mark, Says};
use crate::bytes::sha256;
use crate::cbor::{self, Value};
use crate::clip::{MAX_COPY_TTL_MS, MAX_SECRET_TTL_MS, MIN_COPY_TTL_MS, MIN_SECRET_TTL_MS};

/// The most admins of a group.
pub const MAX_ADMINS: usize = 16;
/// The most devices of a group (format 7.2 of the bus).
pub const MAX_DEVICES: usize = 65_535;
/// How long a copy lives in a group whose owner said nothing else.
pub const DEFAULT_COPY_MS: u64 = 300_000;
/// How long a secret does.
pub const DEFAULT_SECRET_MS: u64 = 60_000;
/// The version of the record.
const VERSION: u64 = 3;
/// The field of [`Settings::alone`].
const ALONE: u16 = 10;

/// How long the random bytes of the settings are.
pub const SALT: usize = 16;

/// The settings of a group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Which ones they are; the greater number is newer. The epoch of the
    /// group stands above the count of the changes in it, so that those of a
    /// new host are newer than any of the host before. 0 before the host gave
    /// any.
    pub number: u64,
    /// Random bytes, new with each change that the group owner signs: the hash
    /// is open to whoever sees a group state, and nobody guesses from it which
    /// settings it is of.
    pub salt: [u8; SALT],
    /// How long a copy lives, in milliseconds.
    pub copy_ms: u64,
    /// How long a secret lives, in milliseconds.
    pub secret_ms: u64,
    /// Whether the host takes in the devices that admins bring without asking its
    /// person ([`crate::bus::locks`]). Not before the group owner says so.
    pub alone: bool,
    /// What the host notes of the devices: each device once, by its ID, and
    /// none of which nothing is noted.
    pub marks: Vec<Mark>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            number: 0,
            salt: [0; SALT],
            copy_ms: DEFAULT_COPY_MS,
            secret_ms: DEFAULT_SECRET_MS,
            alone: false,
            marks: Vec::new(),
        }
    }
}

const fn first(epoch: u16) -> u64 {
    (epoch as u64) << 32 | 1
}

impl Settings {
    /// The settings as bytes, the same ones for the same settings: the record,
    /// and what a message carries.
    pub fn keep(&self) -> Vec<u8> {
        self.fields(Some(self.number))
    }

    fn fields(&self, number: Option<u64>) -> Vec<u8> {
        let mut marks = Vec::with_capacity(self.marks.len().saturating_mul(MARK));
        self.marks.iter().for_each(|m| m.write(&mut marks));
        let mut fields = Vec::from([(0, Value::Uint(VERSION))]);
        fields.extend(number.map(|n| (4, Value::Uint(n))));
        fields.extend([
            (5, Value::Uint(self.copy_ms)),
            (6, Value::Uint(self.secret_ms)),
            (7, Value::Bytes(&marks)),
            (8, Value::Bytes(&self.salt)),
        ]);
        // It is there only when it is on.
        fields.extend(self.alone.then_some((ALONE, Value::Uint(1))));
        Value::Map(fields).encode()
    }

    /// What of them the group owner signs, as bytes: all that the owner alone
    /// changes. The number is not among it.
    pub fn signed(&self) -> Vec<u8> {
        self.fields(None)
    }

    /// Whether the group owner decides the same in both.
    pub fn same(&self, other: &Settings) -> bool {
        let decides = |s: &Settings| (s.copy_ms, s.secret_ms, s.alone);
        decides(self) == decides(other) && self.marks == other.marks
    }

    /// The hash that a group state has of them.
    pub fn hash(&self) -> [u8; 32] {
        sha256(&self.signed())
    }

    /// The settings that [`Settings::keep`] wrote, and no other bytes.
    pub fn restore(bytes: &[u8]) -> Result<Settings, Error> {
        if bytes.len() > Settings::longest(MAX_DEVICES) {
            return Err(Error::Broken("settings/length"));
        }
        let v = cbor::decode(bytes).map_err(|_| Error::Broken("settings/cbor"))?;
        let uint = |key| v.get(key).and_then(Value::as_uint);
        match uint(0) {
            Some(VERSION) => {}
            Some(older) if older < VERSION => return Err(Error::Older),
            _ => return Err(Error::Broken("settings/version")),
        }
        let marks = v.get(7).and_then(Value::as_bytes).ok_or(Error::Broken("settings/marks"))?;
        let (marks, rest) = marks.as_chunks::<MARK>();
        let marks: Option<Vec<Mark>> = marks.iter().map(Mark::read).collect();
        let salt = v.get(8).and_then(Value::as_bytes).and_then(|b| b.try_into().ok());
        let s = Settings {
            salt: salt.ok_or(Error::Broken("settings/salt"))?,
            number: uint(4).ok_or(Error::Broken("settings/number"))?,
            copy_ms: uint(5).filter(|ms| copy_ok(*ms)).ok_or(Error::Broken("settings/copy"))?,
            secret_ms: uint(6).filter(|ms| secret_ok(*ms)).ok_or(Error::Broken("settings/secret"))?,
            alone: v.get(ALONE).is_some(),
            marks: marks.filter(|_| rest.is_empty()).ok_or(Error::Broken("settings/marks"))?,
        };
        let in_order = s.marks.is_sorted_by(|a, b| a.device < b.device) && !s.marks.iter().any(Mark::is_empty);
        if !in_order || s.admins().count() > MAX_ADMINS {
            return Err(Error::Broken("settings/marks"));
        }
        if s.keep() != bytes {
            return Err(Error::Broken("settings/form"));
        }
        Ok(s)
    }

    /// The length of the longest settings of a group of `devices`, in bytes.
    pub const fn longest(devices: usize) -> usize {
        // The other fields, and the head of the marks.
        const REST: usize = 29 + 2 + SALT + 2;
        devices.saturating_mul(MARK).saturating_add(REST)
    }

    /// The length of the longest settings with as many marks as these.
    pub(crate) const fn length(&self) -> usize {
        Settings::longest(self.marks.len())
    }

    /// The mark of `device`; None when nothing is noted of it.
    pub fn mark(&self, device: DeviceId) -> Option<&Mark> {
        self.place(device).ok().and_then(|at| self.marks.get(at))
    }

    /// What `device` said of itself, as the host noted it.
    pub fn says(&self, device: DeviceId) -> Says {
        self.mark(device).map(|m| m.says).unwrap_or_default()
    }

    /// Whether `device` is an admin.
    pub fn is_admin(&self, device: DeviceId) -> bool {
        self.mark(device).is_some_and(|m| m.admin)
    }

    /// The admins.
    pub fn admins(&self) -> impl Iterator<Item = DeviceId> {
        self.marks.iter().filter(|m| m.admin).map(|m| m.device)
    }

    fn place(&self, device: DeviceId) -> Result<usize, usize> {
        self.marks.binary_search_by_key(&device, |m| m.device)
    }

    /// These settings with another mark of `device`.
    fn with(&self, device: DeviceId, change: impl FnOnce(&mut Mark)) -> Settings {
        let mut s = self.clone();
        let mut mark = self.mark(device).copied().unwrap_or(Mark::new(device));
        change(&mut mark);
        match (s.place(device), mark.is_empty()) {
            (Ok(at), true) => drop(s.marks.remove(at)),
            (Ok(at), false) => s.marks.iter_mut().skip(at).take(1).for_each(|m| *m = mark),
            (Err(_), true) => {}
            (Err(at), false) => s.marks.insert(at, mark),
        }
        s
    }

    /// These settings as the group owner signs them with a group of `devices` in
    /// `epoch`: nothing is noted of a device that is not in it, and of `me`, the
    /// host, what it `says`.
    pub fn next(&self, epoch: u16, devices: &[DeviceId], me: DeviceId, says: Says) -> Result<Settings, Error> {
        let mut s = self.with(me, |m| (m.admin, m.no_copy, m.says) = (false, false, says));
        s.marks.retain(|m| devices.contains(&m.device));
        s.number = self.number.saturating_add(1).max(first(epoch));
        crate::random::fill(&mut s.salt).map_err(|e| Error::Random(alloc::format!("{e}")))?;
        Ok(s)
    }

    /// The settings after the person changed the lifetimes; None keeps one, 0
    /// is the default.
    pub fn with_lifetimes(&self, copy_ms: Option<u64>, secret_ms: Option<u64>) -> Result<Settings, Error> {
        let or = |ms: Option<u64>, kept, default| match ms {
            None => kept,
            Some(0) => default,
            Some(ms) => ms,
        };
        let mut s = self.clone();
        s.copy_ms = or(copy_ms, self.copy_ms, DEFAULT_COPY_MS);
        s.secret_ms = or(secret_ms, self.secret_ms, DEFAULT_SECRET_MS);
        if !copy_ok(s.copy_ms) {
            return Err(lifetime("A copy lives from 1 minute to 1 hour."));
        }
        if !secret_ok(s.secret_ms) {
            return Err(lifetime("A secret lives from 5 seconds to 1 minute."));
        }
        Ok(s)
    }

    /// The settings after the person made `device` an admin, or took that
    /// back.
    pub fn with_admin(&self, device: DeviceId, on: bool) -> Result<Settings, Error> {
        let was = self.is_admin(device);
        if on && !was && self.admins().count() >= MAX_ADMINS {
            return Err(Error::Rule { code: "rights/admins", message: "A group has at most 16 admins." });
        }
        if !on && !was {
            return Err(Error::Rule { code: "rights/take_admin", message: "This device is no admin." });
        }
        Ok(self.with(device, |m| m.admin = on))
    }

    /// The settings after the person let the admins bring devices alone, or took
    /// that back.
    pub fn with_alone(&self, on: bool) -> Settings {
        Settings { alone: on, ..self.clone() }
    }

    /// Whether the person lets `device` keep a copy of the group. They do until
    /// they say otherwise.
    pub fn lets_keep(&self, device: DeviceId) -> bool {
        self.mark(device).is_none_or(|m| !m.no_copy)
    }

    /// The settings after the person let `device` keep a copy of the group, or
    /// took that back.
    pub fn with_copy(&self, device: DeviceId, on: bool) -> Result<Settings, Error> {
        if !self.says(device).kind.keeps_copy() {
            let message = "Only a phone or a computer keeps a copy of the group.";
            return Err(Error::Rule { code: "copies/kind", message });
        }
        Ok(self.with(device, |m| m.no_copy = !on))
    }

    /// The settings with what a new device said of itself.
    pub fn with_says(&self, device: DeviceId, says: Says) -> Settings {
        self.with(device, |m| m.says = says)
    }

    /// The settings after `device`, which is in the group, said where its key
    /// is: only for the worse, as nothing proves it. A key in a file does not
    /// move into the hardware.
    pub fn with_key(&self, device: DeviceId, key: KeyPlace) -> Settings {
        if key == KeyPlace::File { self.with(device, |m| m.says.key = key) } else { self.clone() }
    }
}

fn copy_ok(ms: u64) -> bool {
    (MIN_COPY_TTL_MS..=MAX_COPY_TTL_MS).contains(&ms)
}

fn secret_ok(ms: u64) -> bool {
    (MIN_SECRET_TTL_MS..=MAX_SECRET_TTL_MS).contains(&ms)
}

fn lifetime(message: &'static str) -> Error {
    Error::Rule { code: "group/lifetime", message }
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;
    use crate::bus::mark::DeviceKind;

    const fn device(n: u8) -> DeviceId {
        DeviceId([n; 32])
    }

    const PHONE: Says = Says { key: KeyPlace::Hardware, kind: DeviceKind::Phone };
    const PC: Says = Says { key: KeyPlace::File, kind: DeviceKind::Computer };

    fn marked() -> Settings {
        let s =
            Settings { number: 7, salt: [9; SALT], copy_ms: 60_000, secret_ms: 5_000, alone: false, marks: Vec::new() };
        s.with_says(device(2), PHONE).with_admin(device(2), true).unwrap().with_says(device(1), PC)
    }

    #[test]
    fn the_record_keeps_them() {
        let s = marked();
        assert_eq!(Settings::restore(&s.keep()).unwrap(), s);
        assert_eq!(Settings::restore(&Settings::default().keep()).unwrap(), Settings::default());
        assert_eq!((s.says(device(1)), s.says(device(2)), s.says(device(3))), (PC, PHONE, Says::default()));
        assert_eq!(s.admins().collect::<Vec<_>>(), [device(2)]);
    }

    /// The bytes themselves, which every version of the record has to write.
    #[test]
    fn the_bytes_stay() {
        let mut bytes = vec![0xa6, 0, 3, 4, 7, 5, 0x19, 0xea, 0x60, 6, 0x19, 0x13, 0x88, 7, 0x58, 70];
        bytes.extend([&[1; 32][..], &[0, 1, 1], &[2; 32], &[1, 2, 2], &[8, 0x50], &[9; SALT]].concat());
        assert_eq!(marked().keep(), bytes);
        // The group owner signs all of it but the number.
        bytes.drain(3..5);
        bytes[0] = 0xa5;
        assert_eq!(marked().signed(), bytes);
        assert_eq!(marked().hash(), sha256(&bytes));
        // The admins may bring devices alone: one more field, under the hash.
        bytes[0] = 0xa6;
        bytes.extend([10, 1]);
        let alone = marked().with_alone(true);
        assert_eq!(alone.signed(), bytes);
        assert_ne!(alone.hash(), marked().hash());
        assert_eq!(Settings::restore(&alone.keep()).unwrap(), alone);
        assert!(!alone.same(&marked()) && alone.with_alone(false) == marked());
    }

    #[test]
    fn a_record_that_does_not_read_says_what_breaks() {
        let broken = |s: Settings| Settings::restore(&s.keep()).unwrap_err();
        let s = Settings::default;
        assert_eq!(broken(Settings { copy_ms: 59_999, ..s() }), Error::Broken("settings/copy"));
        assert_eq!(broken(Settings { copy_ms: 3_600_001, ..s() }), Error::Broken("settings/copy"));
        assert_eq!(broken(Settings { secret_ms: 4_999, ..s() }), Error::Broken("settings/secret"));
        assert_eq!(broken(Settings { secret_ms: 60_001, ..s() }), Error::Broken("settings/secret"));
        assert_eq!(Settings::restore(b"\xff").unwrap_err(), Error::Broken("settings/cbor"));
        let one = |key, value| {
            let of = [(0, Value::Uint(VERSION)), (4, Value::Uint(1)), (5, Value::Uint(60_000))];
            let mut m = Vec::from(of);
            m.extend([(6, Value::Uint(5_000)), (7, Value::Bytes(&[])), (8, Value::Bytes(&[0; SALT]))]);
            m.retain(|(k, _)| *k != key);
            m.push((key, value));
            Settings::restore(&Value::Map(m).encode()).unwrap_err()
        };
        assert_eq!(one(0, Value::Uint(4)), Error::Broken("settings/version"));
        assert_eq!(one(0, Value::Uint(2)), Error::Older);
        assert_eq!(one(4, Value::Text("1")), Error::Broken("settings/number"));
        assert_eq!(one(7, Value::Bytes(&[1; 34])), Error::Broken("settings/marks"), "half a mark");
        assert_eq!(one(8, Value::Bytes(&[0; SALT - 1])), Error::Broken("settings/salt"));
        assert_eq!(one(9, Value::Uint(1)), Error::Broken("settings/form"), "a field nobody knows");
        for off in [0, 2] {
            assert_eq!(one(10, Value::Uint(off)), Error::Broken("settings/form"), "it is 1 or not there");
        }
        let long = vec![0; Settings::longest(MAX_DEVICES) + 1];
        assert_eq!(Settings::restore(&long).unwrap_err(), Error::Broken("settings/length"));
    }

    /// The same marks have the same bytes: whatever else says the same is
    /// refused.
    #[test]
    fn marks_have_one_form() {
        let mark = |n, admin, says| Mark { admin, says, ..Mark::new(device(n)) };
        let (a, b) = (mark(1, false, PC), mark(2, true, PHONE));
        let read = |marks: &[Mark]| Settings::restore(&Settings { marks: marks.into(), ..marked() }.keep());
        assert_eq!(read(&[a, b]).unwrap(), marked());
        let refused = Err(Error::Broken("settings/marks"));
        assert_eq!(read(&[b, a]), refused, "in another order");
        assert_eq!(read(&[a, a]), refused, "one twice");
        assert_eq!(read(&[mark(1, false, PC), mark(1, false, PHONE)]), refused, "two of one device");
        assert_eq!(read(&[a, Mark::new(device(3))]), refused, "one that says nothing");
        let admins: Vec<Mark> = (0..17).map(|n| mark(n, true, PC)).collect();
        assert_eq!(read(&admins), refused, "too many admins");
        assert!(read(&admins[..16]).is_ok());
        for (at, wrong) in [(32, 4), (33, 3), (34, 5)] {
            let mut bytes = marked().keep();
            let first = bytes.len() - 2 * MARK - 2 - SALT;
            bytes[first + at] = wrong;
            assert_eq!(Settings::restore(&bytes), refused, "byte {at}");
        }
    }

    /// A mark has one length whatever it says, so settings that change with
    /// nobody joining stay within the length that joining looked at.
    #[test]
    fn no_settings_are_longer_than_the_longest() {
        let mut s = Settings { number: cbor::MAX_INT, copy_ms: 3_600_000, ..Settings::default() };
        for n in 0..u32::try_from(MAX_DEVICES).unwrap() {
            let mut id = [0; 32];
            id[..4].copy_from_slice(&n.to_be_bytes());
            s.marks.push(Mark { admin: n < 16, says: PHONE, ..Mark::new(DeviceId(id)) });
        }
        assert_eq!(s.keep().len(), Settings::longest(MAX_DEVICES));
        assert_eq!(Settings::restore(&s.keep()).unwrap(), s, "a full group reads");
        s.marks.truncate(3);
        let length = s.keep().len();
        assert!(length <= Settings::longest(3));
        let first = s.marks[0].device;
        for changed in [s.with_key(first, KeyPlace::File), s.with_admin(first, false).unwrap(), s.with_says(first, PC)]
        {
            assert_eq!(changed.keep().len(), length);
        }
    }

    /// Every change makes the next ones, of the devices that are in the group
    /// with it.
    #[test]
    fn the_next_settings_are_of_the_devices_that_stay() {
        let (me, all) = (device(9), [device(1), device(2), device(9)]);
        let mut s = Settings { number: 9, ..Settings::default() };
        for d in all {
            s = s.with_says(d, PHONE).with_copy(d, false).unwrap().with_admin(d, true).unwrap();
        }
        let began = s.next(2, &all, me, PC).unwrap();
        assert_eq!((began.number, began.admins().count()), (2 << 32 | 1, 2), "the host is no admin");
        assert_eq!((began.says(me), began.lets_keep(me), began.lets_keep(device(1))), (PC, true, false));
        let left = began.next(2, &all[1..], me, PC).unwrap();
        assert_eq!((left.number, left.admins().collect()), (2 << 32 | 2, vec![device(2)]));
        // The same ones again have another hash: it says nothing about them.
        let again = left.next(2, &all[1..], me, PC).unwrap();
        assert!(again.same(&left) && again.salt != left.salt && again.hash() != left.hash());
        assert!(!left.same(&began));
    }

    /// Whatever the group owner decides is in the hash, and the number is not.
    #[test]
    fn the_hash_is_of_all_that_the_owner_signs() {
        let s = marked();
        let of = |f: fn(&mut Settings)| {
            let mut other = s.clone();
            f(&mut other);
            other.hash() == s.hash()
        };
        assert!(of(|s| s.number = 8));
        assert!(!of(|s| s.copy_ms += 1) && !of(|s| s.secret_ms += 1) && !of(|s| s.salt[0] ^= 1));
        assert!(!of(|s| s.marks[0].admin = true) && !of(|s| s.marks[0].no_copy = true));
        assert!(!of(|s| s.marks[0].says = PHONE) && !of(|s| s.marks.truncate(1)));
    }

    #[test]
    fn a_copy_is_only_for_who_can_keep_one() {
        let watch = Says { kind: DeviceKind::Watch, ..PHONE };
        let s = Settings::default().with_says(device(1), PC).with_says(device(2), watch);
        assert_eq!((s.lets_keep(device(1)), s.says(device(2)).kind.keeps_copy()), (true, false));
        let off = s.with_copy(device(1), false).unwrap();
        assert!(!off.lets_keep(device(1)) && off.with_copy(device(1), true).unwrap() == s);
        assert_eq!(s.with_copy(device(2), true).unwrap_err().code(), "copies/kind");
    }

    #[test]
    fn a_change_stays_within_the_rules() {
        let s = Settings::default();
        let code = |r: Result<Settings, Error>| r.unwrap_err().code();
        let changed = s.with_lifetimes(Some(600_000), None).unwrap();
        assert_eq!((changed.copy_ms, changed.secret_ms), (600_000, DEFAULT_SECRET_MS));
        assert_eq!(changed.with_lifetimes(Some(0), Some(0)).unwrap(), s);
        assert_eq!(code(s.with_lifetimes(Some(10), None)), "group/lifetime");
        assert_eq!(code(s.with_lifetimes(None, Some(61_000))), "group/lifetime");
        let mut full = s.clone();
        for n in 0..16 {
            full = full.with_admin(device(n), true).unwrap();
        }
        assert_eq!(full.with_admin(device(3), true).unwrap(), full, "it is one already");
        assert_eq!(code(full.with_admin(device(16), true)), "rights/admins");
        assert!(!full.with_admin(device(3), false).unwrap().is_admin(device(3)));
        assert_eq!(code(s.with_admin(device(3), false)), "rights/take_admin");
    }

    #[test]
    fn a_mark_that_says_nothing_goes() {
        let s = Settings::default();
        let admin = s.with_admin(device(3), true).unwrap();
        assert_eq!(admin.with_admin(device(3), false).unwrap(), s);
        assert_eq!(s.with_says(device(3), Says::default()), s);
        let noted = s.with_says(device(3), PHONE);
        let taken = noted.with_admin(device(3), true).unwrap().with_admin(device(3), false).unwrap();
        assert_eq!(taken, noted, "what it said stays");
    }

    #[test]
    fn a_word_moves_a_key_into_a_file_and_never_out_of_it() {
        let s = Settings::default().with_says(device(1), PC).with_says(device(2), PHONE);
        for key in [KeyPlace::Hardware, KeyPlace::Unknown] {
            assert_eq!(s.with_key(device(1), key), s);
            assert_eq!(s.with_key(device(2), key), s);
            assert_eq!(s.with_key(device(3), key), s);
        }
        for d in [device(2), device(3)] {
            let kind = s.says(d).kind;
            assert_eq!(s.with_key(d, KeyPlace::File).says(d), Says { key: KeyPlace::File, kind }, "the kind stays");
        }
    }
}
