// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The secrets the devices of a group recognize each other by on a local
//! network ([`crate::bus::recognition`]): what a device keeps of them, how
//! long it takes the one before, and what the host makes and gives out
//! (docs/bus.md, "The local secret").
//!
//! A secret changes only once it is on the disk, and goes out only after. The
//! same record has when the device met its group last: one that was removed
//! while it was off hears nothing of it later (docs/bus.md, "A device that
//! was removed").

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::bus::message::LocalSecret;
use crate::bus::recognition::{Secret, Shared, return_key, return_secret};
use crate::bus::records::{RecordName, Records};
use crate::cbor::{self, Value};
use crate::secret::Redacted;

const HOUR_MS: u64 = 3_600_000;
/// A day.
pub const DAY_MS: u64 = 24 * HOUR_MS;
/// How long the secret before is taken: no session is older.
pub const BEFORE_MS: u64 = DAY_MS;
/// No record says that it is taken for longer.
const LONGEST_MS: u64 = 366 * DAY_MS;
/// A clock set back by more than this ends that at once.
const BACK_MS: u64 = 600_000;

/// Which local secret it is; the greater one is newer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Number {
    /// The epoch of the group.
    pub epoch: u16,
    /// The count within the epoch.
    pub count: u32,
}

/// What time it is: by the clock the group runs on, and in milliseconds
/// since 1970 where the device knows.
#[derive(Clone, Copy, Debug)]
pub struct Time {
    pub now: u64,
    pub wall: Option<u64>,
}

/// The secret before the present one.
struct Before {
    secret: Secret,
    /// The milliseconds left at `at`; None after a start until the time of
    /// day was looked at, and nothing is recognized by it so long.
    left: u64,
    at: Option<u64>,
    /// The time of day then; None where the device did not know.
    wall: Option<u64>,
    /// On a new host: the secret from before it became the host. A removal
    /// leaves it here, since who slept through the move knows no other one.
    moved: bool,
}

impl Before {
    /// Whether it is still taken.
    fn lasts(&mut self, t: Time) -> bool {
        let back = |wall: u64| self.wall.is_some_and(|w| wall.saturating_add(BACK_MS) < w);
        let over = |wall: u64| self.wall.is_some_and(|w| wall.saturating_sub(w) >= self.left);
        if t.wall.is_some_and(|w| back(w) || over(w)) {
            return false;
        }
        match self.at {
            Some(at) => t.now.saturating_sub(at) < self.left,
            None => {
                let passed = t.wall.zip(self.wall).map(|(now, then)| now.saturating_sub(then));
                self.left = self.left.saturating_sub(passed.unwrap_or(0));
                self.at = passed.map(|_| t.now);
                passed.is_some()
            }
        }
    }

    /// Notes how much is left, each hour. True when it did.
    fn note(&mut self, t: Time) -> bool {
        let passed = self.at.map_or(0, |at| t.now.saturating_sub(at));
        if passed < HOUR_MS {
            return false;
        }
        self.left = self.left.saturating_sub(passed);
        (self.at, self.wall) = (Some(t.now), t.wall);
        true
    }
}

/// What the host keeps beside.
#[derive(Default)]
struct Host {
    /// The epoch and the number of the group state the list below is of.
    state: (u16, u32),
    /// The other devices of the group, and whether each has the present
    /// secret.
    devices: BTreeMap<DeviceId, bool>,
    /// The devices removed while the secret before the present one is taken.
    /// Each may still come by its return key to hear of it: after a second
    /// removal it knows neither secret.
    gone: BTreeSet<DeviceId>,
    /// Somebody answered since the list was written.
    changed: bool,
}

/// The secrets of one device.
pub struct Local {
    shared: Shared,
    current: Option<(Number, Secret)>,
    before: Option<Before>,
    /// The return key of this device, from the host. The host has one of its
    /// own return secret: the host after it finds it by that.
    own: Option<Secret>,
    /// The return secrets of this host.
    returns: Returns,
    /// The time of day when this device met the host of its group last, to
    /// the day; before the first time, when it began to look.
    met: Option<u64>,
    host: Option<Host>,
    /// How long a new host takes the secret from before it became the host, at
    /// most ([`crate::bus::clip::Times::moved`]).
    pub moved_ms: u64,
}

fn random() -> Result<Secret, Error> {
    let mut secret = Zeroizing::new([0u8; 32]);
    crate::random::fill(secret.as_mut_slice()).map_err(|e| Error::Random(format!("{e}")))?;
    Ok(secret)
}

fn write(records: &mut dyn Records, name: RecordName, bytes: &[u8]) -> Result<(), Error> {
    records.write(name, name == RecordName::Local, bytes).map_err(|error| Error::Record { name, error })
}

fn secret(v: &Value<'_>) -> Result<Secret, Error> {
    let bytes = v.as_bytes().and_then(|b| b.try_into().ok());
    bytes.map(Zeroizing::new).ok_or(Error::Broken("local/secret"))
}

/// The record of a device that got its first secret by `m`.
pub fn first(m: &LocalSecret) -> Zeroizing<Vec<u8>> {
    encode(Some((m.number, &m.secret)), None, Some(&m.return_key), &Returns::default(), None)
}

/// The return secrets that a host has.
#[derive(Clone, Default)]
pub struct Returns {
    /// Its own.
    own: Option<Secret>,
    /// Those of the hosts before it, from the recovery keys that it took the
    /// group with, until every device has a key of its own one: no longer than
    /// the secret from before the move is taken.
    former: Vec<Secret>,
}

impl Returns {
    /// Those of the host that is made with the recovery key `next`, after it took
    /// the group with the ones `given`: with none when it makes the group.
    pub fn of<'a>(next: &[u8; 32], given: impl Iterator<Item = &'a [u8; 32]>) -> Returns {
        Returns { own: Some(return_secret(next)), former: given.map(return_secret).collect() }
    }

    /// The record of the device that made a group.
    pub fn first(&self) -> Zeroizing<Vec<u8>> {
        encode(None, None, None, self, None)
    }
}

/// The local secret that a device has now.
#[derive(Clone, PartialEq, Eq)]
pub struct Present {
    /// Its number.
    pub number: Number,
    /// The secret of the group.
    pub secret: Secret,
}

impl fmt::Debug for Present {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Present").field("number", &self.number).field("secret", &Redacted(32)).finish()
    }
}

/// The record of a device that becomes the host after another one: what it
/// `kept` as a member, if it was one, and what a device of the group `gave` it
/// with the copy of the group, if that is newer, and the return secrets that
/// come of the recovery keys.
pub fn inherited(kept: Option<&[u8]>, gave: Option<&Present>, returns: &Returns) -> Result<Zeroizing<Vec<u8>>, Error> {
    let local = Local::restore(kept, None)?;
    let own = local.current.as_ref().map(|(n, s)| (*n, s));
    let gave = gave.map(|p| (p.number, &p.secret));
    let current = own.into_iter().chain(gave).max_by_key(|(n, _)| *n);
    Ok(encode(current, local.before.as_ref(), local.own.as_ref(), returns, local.met))
}

const VERSION: u64 = 1;

fn encode(
    current: Option<(Number, &Secret)>,
    before: Option<&Before>,
    own: Option<&Secret>,
    returns: &Returns,
    met: Option<u64>,
) -> Zeroizing<Vec<u8>> {
    let mut m = vec![(0, Value::Uint(VERSION))];
    if let Some((n, s)) = current {
        m.extend([(1, Value::Uint(n.epoch.into())), (2, Value::Uint(n.count.into())), (3, Value::Bytes(s.as_slice()))]);
    }
    if let Some(b) = before {
        m.extend([(4, Value::Bytes(b.secret.as_slice())), (5, Value::Uint(b.left))]);
        m.extend(b.wall.map(|w| (6, Value::Uint(w))));
        m.extend(b.moved.then_some((10, Value::Uint(1))));
    }
    m.extend(own.map(|k| (7, Value::Bytes(k.as_slice()))));
    m.extend(returns.own.as_ref().map(|r| (8, Value::Bytes(r.as_slice()))));
    m.extend(met.map(|w| (9, Value::Uint(w))));
    let former: Vec<Value<'_>> = returns.former.iter().map(|r| Value::Bytes(r.as_slice())).collect();
    m.extend((!former.is_empty()).then_some((11, Value::Array(former))));
    Zeroizing::new(Value::Map(m).encode())
}

impl Local {
    /// The secrets of a device that starts, from its records.
    pub fn restore(kept: Option<&[u8]>, devices: Option<&[u8]>) -> Result<Local, Error> {
        let mut local = Local {
            shared: Shared::default(),
            current: None,
            before: None,
            own: None,
            returns: Returns::default(),
            met: None,
            host: devices.map(read_devices).transpose()?,
            moved_ms: BEFORE_MS,
        };
        if let Some(kept) = kept {
            let v = cbor::decode(kept).map_err(|_| Error::Broken("local/cbor"))?;
            let at = |key| v.get(key).and_then(Value::as_uint);
            if at(0) != Some(VERSION) {
                return Err(Error::Broken("local/version"));
            }
            if let Some(s) = v.get(3) {
                let epoch = at(1).and_then(|n| n.try_into().ok()).ok_or(Error::Broken("local/number"))?;
                let count = at(2).and_then(|n| n.try_into().ok()).ok_or(Error::Broken("local/number"))?;
                local.current = Some((Number { epoch, count }, secret(s)?));
            }
            if let Some(s) = v.get(4) {
                let left = at(5).filter(|l| *l <= LONGEST_MS).ok_or(Error::Broken("local/left"))?;
                local.before =
                    Some(Before { secret: secret(s)?, left, at: None, wall: at(6), moved: at(10) == Some(1) });
            }
            local.own = v.get(7).map(secret).transpose()?;
            local.returns.own = v.get(8).map(secret).transpose()?;
            local.met = at(9);
            if let Some(former) = v.get(11) {
                let former = former.as_array().ok_or(Error::Broken("local/former"))?;
                local.returns.former = former.iter().map(secret).collect::<Result<_, _>>()?;
            }
        }
        // The one that becomes the host now has the secret before only then.
        if let Some(h) = local.host.as_mut().filter(|_| local.before.is_none()) {
            local.returns.former.clear();
            h.gone.clear();
        }
        local.publish();
        local.publish_away();
        Ok(local)
    }

    /// What this device recognizes its group by now, and from now on.
    pub fn shared(&self) -> Shared {
        self.shared.clone()
    }

    /// The present secret, for one who takes the group over.
    pub fn present(&self) -> Option<Present> {
        self.current.as_ref().map(|(number, secret)| Present { number: *number, secret: secret.clone() })
    }

    /// The number of the present secret.
    pub fn number(&self) -> Option<Number> {
        self.current.as_ref().map(|(n, _)| *n)
    }

    /// The group state the host's list of devices is of.
    pub fn state(&self) -> Option<(u16, u32)> {
        self.host.as_ref().map(|h| h.state)
    }

    fn publish(&self) {
        let before = self.before.as_ref().filter(|b| b.at.is_some()).map(|b| &b.secret);
        self.shared.lock().know(self.current.as_ref().map(|(_, s)| s), before, self.own.as_ref());
    }

    fn publish_away(&self) {
        let devices = self.host.iter().flat_map(|h| &h.devices).filter(|(_, has)| !**has).map(|(d, _)| d);
        let taken = self.before.as_ref().is_some_and(|b| b.at.is_some());
        let gone = self.host.iter().filter(|_| taken).flat_map(|h| &h.gone);
        let former = self.returns.former.iter().filter(|_| taken);
        let returns = self.returns.own.iter().chain(former);
        let keys = returns.flat_map(|r| devices.clone().chain(gone.clone()).map(|d| (*d, return_key(r, *d))));
        self.shared.lock().wait_for(keys);
    }

    fn keep(&self, records: &mut dyn Records) -> Result<(), Error> {
        let current = self.current.as_ref().map(|(n, s)| (*n, s));
        let bytes = encode(current, self.before.as_ref(), self.own.as_ref(), &self.returns, self.met);
        write(records, RecordName::Local, &bytes)
    }

    /// Notes, once a day, that this device meets the host of its group;
    /// `meets` is false while it is not there.
    pub fn meets(&mut self, t: Time, meets: bool, records: &mut dyn Records) -> Result<(), Error> {
        let Some(wall) = t.wall else { return Ok(()) };
        // One in the future was noted by a clock that was wrong.
        let due = self.met.is_none_or(|met| wall < met || (meets && wall >= met.saturating_add(DAY_MS)));
        if !due {
            return Ok(());
        }
        let before = self.met.replace(wall);
        self.keep(records).inspect_err(|_| self.met = before)
    }

    /// The time of day of the last meeting with the host of the group.
    pub fn met(&self) -> Option<u64> {
        self.met
    }

    /// Does what the time asks for: the secret before goes, or what is left
    /// of it is noted. True when this device recognizes by others now.
    pub fn tick(&mut self, t: Time, records: &mut dyn Records) -> Result<bool, Error> {
        let Some(b) = &mut self.before else { return Ok(false) };
        let began = b.at.is_none();
        if !b.lasts(t) {
            if t.wall.is_none() && began {
                // Nobody recognizes by it before the time is known.
                return Ok(false);
            }
            self.before = None;
            let had = !core::mem::take(&mut self.returns.former).is_empty();
            self.publish();
            self.keep(records)?;
            if let Some(h) = self.host.as_mut().filter(|h| !h.gone.is_empty()) {
                h.gone.clear();
                write(records, RecordName::Devices, &encode_devices(h))?;
                self.publish_away();
            } else if had {
                self.publish_away();
            }
            return Ok(true);
        }
        let noted = b.note(t);
        if began {
            self.publish();
            self.publish_away();
        }
        if noted {
            self.keep(records)?;
        }
        Ok(began)
    }

    /// When to call [`Local::tick`] at the latest.
    pub fn deadline(&self) -> Option<u64> {
        let b = self.before.as_ref()?;
        Some(b.at?.saturating_add(b.left.min(HOUR_MS)))
    }

    /// The present secret as the one before, for `left` more.
    fn passes(&self, t: Time, left: u64, moved: bool) -> Option<Before> {
        let (_, s) = self.current.as_ref()?;
        Some(Before { secret: s.clone(), left, at: Some(t.now), wall: t.wall, moved })
    }

    /// The secret from before the move, which a removal leaves in its place while
    /// it is taken. The devices that knew the one that goes now have a return
    /// key of this host. It stays for a day at least, as long as who was removed
    /// is told.
    fn stays(&self, t: Time) -> Option<Before> {
        let b = self.before.as_ref().filter(|b| b.moved)?;
        let left = b.left.checked_sub(b.at.map_or(0, |at| t.now.saturating_sub(at))).filter(|l| *l > 0)?;
        let (at, wall) = if b.at.is_some() { (Some(t.now), t.wall) } else { (None, b.wall) };
        Some(Before { secret: b.secret.clone(), left: left.max(BEFORE_MS), at, wall, moved: true })
    }

    /// `new` becomes the present secret, and `before` the one before.
    fn turn(&mut self, number: Number, new: Secret, before: Option<Before>) -> impl FnOnce(&mut Local) + use<> {
        let own = (self.own.clone(), self.returns.clone());
        let old = (self.current.replace((number, new)), core::mem::replace(&mut self.before, before), own.0, own.1);
        // What puts everything back when it does not get to the disk.
        move |local| (local.current, local.before, local.own, local.returns) = old
    }

    /// The host gave this device a secret. False for one that is older than
    /// the present one.
    pub fn take(&mut self, t: Time, m: &LocalSecret, records: &mut dyn Records) -> Result<bool, Error> {
        match self.number() {
            Some(n) if n > m.number => return Ok(false),
            Some(n) if n == m.number && self.own.as_ref() == Some(&m.return_key) => return Ok(true),
            _ => {}
        }
        let is_new = self.number() != Some(m.number);
        let (number, new) = (m.number, m.secret.clone());
        let back = if is_new { Some(self.turn(number, new, self.passes(t, BEFORE_MS, false))) } else { None };
        let own = self.own.replace(m.return_key.clone());
        if let Err(e) = self.keep(records) {
            self.own = own;
            if let Some(back) = back {
                back(self);
            }
            return Err(e);
        }
        self.publish();
        Ok(true)
    }

    /// This device is no host, or no longer.
    pub fn serves(&mut self, records: &mut dyn Records) -> Result<(), Error> {
        if self.host.is_none() && self.returns.own.is_none() {
            return Ok(());
        }
        let name = RecordName::Devices;
        records.delete(name).map_err(|error| Error::Record { name, error })?;
        self.host = None;
        self.returns = Returns::default();
        self.publish_away();
        self.keep(records)
    }

    /// This device, `me`, is the host of the group, in the group state `state`
    /// with the other devices `devices`. A new secret is made when one of them
    /// left, when the owner key changed, and when it is the host for the
    /// first time; so it is when a power cut left open whether one was made.
    /// True when this device recognizes by others now.
    pub fn hosts(
        &mut self,
        t: Time,
        me: DeviceId,
        state: (u16, u32),
        devices: &[DeviceId],
        records: &mut dyn Records,
    ) -> Result<bool, Error> {
        let known = self.host.as_ref();
        if known.is_some_and(|h| h.state == state) && self.current.is_some() {
            return Ok(false);
        }
        // Put in one by one: collecting would bring a sort into a board's
        // program, some 5 KB of it.
        let mut now = BTreeMap::new();
        now.extend(devices.iter().map(|d| (*d, false)));
        let stays = |h: &Host| h.devices.keys().all(|d| now.contains_key(d));
        let mut gone = known.map(|h| h.gone.clone()).unwrap_or_default();
        gone.extend(known.iter().flat_map(|h| h.devices.keys()));
        gone.retain(|d| !now.contains_key(d));
        let is_new = known.is_none();
        let number = self.number().filter(|n| n.epoch == state.0);
        if number.is_none() || !known.is_some_and(stays) {
            let next = number.map_or(0, |n| n.count.saturating_add(1));
            let (secret, first) = (random()?, random()?);
            let left = if is_new { self.moved_ms.clamp(BEFORE_MS, LONGEST_MS) } else { BEFORE_MS };
            let before = if is_new { None } else { self.stays(t) }.or_else(|| self.passes(t, left, is_new));
            let back = self.turn(Number { epoch: state.0, count: next }, secret, before);
            if self.returns.own.is_none() {
                self.returns.own = Some(first);
            }
            self.own = self.returns.own.as_ref().map(|r| return_key(r, me));
            if let Err(e) = self.keep(records) {
                back(self);
                return Err(e);
            }
            self.publish();
        } else {
            let has = |d: &DeviceId| known.and_then(|h| h.devices.get(d)).copied().unwrap_or_default();
            now.iter_mut().for_each(|(d, up)| *up = has(d));
        }
        // Until the list is on the disk nobody gets a secret, so that no
        // device has one and is forgotten.
        let host = Host { state, devices: now, gone, changed: false };
        write(records, RecordName::Devices, &encode_devices(&host))?;
        self.host = Some(host);
        self.publish_away();
        Ok(true)
    }

    /// What `device` still has to get from this host.
    pub fn for_device(&self, device: DeviceId) -> Option<LocalSecret> {
        let host = self.host.as_ref()?;
        let (number, secret) = self.current.as_ref()?;
        let returns = self.returns.own.as_ref()?;
        (host.devices.get(&device) == Some(&false)).then(|| LocalSecret {
            number: *number,
            secret: secret.clone(),
            return_key: return_key(returns, device),
        })
    }

    /// `device` has the secret `number`. True when it was not up to date.
    pub fn has(&mut self, device: DeviceId, number: Number) -> bool {
        let present = self.number() == Some(number);
        let Some(host) = &mut self.host else { return false };
        match host.devices.get_mut(&device) {
            Some(up) if present && !*up => *up = true,
            _ => return false,
        }
        host.changed = true;
        self.shared.lock().is_back(device);
        true
    }

    /// Writes who answered. What a power cut takes of it is asked again. Once
    /// everybody did, the secret from before this host goes as any other does.
    pub fn note(&mut self, records: &mut dyn Records) -> Result<(), Error> {
        let Some(host) = self.host.as_mut().filter(|h| h.changed) else { return Ok(()) };
        write(records, RecordName::Devices, &encode_devices(host))?;
        host.changed = false;
        if !host.devices.values().all(|up| *up) {
            return Ok(());
        }
        let had = !core::mem::take(&mut self.returns.former).is_empty();
        let late = self.before.as_mut().filter(|b| b.left > BEFORE_MS).map(|b| b.left = BEFORE_MS);
        if had || late.is_some() {
            self.keep(records)?;
        }
        if had {
            self.publish_away();
        }
        Ok(())
    }

    /// The devices of the group, and those of them that are up to date.
    pub fn given(&self) -> Option<(usize, usize)> {
        let devices = &self.host.as_ref()?.devices;
        Some((devices.len(), devices.values().filter(|up| **up).count()))
    }
}

fn encode_devices(h: &Host) -> Vec<u8> {
    let ids: Vec<u8> = h.devices.keys().flat_map(|d| d.0).collect();
    let up: Vec<u8> = h.devices.values().map(|up| u8::from(*up)).collect();
    let gone: Vec<u8> = h.gone.iter().flat_map(|d| d.0).collect();
    let up: Vec<u8> = up.chunks(8).map(|c| c.iter().rev().fold(0, |byte, bit| byte << 1 | bit)).collect();
    let mut m = vec![
        (0, Value::Uint(VERSION)),
        (1, Value::Uint(h.state.0.into())),
        (2, Value::Uint(h.state.1.into())),
        (3, Value::Bytes(&ids)),
        (4, Value::Bytes(&up)),
    ];
    if !gone.is_empty() {
        m.push((5, Value::Bytes(&gone)));
    }
    Value::Map(m).encode()
}

fn read_devices(kept: &[u8]) -> Result<Host, Error> {
    let broken = || Error::Broken("local/devices");
    let v = cbor::decode(kept).map_err(|_| broken())?;
    let at = |key| v.get(key).and_then(Value::as_uint);
    let state = at(1).and_then(|n| n.try_into().ok()).zip(at(2).and_then(|n| n.try_into().ok()));
    let bytes = |key| v.get(key).and_then(Value::as_bytes);
    let (Some(VERSION), Some(state), Some(ids), Some(up)) = (at(0), state, bytes(3), bytes(4)) else {
        return Err(broken());
    };
    let (ids, rest) = ids.as_chunks::<32>();
    let (gone, cut) =
        v.get(5).map(|g| g.as_bytes().ok_or_else(broken)).transpose()?.unwrap_or_default().as_chunks::<32>();
    if !rest.is_empty() || !cut.is_empty() || up.len() != ids.len().div_ceil(8) {
        return Err(broken());
    }
    let up = up.iter().flat_map(|byte| (0..8u32).map(move |bit| byte >> bit & 1 == 1));
    let mut devices = BTreeMap::new();
    devices.extend(ids.iter().map(|d| DeviceId(*d)).zip(up));
    let mut left = BTreeSet::new();
    left.extend(gone.iter().map(|d| DeviceId(*d)));
    Ok(Host { state, devices, gone: left, changed: false })
}

#[cfg(test)]
mod tests;
