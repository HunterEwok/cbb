// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The settings of the group the bus has no place for: how long a copy and a
//! hidden text live, which server the group uses, a [mark](crate::bus::mark) for each device, and where its
//! mailbox is ([`crate::bus::card`]). The person changes them on the host, and
//! the group owner signs them: each group state has the hash of the settings that
//! belong to it. The host gives them to every device, which takes no others
//! (docs/bus-group.md, "The settings of the group").
//!
//! Each device says of its own mailbox where it is, to whom it meets. The host
//! puts that into the next settings that the group owner signs, for those that
//! did not meet the device.

use alloc::vec::Vec;

use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::card::Card;
use crate::bus::error::Error;
use crate::bus::mark::{KeyPlace, MARK, Mark, Says};
use crate::bytes::sha256;
use crate::cbor::{self, Value};
use crate::clip::{MAX_COPY_TTL_MS, MAX_HIDDEN_TTL_MS, MIN_COPY_TTL_MS, MIN_HIDDEN_TTL_MS};
use crate::mailbox::address::Address;

/// The most admins of a group.
pub const MAX_ADMINS: usize = 16;
/// The most devices of a group (format 7.2 of the bus).
pub const MAX_DEVICES: usize = 65_535;
/// How long a copy lives in a group whose owner said nothing else.
pub const DEFAULT_COPY_MS: u64 = 300_000;
/// How long a hidden text does.
pub const DEFAULT_HIDDEN_MS: u64 = 60_000;
/// The version of the record.
const VERSION: u64 = 3;
/// The field of [`Settings::alone`].
const ALONE: u16 = 10;
/// The fields of [`Settings::recovery`] and [`Settings::devices`].
const RECOVERY: u16 = 11;
const DEVICES: u16 = 12;
/// The field of [`Settings::own_server`].
const SERVER: u16 = 13;
/// The field of [`Settings::changes`].
const CHANGES: u16 = 14;
/// How long the random bytes of the settings are.
pub const SALT: usize = 16;
/// The longest settings, in bytes: room for the marks of every device a group
/// may have. The mailboxes take what is left.
pub const LONGEST: usize = 16 << 20;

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
    /// How long a hidden text lives, in milliseconds.
    pub hidden_ms: u64,
    /// Whether the host takes in the devices that admins bring without asking its
    /// person ([`crate::bus::locks`]). Not before the group owner says so.
    pub alone: bool,
    /// The server of the person's own that the group uses; None: the project's
    /// ([`Settings::server`]).
    pub own_server: Option<Address>,
    /// How often the group has changed its server. Each one has other mailboxes.
    pub changes: u64,
    /// The mark of the recovery key of the group ([`crate::bus::group::Recovery::mark`]),
    /// by which every device of it knows that key; zeros before the host gave
    /// any settings.
    pub recovery: [u8; 16],
    /// How many devices the group has with these settings, the host among them:
    /// a device has to know it before the bus starts, which asks for its memory
    /// first.
    pub devices: u32,
    /// What the host notes of the devices: each device once, by its ID, and
    /// none of which nothing is noted.
    pub marks: Vec<Mark>,
    /// The mailboxes of the devices that have one, each device once, by its ID.
    pub cards: Vec<(DeviceId, Card)>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            number: 0,
            salt: [0; SALT],
            copy_ms: DEFAULT_COPY_MS,
            hidden_ms: DEFAULT_HIDDEN_MS,
            alone: false,
            own_server: None,
            changes: 0,
            recovery: [0; 16],
            devices: 0,
            marks: Vec::new(),
            cards: Vec::new(),
        }
    }
}

const fn first(epoch: u16) -> u64 {
    (epoch as u64) << 32 | 1
}

impl Settings {
    /// The settings as bytes, the same ones for the same settings: the record,
    /// and what the others ask for. The cards in them are secret.
    pub fn keep(&self) -> Zeroizing<Vec<u8>> {
        self.fields(Some(self.number))
    }

    fn fields(&self, number: Option<u64>) -> Zeroizing<Vec<u8>> {
        let mut marks = Vec::with_capacity(self.marks.len().saturating_mul(MARK));
        self.marks.iter().for_each(|m| m.write(&mut marks));
        let cards: Vec<_> = self.cards.iter().map(|(d, c)| (d, c.encode())).collect();
        let cards = cards.iter().map(|(d, c)| Value::Array(Vec::from([Value::Bytes(&d.0), Value::Bytes(c)])));
        let server = self.own_server.as_ref().map(|a| Zeroizing::new(a.link()));
        let mut fields = Vec::from([(0, Value::Uint(VERSION))]);
        fields.extend(number.map(|n| (4, Value::Uint(n))));
        fields.extend([
            (5, Value::Uint(self.copy_ms)),
            (6, Value::Uint(self.hidden_ms)),
            (7, Value::Bytes(&marks)),
            (8, Value::Bytes(&self.salt)),
            (9, Value::Array(cards.collect())),
        ]);
        // It is there only when it is on.
        fields.extend(self.alone.then_some((ALONE, Value::Uint(1))));
        fields.extend([(RECOVERY, Value::Bytes(&self.recovery)), (DEVICES, Value::Uint(self.devices.into()))]);
        fields.extend(server.as_ref().map(|l| (SERVER, Value::Text(l))));
        fields.extend((self.changes > 0).then_some((CHANGES, Value::Uint(self.changes))));
        Zeroizing::new(Value::Map(fields).encode())
    }

    /// What of them the group owner signs, as bytes: all that the owner alone
    /// changes. The number is not among it.
    pub fn signed(&self) -> Zeroizing<Vec<u8>> {
        self.fields(None)
    }

    /// Whether the group owner decides the same in both. Where the mailboxes are
    /// is nothing they decide.
    pub fn same(&self, other: &Settings) -> bool {
        let decides = |s: &Settings| (s.copy_ms, s.hidden_ms, s.alone);
        decides(self) == decides(other) && self.server_now() == other.server_now() && self.marks == other.marks
    }

    /// The hash that a group state has of them.
    pub fn hash(&self) -> [u8; 32] {
        sha256(&self.signed())
    }

    /// The settings that [`Settings::keep`] wrote, and no other bytes.
    pub fn restore(bytes: &[u8]) -> Result<Settings, Error> {
        if bytes.len() > LONGEST {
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
        let card = |v: &Value<'_>| {
            let Some([Value::Bytes(d), Value::Bytes(c)]) = v.as_array() else { return None };
            Some((DeviceId::from_reference(d)?, Card::read(c)?))
        };
        let cards = v.get(9).and_then(Value::as_array).ok_or(Error::Broken("settings/cards"))?;
        let cards: Option<Vec<(DeviceId, Card)>> = cards.iter().map(card).collect();
        let salt = v.get(8).and_then(Value::as_bytes).and_then(|b| b.try_into().ok());
        let recovery = v.get(RECOVERY).and_then(Value::as_bytes).and_then(|b| b.try_into().ok());
        let server = |l: &Value<'_>| l.as_text().and_then(Address::from_own_link);
        let server = v.get(SERVER).map(|l| server(l).ok_or(Error::Broken("settings/server"))).transpose()?;
        let devices = uint(DEVICES).and_then(|n| u32::try_from(n).ok());
        let s = Settings {
            salt: salt.ok_or(Error::Broken("settings/salt"))?,
            number: uint(4).ok_or(Error::Broken("settings/number"))?,
            copy_ms: uint(5).filter(|ms| copy_ok(*ms)).ok_or(Error::Broken("settings/copy"))?,
            hidden_ms: uint(6).filter(|ms| hidden_ok(*ms)).ok_or(Error::Broken("settings/hidden"))?,
            alone: v.get(ALONE).is_some(),
            own_server: server,
            changes: v.get(CHANGES).map_or(Some(0), Value::as_uint).ok_or(Error::Broken("settings/server"))?,
            recovery: recovery.ok_or(Error::Broken("settings/recovery"))?,
            devices: devices.ok_or(Error::Broken("settings/devices"))?,
            marks: marks.filter(|_| rest.is_empty()).ok_or(Error::Broken("settings/marks"))?,
            cards: cards.ok_or(Error::Broken("settings/cards"))?,
        };
        let in_order = s.marks.is_sorted_by(|a, b| a.device < b.device) && !s.marks.iter().any(Mark::is_empty);
        if !in_order || s.admins().count() > MAX_ADMINS {
            return Err(Error::Broken("settings/marks"));
        }
        if !s.cards.is_sorted_by(|a, b| a.0 < b.0) {
            return Err(Error::Broken("settings/cards"));
        }
        if s.keep().as_slice() != bytes {
            return Err(Error::Broken("settings/form"));
        }
        Ok(s)
    }

    /// The mailbox of `device`, as the host has it.
    pub fn card(&self, device: DeviceId) -> Option<&Card> {
        let at = self.cards.binary_search_by_key(&device, |(d, _)| *d).ok()?;
        self.cards.get(at).map(|(_, c)| c)
    }

    /// The settings after `device` said where its mailbox is, or that it has
    /// none; None when there is no room for one more.
    pub fn with_card(&self, device: DeviceId, card: Option<&Card>) -> Option<Settings> {
        let mut s = self.clone();
        match (s.cards.binary_search_by_key(&device, |(d, _)| *d), card) {
            (Ok(at), Some(card)) => s.cards.iter_mut().skip(at).take(1).for_each(|(_, c)| c.clone_from(card)),
            (Ok(at), None) => drop(s.cards.remove(at)),
            (Err(at), Some(card)) => s.cards.insert(at, (device, card.clone())),
            (Err(_), None) => {}
        }
        (s.keep().len() <= LONGEST).then_some(s)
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
        s.cards.retain(|(d, _)| devices.contains(d));
        s.devices = u32::try_from(devices.len()).unwrap_or(u32::MAX);
        s.number = self.number.saturating_add(1).max(first(epoch));
        crate::random::fill(&mut s.salt).map_err(|e| Error::Random(alloc::format!("{e}")))?;
        Ok(s)
    }

    /// The settings after the person changed the lifetimes; None keeps one, 0
    /// is the default.
    pub fn with_lifetimes(&self, copy_ms: Option<u64>, hidden_ms: Option<u64>) -> Result<Settings, Error> {
        let or = |ms: Option<u64>, kept, default| match ms {
            None => kept,
            Some(0) => default,
            Some(ms) => ms,
        };
        let mut s = self.clone();
        s.copy_ms = or(copy_ms, self.copy_ms, DEFAULT_COPY_MS);
        s.hidden_ms = or(hidden_ms, self.hidden_ms, DEFAULT_HIDDEN_MS);
        if !copy_ok(s.copy_ms) {
            return Err(lifetime("A copy lives from 1 minute to 1 hour."));
        }
        if !hidden_ok(s.hidden_ms) {
            return Err(lifetime("A hidden text lives from 5 seconds to 2 minutes."));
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

    /// The server that every device of the group uses over the internet.
    pub fn server(&self) -> Address {
        self.own_server.clone().unwrap_or_else(Address::project)
    }

    /// The settings after the person named the server of the group; the project's
    /// own one is none of theirs.
    pub fn with_server(&self, server: Address) -> Settings {
        if server == self.server() {
            return self.clone();
        }
        let own_server = Some(server).filter(|a| *a != Address::project());
        Settings { own_server, changes: self.changes.saturating_add(1), ..self.clone() }
    }

    fn server_now(&self) -> (&Option<Address>, u64) {
        (&self.own_server, self.changes)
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

fn hidden_ok(ms: u64) -> bool {
    (MIN_HIDDEN_TTL_MS..=MAX_HIDDEN_TTL_MS).contains(&ms)
}

fn lifetime(message: &'static str) -> Error {
    Error::Rule { code: "group/lifetime", message }
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;
    use crate::bus::card::tests::card;
    use crate::bus::mark::DeviceKind;

    const fn device(n: u8) -> DeviceId {
        DeviceId([n; 32])
    }

    const PHONE: Says = Says { key: KeyPlace::Hardware, kind: DeviceKind::Phone };
    const PC: Says = Says { key: KeyPlace::File, kind: DeviceKind::Computer };

    fn marked() -> Settings {
        let first = Settings { number: 7, salt: [9; SALT], recovery: [6; 16], devices: 3, ..Settings::default() };
        let s = Settings { copy_ms: 60_000, hidden_ms: 5_000, ..first };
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
        let mut bytes = vec![0xa9, 0, 3, 4, 7, 5, 0x19, 0xea, 0x60, 6, 0x19, 0x13, 0x88, 7, 0x58, 70];
        bytes.extend([&[1; 32][..], &[0, 1, 1], &[2; 32], &[1, 2, 2], &[8, 0x50], &[9; SALT], &[9, 0x80]].concat());
        let last = [&[11, 0x50][..], &[6; 16], &[12, 3]].concat();
        bytes.extend(&last);
        assert_eq!(*marked().keep(), bytes);
        // The group owner signs all of it but the number.
        bytes.drain(3..5);
        bytes[0] = 0xa8;
        assert_eq!(*marked().signed(), bytes);
        assert_eq!(marked().hash(), sha256(&bytes));
        // The admins may bring devices alone: one more field, under the hash.
        bytes[0] = 0xa9;
        bytes.truncate(bytes.len() - last.len());
        bytes.extend([&[10, 1], last.as_slice()].concat());
        let alone = marked().with_alone(true);
        assert_eq!(*alone.signed(), bytes);
        assert_ne!(alone.hash(), marked().hash());
        assert_eq!(Settings::restore(&alone.keep()).unwrap(), alone);
        assert!(!alone.same(&marked()) && alone.with_alone(false) == marked());
    }

    /// Without a server of their own the group uses the project's, and the record
    /// says nothing of it.
    #[test]
    fn the_person_names_the_server() {
        let s = marked();
        assert_eq!(s.server(), Address::project());
        assert_eq!(s.with_server(Address::project()), s);
        let link = "cbb://server?addr=server.example.org%3A8765&path=a_Path-9";
        let own = s.with_server(Address::from_link(link).unwrap());
        assert_eq!((own.server().link().as_str(), own.hash() == s.hash(), own.same(&s)), (link, false, false));
        assert_eq!(Settings::restore(&own.keep()).unwrap(), own);
        assert_eq!(own.next(2, &[device(9)], device(9), PC).unwrap().server(), own.server());
        assert_eq!(own.with_server(own.server()), own, "nothing changed");
        let back = own.with_server(Address::project());
        assert_eq!((&back.own_server, own.changes, back.changes), (&None, 1, 2));
        assert_eq!(Settings::restore(&back.keep()).unwrap(), back);
        assert!(!back.same(&s));
        assert!(!alloc::format!("{own:?}").contains("a_Path-9"));
    }

    #[test]
    fn a_record_that_does_not_read_says_what_breaks() {
        let broken = |s: Settings| Settings::restore(&s.keep()).unwrap_err();
        let s = Settings::default;
        assert_eq!(broken(Settings { copy_ms: 59_999, ..s() }), Error::Broken("settings/copy"));
        assert_eq!(broken(Settings { copy_ms: 3_600_001, ..s() }), Error::Broken("settings/copy"));
        assert_eq!(broken(Settings { hidden_ms: 4_999, ..s() }), Error::Broken("settings/hidden"));
        assert_eq!(broken(Settings { hidden_ms: 120_001, ..s() }), Error::Broken("settings/hidden"));
        assert_eq!(Settings::restore(b"\xff").unwrap_err(), Error::Broken("settings/cbor"));
        let one = |key, value| {
            let of = [(0, Value::Uint(VERSION)), (4, Value::Uint(1)), (5, Value::Uint(60_000))];
            let mut m = Vec::from(of);
            m.extend([(6, Value::Uint(5_000)), (7, Value::Bytes(&[])), (8, Value::Bytes(&[0; SALT]))]);
            m.push((9, Value::Array(Vec::new())));
            m.extend([(RECOVERY, Value::Bytes(&[0; 16])), (DEVICES, Value::Uint(1))]);
            m.retain(|(k, _)| *k != key);
            m.push((key, value));
            m.sort_by_key(|(k, _)| *k);
            Settings::restore(&Value::Map(m).encode()).unwrap_err()
        };
        assert_eq!(one(0, Value::Uint(4)), Error::Broken("settings/version"));
        assert_eq!(one(0, Value::Uint(2)), Error::Older);
        assert_eq!(one(4, Value::Text("1")), Error::Broken("settings/number"));
        assert_eq!(one(7, Value::Bytes(&[1; 34])), Error::Broken("settings/marks"), "half a mark");
        assert_eq!(one(8, Value::Bytes(&[0; SALT - 1])), Error::Broken("settings/salt"));
        assert_eq!(one(9, Value::Uint(1)), Error::Broken("settings/cards"));
        assert_eq!(one(11, Value::Bytes(&[0; 15])), Error::Broken("settings/recovery"));
        assert_eq!(one(12, Value::Uint(1 << 32)), Error::Broken("settings/devices"));
        assert_eq!(one(13, Value::Text("cbb://server?addr=a:1")), Error::Broken("settings/server"), "another spelling");
        assert_eq!(one(15, Value::Uint(1)), Error::Broken("settings/form"), "a field nobody knows");
        for off in [0, 2] {
            assert_eq!(one(10, Value::Uint(off)), Error::Broken("settings/form"), "it is 1 or not there");
        }
        let long = vec![0; LONGEST + 1];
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
            let first = bytes.len() - (2 + 16 + 2) - 2 - (2 + SALT) - 2 * MARK;
            bytes[first + at] = wrong;
            assert_eq!(Settings::restore(&bytes), refused, "byte {at}");
        }
    }

    /// The mailboxes are in the order of their devices, each once, and change
    /// nothing else. Without room for one more, the settings stay as they are.
    #[test]
    fn each_device_has_one_mailbox() {
        let (a, b) = (card(1, 64), card(2, 128));
        let s = marked().with_card(device(2), Some(&b)).unwrap().with_card(device(1), Some(&a)).unwrap();
        assert_eq!((s.card(device(1)), s.card(device(2)), s.card(device(3))), (Some(&a), Some(&b), None));
        assert_eq!(Settings { cards: Vec::new(), ..s.clone() }, marked());
        assert_eq!(Settings::restore(&s.keep()).unwrap(), s);
        let moved = s.with_card(device(1), Some(&b)).unwrap();
        assert_eq!((moved.card(device(1)), moved.cards.len()), (Some(&b), 2));
        let one = s.with_card(device(1), None).unwrap();
        assert_eq!((one.card(device(1)), one.with_card(device(1), None)), (None, Some(one.clone())));
        let refused = Err(Error::Broken("settings/cards"));
        for cards in [[s.cards[1].clone(), s.cards[0].clone()], [s.cards[0].clone(), s.cards[0].clone()]] {
            assert_eq!(Settings::restore(&Settings { cards: cards.into(), ..s.clone() }.keep()), refused);
        }
        assert!(s.same(&marked()) && s.hash() != marked().hash(), "no change by itself, and signed with one");
        let left = s.next(2, &[device(2), device(9)], device(9), PC).unwrap();
        assert_eq!(left.cards, s.cards[1..], "a device that left has none");
    }

    /// The marks of every device a group may have fit, whatever they say, and
    /// leave room for thousands of mailboxes.
    #[test]
    fn the_marks_of_a_full_group_fit() {
        let devices = u32::try_from(MAX_DEVICES).unwrap();
        let mut s = Settings { number: cbor::MAX_INT, copy_ms: 3_600_000, alone: true, devices, ..Settings::default() };
        for n in 0..devices {
            let mut id = [0; 32];
            id[..4].copy_from_slice(&n.to_be_bytes());
            s.marks.push(Mark { admin: n < 16, says: PHONE, ..Mark::new(DeviceId(id)) });
        }
        assert_eq!(Settings::restore(&s.keep()).unwrap(), s, "a full group reads");
        let mailbox = Settings { cards: Vec::from([(device(1), card(1, 64))]), ..Settings::default() }.keep().len();
        assert!((LONGEST - s.keep().len()) / mailbox > 40_000, "{mailbox} bytes");
        let long = Vec::from_iter((0..60_000u32).map(|n| {
            let mut id = [0; 32];
            id[..4].copy_from_slice(&n.to_be_bytes());
            let address = Address::typed(&alloc::format!("{}.example.org:8765", "x".repeat(60))).unwrap();
            (DeviceId(id), Card { address, ..card(1, 64) })
        }));
        s.cards = long;
        assert!(s.keep().len() > LONGEST);
        assert_eq!(s.with_card(device(255), Some(&card(1, 64))), None, "there is no room for one more");
        s.cards = Vec::new();
        s.marks.truncate(3);
        let length = s.keep().len();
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
        assert!(!of(|s| s.copy_ms += 1) && !of(|s| s.hidden_ms += 1) && !of(|s| s.salt[0] ^= 1));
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
        assert_eq!((changed.copy_ms, changed.hidden_ms), (600_000, DEFAULT_HIDDEN_MS));
        assert_eq!(changed.with_lifetimes(Some(0), Some(0)).unwrap(), s);
        assert_eq!(code(s.with_lifetimes(Some(10), None)), "group/lifetime");
        assert_eq!(code(s.with_lifetimes(None, Some(121_000))), "group/lifetime");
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
