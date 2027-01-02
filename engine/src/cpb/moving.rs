// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! This device takes its group over with the recovery key, as a process of
//! the app API (docs/bus-owner.md, "Moving the group"). The core has the move
//! itself ([`cbb_core::bus::moving`]); here is what the person does for it, and what
//! this device does around it.
//!
//! The person gives the recovery key, sees the devices of the group and takes
//! out those that do not stay, and keeps the new recovery key. Until then the
//! device goes on as it is, and closing the process forgets both keys. At the
//! end the vault asks the person once; then the device stops, signs aside,
//! writes everything in one step, and starts from what is on its disk. That
//! alone says what it is now, whatever failed.

use std::cmp::Reverse;
use std::sync::Arc;

use cbb_api::v1::process_answer::Answer as A;
use cbb_api::v1::process_state::{self as state, State};
use cbb_api::v1::{self as api};
use cbb_core::bus::DeviceId;
use cbb_core::bus::error::Error as BusError;
use cbb_core::bus::group::Recovery;
use cbb_core::bus::group_copy::{Held, Opens};
use cbb_core::bus::local::Present;
use cbb_core::bus::mark::Says;
use cbb_core::bus::moving::{self, Key, Listed, Means, Offer, Refused};
use cbb_core::bus::node::{DeviceKey, Role};
use cbb_core::bus::owner::{SEED, Seed};
use cbb_core::bus::records::{RecordName, Records as _, Stored};
use cbb_core::sheet;
use cbb_core::sheet::yubikey::Which;

use super::chip::{NewOwner, Purpose, Signing, Unmade};
use super::disk::{Disk, Vault};
use super::lan::Lan;
use super::owner::Lock;
use super::process::{Doing, NOW, Process, random_id, sheet, unfit, unknown};
use super::running::{Running, diagnostics, says};
use super::{Cpb, Home, Inner, bus_error, device_id, done, lock};
use crate::error;
use crate::{Answer, Log};

/// What a place has for a recovery key.
#[derive(Clone)]
pub struct Found {
    /// This device has it itself: nobody else said that nothing is newer.
    pub own: bool,
    /// The name of the place.
    pub from: String,
    /// The state of the group that it knows.
    pub state: (u16, u32),
    /// What the devices of the group recognize each other by on a local network,
    /// if it said that.
    pub local: Option<Present>,
    /// The copy; None when the key moved the group before.
    pub copy: Option<Held>,
}

/// Where the copies of a group are.
pub trait Copies: Send {
    /// The copies there are for the recovery key with the seed `key`, in any
    /// order; `own` is the one that this device keeps itself. Nothing says yet
    /// that they are good, or that it opens them. Another device may have a newer
    /// copy, or know that the key was used, so an own one is no reason to look less.
    /// `lan` is the way of the group that runs here, which knows other devices already.
    fn find(&self, key: &[u8; SEED], own: Option<Found>, lan: Option<&Lan>) -> Result<Vec<Found>, api::Error>;
}

/// The copy that this device keeps, and no other.
pub struct Own;

impl Copies for Own {
    fn find(&self, _: &[u8; SEED], own: Option<Found>, _: Option<&Lan>) -> Result<Vec<Found>, api::Error> {
        Ok(own.into_iter().collect())
    }
}

/// What the process does.
pub(super) struct Takes {
    copies: Box<dyn Copies>,
    /// This device, by the name it has in the group or comes in with.
    me: api::DeviceRef,
    /// The person agreed that the keys of the group lie in a file.
    in_file: bool,
    /// The person wants no owner key in the chip.
    sealed: bool,
    /// The group, once a recovery key opened it.
    group: Option<Group>,
}

struct Group {
    key: Key,
    /// The recovery keys that moves on devices which are lost now made, the one
    /// of the move with `key` first, as the person says.
    again: Vec<Key>,
    offer: Offer,
    made_ms: u64,
    from: String,
    /// Some device knows a later state of the group than the copy has.
    older: bool,
    /// No other device said what it has.
    alone: bool,
    /// The devices that do not stay.
    without: Vec<DeviceId>,
    /// The new recovery key, which stays the same when the list is shown again.
    next: Recovery,
    asks: Asks,
}

/// What the person does next.
#[derive(Clone, Copy, PartialEq)]
enum Asks {
    /// They look at the devices.
    List,
    /// They keep the new recovery key.
    Keep,
    /// They did, or went `without`, and look at the devices again.
    Again { without: bool },
}

impl Takes {
    fn state(&self, inner: &Inner) -> State {
        match &self.group {
            None => State::NeedKey(state::NeedKey {}),
            Some(g) if g.asks == Asks::Keep => sheet(&g.next, &*inner.place),
            Some(g) => State::Preview(g.preview(&self.me)),
        }
    }
}

impl Group {
    /// The devices as they are signed.
    fn preview(&self, me: &api::DeviceRef) -> state::Preview {
        let row = |device: api::DeviceRef, out: bool, main: bool, me: bool| state::preview::Row {
            device: Some(device),
            outcome: if out { "out" } else { "stays" }.into(),
            main,
            me,
            ..Default::default()
        };
        let listed = self.offer.devices();
        let one = |d: &Listed| {
            let device = api::DeviceRef { id: d.id.0.to_vec(), name: d.name.clone() };
            row(device, self.without.contains(&d.id), d.host, d.me)
        };
        let mut rows: Vec<_> = listed.iter().map(one).collect();
        if !listed.iter().any(|d| d.me) {
            rows.push(row(me.clone(), false, false, true));
        }
        let again = !self.again.is_empty();
        state::Preview {
            rows,
            made_ms: self.made_ms,
            from: self.from.clone(),
            older: self.older,
            again,
            alone: self.alone,
        }
    }

    /// Another device than this one that the list has.
    fn others(&self) -> Vec<DeviceId> {
        self.offer.devices().iter().filter(|d| !d.me).map(|d| d.id).collect()
    }
}

/// Whether the step that asks `state` takes this answer.
fn fits(state: &State, answer: &A) -> bool {
    match state {
        State::NeedKey(_) => matches!(answer, A::Sheet(_) | A::Card(_)),
        State::Preview(_) => matches!(answer, A::Confirm(true) | A::LeaveOut(_) | A::Sheet(_) | A::Card(_)),
        State::ShowRecovery(_) => matches!(answer, A::Saved(true) | A::Skip(true) | A::Card(_)),
        _ => false,
    }
}

/// The recovery key of a sheet.
fn read(sheet: &api::process_answer::Sheet) -> Result<Seed, api::Error> {
    use api::process_answer::sheet::Sheet as S;
    let (S::Text(text) | S::Qr(text)) = sheet.sheet.as_ref().ok_or_else(|| super::args("Give the recovery key."))?;
    let read = sheet::read(text).map_err(|why| error::refused("recovery/sheet", why.message()))?;
    Ok(read.secret)
}

impl Cpb {
    /// This device begins to take a group over.
    pub(super) fn change_root(&self, c: &api::process_open::ChangeRoot) -> Answer {
        let s = &self.inner;
        let copies = s.place.copies();
        let _held = lock(&s.processes.making);
        {
            let _alone = s.processes.alone()?;
            s.end_process();
        }
        let mut me = api::DeviceRef { name: s.setup.name.clone(), ..Default::default() };
        if s.in_group() {
            let role;
            (role, me) = s.ask(|m, _, names| (m.standing().role, names.me()))?;
            match role {
                Role::Host => {
                    let cause = "it is asked for the recovery key".into();
                    return Err(bus_error(&BusError::NotMoved { why: Refused::Host, cause }));
                }
                Role::HostAfterClosure => return Err(error::group_closed()),
                _ => {}
            }
        }
        // Whether this device may have the keys of a group owner.
        s.owner_vault(c.keys_in_file)?;
        let (in_file, sealed) = (c.keys_in_file, c.owner_key_sealed);
        let takes = Takes { copies, me, in_file, sealed, group: None };
        let p = Process::new(random_id()?, takes.state(s), Doing::Takes(Some(Box::new(takes))));
        let opened = p.opened();
        s.processes.begin(p);
        s.open().inspect_err(|_| s.end_process())?;
        opened
    }

    /// What the person says to the process that takes a group over.
    pub(super) fn takes(&self, process: &str, version: u64, answer: &A) -> Answer {
        let s = &self.inner;
        let _alone = s.processes.alone()?;
        if matches!(answer, A::Confirm(false)) {
            let shown = s.processes.with(|p| p.id == process, |p| matches!(p.state, State::Preview(_)));
            if !shown.ok_or_else(unknown)? {
                return Err(unfit());
            }
            s.end(process, State::Closed(state::Closed { reason: "refused".into() }));
            return done();
        }
        let begun = s.processes.with(
            |p| p.id == process,
            |p| {
                let shown = p.version();
                let fits = fits(&p.state, answer);
                let Doing::Takes(takes) = &mut p.doing else { return Err(unfit()) };
                let takes = takes.take_if(|_| fits).ok_or_else(unfit)?;
                if matches!(answer, A::Confirm(_)) && shown != version {
                    p.doing = Doing::Takes(Some(takes));
                    return Err(error::refused("process/stale", "The list has changed. Look at it again."));
                }
                p.go(match answer {
                    A::Card(_) => State::TouchCard(state::TouchCard {}),
                    _ => works(),
                });
                Ok(takes)
            },
        );
        let mut takes = begun.ok_or_else(unknown)??;
        let taken = s.step(process, &mut takes, answer);
        if let Ok(true) = taken {
            s.came_in(process, "this device took the group over with the recovery key")?;
            return done();
        }
        let back = s.processes.with(
            |p| p.id == process,
            |p| {
                p.go(takes.state(s));
                p.doing = Doing::Takes(Some(takes));
            },
        );
        taken?;
        back.ok_or_else(unknown)?;
        done()
    }
}

/// The device looks for a copy, or takes the group.
fn works() -> State {
    State::Connecting(state::Connecting::default())
}

impl Inner {
    /// Does what the answer says; true once this device is the host.
    fn step(self: &Arc<Self>, process: &str, takes: &mut Takes, answer: &A) -> Result<bool, api::Error> {
        let Some(group) = &mut takes.group else {
            let tag = moving::tag(&self.kept()?);
            let key = self.given(process, answer, Which { tag: tag.as_deref(), ..Which::default() })?;
            return self.look(takes, key).map(|()| false);
        };
        if group.asks != Asks::Keep && matches!(answer, A::Sheet(_) | A::Card(_)) {
            let had = || [&group.key].into_iter().chain(&group.again);
            let not = had().map(Key::tag).collect::<Result<Vec<_>, _>>().map_err(|e| bus_error(&e))?;
            let again = self.given(process, answer, Which { not: &not, ..Which::default() })?;
            if had().any(|k| k.seed == again.seed) {
                return Err(error::refused("move/same_key", moving::SAME_KEY));
            }
            group.again.push(again);
            return Ok(false);
        }
        let without = match answer {
            A::LeaveOut(l) => {
                let ids = l.devices.iter().map(|d| device_id(d)).collect::<Result<Vec<_>, _>>()?;
                let others = group.others();
                if ids.iter().any(|d| !others.contains(d)) {
                    return Err(error::refused("devices/unknown", "There is no such device in the group."));
                }
                group.without = ids;
                return Ok(false);
            }
            A::Confirm(_) => match group.asks {
                Asks::Again { without } => without,
                _ => {
                    group.asks = Asks::Keep;
                    return Ok(false);
                }
            },
            A::Card(card) => {
                group.next.place = Some(self.place.seal(card, &group.next)?);
                self.processes.with(|p| p.id == process, |p| p.go(works())).ok_or_else(unknown)?;
                false
            }
            answer => matches!(answer, A::Skip(_)),
        };
        // They have it from here on: what fails now does not ask for it again.
        group.asks = Asks::Again { without };
        let taken = self.take(process, group, &takes.me.name, (takes.in_file, takes.sealed), without);
        let changed = |e: &api::Error| e.code == Refused::Changed.code();
        if taken.as_ref().is_err_and(changed) {
            let key = group.key.clone();
            // A copy that is gone meanwhile has the person begin with the key again.
            if let Err(e) = self.look(takes, key) {
                takes.group = None;
                return Err(e);
            }
        }
        taken.map(|()| true)
    }

    /// The recovery key that the person gives; `which` is meant on a YubiKey.
    fn given(self: &Arc<Self>, process: &str, answer: &A, which: Which<'_>) -> Result<Key, api::Error> {
        match answer {
            A::Sheet(sheet) => Ok(Key { seed: read(sheet)?, place: None }),
            A::Card(card) => {
                let slot = u8::try_from(card.slot).ok().filter(|s| *s > 0);
                let key = self.place.unseal(card, Which { slot, ..which })?;
                self.processes.with(|p| p.id == process, |p| p.go(works())).ok_or_else(unknown)?;
                Ok(key)
            }
            _ => Err(unfit()),
        }
    }

    /// The records of this device; none in no group.
    fn kept(self: &Arc<Self>) -> Result<Vec<Stored>, api::Error> {
        if !self.in_group() {
            return Ok(Vec::new());
        }
        self.ask(|m, _, _| m.kept())?.map_err(|e| bus_error(&e))
    }

    /// Finds the newest group that the recovery key opens for this device.
    fn look(self: &Arc<Self>, takes: &mut Takes, key: Key) -> Result<(), api::Error> {
        let kept = self.kept()?;
        let own = own_copy(&kept, &takes.me.name, &Opens::of(&key.seed))?;
        let lan = lock(&self.lan).clone();
        let found = takes.copies.find(&key.seed, own, lan.as_ref())?;
        if let Some(f) = found.iter().find(|f| f.copy.is_none()) {
            let cause = cbb_core::said!("{} says that it moved the group before", f.from);
            return Err(bus_error(&BusError::NotMoved { why: Refused::Used, cause }));
        }
        let known = found.iter().map(|f| f.state).max();
        let alone = found.iter().all(|f| f.own);
        let (mut offers, mut why) = (Vec::new(), None);
        for Found { from, local, copy, .. } in found {
            let Some(copy) = copy else { continue };
            let made_ms = copy.made_ms;
            // A look says nothing of this device.
            let means = means(&self.setup.log, Says::default());
            match moving::look(NOW, means, &kept, copy, key.clone()) {
                Ok(offer) => offers.push((offer, made_ms, from, local)),
                Err(e) => {
                    let e = bus_error(&e);
                    let line =
                        cbb_core::said!("a copy of the group from {} is no good: {} ({})", from, e.code, e.details);
                    (self.setup.log)(&line);
                    // A damaged copy says the least about the others.
                    let damaged = |e: &api::Error| e.code == Refused::Damaged.code();
                    if why.as_ref().is_none_or(damaged) {
                        why = Some(e);
                    }
                }
            }
        }
        offers.sort_by_key(|(offer, made_ms, ..)| Reverse((offer.state(), *made_ms)));
        // Those with a copy as new know the group as it is, this device too, and
        // the newest secret of the local network counts.
        let newest = offers.first().map(|(offer, ..)| offer.state());
        let new = offers.iter().filter(|(offer, ..)| Some(offer.state()) == newest);
        let local = new.filter_map(|(.., local)| local.clone()).max_by_key(|l| l.number);
        let Some((offer, made_ms, from, _)) = offers.into_iter().next() else {
            return Err(why.unwrap_or_else(no_copy));
        };
        let offer = offer.with_local(local);
        let older = offer.older() || known.is_some_and(|k| k > offer.state());
        let (next, asks, mut without, again) = match takes.group.take() {
            Some(g) => (g.next, g.asks, g.without, g.again),
            None => (Recovery::random().map_err(|e| bus_error(&e))?.0, Asks::List, Vec::new(), Vec::new()),
        };
        let mut group = Group { key, again, offer, made_ms, from, older, alone, without: Vec::new(), next, asks };
        let others = group.others();
        without.retain(|d| others.contains(d));
        group.without = without;
        takes.group = Some(group);
        Ok(())
    }

    /// Makes this device the host. After an error it is what it was.
    fn take(
        self: &Arc<Self>,
        process: &str,
        group: &mut Group,
        name: &str,
        (in_file, sealed): (bool, bool),
        unkept: bool,
    ) -> Result<(), api::Error> {
        let (home, vault) = (self.place.home()?, self.owner_vault(in_file)?);
        let owner = self.new_owner(sealed)?;
        // Here the person confirms a sealed key, while the device goes on. A chip
        // asks them once it has what it is to sign.
        let keys = if owner.is_in_chip() { None } else { Some(Lock::new(&*vault)?) };
        // Nobody closes the process from here on.
        let _making = lock(&self.processes.making);
        self.processes.with(|p| p.id == process, |_| ()).ok_or_else(unknown)?;
        let _leaving = lock(&self.leaving);
        let to = To { home: &home, vault: &*vault, inside: self.in_group(), name, unkept };
        let (signed, in_chip) = {
            let _erasing = lock(&self.erasing);
            self.open()?;
            if to.inside {
                self.pause();
            }
            match self.sign_move(&to, group, &owner, keys) {
                Err(Unmade::ChipCannot(why)) => {
                    self.without_chip(&why);
                    let signed = NewOwner::sealed().map_err(Unmade::Failed);
                    (signed.and_then(|owner| self.sign_move(&to, group, &owner, None)), false)
                }
                signed => (signed, owner.is_in_chip()),
            }
        };
        // The disk says what this device is now, also when the write failed.
        match Disk::open(&home.dir, &*home.vault) {
            Ok(None) => *lock(&self.group) = None,
            Ok(Some(disk)) => {
                if !to.inside {
                    self.place.joined();
                }
                self.run(self.place.start(disk));
                self.place.runs(!to.inside);
            }
            Err(e) => self.run(Err(e)),
        }
        // The record names its key by now, or the chip erases it.
        drop(owner);
        self.open().inspect_err(|_| self.stop())?;
        self.poke();
        self.count();
        if let Err(e) = signed {
            let e = api::Error::from(e);
            let hosts = self.ask(|m, _, _| m.standing().role == Role::Host);
            if !hosts.unwrap_or(false) {
                return Err(e);
            }
            (self.setup.log)(&cbb_core::said!("the group is here, although: {} ({})", e.code, e.details));
        }
        if in_chip && group.offer.is_alone() {
            *lock(&self.asks_each_time) = Some(process.to_owned());
        }
        Ok(())
    }

    /// Signs the move aside with the new `owner` and writes it. `keys` closes the
    /// record of the owner key; without it the vault is asked once all is signed.
    fn sign_move(
        self: &Arc<Self>,
        to: &To<'_>,
        group: &mut Group,
        owner: &NewOwner,
        keys: Option<Lock>,
    ) -> Result<(), Unmade> {
        let To { home, vault, inside, name, unkept } = *to;
        let mut disk = if inside {
            Disk::open(&home.dir, &*home.vault)?.ok_or_else(error::no_group)?
        } else {
            Disk::create(&home.dir, &*home.vault)?
        };
        let bus = |e: BusError| bus_error(&e);
        let kept = disk.load().map_err(|error| bus(BusError::Record { name: RecordName::GroupCopy, error }))?;
        let says = says(&disk, &self.setup.about.form);
        if !group.offer.has_settings() {
            (self.setup.log)(
                "the settings of the group did not come with its copy; it goes on with the first ones, without admins",
            );
        }
        let means = means(&self.setup.log, says);
        group.offer.can_alone(!owner.is_in_chip());
        let Signing { signer, why } = owner.begins(self, Purpose::Move)?;
        let moved = group.offer.take(NOW, means, &kept, &group.again, signer, &group.next, &group.without, name);
        let mut moved = moved.map_err(|e| why.unmade(&e))?;
        if unkept {
            moved.without_recovery().map_err(bus)?;
        }
        if !inside {
            moved.with_internet().map_err(bus)?;
        }
        let keys = keys.map_or_else(|| Lock::new(vault), Ok)?;
        let mut safe = owner.close(keys, &moved.closure)?;
        safe.set_unkept(unkept);
        moved.keep(&mut disk, &safe.record()?).map_err(bus)?;
        Ok(disk.stand()?)
    }

    /// Stops the group for a moment. Whoever asks for it meanwhile hears so.
    /// Whoever calls holds `erasing`.
    fn pause(&self) {
        let m = "The group is moving to this device. Try again in a moment.";
        let paused = Arc::new(Running::failed(error::refused("move/going", m)));
        let group = lock(&self.group).replace(paused);
        self.way(super::Lan::close);
        self.no_away();
        group.into_iter().for_each(|g| g.stop());
        self.no_progress();
    }
}

/// Where a group moves to.
struct To<'a> {
    home: &'a Home,
    /// What keeps the keys of the group owner.
    vault: &'a dyn Vault,
    /// This device is in the group.
    inside: bool,
    /// What it calls itself when it is not.
    name: &'a str,
    /// The person kept no recovery key.
    unkept: bool,
}

fn means(log: &Log, says: Says) -> Means {
    let log = log.clone();
    Means { key: DeviceKey::InRecords, log: Box::new(move |l: &str| log(l)), diagnostics: diagnostics(), says }
}

/// What the records `kept` of the device `name` have for the recovery key.
fn own_copy(kept: &[Stored], name: &str, opens: &Opens) -> Result<Option<Found>, api::Error> {
    let of = |name| kept.iter().find(|(n, _)| *n == name).map(|(_, bytes)| bytes.as_slice());
    let Some(record) = of(RecordName::KeptCopy) else { return Ok(None) };
    let held = Held::read(record).map_err(|e| bus_error(&e))?;
    let state = (held.edition.epoch, held.edition.state);
    let copy = (!held.is_used(&opens.name())).then_some(held);
    Ok(Some(Found { own: true, from: name.to_owned(), state, local: None, copy }))
}

fn no_copy() -> api::Error {
    let m = "CBB found no copy of the group for this recovery key. Turn on a phone or a computer of the group in this local network, then try again.";
    error::refused("move/no_copy", m)
}
