// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The owner of the test group: their keys, and what they change on a host
//! that is off, with the functions of the bus itself.

use std::sync::{Arc, Mutex};

use cbb_core::bus::DeviceId;
use cbb_core::bus::memory::SUITE;
use cbb_core::bus::message::Id;
use cbb_core::bus::node::Signer;
use cbb_core::bus::owner::OwnerKey;
use cbb_core::bus::records::{MemoryRecords, RecordName, Records};
use cpb::codec::{
    Element as Encoded, EncodeError, Group as Epoch, MessageKind, NextOwnerKey, Place, RefHashInput, RefHashValue,
    Sink, label,
};
use cpb::crypto::schedule::ref_hash;
use cpb::crypto::{Signer as Whose, suite_crypto};
use cpb::device::config::{Config, Limits};
use cpb::device::names::{KeyLocation, RecordKind, Role, StoreOperation};
use cpb::device::transmit::Destination;
use cpb::device::{Core, Tables};
use cpb::signed::sign_signed;
use cpb::status::Status;

use super::EPOCH;

/// The owner's key of one epoch: another one in each, naming the next. Made
/// as the bus's own tests make them.
pub struct Owner {
    private: Vec<u8>,
    pub public: Vec<u8>,
}

/// The owner key for one change on a host that is on, as the person has it
/// sign.
pub struct Hand {
    key: OwnerKey,
    /// The person refuses.
    refuses: bool,
    /// What it signed.
    pub signed: Arc<Mutex<Vec<Vec<u8>>>>,
}

impl Hand {
    pub fn of(epoch: u16, refuses: bool) -> Hand {
        Hand { key: Owner::of(epoch).signer(), refuses, signed: Arc::default() }
    }
}

impl Signer for Hand {
    fn public_key(&self) -> &[u8] {
        self.key.public_key()
    }

    fn begin(&mut self, request: u32, purpose: &'static str, content: &[u8]) {
        if !self.refuses {
            self.signed.lock().unwrap().push(content.to_vec());
        }
        self.key.begin(request, purpose, content);
    }

    fn ready(&mut self) -> Option<(u32, Option<Vec<u8>>)> {
        self.key.ready().map(|(request, signature)| (request, signature.filter(|_| !self.refuses)))
    }
}

/// Collects what the bus encodes.
pub struct Written(pub Vec<u8>);

impl Sink for Written {
    fn put(&mut self, bytes: &[u8], _: Place) -> Result<(), EncodeError> {
        self.0.extend_from_slice(bytes);
        Ok(())
    }
}

impl Owner {
    pub fn of(epoch: u16) -> Owner {
        let crypto = suite_crypto(SUITE).unwrap();
        let lengths = crypto.private_lengths().signature(Whose::Owner);
        let mut candidate = vec![1; lengths.candidate];
        for (byte, epoch) in candidate[1..3].iter_mut().zip((epoch - EPOCH).to_be_bytes()) {
            *byte ^= epoch;
        }
        let (mut private, mut public) = (vec![0; lengths.private_key], vec![0; SUITE.lengths().owner_key]);
        crypto.signature_key_pair(Whose::Owner, &candidate, &mut private, &mut public).unwrap();
        Owner { private, public }
    }

    /// The private key, for a test that looks where it must not be.
    pub fn private(&self) -> &[u8] {
        &self.private
    }

    /// The key, as this core holds it for one change.
    pub fn signer(&self) -> OwnerKey {
        // The bus writes what key it is before the key itself.
        let any = OwnerKey::random().unwrap();
        let whole = [any.private().strip_suffix(any.seed().unwrap().as_slice()).unwrap(), &self.private].concat();
        OwnerKey::of(&whole, &self.public).unwrap()
    }

    /// The group in the epoch of this key, `next` naming the key after it.
    pub fn group<'a>(&'a self, epoch: u16, next: &'a [u8; 32]) -> Epoch<'a> {
        Epoch { owner_key: &self.public, epoch, next_owner_key_hash: next }
    }

    pub fn revealed(&self) -> NextOwnerKey<'_> {
        NextOwnerKey { cipher_suite: SUITE, owner_key: &self.public }
    }

    /// The hash by which the epoch before names this key.
    pub fn named(&self) -> [u8; 32] {
        let mut key = Written(Vec::new());
        Encoded::write(&self.revealed(), SUITE, &mut key).unwrap();
        let input = RefHashInput { label: label::NEXT_OWNER_KEY, value: RefHashValue::Bytes(&key.0) };
        let mut hash = [0; 32];
        ref_hash(suite_crypto(SUITE).unwrap(), &input, &mut hash).unwrap();
        hash
    }

    pub fn sign(&self, epoch: &Epoch<'_>, content: &[u8]) -> Vec<u8> {
        let crypto = suite_crypto(SUITE).unwrap();
        let randomness = vec![7; crypto.private_lengths().signature(Whose::Owner).randomness];
        let mut signature = vec![0; SUITE.lengths().owner_signature];
        sign_signed(crypto, Whose::Owner, &self.private, epoch, content, &randomness, &mut signature).unwrap();
        signature
    }
}

/// What the owner changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// The owner key, once in every epoch until this one, the same devices
    /// approved in each.
    Keys(u16),
    /// This device is out of the group.
    Remove(DeviceId),
    /// Sessions last this many seconds. Made in calm only, and once.
    Sessions(u32),
}

/// One thing the owner signed.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Signed {
    kind: MessageKind,
    /// The epoch, and the number of a group state.
    number: (u16, u32),
    content: Vec<u8>,
}

impl Signed {
    /// `content` is what the bus gives to sign: the group, then the message,
    /// which names the group again and then, in a group state, its number.
    fn of(kind: MessageKind, content: &[u8]) -> Signed {
        let group = SUITE.lengths().owner_key + 2 + 32;
        let named = &content[2..2 + group];
        let epoch = &named[SUITE.lengths().owner_key..][..2];
        let after = content[2 + group..].windows(group).position(|w| w == named).expect("the message names its group");
        let at = 2 + 2 * group + after;
        let number = if kind == MessageKind::GroupState { &content[at..at + 4] } else { &[0; 4] };
        Signed {
            kind,
            number: (u16::from_be_bytes(epoch.try_into().unwrap()), u32::from_be_bytes(number.try_into().unwrap())),
            content: content.to_vec(),
        }
    }
}

/// Where the owner changes the group: on the host alone, with a copy of the
/// group kept elsewhere.
#[derive(Default)]
pub struct Desk {
    /// The other place, which has the copy of the group.
    pub copies: MemoryRecords,
    /// What the owner signed and a record has.
    signed: Vec<Signed>,
    /// Signatures that went with the power before a record had them.
    pub lost: usize,
    /// Whether the other place has the copy made for the last change that a
    /// record of the host has.
    copied: bool,
    /// The owner refuses after so many more signatures, once.
    pub refuses: Option<usize>,
    /// The hash of the settings that the owner signs with the group.
    pub settings: Option<[u8; 32]>,
}

/// How far a change is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Saved {
    Nothing,
    Change,
    Copy,
}

/// The host's bus while the owner works on it.
struct Work<'a, 'm> {
    core: Core<'m>,
    records: MemoryRecords,
    desk: &'a mut Desk,
    fresh: Vec<Signed>,
    saved: Saved,
}

impl Desk {
    /// The owner signed `content` for a group state on the host that is on;
    /// `there`: its records have it.
    pub fn signed_there(&mut self, content: Vec<u8>, there: bool) -> Result<(), String> {
        self.seal(vec![Signed::of(MessageKind::GroupState, &content)], there)
    }

    /// Whether a host that holds the group state `held`, and has `waits` as the
    /// record of a change that is not in force yet, has the group state that
    /// `content` was signed for.
    pub fn has(content: &[u8], held: (u16, u32), waits: Option<&[u8]>) -> bool {
        let s = Signed::of(MessageKind::GroupState, content);
        let message = &content[2 + SUITE.lengths().owner_key + 2 + 32..];
        s.number <= held || waits.is_some_and(|r| r.windows(message.len()).any(|w| w == message))
    }

    /// The signatures made for a change are with it on the disk, or gone.
    fn seal(&mut self, fresh: Vec<Signed>, there: bool) -> Result<(), String> {
        for s in fresh {
            if !there {
                self.lost += 1;
                continue;
            }
            let same = |o: &&Signed| (o.kind, o.number) == (s.kind, s.number);
            match self.signed.iter().find(same) {
                Some(o) if *o != s => {
                    return Err(format!("the owner signed two different {:?} of {:?}", s.kind, s.number));
                }
                Some(_) => {}
                None => self.signed.push(s),
            }
        }
        Ok(())
    }

    /// Makes `change` on the host whose records these are, going on where it
    /// stopped. False when a record could not be written or the owner
    /// refused a signature: they try again later. An error is a promise of the bus or of this core that did
    /// not hold.
    pub fn change(&mut self, records: &MemoryRecords, now: u64, change: Change) -> Result<bool, String> {
        fn slots<T: Default>(n: usize) -> Vec<T> {
            std::iter::repeat_with(T::default).take(n).collect()
        }
        let limits = Limits {
            max_peers: 4,
            max_open_transfers: 1,
            max_queued_packets: 1,
            receive_window: 64,
            max_hosted_members: 4,
            kept_owner_key_updates: 16,
            max_hosted_epochs: 64,
            max_message_part: 4096,
            max_queued_outputs: 32,
            max_log_records: 64,
            max_addresses_per_peer: 1,
            ..Limits::default()
        };
        let config = Config::new(&[SUITE], limits, KeyLocation::InLibrary, 0).unwrap();
        let plan = config.plan().unwrap();
        let tables = Tables {
            store: &mut slots(plan.store_slots),
            events: &mut slots(plan.event_slots),
            log: &mut slots(plan.log_slots),
            peers: &mut slots(plan.peer_slots),
            addresses: &mut slots(plan.address_slots),
            copied: &mut slots(plan.copied_slots),
            taken_sessions: &mut slots(plan.taken_session_slots),
            transfers: &mut slots(plan.transfer_slots),
            queue: &mut slots(plan.queue_slots),
            codes: &mut slots(plan.code_slots),
            exchanges: &mut slots(plan.exchange_slots),
            requests: &mut slots(plan.request_slots),
            bytes: &mut slots(plan.areas.total().unwrap()),
        };
        let mut core = Core::new(config, tables).unwrap();
        for _ in 0..4 {
            core.add_entropy(&Id::random().unwrap().0).unwrap();
        }
        let mut records = records.clone();
        for (name, bytes) in records.load().unwrap() {
            let RecordName::Bus { kind, index } = name else { continue };
            let given = core.load_record(kind, index, bytes.len() as u64, 0, &bytes);
            given.map_err(|s| format!("the owner's host does not take {name} back: {s:?}, {:?}", core.last_error()))?;
        }
        // The bus deletes a change once it took it, which the power may have
        // kept it from.
        let begun = RecordName::Bus { kind: RecordKind::ApprovedChange.value(), index: 0 };
        let waits = records.load().unwrap().iter().any(|(n, _)| *n == begun);
        let saved = if waits && !self.copied { Saved::Change } else { Saved::Copy };
        let mut work = Work { core, records, desk: self, fresh: Vec::new(), saved };
        // A host whose new epoch has no group state yet begins no session.
        if work.core.state().role != Role::HostWithoutGroupState {
            let started = work.core.start_session(now);
            work.said("start a session", started)?;
        }
        let r = work.core.handle_timeout(now);
        work.said("go on", r)?;
        while work.pump()? {
            if work.next(now, change)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl Work<'_, '_> {
    fn said<T: std::fmt::Debug>(&self, doing: &str, r: Result<T, Status>) -> Result<T, String> {
        r.map_err(|s| {
            let (state, why) = (self.core.state(), self.core.last_error());
            format!("the owner's host cannot {doing}: {s:?}, {why:?}, as {:?} in epoch {}", state.role, state.epoch)
        })
    }

    /// Begins the next step of `change`; true when it is done.
    fn next(&mut self, now: u64, change: Change) -> Result<bool, String> {
        let epoch = self.core.state().epoch;
        let state = self.desk.signed.iter().filter(|s| s.kind == MessageKind::GroupState).map(|s| s.number.0).max();
        let approved = epoch == EPOCH || state == Some(epoch);
        if let Change::Keys(until) = change
            && approved
        {
            if epoch >= until {
                return Ok(true);
            }
            let [next, after] = [1, 2].map(|n| Owner::of(epoch + n).public);
            let begun = self.core.update_owner_key(now, &next, &after);
            self.said("change the owner key", begun)?;
        } else {
            let begun = self.core.draft_begin();
            self.said("begin a draft", begun)?;
            if let Change::Remove(device) = change {
                if self.core.draft_find_member(&device.0).is_err() && approved {
                    return Ok(true);
                }
                let _ = self.core.draft_remove_member(&device.0);
            }
            if let Change::Sessions(seconds) = change {
                let states =
                    self.desk.signed.iter().filter(|s| s.kind == MessageKind::GroupState && s.number.0 == epoch);
                if states.count() > 1 {
                    return Ok(true);
                }
                let set = self.core.draft_set_session_lifetime(seconds);
                self.said("set how long a session lasts", set)?;
            }
            if let Some(hash) = self.desk.settings {
                let set = self.core.draft_set_application_data_hash(&hash);
                self.said("set the hash of the settings", set)?;
            }
            let approval = self.core.approve_draft(now);
            self.said("approve the draft", approval)?;
        }
        self.saved = Saved::Nothing;
        Ok(false)
    }

    /// Does what the bus asks for until it asks for nothing: writes its
    /// records, signs as the owner, and drops what it sends. False when a
    /// record could not be written.
    fn pump(&mut self) -> Result<bool, String> {
        loop {
            let mut moved = false;
            let mut whole = Vec::new();
            while let Some(p) = self.core.poll_store().unwrap() {
                moved = true;
                whole.extend_from_slice(p.part);
                if (whole.len() as u64) < p.record_length {
                    continue;
                }
                let (id, kind) = (p.store_id, p.record_kind);
                let name = RecordName::Bus { kind: kind.value(), index: p.record_index };
                let done = match p.operation {
                    StoreOperation::Delete => self.records.delete(name),
                    StoreOperation::Write if kind == RecordKind::GroupCopy => {
                        self.desk.copies.write(name, p.secret, &whole)
                    }
                    StoreOperation::Write => self.records.write(name, p.secret, &whole),
                };
                let has =
                    |r: &mut MemoryRecords| r.load().unwrap().iter().any(|(n, b)| *n == name && b[..] == whole[..]);
                match (kind, p.operation) {
                    (RecordKind::ApprovedChange, StoreOperation::Write) => {
                        let there = has(&mut self.records);
                        self.desk.copied &= !there;
                        self.desk.seal(std::mem::take(&mut self.fresh), there)?;
                    }
                    (RecordKind::GroupCopy, StoreOperation::Write) => self.desk.copied |= has(&mut self.desk.copies),
                    _ => {}
                }
                if done.is_err() {
                    return Ok(false);
                }
                match kind {
                    RecordKind::ApprovedChange if self.saved == Saved::Nothing => self.saved = Saved::Change,
                    RecordKind::GroupCopy => self.saved = Saved::Copy,
                    _ => {}
                }
                whole.clear();
                self.core.confirm_store(id, 0, 0).unwrap();
            }
            while let Some(r) = self.core.poll_signature_request().unwrap() {
                moved = true;
                if self.desk.refuses.take_if(|n| *n == 0).is_some() {
                    let id = r.request_id;
                    self.core.cancel_signature_request(id).unwrap();
                    return Ok(false);
                }
                self.desk.refuses = self.desk.refuses.map(|n| n - 1);
                let owner = (EPOCH..EPOCH + 200).map(Owner::of).find(|o| o.public == r.public_key).unwrap();
                self.fresh.push(Signed::of(r.message_kind, r.signed_content));
                let crypto = suite_crypto(SUITE).unwrap();
                let randomness = vec![7; crypto.private_lengths().signature(Whose::Owner).randomness];
                let mut signature = vec![0; SUITE.lengths().owner_signature];
                crypto.sign(Whose::Owner, &owner.private, &[r.signed_content], &randomness, &mut signature).unwrap();
                let id = r.request_id;
                self.core.supply_signature(id, &signature).unwrap();
            }
            while let Some(p) = self.core.poll_transmit().unwrap() {
                moved = true;
                if self.saved != Saved::Copy && p.destination != Destination::Application {
                    return Err("the owner's host sends before the change and the copy of the group are saved".into());
                }
            }
            while self.core.poll_event().unwrap().is_some() {
                moved = true;
            }
            if !moved {
                return Ok(true);
            }
        }
    }
}
