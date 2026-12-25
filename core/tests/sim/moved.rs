// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The moves of the group in a run of the simulation (docs/testing.md, "The
//! simulation"): another device takes it with the recovery key, amid all
//! other troubles, with the copy of the host or with the sealed one that any
//! device keeps.

use cbb_core::bus::DeviceId;
use cbb_core::bus::error::Error;
use cbb_core::bus::group::Recovery;
use cbb_core::bus::group_copy::{Fits, Held, Opens, Seals};
use cbb_core::bus::member::{About, Member};
use cbb_core::bus::memory::Room;
use cbb_core::bus::moving::{Copy, Means, Moved, Offer, Refused, look};
use cbb_core::bus::node::{Parts, Role, Signer};
use cbb_core::bus::owner::SEED;
use cbb_core::bus::records::{MemoryRecords, RecordName, Records as _, Stored};
use cbb_core::bus::transport::Nowhere;
use zeroize::Zeroizing;

use super::{ALL, KEPT_EPOCHS, MINUTE, NAMES, OUTSIDE, World};
use crate::group::{Change, EPOCH, Hand, Owner};

/// The moves of a run at most: a device that sleeps through all of them still
/// comes along.
const MOST: usize = 6;

/// The moves of a run.
#[derive(Default)]
pub struct Road {
    pub moves: usize,
    /// The epoch in which the host of now became the host.
    pub since: u16,
    /// The ones that the person gave up, or that a rule or the disk refused.
    pub stays: usize,
    /// The copy of the group that the owner's last change on a host that was
    /// off made.
    copied: Vec<u8>,
    /// The epochs whose recovery key moved the group.
    used: Vec<u16>,
    /// The moves with a sealed copy.
    pub sealed: usize,
    /// The closure signed with the last move, and its epoch.
    pub closure: Option<(u16, Vec<u8>)>,
}

fn kept(records: &MemoryRecords) -> Vec<Stored> {
    records.clone().load().unwrap()
}

/// The sealed copy that these records have.
fn sealed(records: &MemoryRecords) -> Option<Held> {
    let kept = kept(records);
    let (_, record) = kept.iter().find(|(n, _)| *n == RecordName::SealedCopy)?;
    Some(Held::read(record).expect("a device keeps a copy that reads"))
}

/// The recovery key of `epoch`: the owner key of the one after it.
fn recovery(epoch: u16) -> Zeroizing<[u8; SEED]> {
    Owner::of(epoch + 1).signer().seed().unwrap()
}

impl World<'_> {
    /// What the owner of these moves keeps on the host.
    fn owner_record(&self) -> Vec<u8> {
        format!("the owner keys of epoch {}, sealed", self.epoch).into_bytes()
    }

    /// The test group gets a recovery key, and its host the records that a
    /// host of CBB has.
    pub fn ready_to_move(&mut self) -> Result<(), String> {
        if self.road.is_none() {
            return Ok(());
        }
        self.change = Some(Change::Keys(EPOCH + 1));
        self.watch.owner(EPOCH + 1);
        self.finish().map(drop)
    }

    /// The owner changed the group on the host while it was off, which puts
    /// the copy elsewhere: the host has it too.
    pub fn host_has_a_copy(&mut self) {
        let owner = self.owner_record();
        let Some(road) = &mut self.road else { return };
        let copy = self.g.desk.copies.load().unwrap().pop().unwrap().1.to_vec();
        let records = &mut self.g.records[self.g.host];
        let mut put = |name, secret, bytes: &[u8]| while records.write(name, secret, bytes).is_err() {};
        put(RecordName::Owner, true, &owner);
        // A new owner key is a new recovery key too.
        let used = road.used.iter().map(|e| *Opens::of(&recovery(*e)).tag()).collect();
        put(RecordName::Seals, true, &Seals::new(Some(&recovery(self.epoch)), used).keep());
        if copy != road.copied {
            put(RecordName::GroupCopy, false, &copy);
            road.copied = copy;
        }
    }

    fn means(&self, d: usize) -> Means {
        let Parts { key, log, diagnostics, .. } = self.g.parts(d);
        Means { key, log, diagnostics }
    }

    /// The person takes the group to another device, or gives it up, or the
    /// power goes at the last step.
    pub fn leave_for(&mut self) -> Result<(), String> {
        let d = self.random.one(&self.others());
        let new = self.over[d].is_some();
        let busy = self.closure.is_some() || self.change.is_some() || self.removing.is_some();
        // The key of three is not a new one in another group.
        if busy || new && d == OUTSIDE || self.road.as_ref().is_some_and(|r| r.moves == MOST) {
            return Ok(());
        }
        let used = self.random.of(10);
        self.tell(format!("{} takes the group, new: {new}, with a used key: {used}", NAMES[d]));
        self.watch.owner(self.epoch + 2);
        let stays = |w: &mut Self, why: &str| {
            w.tell(format!("it does not: {why}"));
            w.road.as_mut().unwrap().stays += 1;
            Ok(())
        };
        let copy = if used { None } else { self.sealed_copy()? };
        let with = copy.is_some();
        let Some(offer) = self.look(d, new, used, copy)? else { return stays(self, "it is refused") };
        let mut without = Vec::new();
        for x in ALL.into_iter().filter(|x| *x != d && !self.removed[*x]) {
            if self.random.of(if x == self.g.host { 30 } else { 10 }) {
                without.push(x);
            }
        }
        let Some(moved) = self.sign(d, &offer, &without)? else { return stays(self, "nobody signs it") };
        if self.random.of(40) {
            // The device goes on as it was meanwhile.
            let ms = self.random.below(5 * MINUTE);
            self.pass(ms)?;
        }
        if self.random.of(15) {
            return stays(self, "the person gives it up");
        }
        self.stop(d);
        if !self.keep(d, &moved)? {
            return stays(self, "nothing is written");
        }
        let named: Vec<_> = without.iter().map(|x| NAMES[*x]).collect();
        self.tell(format!("{} is the host, without {named:?}", NAMES[d]));
        without.iter().for_each(|x| self.removed[*x] = true);
        self.g.host = d;
        let road = self.road.as_mut().unwrap();
        road.used.push(self.epoch);
        road.sealed += usize::from(with);
        self.epoch += 2;
        road.moves += 1;
        road.since = self.epoch;
        road.closure = Some((self.epoch, moved.closure.to_vec()));
        if new {
            (self.over[d], self.removed[d]) = (None, false);
            self.g.ids[d] = self.id(d)?;
        }
        if self.random.of(70) { self.start(d) } else { Ok(()) }
    }

    /// The group in the sealed copy that some device keeps, if it is of the
    /// group as the host has it now; an older one is only opened.
    fn sealed_copy(&mut self) -> Result<Option<Copy>, String> {
        let from = self.random.one(&ALL);
        let Some(held) = sealed(&self.g.records[from]) else { return Ok(None) };
        let (epoch, name, opens) = (held.edition.epoch, NAMES[from], Opens::of(&recovery(self.epoch)));
        let copy = match held.is(&opens) {
            Fits::Opens(sealed) if epoch == self.epoch => opens.open(sealed),
            Fits::Nothing if epoch < self.epoch => return Ok(None),
            fits => {
                let is = if fits == Fits::Used { "used" } else { "not the one" };
                return Err(format!(
                    "the recovery key of epoch {} is {is} for the copy of {name}: {held:?}",
                    self.epoch
                ));
            }
        };
        let (copy, _) = copy.map_err(|e| format!("the copy of {name} does not open: {e:?}"))?;
        let host = self.g.members[self.g.host].as_ref().map(|m| m.standing().group);
        self.tell(format!("the sealed copy of {name} is {:?}, the host has {host:?}", held.edition));
        Ok((host == Some((epoch, held.edition.state))).then_some(copy))
    }

    /// Every device that is `there` keeps the copy of the group as it is now.
    fn check_copies(&mut self, there: &[usize]) -> Result<(), String> {
        let (group, key) = (self.g.member(self.g.host).standing().group, Opens::of(&recovery(self.epoch)));
        let settings = self.g.member(self.g.host).settings().number;
        let used = self.road.as_ref().and_then(|r| r.used.last()).map(|e| Opens::of(&recovery(*e)));
        let whole = sealed(&self.g.records[self.g.host]);
        for d in there {
            let held = sealed(&self.g.records[*d]).ok_or_else(|| format!("{} keeps no copy", NAMES[*d]))?;
            let is = held.edition;
            if (is.epoch, is.state) != group || is.settings != settings || whole.as_ref() != Some(&held) {
                return Err(format!("{} keeps {held:?}, and the host {whole:?} in {group:?}, {settings}", NAMES[*d]));
            }
            let opens = matches!(held.is(&key), Fits::Opens(sealed) if key.open(sealed).is_ok());
            if !opens || used.as_ref().is_some_and(|u| held.is(u) != Fits::Used) {
                return Err(format!("the recovery key opens the copy of {}: {opens}, {held:?}", NAMES[*d]));
            }
        }
        Ok(())
    }

    /// What the device `d` finds in this copy, or in the one of the host. None
    /// when it is refused, as it must be.
    fn look(&mut self, d: usize, new: bool, used: bool, copy: Option<Copy>) -> Result<Option<Offer>, String> {
        let of_host = || Copy::of(&kept(&self.g.records[self.g.host]));
        let copy = copy.map_or_else(of_host, Ok).map_err(|e| format!("the host has no copy: {e:?}"))?;
        let (now, key) = (self.g.time(d).now, recovery(self.epoch - u16::from(used)));
        let removed = self.removed[d] && !new;
        // A former host that did not hear of the move yet still is one, and the
        // power may have gone before one that did threw away what a host has.
        let was_host = kept(&self.g.records[d]).iter().any(|(n, _)| *n == RecordName::GroupCopy);
        let offer = match look(now, self.means(d), &kept(&self.g.records[d]), copy, key) {
            Err(Error::NotMoved { why: Refused::Key, .. }) if used => return Ok(None),
            Err(Error::NotMoved { why: Refused::Removed, .. }) if removed => return Ok(None),
            Err(Error::NotMoved { why: Refused::Host, .. }) if was_host => return Ok(None),
            // It slept through more owner keys than the copy brings it over.
            Err(Error::NotMoved { why: Refused::Other, .. }) if self.asleep(d) => return Ok(None),
            Err(e) => return Err(format!("{} cannot take the group: {e:?}", NAMES[d])),
            Ok(_) if used || removed => return Err(format!("{} can take the group", NAMES[d])),
            Ok(offer) => offer,
        };
        let mut there: Vec<_> = offer.devices().into_iter().map(|l| l.id).collect();
        let mut right: Vec<_> = ALL.iter().filter(|x| !self.removed[**x]).map(|x| self.g.ids[*x]).collect();
        there.sort_unstable();
        right.sort_unstable();
        if there != right || offer.older() {
            return Err(format!("the copy of the host has {there:?}, older: {}, and not {right:?}", offer.older()));
        }
        Ok(Some(offer))
    }

    /// Whether a device may be too far behind to take the group.
    fn asleep(&self, d: usize) -> bool {
        let epoch = self.g.members[d].as_ref().map_or(EPOCH, |m| m.standing().group.0);
        self.epoch - epoch > KEPT_EPOCHS
    }

    /// The owner signs the move, or refuses to.
    fn sign(&mut self, d: usize, offer: &Offer, without: &[usize]) -> Result<Option<Moved>, String> {
        let refuses = self.random.of(10);
        let next = Recovery { seed: recovery(self.epoch + 2), mark: [0; 16] };
        let hand: Box<dyn Signer> = Box::new(Hand::of(self.epoch + 2, refuses));
        let without: Vec<DeviceId> = without.iter().map(|x| self.g.ids[*x]).collect();
        let records = kept(&self.g.records[d]);
        match offer.take(self.g.time(d).now, self.means(d), &records, hand, &next, &without, "New") {
            Ok(moved) if !refuses => Ok(Some(moved)),
            Err(Error::Unsigned) if refuses => Ok(None),
            Ok(_) => Err("the group is moved, and its owner did not sign".into()),
            Err(e) => Err(format!("the group is not moved: {e:?}")),
        }
    }

    /// The last step of a move, in which the power may go or the disk fail:
    /// whether `d` is the host now.
    fn keep(&mut self, d: usize, moved: &Moved) -> Result<bool, String> {
        let before = kept(&self.g.records[d]);
        let trouble = self.random.below(6);
        match trouble {
            0 | 1 => self.g.records[d].cut(0, trouble == 1, || {}),
            2 => {
                self.g.records[d].slip(0, 28);
                self.filled = true;
            }
            _ => {}
        }
        self.tell(format!("it writes the group, with trouble {trouble}"));
        let owner = format!("the owner keys of epoch {}, sealed", self.epoch + 2).into_bytes();
        let mut done = moved.keep(&mut self.g.records[d], &owner);
        if trouble == 2 && matches!(done, Err(Error::Record { .. })) && self.random.of(50) {
            // The person tries again.
            done = moved.keep(&mut self.g.records[d], &owner);
        }
        if self.g.records[d].slips() {
            self.g.records[d].slip(usize::MAX, 28);
        }
        let after = kept(&self.g.records[d]);
        let there = after.iter().any(|(n, b)| *n == RecordName::Owner && b[..] == owner[..]);
        let right = match &done {
            Ok(()) => there,
            Err(Error::NotMoved { why: Refused::Changed, .. }) => !there,
            Err(Error::Record { .. }) => self.full[d] || self.g.records[d].dark() || trouble == 2 && !there,
            Err(_) => false,
        };
        if !right || !there && after != before {
            return Err(format!("{} wrote the group: {there}, and says {done:?}", NAMES[d]));
        }
        Ok(there)
    }

    /// Who a device is that was in no group before.
    fn id(&self, d: usize) -> Result<DeviceId, String> {
        let mut records = MemoryRecords::default();
        for (name, bytes) in kept(&self.g.records[d]) {
            records.write(name, true, &bytes).unwrap();
        }
        let parts = Parts { records: Box::new(records), transport: Box::new(Nowhere), ..self.g.parts(d) };
        let mut memory = parts.memory(Room::group(4)).unwrap();
        let m = Member::start(self.g.time(d), &mut memory, parts, About::default(), self.g.times);
        m.map_err(|e| format!("the new host does not start: {e:?}"))?.standing().me.ok_or("it is nobody".into())
    }

    /// Only the host has what a host has, and only the recovery key of now
    /// opens the group.
    pub fn check_moves(&mut self, there: &[usize]) -> Result<(), String> {
        if self.road.is_none() {
            return Ok(());
        }
        let owner = self.owner_record();
        for d in there {
            let records = kept(&self.g.records[*d]);
            let of = |name| records.iter().find(|(n, _)| *n == name).map(|(_, b)| b);
            let host = *d == self.g.host;
            let role = self.g.member(*d).standing().role;
            let right = role == if host { Role::Host } else { Role::Member }
                && of(RecordName::Owner).is_some_and(|b| b[..] == owner[..]) == host
                && of(RecordName::GroupCopy).is_some() == host;
            if !right {
                let names: Vec<_> = records.iter().map(|(n, _)| n.to_string()).collect();
                return Err(format!("{} is {role:?}, the host: {host}, and has {names:?}", NAMES[*d]));
            }
        }
        if let Some(d) = there.iter().find(|d| **d != self.g.host) {
            self.look(*d, false, true, None)?;
            self.look(*d, false, false, None)?;
        }
        self.check_copies(there)
    }
}
