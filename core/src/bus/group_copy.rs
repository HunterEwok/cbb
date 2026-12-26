// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The copy of the group as a device keeps it (docs/bus-owner.md, "The copy of
//! the group"): what the bus made at the group owner's last change, the
//! settings that belong to it, which one it is and when it was made. Another
//! device becomes the host with it and with the recovery key
//! ([`crate::bus::moving`]).
//!
//! The bus checks every signature in it before a device takes the group from
//! it, and it has no private key in it. The settings in it say where the
//! mailboxes of the devices are, so it lies sealed on the disk; every device of
//! the group knows them, and it goes from one to another as anything else.
//!
//! A device outside the group asks for it on the local network with the
//! recovery key alone. The copy names the devices of the group, so what it gets
//! is sealed ([`crate::seal`]) to a public key that the host made from the
//! recovery key and put beside the copy: whoever has the recovery key opens it,
//! and nobody else, a device of the group neither. The key pair serves for
//! nothing else, and the owner key of the group signs nothing for it.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use cpb::device::names::RecordKind;
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::Zeroizing;

use crate::bus::error::Error;
use crate::bus::local::{Number, Present};
use crate::bus::owner::SEED;
use crate::bus::recognition::{Secret, keyed, mac};
use crate::bus::records::{RecordName, Stored};
use crate::bus::settings::Settings;
use crate::bytes::sha256;
use crate::cbor::{self, Value};
use crate::seal;
use crate::secret::ct_eq;
use crate::sheet::yubikey::{PLACE, Place};

/// The longest copy a device keeps, in bytes, with what is around it.
pub const MAX_COPY: usize = 16 << 20;
/// The version of the record and of an answer.
const VERSION: u64 = 1;
/// The used recovery keys a copy knows; the oldest go first.
const MAX_USED: usize = 16;
/// The record of a change that the group owner approved and the group has not
/// taken yet.
const APPROVED_CHANGE: u32 = RecordKind::ApprovedChange.value();
/// What the key pair of a recovery key is made with, what its mark is, and what
/// an answer is bound to beside its connection.
const COPY_KEY: &[u8] = b"cbb group copy key v1";
const USED_MARK: &[u8] = b"cbb group copy used v1";
const ANSWER: &[u8] = b"cbb group copy answer v1";
/// What an answer begins with.
const COPY: u8 = 1;
const USED: u8 = 2;

/// How long the name of a recovery key is.
pub const NAME: usize = 32;
/// The label of the TLS exporter that binds an answer to its connection.
pub const EXPORTER: &[u8] = b"EXPORTER-cbb-group-copy-v1";

/// Which copy of the group it is: the greater one is newer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Edition {
    /// The epoch of the group, which grows with each move.
    pub epoch: u16,
    /// The number of the group state.
    pub state: u32,
}

impl From<(u16, u32)> for Edition {
    fn from((epoch, state): (u16, u32)) -> Edition {
        Edition { epoch, state }
    }
}

/// What a recovery key opens an answer with, and asks for it by.
pub struct Opens {
    secret: Zeroizing<[u8; seal::SECRET_SIZE]>,
    public: Vec<u8>,
    mark: Zeroizing<[u8; 32]>,
}

/// The value of the recovery key with this seed for one use.
fn derived(seed: &[u8; SEED], label: &[u8]) -> Zeroizing<[u8; 32]> {
    let mut value = Zeroizing::new([0; 32]);
    // The length is right for this KDF.
    let _ = Hkdf::<Sha256>::new(None, seed).expand(label, value.as_mut_slice());
    value
}

impl Opens {
    /// The key pair of the recovery key with this seed.
    pub fn of(seed: &[u8; SEED]) -> Opens {
        let secret = derived(seed, COPY_KEY);
        // Every value of this length is a secret of the seal.
        let public = seal::public_key(secret.as_slice()).unwrap_or_default();
        Opens { secret, public, mark: derived(seed, USED_MARK) }
    }

    /// The name it asks by. It says nothing of the recovery key, and only those
    /// who keep a copy of the group know whose it is.
    pub fn name(&self) -> [u8; NAME] {
        sha256(&self.public)
    }

    /// Opens an answer from the connection that gave `exported`; None when it is
    /// no answer to this recovery key.
    pub fn answered(&self, exported: &[u8; 32], answer: &[u8]) -> Option<Answered> {
        let (is, answer) = answer.split_first()?;
        if *is == USED {
            return ct_eq(&used(&self.mark, exported), answer).then_some(Answered::Used);
        }
        if *is != COPY {
            return None;
        }
        let clear = Zeroizing::new(seal::open(self.secret.as_slice(), &bound(exported), answer).ok()?);
        let v = cbor::decode(&clear).ok()?;
        let uint = |key| v.get(key).and_then(Value::as_uint);
        uint(0).filter(|v| *v == VERSION)?;
        let bytes = |key| v.get(key).and_then(Value::as_bytes);
        let local = match (uint(6), uint(7), bytes(8)) {
            (None, None, None) => None,
            (Some(epoch), Some(count), Some(secret)) => Some(Present {
                number: Number { epoch: epoch.try_into().ok()?, count: count.try_into().ok()? },
                secret: Secret::new(secret.try_into().ok()?),
            }),
            _ => return None,
        };
        Some(Answered::Copy {
            local,
            from: v.get(1).and_then(Value::as_text)?.to_string(),
            state: (uint(2)?.try_into().ok()?, uint(3)?.try_into().ok()?),
            copy: Held::read(bytes(5)?).ok()?.with(Settings::restore(bytes(4)?).ok()?),
        })
    }
}

/// Proves on the connection that gave `exported` that the recovery key with
/// this mark was used.
fn used(mark: &[u8; 32], exported: &[u8; 32]) -> [u8; 32] {
    mac(&keyed(mark), &[ANSWER, exported])
}

fn bound(exported: &[u8; 32]) -> Vec<u8> {
    [ANSWER, exported].concat()
}

/// What a device that gives its copy says beside it, sealed with it.
#[derive(Clone, Debug)]
pub struct Beside {
    /// The name of this device in the group.
    pub name: String,
    /// The state of the group that it knows.
    pub state: (u16, u32),
    /// The settings that it has now.
    pub settings: Settings,
    /// Its present local secret.
    pub local: Option<Present>,
}

/// The answer of a device to one who asks it on the local network. It proves
/// that the device is or was of the group, and no more.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant, reason = "one is there at a time")]
pub enum Answered {
    /// A copy of the group.
    Copy {
        /// The name the device has in the group.
        from: String,
        /// The state of the group that it knows.
        state: (u16, u32),
        /// What the devices of the group recognize each other by on a local
        /// network, for the new host to be recognized by them.
        local: Option<Present>,
        /// The copy, with the settings the device has now.
        copy: Held,
    },
    /// The recovery key moved the group before.
    Used,
}

/// A recovery key that moved the group and that the person did not say to be
/// gone: until it is, whoever has it acts for the group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Former {
    /// Its name ([`Opens::name`]).
    pub name: [u8; NAME],
    /// Where it is on a YubiKey, if it is on one.
    pub place: Option<Place>,
}

/// How long a former recovery key is in a record: its name and its place, which
/// is all zeros for one that is on no YubiKey.
const FORMER: usize = NAME + PLACE;

fn written(f: &Former) -> Vec<u8> {
    [&f.name[..], &f.place.map_or([0; PLACE], |p| p.bytes())].concat()
}

fn read_former(b: &[u8; FORMER]) -> Former {
    let (name, place) = b.split_first_chunk().unwrap_or((&[0; NAME], &[]));
    Former { name: *name, place: place.try_into().ok().and_then(Place::read) }
}

/// What a copy knows of the recovery keys of its group.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recoveries {
    /// The public key to seal to; None when the person kept no recovery key.
    present: Option<Vec<u8>>,
    /// Where that key is on a YubiKey, if it is on one.
    place: Option<Place>,
    /// Those of the used ones that are not gone, the last one at the end.
    former: Vec<Former>,
    /// The names and the marks of those used up before it, the last one at the
    /// end.
    used: Vec<([u8; NAME], [u8; 32])>,
}

impl Recoveries {
    /// Of a new group with the recovery key `next`.
    pub fn new(next: Option<&[u8; SEED]>) -> Recoveries {
        Recoveries { present: next.map(|seed| Opens::of(seed).public), ..Recoveries::default() }
    }

    /// The same ones when the recovery key of the group is on a YubiKey.
    #[must_use]
    pub fn on_yubikey(self, place: Option<Place>) -> Recoveries {
        Recoveries { place, ..self }
    }

    /// The same ones when the person kept no recovery key.
    #[must_use]
    pub fn without(self) -> Recoveries {
        Recoveries { present: None, place: None, ..self }
    }

    /// After a move with the recovery key `by`, when `next` is the new one. `at`
    /// is the YubiKey that `by` was read from.
    #[must_use]
    pub fn moved(&self, by: &[u8; SEED], at: Option<Place>, next: Option<&[u8; SEED]>) -> Recoveries {
        let (mut used, mut former) = (self.used.clone(), self.former.clone());
        let by = Opens::of(by);
        let known = self.place.filter(|_| self.present.as_ref() == Some(&by.public));
        former.push(Former { name: by.name(), place: at.or(known) });
        used.push((by.name(), *by.mark));
        used.drain(..used.len().saturating_sub(MAX_USED));
        former.drain(..former.len().saturating_sub(MAX_USED));
        Recoveries { used, former, ..Recoveries::new(next) }
    }

    /// The recovery keys that moved the group and are not gone.
    pub fn former(&self) -> &[Former] {
        &self.former
    }

    /// The same ones once the former key called `name` is gone; None when there
    /// is no such key.
    pub fn gone(&self, name: &[u8; NAME]) -> Option<Recoveries> {
        let mut left = self.clone();
        left.former.retain(|f| f.name != *name);
        (left.former.len() < self.former.len()).then_some(left)
    }
}

/// A copy of the group on a device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    /// Which one it is.
    pub edition: Edition,
    /// When the host made it, in milliseconds since 1970; 0 when it did not
    /// know the time.
    pub made_ms: u64,
    /// The settings of the group with it.
    pub settings: Settings,
    /// Who may ask for it from outside the group.
    pub recoveries: Recoveries,
    record: Vec<u8>,
    /// Where the copy of the bus begins in the record.
    group: usize,
    sha256: [u8; 32],
}

impl Held {
    /// The copy in the `records` of a host whose group is in the state `edition`;
    /// None while they do not say that it is of that state.
    ///
    /// The bus writes the change that the group owner approved, then the copy, and
    /// only then the group takes the change, whose record goes last. So while that
    /// record is there the copy may be of the state before or of the next one, and
    /// without it the copy is of the state in force. The bus goes on with a change
    /// that waits, also after a restart, and nobody has to do anything for it.
    pub fn of_host(
        records: &[Stored],
        edition: Edition,
        made_ms: u64,
        recoveries: &Recoveries,
    ) -> Result<Option<Held>, Error> {
        let of = |name| records.iter().find(|(n, _)| *n == name).map(|(_, bytes)| bytes.as_slice());
        let change = |name: RecordName| matches!(name, RecordName::Bus { kind, .. } if kind == APPROVED_CHANGE);
        let Some(group) = of(RecordName::GroupCopy).filter(|_| !records.iter().any(|(name, _)| change(*name))) else {
            return Ok(None);
        };
        let settings = of(RecordName::Settings).map_or(Ok(Settings::default()), Settings::restore)?;
        Held::new(edition, made_ms, &settings, recoveries, group).map(Some)
    }

    /// The copy `group` of the bus, which is `edition`.
    pub fn new(
        edition: Edition,
        made_ms: u64,
        settings: &Settings,
        recoveries: &Recoveries,
        group: &[u8],
    ) -> Result<Held, Error> {
        let settings = settings.keep();
        let used = recoveries.used.iter().flat_map(|(name, mark)| [*name, *mark]).collect::<Vec<_>>().concat();
        let mut m = Vec::from([
            (0, Value::Uint(VERSION)),
            (1, Value::Uint(edition.epoch.into())),
            (2, Value::Uint(edition.state.into())),
            (3, Value::Uint(made_ms)),
            (4, Value::Bytes(&settings)),
            (5, Value::Bytes(&used)),
        ]);
        let place = recoveries.place.map(|p| p.bytes());
        let former: Vec<u8> = recoveries.former.iter().flat_map(written).collect();
        m.extend(recoveries.present.as_ref().map(|k| (6, Value::Bytes(k))));
        m.extend(place.as_ref().map(|p| (7, Value::Bytes(p))));
        m.extend([(8, Value::Bytes(&former)), (9, Value::Bytes(group))]);
        Held::read(&Value::Map(m).encode())
    }

    /// Reads a record, from the disk or from another device. Nothing says yet
    /// that the bus takes it.
    pub fn read(record: &[u8]) -> Result<Held, Error> {
        if record.len() > MAX_COPY {
            return Err(Error::Broken("copy/length"));
        }
        let v = cbor::decode(record).map_err(|_| Error::Broken("copy/cbor"))?;
        let uint = |key| v.get(key).and_then(Value::as_uint);
        if uint(0) != Some(VERSION) {
            return Err(Error::Broken("copy/version"));
        }
        let edition = uint(1).and_then(|n| n.try_into().ok()).zip(uint(2).and_then(|n| n.try_into().ok()));
        let (epoch, state) = edition.ok_or(Error::Broken("copy/edition"))?;
        let settings = v.get(4).and_then(Value::as_bytes).ok_or(Error::Broken("copy/settings"))?;
        let key = |k: &Value<'_>| k.as_bytes().filter(|k| k.len() == seal::PUBLIC_KEY_SIZE).map(<[u8]>::to_vec);
        let (used, rest) = v.get(5).and_then(Value::as_bytes).ok_or(Error::Broken("copy/used"))?.as_chunks::<32>();
        let (used, half) = used.as_chunks::<2>();
        if !rest.is_empty() || !half.is_empty() || used.len() > MAX_USED {
            return Err(Error::Broken("copy/used"));
        }
        let used = used.iter().map(|[name, mark]| (*name, *mark)).collect();
        let present = v.get(6).map(|k| key(k).ok_or(Error::Broken("copy/recovery"))).transpose()?;
        let place = |p: &Value<'_>| p.as_bytes().and_then(|p| p.try_into().ok()).and_then(Place::read);
        let place = v.get(7).map(|p| place(p).ok_or(Error::Broken("copy/place"))).transpose()?;
        let former = v.get(8).and_then(Value::as_bytes).ok_or(Error::Broken("copy/former"))?.as_chunks::<FORMER>();
        let former = Some(former).filter(|(f, rest)| rest.is_empty() && f.len() <= MAX_USED);
        let former = former.ok_or(Error::Broken("copy/former"))?.0.iter().map(read_former).collect();
        let group = v.get(9).and_then(Value::as_bytes).ok_or(Error::Broken("copy/group"))?.len();
        let fields =
            8_usize.saturating_add(usize::from(present.is_some())).saturating_add(usize::from(place.is_some()));
        if v.as_map().is_none_or(|m| m.len() != fields) {
            return Err(Error::Broken("copy/form"));
        }
        Ok(Held {
            edition: Edition { epoch, state },
            made_ms: uint(3).ok_or(Error::Broken("copy/date"))?,
            settings: Settings::restore(settings)?,
            recoveries: Recoveries { present, place, former, used },
            // The last field is the last of the bytes.
            group: record.len().saturating_sub(group),
            record: record.to_vec(),
            sha256: sha256(record),
        })
    }

    /// The record.
    pub fn record(&self) -> &[u8] {
        &self.record
    }

    /// The SHA-256 of the record.
    pub fn sha256(&self) -> &[u8; 32] {
        &self.sha256
    }

    /// The copy as the bus wrote it.
    pub fn group(&self) -> &[u8] {
        self.record.get(self.group..).unwrap_or_default()
    }

    /// Whether `name` is of the recovery key of the group, or of a used one.
    pub fn knows(&self, name: &[u8; NAME]) -> bool {
        self.is_used(name) || self.recoveries.present.as_ref().is_some_and(|k| sha256(k) == *name)
    }

    /// This copy with the settings `now` of the same device, when they differ
    /// in nothing that the group owner signed with the copy.
    #[must_use]
    pub fn with(mut self, now: Settings) -> Held {
        if now.number > self.settings.number && now.signed() == self.settings.signed() {
            self.settings = now;
        }
        self
    }

    /// Whether the recovery key called `name` moved the group before this copy.
    pub fn is_used(&self, name: &[u8; NAME]) -> bool {
        self.recoveries.used.iter().any(|(used, _)| used == name)
    }

    /// The answer of this device to one who asks by the `name` of a recovery key
    /// on the connection that gave `exported`. None for a name that is none of
    /// the group's.
    pub fn answer(
        &self,
        name: &[u8; NAME],
        exported: &[u8; 32],
        beside: &Beside,
    ) -> Result<Option<Vec<u8>>, crate::error::Error> {
        let Some(to) = self.recoveries.present.as_ref().filter(|k| sha256(k) == *name) else {
            let was = self.recoveries.used.iter().find(|(used, _)| used == name);
            return Ok(was.map(|(_, mark)| [&[USED][..], &used(mark, exported)].concat()));
        };
        let settings = beside.settings.keep();
        let mut m = Vec::from([
            (0, Value::Uint(VERSION)),
            (1, Value::Text(&beside.name)),
            (2, Value::Uint(beside.state.0.into())),
            (3, Value::Uint(beside.state.1.into())),
            (4, Value::Bytes(&settings)),
            (5, Value::Bytes(&self.record)),
        ]);
        if let Some(Present { number, secret }) = &beside.local {
            m.extend([
                (6, Value::Uint(number.epoch.into())),
                (7, Value::Uint(number.count.into())),
                (8, Value::Bytes(secret.as_slice())),
            ]);
        }
        let sealed = seal::seal(to, &bound(exported), &Zeroizing::new(Value::Map(m).encode()))?;
        Ok(Some([&[COPY][..], &sealed].concat()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EDITION: Edition = Edition { epoch: 3, state: 9 };
    const EXPORTED: [u8; 32] = [8; 32];

    fn held(recoveries: &Recoveries) -> Held {
        Held::new(EDITION, 5, &Settings::default(), recoveries, b"the group").unwrap()
    }

    fn beside(local: Option<Present>) -> Beside {
        Beside { name: "desk".into(), state: (3, 11), settings: Settings::default(), local }
    }

    #[test]
    fn a_copy_reads_back_and_a_damaged_one_does_not() {
        let held = held(&Recoveries::new(Some(&[1; SEED])).moved(&[1; SEED], None, Some(&[2; SEED])));
        assert_eq!((held.edition, held.made_ms, held.group()), (EDITION, 5, &b"the group"[..]));
        assert_eq!(Held::read(held.record()).unwrap(), held);
        assert_eq!(held.sha256(), &sha256(held.record()));
        for cut in 0..held.record().len() {
            assert!(Held::read(&held.record()[..cut]).is_err(), "{cut}");
        }
        let with = |fields: &[(u16, Value<'_>)]| Held::read(&Value::Map(fields.to_vec()).encode()).unwrap_err();
        let settings = Settings::default().keep();
        let whole = |version| {
            let n = Value::Uint;
            let head = [(0, n(version)), (1, n(1)), (2, n(2)), (3, n(3)), (4, Value::Bytes(&settings))];
            [&head[..], &[(5, Value::Bytes(&[])), (8, Value::Bytes(&[])), (9, Value::Bytes(b"g"))]].concat()
        };
        assert_eq!(with(&whole(2)), Error::Broken("copy/version"));
        assert!(Held::read(&Value::Map(whole(1)).encode()).is_ok());
        assert_eq!(with(&whole(1)[..7]), Error::Broken("copy/group"));
        assert_eq!(with(&whole(1)[..6]), Error::Broken("copy/former"));
        assert_eq!(with(&whole(1)[..5]), Error::Broken("copy/used"));
        let more = [whole(1), Vec::from([(10, Value::Uint(1))])].concat();
        assert_eq!(with(&more), Error::Broken("copy/form"));
        let mut short = whole(1);
        short.insert(6, (6, Value::Bytes(&[1; 5])));
        assert_eq!(with(&short), Error::Broken("copy/recovery"));
        for (key, value) in [(7, &[1; PLACE - 1][..]), (7, &[1; PLACE])] {
            // Of the wrong length, and in a slot where cbb puts nothing.
            let mut placed = whole(1);
            placed.insert(6, (key, Value::Bytes(value)));
            assert_eq!(with(&placed), Error::Broken("copy/place"));
        }
        for n in [FORMER - 1, FORMER * (MAX_USED + 1)] {
            let (mut former, bytes) = (whole(1), alloc::vec![0; n]);
            former[6] = (8, Value::Bytes(&bytes));
            assert_eq!(with(&former), Error::Broken("copy/former"), "{n}");
        }
        assert_eq!(Held::read(&alloc::vec![0; MAX_COPY + 1]), Err(Error::Broken("copy/length")));
    }

    #[test]
    fn a_move_makes_a_newer_copy_and_so_does_a_change() {
        let of = |epoch, state| Edition { epoch, state };
        assert!(of(2, 1) > of(1, 9) && of(1, 9) > of(1, 8) && of(0, 1) > Edition::default());
    }

    #[test]
    fn the_recovery_key_opens_the_answer_and_nothing_else_does() {
        let held = held(&Recoveries::new(Some(&[1; SEED])));
        let (opens, other) = (Opens::of(&[1; SEED]), Opens::of(&[2; SEED]));
        let local = Present { number: Number { epoch: 3, count: 2 }, secret: Secret::new([5; 32]) };
        assert!(!alloc::format!("{local:?}").contains('5'));
        let ask = |by: &Opens| held.answer(&by.name(), &EXPORTED, &beside(Some(local.clone()))).unwrap();
        let answer = ask(&opens).unwrap();
        let of = |local| Answered::Copy { from: "desk".into(), state: (3, 11), local, copy: held.clone() };
        assert_eq!(opens.answered(&EXPORTED, &answer), Some(of(Some(local.clone()))));
        let without = held.answer(&opens.name(), &EXPORTED, &beside(None)).unwrap().unwrap();
        assert_eq!(opens.answered(&EXPORTED, &without), Some(of(None)));
        assert_eq!(other.answered(&EXPORTED, &answer), None);
        assert_eq!(opens.answered(&[9; 32], &answer), None, "another connection");
        assert_eq!(opens.answered(&EXPORTED, &answer[1..]), None);
        assert_eq!(ask(&other), None);
        let shown = |what: &[u8]| answer.windows(what.len()).any(|w| w == what);
        assert!(!shown(b"desk") && !shown(b"the group") && !shown(&[5; 32]));
    }

    #[test]
    fn a_used_recovery_key_hears_so_and_gets_no_copy() {
        let mut all = Recoveries::new(Some(&[0; SEED]));
        for n in 0..18 {
            all = all.moved(&[n; SEED], None, Some(&[n + 1; SEED]));
        }
        let copy = held(&all);
        let ask = |copy: &Held, name: &[u8; 32]| copy.answer(name, &EXPORTED, &beside(None)).unwrap();
        let of = |n: u8| {
            let opens = Opens::of(&[n; SEED]);
            let answer = ask(&copy, &opens.name())?;
            assert_eq!(opens.answered(&[9; 32], &answer), None, "another connection");
            let said = opens.answered(&EXPORTED, &answer).unwrap();
            Some((copy.is_used(&opens.name()), said == Answered::Used))
        };
        let used = Some((true, true));
        assert_eq!([1, 2, 17, 18, 19].map(of), [None, used, used, Some((false, false)), None]);
        assert_eq!(ask(&held(&Recoveries::new(None)), &sha256(b"")), None);
        // Nothing of a used key is there to seal to.
        let old = Opens::of(&[17; SEED]).public;
        assert!(!copy.record().windows(old.len()).any(|w| w == old));
    }

    /// A device has settings that the copy does not have yet; what the group
    /// owner signed is as in the copy.
    #[test]
    fn the_settings_are_those_of_now_unless_the_signed_ones_differ() {
        let copy = held(&Recoveries::default());
        let newer = Settings { number: 7, ..Settings::default() };
        assert_eq!(copy.clone().with(newer.clone()).settings, newer);
        let other = Settings { copy_ms: 60_000, ..newer };
        assert_eq!(copy.clone().with(other).settings, copy.settings);
    }
}
