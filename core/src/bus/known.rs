// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What a device remembers of the others over a restart: what they are called,
//! which one is the host, which copy of the group each keeps, whose key is
//! copied, and where the mailbox of each is. The bus says none of it before the
//! device meets them again, and the host may be off for days. Two devices that
//! only a server connects would never meet again without the last. It remembers
//! also that the owner key signed two group states with one number, until the
//! group has a new one.
//!
//! Who is in the group say the settings, which have a mark of each device. A
//! device without one is remembered no longer than it is seen. The host is
//! another one after a move, so which one it is holds for one epoch. A small
//! device shows nobody and remembers nothing.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use cpb::device::names::Role;
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::card::Card;
use crate::bus::error::Error;
use crate::bus::group_copy::Edition;
use crate::bus::mark::DeviceKind;
use crate::bus::member::{Event, MAX_AGAIN_MS, Member, NOTE_MS};
use crate::bus::node::Peer;
use crate::bus::records::RecordName;
use crate::bus::settings::Settings;
use crate::cbor::{self, Value};

/// The version of the record.
const VERSION: u64 = 1;

/// One device as it was when this one met it last.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Kept {
    name: String,
    host: bool,
    /// The copy of the group that it keeps; None when it said none.
    copy: Option<Edition>,
    /// Another device uses its key too, as the bus said.
    copied: bool,
    /// Its mailbox, as it said itself.
    card: Option<Card>,
}

/// The devices of the group as this one met them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Known {
    /// The epoch in which the host was seen.
    epoch: u16,
    /// On the host, the epoch whose copy of the group another device had.
    placed: Option<u16>,
    /// A group state besides which there is another one with the same number,
    /// signed by the same owner key.
    conflict: Option<Edition>,
    devices: BTreeMap<DeviceId, Kept>,
    /// When to write what changed.
    due: Option<u64>,
}

impl Known {
    /// The record as bytes. The cards in it are secret.
    fn keep(&self) -> Zeroizing<Vec<u8>> {
        let one = |(id, k): (&'_ DeviceId, &'_ Kept)| {
            let mut fields = Vec::from([(1, Value::Uint(k.host.into()))]);
            if let Some(e) = k.copy {
                fields.extend([(2, Value::Uint(e.epoch.into())), (3, Value::Uint(e.state.into()))]);
            }
            fields.extend(k.copied.then_some((6, Value::Uint(1))));
            (id.0, k.name.clone(), k.card.as_ref().map(Card::encode), fields)
        };
        let all: Vec<_> = self.devices.iter().map(one).collect();
        let devices = all.iter().map(|(id, name, card, fields)| {
            let mut fields = fields.clone();
            fields.extend([(4, Value::Bytes(id)), (5, Value::Text(name))]);
            fields.extend(card.as_ref().map(|c| (7, Value::Bytes(c))));
            fields.sort_by_key(|(key, _)| *key);
            Value::Map(fields)
        });
        let mut m = Vec::from([
            (0, Value::Uint(VERSION)),
            (1, Value::Uint(self.epoch.into())),
            (2, Value::Array(devices.collect())),
        ]);
        m.extend(self.placed.map(|e| (3, Value::Uint(e.into()))));
        if let Some(e) = self.conflict {
            m.extend([(4, Value::Uint(e.epoch.into())), (5, Value::Uint(e.state.into()))]);
        }
        Zeroizing::new(Value::Map(m).encode())
    }

    /// What [`Known::keep`] wrote.
    pub fn restore(bytes: &[u8]) -> Result<Known, Error> {
        Known::read(bytes).ok_or(Error::Broken("known/form"))
    }

    fn read(bytes: &[u8]) -> Option<Known> {
        let v = cbor::decode(bytes).ok()?;
        let uint = |v: &Value<'_>, key| v.get(key).and_then(Value::as_uint);
        if uint(&v, 0)? != VERSION {
            return None;
        }
        // The epoch is under the key `at`, and the number after it.
        let edition = |v: &Value<'_>, at: u16| match uint(v, at) {
            Some(epoch) => Some(Some(Edition {
                epoch: epoch.try_into().ok()?,
                state: uint(v, at.saturating_add(1))?.try_into().ok()?,
            })),
            None => Some(None),
        };
        let one = |v: &Value<'_>| {
            let id = DeviceId(v.get(4)?.as_bytes()?.try_into().ok()?);
            let copy = edition(v, 2)?;
            let copied = match uint(v, 6) {
                None => false,
                Some(1) => true,
                Some(_) => return None,
            };
            let card = match v.get(7) {
                Some(card) => Some(Card::read(card.as_bytes()?)?),
                None => None,
            };
            Some((id, Kept { name: v.get(5)?.as_text()?.to_string(), host: uint(v, 1)? == 1, copy, copied, card }))
        };
        let mut devices = BTreeMap::new();
        for v in v.get(2)?.as_array()? {
            let (id, kept) = one(v)?;
            devices.insert(id, kept);
        }
        let placed = match uint(&v, 3) {
            Some(e) => Some(e.try_into().ok()?),
            None => None,
        };
        let conflict = edition(&v, 4)?;
        Some(Known { epoch: uint(&v, 1)?.try_into().ok()?, placed, conflict, devices, due: None })
    }

    /// Those that keep no copy of the group any more have none.
    pub fn forget_copies(&mut self, settings: &Settings) {
        self.devices.iter_mut().filter(|(d, _)| !settings.lets_keep(**d)).for_each(|(_, k)| k.copy = None);
    }

    /// The mailboxes, as the devices said themselves.
    pub fn cards(&self) -> impl Iterator<Item = (DeviceId, &Card)> {
        self.devices.iter().filter_map(|(d, k)| Some((*d, k.card.as_ref()?)))
    }

    /// When to write it.
    pub fn due(&self) -> Option<u64> {
        self.due
    }
}

impl Member<'_> {
    /// Remembers `device` as it is now.
    pub(super) fn know(&mut self, now: u64, device: DeviceId) {
        if self.about().says().kind == DeviceKind::Small {
            return;
        }
        let Some(peer) = self.node.peer(device) else { return };
        let (epoch, copy) = (self.node.standing().group.0, self.copy_of(device));
        let said = self.said_card(device).map(|card| card.cloned());
        let known = &mut self.known;
        if peer.host || known.epoch != epoch {
            // Another one than the host of before, or nobody knows yet which.
            known.devices.iter_mut().filter(|(d, _)| **d != device).for_each(|(_, k)| k.host = false);
            known.epoch = epoch;
        }
        let before = known.devices.get(&device);
        let name = if peer.name.is_empty() { before.map(|k| k.name.clone()).unwrap_or_default() } else { peer.name };
        let copied = peer.copied || before.is_some_and(|k| k.copied);
        // One that said nothing of itself yet has the mailbox it had.
        let card = match said {
            Some(card) => card,
            None => before.and_then(|k| k.card.clone()),
        };
        let is = Kept { name, host: peer.host, copy: copy.or(before.and_then(|k| k.copy)), copied, card };
        if before != Some(&is) {
            known.devices.insert(device, is);
            known.due.get_or_insert(now.saturating_add(NOTE_MS));
        }
    }

    /// The bus said that the key of `device` is copied, or that a new host does
    /// not say so any more. It says it once, and after a restart it shows no
    /// session of such a device.
    pub(super) fn know_copied(&mut self, now: u64, device: DeviceId, copied: bool) {
        if self.about().says().kind == DeviceKind::Small {
            return;
        }
        let was = self.known.devices.get(&device).is_some_and(|k| k.copied);
        self.know(now, device);
        // What this device checked itself stays, whatever the host says.
        let copied = copied || self.node.peer(device).is_some_and(|p| p.copied);
        // The host also hears it of a device that it did not meet.
        self.known.devices.entry(device).or_default().copied = copied;
        if was != copied {
            // At once: the bus does not say it again.
            self.known.due = Some(now);
        }
    }

    /// The bus said that there is another group state than `held` with its number,
    /// signed by the owner key too. It says it again only of another state, or
    /// after a restart when the other one comes once more.
    pub(super) fn know_conflict(&mut self, now: u64, held: Edition) {
        self.known.conflict = Some(held);
        if self.about().says().kind != DeviceKind::Small {
            self.known.due = Some(now);
        }
    }

    /// The group state of which the owner key signed two. That key is stolen, or
    /// its owner made a mistake, and a new one ends it: the group moves to
    /// another device with the recovery key.
    pub fn conflict(&self) -> Option<Edition> {
        self.known.conflict.filter(|e| e.epoch == self.node.standing().group.0)
    }

    /// Writes what changed, in one go. Without it the names are missing after
    /// the next start, no more, so the error goes to the app and the device goes
    /// on.
    pub(super) fn write_known(&mut self, now: u64) {
        if self.known.due.is_none_or(|at| at > now) {
            return;
        }
        let name = RecordName::Known;
        let gone = |d: &DeviceId| self.settings().mark(*d).is_none() && self.node.peer(*d).is_none();
        let gone: Vec<DeviceId> = self.known.devices.keys().copied().filter(gone).collect();
        gone.iter().for_each(|d| drop(self.known.devices.remove(d)));
        self.known.due = None;
        self.known.conflict = self.conflict();
        if let Err(error) = self.node.records().write(name, true, &self.known.keep()) {
            self.known.due = Some(now.saturating_add(MAX_AGAIN_MS));
            self.problem(Error::Record { name, error });
        }
    }

    /// Whether the key of `device` is copied: as the bus says, which has a device
    /// only once it met it since the start, or as this device remembers.
    pub(super) fn is_copied(&self, device: DeviceId) -> bool {
        self.node.peer(device).is_some_and(|p| p.copied) || self.known.devices.get(&device).is_some_and(|k| k.copied)
    }

    /// `peers` with what this device remembers: the name of one the bus did not
    /// name yet, whose key is copied, and on a device other than the host those
    /// it did not meet since the start.
    pub(super) fn with_known(&self, mut peers: Vec<Peer>) -> Vec<Peer> {
        for p in peers.iter_mut().filter(|p| p.name.is_empty()) {
            p.name = self.known.devices.get(&p.id).map(|k| k.name.clone()).unwrap_or_default();
        }
        for p in &mut peers {
            p.copied |= self.known.devices.get(&p.id).is_some_and(|k| k.copied);
        }
        let standing = self.node.standing();
        if standing.role == Role::Member {
            let met: Vec<DeviceId> = peers.iter().map(|p| p.id).collect();
            let host = !peers.iter().any(|p| p.host) && self.known.epoch == standing.group.0;
            let there =
                |d: &DeviceId| !met.contains(d) && Some(*d) != standing.me && self.settings().mark(*d).is_some();
            let others = self.known.devices.iter().filter(|(d, _)| there(d));
            peers.extend(others.map(|(d, k)| Peer {
                id: *d,
                name: k.name.clone(),
                host: k.host && host,
                heard: None,
                boots: 0,
                copied: k.copied,
            }));
        }
        peers
    }

    /// On the host, whether `device` keeps the present copy of the group, as it
    /// said last; None for one that keeps none, and on any other device.
    pub fn has_copy(&self, device: DeviceId) -> Option<bool> {
        let present = self.present_copy()?;
        let says = self.copy_of(device).or(self.known.devices.get(&device).and_then(|k| k.copy));
        self.should_keep(device).then_some(says == Some(present))
    }

    /// Whether the recovery key that moved the group here has to be kept
    /// still: the others have copies of the group from before the move alone,
    /// and those take that key.
    pub fn needs_last_key(&self) -> bool {
        // A group begins in the epoch 0, and each move makes a later one.
        let epoch = self.present_copy().map_or(0, |e| e.epoch);
        epoch > 0 && self.known.placed != Some(epoch)
    }

    /// Another device that has a copy of the group from after the last move.
    pub fn fresh_copy_on(&self) -> Option<DeviceId> {
        let (epoch, me) = (self.present_copy()?.epoch, self.node.standing().me);
        let hosted = self.node.hosted()?;
        let has = |d: &DeviceId| Some(*d) != me && self.copy_of(*d).is_some_and(|e| e.epoch == epoch);
        hosted.devices.iter().copied().find(has)
    }

    /// Notes that another device has a copy from after the move, or that there
    /// is none to have one.
    pub(super) fn note_placed(&mut self, now: u64) {
        if !self.needs_last_key() {
            return;
        }
        let Some(epoch) = self.present_copy().map(|e| e.epoch) else { return };
        let Some(hosted) = self.node.hosted() else { return };
        let me = self.node.standing().me;
        let mut others = hosted.devices.iter().filter(|d| Some(**d) != me);
        let has = |d: &DeviceId| self.copy_of(*d).is_some_and(|e| e.epoch == epoch);
        let none = |d: &DeviceId| self.has_copy(*d).is_none();
        if others.clone().any(has) || others.all(none) {
            self.known.placed = Some(epoch);
            self.known.due = Some(now);
            self.push(Event::Devices);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mailbox::address::Address;
    use crate::mailbox::names::Name;

    #[test]
    fn a_record_reads_back() {
        let card = Card {
            number: 2,
            address: Address::typed("server.example.org:8765").unwrap(),
            changes: 1,
            next: (Name([4; 32]), Zeroizing::new([5; 32])),
            name: Name([1; 32]),
            token: Zeroizing::new([2; 32]),
            packets: 64,
            key: Zeroizing::new([3; 32]),
            push: Zeroizing::default(),
        };
        let mailbox = |host: bool| host.then(|| card.clone());
        let kept = |name: &str, host, copy| Kept { name: name.into(), host, copy, copied: !host, card: mailbox(host) };
        let copy = Edition { epoch: 3, state: 9 };
        let conflict = Some(Edition { epoch: 3, state: 7 });
        let mut known = Known { epoch: 3, placed: Some(2), conflict, ..Known::default() };
        known.devices.insert(DeviceId([7; 32]), kept("\u{414}\u{43e}\u{43c}", true, None));
        known.devices.insert(DeviceId([1; 32]), kept("phone", false, Some(copy)));
        let bytes = known.keep();
        assert_eq!(Known::restore(&bytes).unwrap(), known);
        for cut in 0..bytes.len() {
            assert_eq!(Known::restore(&bytes[..cut]), Err(Error::Broken("known/form")));
        }
    }
}
