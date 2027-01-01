// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The owner of the test group: their keys, and what they change on a host
//! that is off, with the functions of the bus itself.

use std::sync::{Arc, Mutex};

use cbb_core::bus::DeviceId;
use cbb_core::bus::group_copy::{Held, Recoveries};
use cbb_core::bus::memory::SUITE;
use cbb_core::bus::message::Id;
use cbb_core::bus::node::Signer;
use cbb_core::bus::owner::{OwnerKey, SEED, Seed};
use cbb_core::bus::records::{MemoryRecords, RecordName, Records};
use cbb_core::sheet::secret;
use cpb::codec::{MessageKind, Number};
use cpb::device::config::{Config, Limits};
use cpb::device::names::{KeyLocation, RecordKind, Role, StoreOperation};
use cpb::device::transmit::Destination;
use cpb::device::{Core, Tables};
use cpb::status::Status;

use super::{EPOCH, Group, HOST};

/// A key of the group owner. Each epoch has two: the owner key, which signs the
/// group states of that epoch alone, and the recovery key, which begins the epoch
/// after it and confirms the owner key of that one.
pub struct Owner {
    key: OwnerKey,
    seed: Seed,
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

impl Owner {
    /// The owner key of `epoch`.
    pub fn of(epoch: u16) -> Owner {
        Owner::made(1, epoch)
    }

    /// The recovery key of `epoch`.
    pub fn recovery(epoch: u16) -> Owner {
        Owner::made(2, epoch)
    }

    /// The key that confirms the owner key of the first epoch, and nothing else.
    pub fn first() -> Owner {
        Owner::made(3, 0)
    }

    /// The seeds are counted: these keys protect nothing.
    fn made(is: u8, epoch: u16) -> Owner {
        let mut seed = [0; SEED];
        seed[0] = is;
        seed[1..3].copy_from_slice(&epoch.to_be_bytes());
        let key = OwnerKey::of_seed(&seed).unwrap();
        Owner { public: key.public_key().to_vec(), key, seed: secret(&seed) }
    }

    /// The key that the bus asks for a signature of in `epoch`: one of it, or the
    /// one that began it.
    fn asked(public: &[u8], epoch: u16) -> Owner {
        let before = epoch.checked_sub(1).map_or_else(Owner::first, Owner::recovery);
        let next = Owner::recovery(epoch + 1);
        let all = [Owner::of(epoch), before, Owner::recovery(epoch), next];
        all.into_iter().find(|o| o.public == public).expect("a key of the group owner")
    }

    /// The private key, for a test that looks where it must not be.
    pub fn private(&self) -> &[u8] {
        self.key.private()
    }

    /// The seed of the key: what the person has of a recovery key.
    pub fn seed(&self) -> Seed {
        self.seed.clone()
    }

    /// The key, as this core holds it for one change.
    pub fn signer(&self) -> OwnerKey {
        OwnerKey::of(self.key.private(), &self.public).unwrap()
    }

    fn sign(&self, content: &[u8]) -> Vec<u8> {
        let mut key = self.signer();
        key.begin(0, "sign", content);
        key.ready().unwrap().1.unwrap()
    }
}

/// What the owner changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// The group moves on by an owner key update, once in every epoch until this
    /// one, the same devices approved in each with a new owner key.
    Keys(u16),
    /// This device is out of the group.
    Remove(DeviceId),
    /// Sessions last this many seconds. Made in calm only, and once.
    Sessions(u32),
    /// The message that ends the group, which nobody gives to it yet.
    Closure,
}

/// One thing the owner signed.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Signed {
    kind: MessageKind,
    /// The public key of the one that signed.
    by: Vec<u8>,
    /// The epoch, and the number of a group state.
    number: (u16, u32),
    content: Vec<u8>,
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
    /// The messages that the bus made in the last change.
    said: Vec<Vec<u8>>,
    /// The group is made only now: its [`EPOCH`] has no state yet either.
    makes: bool,
}

/// Makes `$core` of the records `$from`, as the host of the test group has it:
/// `$records` are the same, to write to.
macro_rules! lift {
    ($core:ident, $records:ident, $from:expr, $key:expr) => {
        let mut $records = $from.clone();
        fn slots<T: Default>(n: usize) -> Vec<T> {
            std::iter::repeat_with(T::default).take(n).collect()
        }
        let mut limits = Limits::default();
        limits.max_peers = 4;
        limits.max_open_transfers = 1;
        limits.max_queued_packets = 1;
        limits.receive_window = 64;
        limits.max_hosted_members = 4;
        limits.kept_owner_key_updates = 16;
        limits.max_hosted_epochs = 64;
        limits.max_message_part = 4096;
        limits.max_queued_outputs = 32;
        limits.max_log_records = 64;
        limits.max_addresses_per_peer = 1;
        let config = Config::new(&[SUITE], limits, $key, 0).unwrap();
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
        let mut $core = Core::new(config, tables).unwrap();
        for _ in 0..4 {
            $core.add_entropy(&Id::random().unwrap().0).unwrap();
        }
        for (name, bytes) in $records.load().unwrap() {
            let RecordName::Bus { kind, index } = name else { continue };
            let given = $core.load_record(kind, index, bytes.len() as u64, 0, &bytes);
            given
                .map_err(|s| format!("the owner's host does not take {name} back: {s:?}, {:?}", $core.last_error()))?;
        }
    };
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
    now: u64,
}

impl Desk {
    /// The group state that a host with these records comes to: a change that is
    /// approved there is taken first. Nothing of that is written, and nobody hears
    /// of it. None when the device was taken out of the group: it is no host any more.
    pub fn state_of(records: &MemoryRecords, key: KeyLocation, now: u64) -> Result<Option<(u16, u32)>, String> {
        lift!(core, held, records, key);
        drop(held);
        if core.state().role != Role::HostWithoutGroupState {
            match core.start_session(now) {
                Err(Status::Stopped) => return Ok(None),
                begun => begun.map_err(|s| format!("the copy of the host does not start: {s:?}"))?,
            }
        }
        core.handle_timeout(now).map_err(|s| format!("the copy of the host does not go on: {s:?}"))?;
        loop {
            let mut moved = false;
            while let Some(p) = core.poll_store().unwrap() {
                moved = true;
                if p.offset + p.part.len() as u64 == p.record_length || p.operation == StoreOperation::Delete {
                    let id = p.store_id;
                    core.confirm_store(id, 0, 0).unwrap();
                }
            }
            while core.poll_transmit().unwrap().is_some() {
                moved = true;
            }
            while core.poll_event().unwrap().is_some() {
                moved = true;
            }
            if !moved {
                let s = core.state();
                return Ok(Some((s.epoch, s.group_state_number.map_or(0, Number::get))));
            }
        }
    }

    /// The group state that is in force on a host with these records. A change
    /// that is approved there and waits is not in force.
    pub fn in_force(records: &MemoryRecords, key: KeyLocation) -> Result<(u16, u32), String> {
        lift!(core, held, records, key);
        drop(held);
        core.start_session(1).map_err(|s| format!("the copy of the host does not start: {s:?}"))?;
        let s = core.state();
        Ok((s.epoch, s.group_state_number.map_or(0, Number::get)))
    }

    /// The copy of the group that a host with these records has for others; None
    /// while they do not say of which state it is.
    pub fn copy_of(records: &MemoryRecords, key: KeyLocation, made_ms: u64, known: &Recoveries) -> Option<Held> {
        let state = Desk::in_force(records, key).unwrap();
        Held::of_host(&records.clone().load().unwrap(), state.into(), made_ms, known).unwrap()
    }

    /// The owner signed `content` for group state `number` on the host that is
    /// on; `there`: its records have it.
    pub fn signed_there(&mut self, number: (u16, u32), content: Vec<u8>, there: bool) -> Result<(), String> {
        self.seal(
            vec![Signed { kind: MessageKind::GroupState, by: Owner::of(number.0).public, number, content }],
            there,
        )
    }

    /// The signatures made for a change are with it on the disk, or gone.
    fn seal(&mut self, fresh: Vec<Signed>, there: bool) -> Result<(), String> {
        for s in fresh {
            if !there {
                self.lost += 1;
                continue;
            }
            let same = |o: &&Signed| (o.kind, o.number, &o.by) == (s.kind, s.number, &s.by);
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

    /// The message of the kind `kind` that the bus made in the last change.
    fn has_said(&self, kind: MessageKind) -> Option<&Vec<u8>> {
        self.said.iter().find(|m| MessageKind::of_message(m) == Some(kind))
    }

    /// The message that ends the group in `epoch`, or the one that begins that
    /// epoch, as the owner of the test group makes it: aside, on the records of its
    /// first host. It depends on the keys of the owner alone.
    pub fn message(kind: MessageKind, epoch: u16) -> Vec<u8> {
        let (records, mut desk) = (Group::new().records[HOST].clone(), Desk::default());
        assert!(desk.change(&records, 1, Change::Keys(epoch)).unwrap());
        if kind == MessageKind::GroupClosure {
            assert!(desk.change(&records, 1, Change::Closure).unwrap());
        }
        desk.has_said(kind).expect("the bus made it").clone()
    }

    /// Makes the test group on a new device. The others come to it in its first
    /// epoch, and `self` brings it to [`EPOCH`] then.
    pub fn create(&mut self, records: &MemoryRecords, now: u64) -> Result<(), String> {
        self.makes = true;
        lift!(core, records, records, KeyLocation::InLibrary);
        // The seed of its random values goes to the disk first.
        assert_eq!(core.generate_device_key(SUITE.value().into()), Err(Status::SeedNotStored));
        let mut work = Work { core, records, desk: self, fresh: Vec::new(), saved: Saved::Copy, now };
        assert!(work.pump().unwrap());
        work.core.generate_device_key(SUITE.value().into()).unwrap();
        assert!(work.pump().unwrap());
        let [first, recovery, owner] = [Owner::first(), Owner::recovery(0), Owner::of(0)].map(|o| o.public);
        work.core.create_group(SUITE.value().into(), &first, &recovery).unwrap();
        assert!(work.pump().unwrap());
        work.core.draft_begin().unwrap();
        work.core.draft_add_member(None, b"device 0").unwrap();
        work.core.draft_set_session_lifetime(60 * 60).unwrap();
        work.core.draft_set_group_name(b"test").unwrap();
        work.core.approve_draft(now, &owner).unwrap();
        work.saved = Saved::Nothing;
        assert!(work.pump().unwrap());
        Ok(())
    }

    /// Makes `change` on the host whose records these are, going on where it
    /// stopped. False when a record could not be written or the owner
    /// refused a signature: they try again later. An error is a promise of the bus or of this core that did
    /// not hold.
    pub fn change(&mut self, records: &MemoryRecords, now: u64, change: Change) -> Result<bool, String> {
        lift!(core, records, records, KeyLocation::InLibrary);
        self.said.clear();
        // The bus deletes a change once it took it, which the power may have
        // kept it from.
        let begun = RecordName::Bus { kind: RecordKind::ApprovedChange.value(), index: 0 };
        let waits = records.load().unwrap().iter().any(|(n, _)| *n == begun);
        let saved = if waits && !self.copied { Saved::Change } else { Saved::Copy };
        let mut work = Work { core, records, desk: self, fresh: Vec::new(), saved, now };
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
        let approved = epoch == EPOCH && !self.desk.makes || state == Some(epoch);
        if let Change::Keys(until) = change
            && approved
        {
            if epoch >= until {
                return Ok(true);
            }
            let [next, after] = [epoch, epoch + 1].map(|e| Owner::recovery(e).public);
            let begun = self.core.update_owner_key(now, &next, &after);
            self.said("update the owner key", begun)?;
        } else if change == Change::Closure {
            if self.desk.has_said(MessageKind::GroupClosure).is_some() {
                return Ok(true);
            }
            let begun = self.core.sign_group_closure(&Owner::recovery(epoch).public);
            self.said("sign the closure", begun)?;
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
            let approval = self.core.approve_draft(now, &Owner::of(epoch).public);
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
                        if there && self.fresh.iter().any(|s| s.kind == MessageKind::GroupState) {
                            // Its number is what the host comes to with it.
                            let number = Desk::state_of(&self.records, KeyLocation::InLibrary, self.now)?
                                .ok_or("the host is out of the group")?;
                            let states = self.fresh.iter_mut().filter(|s| s.kind == MessageKind::GroupState);
                            states.for_each(|s| s.number = number);
                        }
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
            let epoch = self.core.state().epoch;
            while let Some(r) = self.core.poll_signature_request().unwrap() {
                moved = true;
                if self.desk.refuses.take_if(|n| *n == 0).is_some() {
                    let id = r.request_id;
                    self.core.cancel_signature_request(id).unwrap();
                    return Ok(false);
                }
                self.desk.refuses = self.desk.refuses.map(|n| n - 1);
                let content = r.signed_content.to_vec();
                let signature = Owner::asked(r.public_key, epoch).sign(&content);
                self.fresh.push(Signed {
                    kind: r.message_kind,
                    by: r.public_key.to_vec(),
                    number: (epoch, 0),
                    content,
                });
                let id = r.request_id;
                self.core.supply_signature(id, &signature).unwrap();
            }
            let mut message = Vec::new();
            while let Some(p) = self.core.poll_transmit().unwrap() {
                moved = true;
                message.extend_from_slice(p.part);
                if message.len() as u64 == p.message_length {
                    self.desk.said.push(std::mem::take(&mut message));
                }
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
