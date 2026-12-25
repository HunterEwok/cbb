// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! How the devices of a group recognize each other on a local network before
//! one of them says who it is (docs/bus.md, "Finding each other"): the marks
//! of an announcement, and the proof at the start of a connection. Without
//! input or output.
//!
//! Neither gives a right. Who a device is, the bus alone proves, afterwards.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use core::ops::Bound;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{KeyInit, Mac};
use sha2::Sha256;
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bytes::random_bytes;
use crate::secret::ct_eq;
use crate::sync::Mutex;

/// A secret of 32 random bytes.
pub type Secret = Zeroizing<[u8; 32]>;

/// How long a mark is, how many of them an announcement has, and how long
/// each serves, in seconds.
pub const MARK: usize = 16;
pub const MARKS: usize = 3;
pub const STEP_S: u64 = 600;
/// How far another clock may be off for [`Recognition::clock_off`] to see it,
/// in steps: 24 hours.
const MAX_OFF: u64 = 144;

/// The value each end takes from the TLS of a connection, and its label.
pub type Exported = Zeroizing<[u8; 32]>;
pub const EXPORTER: &[u8] = b"EXPORTER-cbb-local-v1";
/// What the end that connected sends first, and what the other one answers.
pub const DIAL: usize = 3 * PROOF;
pub const PROOF: usize = 32;

const DIALS: &[u8] = b"cbb dial";
const ANSWERS: &[u8] = b"cbb answer";

pub(super) type Hmac = hmac::Hmac<Sha256>;

#[allow(clippy::expect_used, reason = "HMAC takes a key of any length")]
pub(super) fn keyed(key: &[u8]) -> Hmac {
    <Hmac as KeyInit>::new_from_slice(key).expect("HMAC takes any key")
}

pub(super) fn mac(key: &Hmac, parts: &[&[u8]]) -> [u8; 32] {
    let mut m = key.clone();
    parts.iter().for_each(|p| m.update(p));
    m.finalize().into_bytes().into()
}

/// HKDF-SHA256 of a secret without a salt.
#[allow(clippy::expect_used, reason = "HKDF gives 32 bytes")]
fn derived(secret: &[u8; 32], info: &[&[u8]]) -> Secret {
    let mut out = Zeroizing::new([0u8; 32]);
    let made = hkdf::Hkdf::<Sha256>::new(None, secret).expand_multi_info(info, out.as_mut_slice());
    made.expect("32 bytes are not too many");
    out
}

/// The return secret of the host that is made together with the recovery key of
/// this seed: whoever takes the group over with that key finds the devices that
/// slept by it.
pub fn return_secret(recovery: &[u8; 32]) -> Secret {
    derived(recovery, &[b"cbb local return secret v1"])
}

/// The return key of `device`, which it shares with the host alone.
pub fn return_key(secret: &Secret, device: DeviceId) -> Secret {
    derived(secret, &[b"cbb local return v1", &device.0])
}

/// The two keys made from a local secret or a return key.
pub struct Keys {
    mark: Hmac,
    proof: Hmac,
}

impl Keys {
    /// The keys of `secret`.
    pub fn of(secret: &Secret) -> Keys {
        let key = |info: &[u8]| keyed(derived(secret, &[info]).as_slice());
        Keys { mark: key(b"cbb local mark v1"), proof: key(b"cbb local proof v1") }
    }

    fn mark(&self, place: &Place, step: u64) -> [u8; 32] {
        mac(&self.mark, &[b"cbb mark", &place.name, &place.port.to_be_bytes(), &step.to_be_bytes()])
    }

    fn marked(&self, place: &Place, step: u64, marks: &[&[u8; MARK]]) -> bool {
        let made = self.mark(place, step);
        let (made, _) = made.split_at(MARK);
        // No short cut: the time says nothing of the mark that fits.
        marks.iter().fold(false, |fits, m| fits | ct_eq(made, *m))
    }

    /// Whether the third mark of a place was made with these keys within a
    /// step of `step`: its device waits for the host.
    pub fn calls(&self, place: &Place, marks: &Marks, step: u64) -> bool {
        near(step, 1).any(|s| self.marked(place, s, &[&marks.0[2]]))
    }

    fn dial(&self, exported: &Exported) -> [u8; PROOF] {
        mac(&self.proof, &[DIALS, exported.as_slice()])
    }

    fn answer(&self, exported: &Exported) -> [u8; PROOF] {
        mac(&self.proof, &[ANSWERS, exported.as_slice()])
    }
}

fn near(step: u64, off: u64) -> impl Iterator<Item = u64> {
    step.saturating_sub(off)..=step.saturating_add(off)
}

/// The step at `unix`, in seconds since 1970.
pub fn step(unix: u64) -> u64 {
    unix / STEP_S
}

/// What an announcement says of its place, bound into its marks: the random
/// name and the port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    /// The random name.
    pub name: [u8; 8],
    /// The port.
    pub port: u16,
}

impl Place {
    /// The place the network names `name`, 16 digits in lower case with or
    /// without the service behind them; None for a name of another form.
    pub fn of(name: &str, port: u16) -> Option<Place> {
        let (digits, _) = name.split_once('.').unwrap_or((name, ""));
        let digits: &[u8; 16] = digits.as_bytes().try_into().ok()?;
        let (pairs, _) = digits.as_chunks::<2>();
        let value = |d: u8| match d {
            b'0'..=b'9' => Some(d.wrapping_sub(b'0')),
            b'a'..=b'f' => Some(d.wrapping_sub(b'a').wrapping_add(10)),
            _ => None,
        };
        let mut place = Place { name: [0; 8], port };
        for (byte, pair) in place.name.iter_mut().zip(pairs) {
            *byte = pair.iter().try_fold(0u8, |b, d| Some(b << 4 | value(*d)?))?;
        }
        Some(place)
    }
}

/// The three marks of an announcement: with the local secret, with the one
/// before and with the return key; random bytes stand for one that is
/// missing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marks(pub [[u8; MARK]; MARKS]);

impl Marks {
    /// As the TXT record has them.
    pub fn text(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.0.concat())
    }

    /// Reads [`Marks::text`]; None for anything else.
    pub fn read(text: &str) -> Option<Marks> {
        let mut all = [0u8; MARK * MARKS];
        let length = URL_SAFE_NO_PAD.decode_slice(text, &mut all).ok()?;
        let (marks, _) = all.as_chunks::<MARK>();
        if length == MARK * MARKS { marks.try_into().ok().map(Marks) } else { None }
    }
}

/// The value of `key` in a TXT record: strings with their length before them,
/// of which the first with the key counts. None as well when the record is
/// cut short before it.
pub fn txt<'a>(record: &'a [u8], key: &str) -> Option<&'a str> {
    let mut rest = record;
    while let [length, tail @ ..] = rest {
        let (one, tail) = tail.split_at_checked((*length).into())?;
        rest = tail;
        let mut parts = one.splitn(2, |b| *b == b'=');
        if parts.next().is_some_and(|k| k.eq_ignore_ascii_case(key.as_bytes())) {
            return core::str::from_utf8(parts.next().unwrap_or_default()).ok();
        }
    }
    None
}

/// Which end of a proven connection says first who it is. The other one is
/// silent until the bus took that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum First {
    /// This one: the other end proved this device's local secret or its
    /// return key.
    This,
    /// The other one.
    Other,
}

/// A return key that the host tries: its device, and which one of that device it
/// is. After a move a device has the one of a host before.
pub type Waited = (DeviceId, u8);

/// What this device recognizes its group by.
#[derive(Default)]
pub struct Recognition {
    /// The local secret, and the one before while it is taken.
    current: Option<Keys>,
    before: Option<Keys>,
    /// The return key of this device.
    own: Option<Keys>,
    /// On the host the return keys of the devices that are not up to date.
    away: BTreeMap<Waited, Keys>,
    /// Counts the changes.
    version: u64,
}

/// What a device recognizes its group by, for everything that connects it.
pub type Shared = Arc<Mutex<Recognition>>;

impl Recognition {
    /// Counts the changes: the marks made before the last one are old.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// The secrets and the return key of this device.
    pub fn know(&mut self, current: Option<&Secret>, before: Option<&Secret>, own: Option<&Secret>) {
        self.version = self.version.wrapping_add(1);
        [self.current, self.before, self.own] = [current, before, own].map(|s| s.map(Keys::of));
    }

    /// The devices that are not up to date, with their return keys: one device may
    /// have several.
    pub fn wait_for(&mut self, away: impl Iterator<Item = (DeviceId, Secret)>) {
        self.version = self.version.wrapping_add(1);
        self.away.clear();
        for (device, key) in away {
            // Of a host and the two before it at the most.
            let n = u8::try_from(self.of(device).count()).unwrap_or(u8::MAX);
            self.away.insert((device, n), Keys::of(&key));
        }
    }

    /// `device` is up to date.
    pub fn is_back(&mut self, device: DeviceId) {
        self.away.retain(|(d, _), _| *d != device);
    }

    fn of(&self, device: DeviceId) -> impl Iterator<Item = &Keys> {
        self.away.range((device, 0)..=(device, u8::MAX)).map(|(_, keys)| keys)
    }

    /// The next return key after `last` of a device that is not up to date;
    /// after the last one the first again.
    pub fn next_away(&self, last: Option<Waited>) -> Option<(Waited, &Keys)> {
        let after = last.map_or(Bound::Unbounded, Bound::Excluded);
        let next = self.away.range((after, Bound::Unbounded)).next().or_else(|| self.away.first_key_value());
        next.map(|(d, keys)| (*d, keys))
    }

    /// How many return keys there are of the devices that are not up to date.
    pub fn away(&self) -> usize {
        self.away.len()
    }

    /// Whether a device of the group could know this one by its marks.
    pub fn is_known(&self) -> bool {
        self.current.is_some() || self.before.is_some() || self.own.is_some()
    }

    /// The marks of this device at `place`.
    pub fn marks(&self, place: &Place, step: u64) -> Marks {
        let mark = |keys: &Option<Keys>| match keys {
            Some(k) => {
                let made = k.mark(place, step);
                made.first_chunk().copied().unwrap_or_default()
            }
            None => random_bytes(),
        };
        Marks([mark(&self.current), mark(&self.before), mark(&self.own)])
    }

    /// Whether a device with the local secret or the one before announced
    /// `place` within a step of `step`. The secret before of both is no
    /// ground to connect: neither would say who it is.
    pub fn fits(&self, place: &Place, marks: &Marks, step: u64) -> bool {
        self.fits_at(place, marks, near(step, 1))
    }

    fn fits_at(&self, place: &Place, marks: &Marks, mut steps: impl Iterator<Item = u64>) -> bool {
        let [current, before, _] = &marks.0;
        steps.any(|s| {
            let now = self.current.as_ref().is_some_and(|k| k.marked(place, s, &[current, before]));
            now || self.before.as_ref().is_some_and(|k| k.marked(place, s, &[current]))
        })
    }

    /// By how many minutes the clock of `place` is ahead of this one, when
    /// its marks would fit up to 24 hours off and not now.
    pub fn clock_off(&self, place: &Place, marks: &Marks, step: u64) -> Option<i64> {
        let mut off = (2..=MAX_OFF).flat_map(|n| [step.checked_add(n), step.checked_sub(n)]).flatten();
        let at = off.find(|s| self.fits_at(place, marks, core::iter::once(*s)))?;
        let steps = i64::try_from(at.abs_diff(step)).ok()?;
        let minutes = steps.saturating_mul(10);
        Some(if at > step { minutes } else { minutes.saturating_neg() })
    }

    /// What this device sends first over a connection it made; `returns` is
    /// the device whose third mark the host found: its key goes before the one
    /// of this device.
    pub fn dial(&self, exported: &Exported, returns: Option<Waited>) -> [u8; DIAL] {
        let returns = returns.and_then(|d| self.key(d)).or(self.own.as_ref());
        let mut all = [0u8; DIAL];
        let (parts, _) = all.as_chunks_mut::<PROOF>();
        for (part, keys) in parts.iter_mut().zip([self.current.as_ref(), self.before.as_ref(), returns]) {
            *part = keys.map_or_else(random_bytes, |k| k.dial(exported));
        }
        all
    }

    /// The return key of a device that is not up to date.
    pub fn key(&self, waited: Waited) -> Option<&Keys> {
        self.away.get(&waited)
    }

    /// What this device answers to `dial` of the end that connected, and who
    /// goes first; None when nothing fits, and for a return key of another
    /// device, which [`Recognition::finds`] looks for.
    pub fn answer(&self, dial: &[u8; DIAL], exported: &Exported) -> Option<([u8; PROOF], First)> {
        let (parts, _) = dial.as_chunks::<PROOF>();
        let [current, before, returns] = parts else { return None };
        let fits = |keys: &Option<Keys>, part, first| {
            let k = keys.as_ref()?;
            ct_eq(&k.dial(exported), part).then(|| (k.answer(exported), first))
        };
        // The secret before of both proves only that they were in the group
        // once, so it stays without an answer.
        fits(&self.current, current, First::Other)
            .or_else(|| fits(&self.current, before, First::This))
            .or_else(|| fits(&self.before, current, First::Other))
            .or_else(|| fits(&self.own, returns, First::This))
    }

    /// The same for the return key of a device that is not up to date: tries
    /// `waited`.
    pub fn finds(&self, dial: &[u8; DIAL], exported: &Exported, waited: Waited) -> Option<[u8; PROOF]> {
        let (parts, _) = dial.as_chunks::<PROOF>();
        let returns = parts.last()?;
        let k = self.key(waited)?;
        ct_eq(&k.dial(exported), returns).then(|| k.answer(exported))
    }

    /// Who goes first after the `answer` to what [`Recognition::dial`] made;
    /// None when it proves nothing.
    pub fn answered(&self, answer: &[u8; PROOF], exported: &Exported, returns: Option<Waited>) -> Option<First> {
        let fits = |keys: Option<&Keys>| keys.is_some_and(|k| ct_eq(&k.answer(exported), answer));
        if fits(self.current.as_ref()) || fits(self.own.as_ref()) {
            return Some(First::This);
        }
        (fits(self.before.as_ref()) || fits(returns.and_then(|d| self.key(d)))).then_some(First::Other)
    }
}

#[cfg(test)]
mod tests;
