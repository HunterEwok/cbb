// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What somebody who hears every message, and somebody who reads every
//! disk, must never see.

use std::collections::BTreeMap;

use cbb_core::bus::memory::SUITE;
use cbb_core::bus::records::{MemoryRecords, Records};
use cbb_core::bus::transport::Flying;
use cbb_core::bytes::hex;
use cpb::codec::{
    AddressedSessionAnnouncement, Announcement, AnnouncementWithLine, Element, Reader, RefHashInput, RefHashValue,
    SessionAnnouncement, label,
};
use cpb::crypto::schedule::ref_hash;
use cpb::crypto::suite_crypto;

use crate::group::{EPOCH, Owner};

/// A device and the number of one of its sessions.
pub type Session = (Vec<u8>, u32);

/// Every text of a copy begins with it.
const MARK: &str = "the text of a copy in the simulation";

pub struct Watch {
    /// The key of each session, by its device and number.
    sessions: BTreeMap<Session, Vec<u8>>,
    /// The sessions by the reference that names them (format 7.2 of the bus).
    named: BTreeMap<Vec<u8>, Session>,
    /// The answers the devices made to each other, by the two sessions.
    answers: BTreeMap<(Session, Session), Answer>,
    /// The owner's private keys, from the one that is the recovery key at the
    /// beginning. The one before is a byte 32 times, as other bytes of the
    /// test group are.
    keys: Vec<Vec<u8>>,
    pub seen: usize,
    pub sum: u64,
}

/// The answer of a device to a session of another one (format 7.2 of the
/// bus). The bus makes one.
struct Answer {
    /// The group state of the line it came with.
    state: (u16, u32),
    signed: Vec<u8>,
    /// It arrived while the other device was in that group state.
    taken: bool,
}

/// The announcement in a message, with the group state of its line.
fn announcement(bytes: &[u8]) -> Option<(Announcement<'_>, Option<(u16, u32)>)> {
    let read = &mut Reader::new(bytes);
    if let Ok(a) = AnnouncementWithLine::read(read, SUITE) {
        return Some((a.announcement, Some((a.group_state_epoch, a.group_state_number))));
    }
    if let Ok(a) = SessionAnnouncement::read(&mut Reader::new(bytes), SUITE) {
        return Some((Announcement::Session(a), None));
    }
    let a = AddressedSessionAnnouncement::read(&mut Reader::new(bytes), SUITE).ok()?;
    Some((Announcement::Addressed(a), None))
}

/// A message in a few words.
pub fn look(bytes: &[u8]) -> String {
    let what = match announcement(bytes) {
        Some((Announcement::Session(a), line)) => {
            format!("session {} of {:02x?} in epoch {}, line of {line:?}", a.boot_count, &a.device[..2], a.epoch)
        }
        Some((Announcement::Addressed(a), line)) => format!(
            "answer of session {} of {:02x?} to {:02x?} in epoch {}, line of {line:?}",
            a.boot_count,
            &a.device[..2],
            &a.addressee[..2],
            a.epoch
        ),
        None => format!("message of kind {}", bytes.get(2).copied().unwrap_or_default()),
    };
    format!("{what}, {} bytes", bytes.len())
}

pub fn holds(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|w| w == part)
}

impl Watch {
    pub fn new() -> Watch {
        let mut w = Watch::of(Vec::new());
        w.owner(EPOCH);
        w
    }

    /// Of a group with these private keys of its owner.
    pub fn of(keys: Vec<Vec<u8>>) -> Watch {
        Watch {
            sessions: BTreeMap::new(),
            named: BTreeMap::new(),
            answers: BTreeMap::new(),
            keys,
            seen: 0,
            sum: 0xcbf2_9ce4_8422_2325,
        }
    }

    /// One more private key of the owner.
    pub fn secret(&mut self, key: Vec<u8>) {
        self.keys.push(key);
    }

    /// The owner key is that of `epoch`, and the one after it the recovery
    /// key.
    pub fn owner(&mut self, epoch: u16) {
        let first = EPOCH + 1 + self.keys.len() as u16;
        self.keys.extend((first..=epoch + 1).map(|e| Owner::of(e).private().to_vec()));
    }

    /// The text of copy `number`.
    pub fn text(&self, number: usize) -> String {
        format!("{MARK} {number}")
    }

    /// A message goes out.
    pub fn message(&mut self, m: &Flying) -> Result<(), String> {
        self.seen += 1;
        for b in &m.bytes {
            self.sum = (self.sum ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
        }
        if holds(&m.bytes, MARK.as_bytes()) {
            return Err("the text of a copy is on the network for everybody to read".into());
        }
        if self.keys.iter().any(|k| holds(&m.bytes, k)) {
            return Err("a key of the owner is on the network".into());
        }
        // Not always the sender's own: a device that hears of an earlier session
        // sends back the later announcement it holds (format 7.1 of the bus).
        let Some((a, state)) = announcement(&m.bytes) else { return Ok(()) };
        let (device, boots, key) = match &a {
            Announcement::Session(a) => (a.device, a.boot_count, a.session_key),
            Announcement::Addressed(a) => (a.device, a.boot_count, a.session_key),
        };
        let session = (device.to_vec(), boots);
        if self.sessions.entry(session.clone()).or_insert_with(|| key.to_vec()) != key {
            // It went out before its number was on the disk.
            return Err(format!("{} announced two different sessions number {boots}", hex(&device[..4])));
        }
        let mut name = [0; 32];
        let input = RefHashInput { label: label::SESSION_REFERENCE, value: RefHashValue::Bytes(key) };
        ref_hash(suite_crypto(SUITE).unwrap(), &input, &mut name).unwrap();
        self.named.insert(name.to_vec(), session.clone());
        if let (Announcement::Addressed(a), Some(state)) = (a, state)
            && let Some(to) = self.named.get(a.addressee_session)
        {
            let answer = Answer { state, signed: m.bytes.clone(), taken: false };
            self.answers.entry((session, to.clone())).or_insert(answer);
        }
        Ok(())
    }

    /// A message arrives at a device that is in group state `state`.
    pub fn arrives(&mut self, m: &Flying, state: (u16, u32)) {
        for a in self.answers.values_mut() {
            a.taken |= a.state == state && a.signed == m.bytes;
        }
    }

    /// Whether the session `to` cannot hear the session `from` any more: the
    /// answer of `from` is of an earlier group state than the one `to` is in,
    /// and did not arrive before. `to` discards it (format 7.5 of the bus),
    /// and the bus of `from` makes no other one in these two sessions.
    pub fn missed(&self, from: &Session, to: &Session, state: (u16, u32)) -> bool {
        self.answers.get(&(from.clone(), to.clone())).is_some_and(|a| !a.taken && a.state < state)
    }

    /// Looks into the records of `whose`.
    pub fn records(&self, whose: &str, records: &mut MemoryRecords) -> Result<(), String> {
        for (name, bytes) in records.load().unwrap() {
            if self.keys.iter().any(|k| holds(&bytes, k)) {
                return Err(format!("a key of the owner is in {name} of {whose}"));
            }
            if holds(&bytes, MARK.as_bytes()) {
                return Err(format!("the text of a copy is in {name} of {whose}"));
            }
        }
        Ok(())
    }
}
