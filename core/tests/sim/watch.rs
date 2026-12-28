// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What somebody who hears every message, and somebody who reads every
//! disk, must never see.

use std::collections::BTreeMap;

use cbb_core::bus::DeviceId;
use cbb_core::bus::member::Member;
use cbb_core::bus::records::{MemoryRecords, Records};
use cbb_core::bus::transport::{Flying, announces};
use cbb_core::bytes::hex;

use crate::group::{EPOCH, Owner};

/// A device and the number of one of its sessions.
pub type Session = (Vec<u8>, u32);

/// What a device knows that sends something.
#[derive(Clone, Debug, Default)]
pub struct Knows {
    session: Session,
    /// How often it was turned on.
    starts: u32,
}

impl Knows {
    /// The device was turned on.
    pub fn starts(&mut self) {
        self.starts += 1;
    }

    /// Looks at the device again.
    pub fn look(&mut self, m: &Member<'_>, id: DeviceId) {
        self.session = (id.0.to_vec(), m.standing().boots);
    }
}

/// Every text of a copy begins with it.
const MARK: &str = "the text of a copy in the simulation";

pub struct Watch {
    /// In which start of its device each session was announced.
    announced: BTreeMap<Session, u32>,
    /// The private keys of the owner, or what is in each of them alone.
    keys: Vec<Vec<u8>>,
    /// With which two bytes one of them starts.
    starts: Vec<bool>,
    pub seen: usize,
    pub sum: u64,
}

/// A message in a few words.
pub fn look(m: &Flying) -> String {
    let (kind, to) = (m.bytes.get(2).copied().unwrap_or_default(), if m.all { ", to all" } else { "" });
    format!("message of kind {kind}, {} bytes{to}", m.bytes.len())
}

pub fn holds(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|w| w == part)
}

/// The first two bytes of a key, or of a place where one may be.
fn start(bytes: &[u8]) -> usize {
    usize::from(u16::from_be_bytes([bytes[0], bytes[1]]))
}

impl Watch {
    pub fn new() -> Watch {
        let mut w = Watch::of(Vec::new());
        w.owner(EPOCH);
        w
    }

    /// Of a group with these private keys of its owner.
    pub fn of(keys: Vec<Vec<u8>>) -> Watch {
        let mut w = Watch {
            announced: BTreeMap::new(),
            keys: Vec::new(),
            starts: vec![false; 1 << 16],
            seen: 0,
            sum: 0xcbf2_9ce4_8422_2325,
        };
        keys.into_iter().for_each(|k| w.secret(k));
        w
    }

    /// One more private key of the owner.
    pub fn secret(&mut self, key: Vec<u8>) {
        self.starts[start(&key)] = true;
        self.keys.push(key);
    }

    /// Whether a private key of the owner is in `bytes`. A long run looks for many
    /// keys in some hundred thousand messages, so the first two bytes go first.
    fn has_key(&self, bytes: &[u8]) -> bool {
        let known = |at: usize| self.keys.iter().any(|k| bytes[at..].starts_with(k));
        bytes.windows(2).enumerate().any(|(at, w)| self.starts[start(w)] && known(at))
    }

    /// The group comes to `epoch`, with the two keys of it.
    pub fn owner(&mut self, epoch: u16) {
        let first = EPOCH + self.keys.len() as u16 / 2;
        let keys = (first..=epoch).flat_map(|e| [Owner::of(e), Owner::recovery(e)]);
        // The private key as the bus writes it has the seed in it.
        keys.for_each(|o| self.secret(o.seed().to_vec()));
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
        if self.has_key(&m.bytes) {
            return Err("a key of the owner is on the network".into());
        }
        Ok(())
    }

    /// A message goes from a device of the group, which knew `from` when it
    /// made it.
    pub fn sends(&mut self, m: &Flying, from: &Knows) -> Result<(), String> {
        if m.all && announces(&m.bytes) {
            // The same number after another start: the session went out before
            // its number was on the disk.
            let (device, boots) = &from.session;
            if *self.announced.entry(from.session.clone()).or_insert(from.starts) != from.starts {
                return Err(format!("{} announced two different sessions number {boots}", hex(&device[..4])));
            }
        }
        Ok(())
    }

    /// Looks into the records of `whose`.
    pub fn records(&self, whose: &str, records: &mut MemoryRecords) -> Result<(), String> {
        for (name, bytes) in records.load().unwrap() {
            if self.has_key(&bytes) {
                return Err(format!("a key of the owner is in {name} of {whose}"));
            }
            if holds(&bytes, MARK.as_bytes()) {
                return Err(format!("the text of a copy is in {name} of {whose}"));
            }
        }
        Ok(())
    }
}

/// The simulation sees a private key wherever it is in a message, and nothing where
/// only a part of one is.
#[test]
fn a_private_key_in_a_message_is_seen() {
    let keys = [[1, 2, 3], [1, 2, 4], [9, 9, 1]].map(|k| k.to_vec());
    let w = Watch::of(keys.to_vec());
    for (bytes, seen) in [
        (&[1, 2, 3][..], true),
        (&[0, 1, 2, 4], true),
        (&[9, 9, 9, 1, 5], true),
        (&[1, 2, 5, 9, 9], false),
        (&[1], false),
        (&[], false),
    ] {
        assert_eq!(w.has_key(bytes), seen, "{bytes:?}");
    }
}
