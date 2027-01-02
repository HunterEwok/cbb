// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Another device becomes the host of the group with the recovery key and the
//! copy of the group its host made (docs/bus-owner.md, "Moving the group").
//!
//! It is all done aside: a core of its own works on a copy of the records in
//! memory. That core has no way to the network, and nothing it makes gets to
//! the disk before the end, when [`Moved::keep`] puts the whole new set in the
//! place of the records in one step. The group owner has approved the move from that
//! moment on, and not before: whatever ends it earlier leaves this device and
//! its group as they were, and the recovery key good.
//!
//! A move is one owner key update: the recovery key that the group named before
//! begins an epoch and names the new recovery key. In that epoch the group has a
//! new owner key, made on the new host, and the used recovery key confirms it,
//! once. So the used recovery key is good for one thing more: whoever has it can
//! give another owner key to a device that has not heard of the move, and the
//! person destroys it once another device has the copy of the group. When the new
//! host is lost before that, another device repeats the move from a copy of before
//! it: the same update first, for which it needs both recovery keys, and then one
//! more ([`Offer::take`], `again`). When that one is lost too, the next repeats
//! both moves, with all three keys. The lost host may have had its owner key
//! confirmed, and nobody confirms two in one epoch: that is what the update more is
//! for, and why the epochs between get no group state. Without the keys of the
//! moves before, the devices that know a lost host do not follow, and are added
//! again.
//!
//! The steps, for the program around it:
//!
//! 1. [`look`] checks the key and the copy, and says which devices the group has;
//! 2. the person takes out those they do not want, and saves the new recovery
//!    key ([`Recovery::random`]), which is good for nothing yet;
//! 3. the member of this device, if there is one, stops, so that nothing
//!    changes the records;
//! 4. [`Offer::take`] signs everything, after the one confirmation of the
//!    person, with the new owner key too, and [`Moved::keep`] writes it. Then a member starts from the
//!    records, as the host. After an error it starts as what it was.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use cpb::device::log::LogRecord;
use cpb::device::names::{Role, Rule};
use cpb::status::Status;
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::away::Away;
use crate::bus::error::{Error, cause};
use crate::bus::group::{Recovery, mark, mark_tag};
use crate::bus::group_copy::{Edition, Held, NAME, Opens, Recoveries};
use crate::bus::local::{self, Present, Returns};
use crate::bus::mail::NoMail;
use crate::bus::mark::Says;
use crate::bus::memory::{Hosted, Memory, Room, SUITE, devices};
use crate::bus::node::{DeviceKey, Diagnostics, Log, Node, Parts, Signer};
use crate::bus::owner::{OwnerKey, Seed};
use crate::bus::records::{Aside, RecordName, Records, Stored};
use crate::bus::settings::Settings;
use crate::bus::transport::Nowhere;
use crate::names::device_ok;
use crate::sheet::yubikey::Place;

/// Two recovery keys of a repeated move are one.
pub const SAME_KEY: &str = "You gave this recovery key already. Give the one that the lost main device made.";

/// Why a device does not take a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// It is the main device of a group.
    Host,
    /// The recovery key is not the one of this copy: another group's, or one
    /// from before a move.
    Key,
    /// It moved the group before: later copies have another one.
    Used,
    /// The group owner removed this device.
    Removed,
    /// The copy is of another group than this device is in, or from before a
    /// move that this device knows of.
    Other,
    /// The copy does not read, or its signatures do not hold.
    Damaged,
    /// The group changed after the person saw its devices.
    Changed,
}

impl Refused {
    /// The code.
    pub fn code(self) -> &'static str {
        match self {
            Refused::Host => "move/host",
            Refused::Key => "move/key",
            Refused::Used => "move/used",
            Refused::Removed => "move/removed",
            Refused::Other => "move/other",
            Refused::Damaged => "move/damaged",
            Refused::Changed => "move/changed",
        }
    }

    /// What the person hears.
    pub fn message(self) -> &'static str {
        match self {
            Refused::Host => {
                "This is the main device already. If it lost its key, leave the group here and use the \
                 recovery key on another device."
            }
            Refused::Key => "This recovery key does not open this group.",
            Refused::Used => {
                "This recovery key moved the group already, and a device here has the newer copy of the group. Use the \
                 newer recovery key."
            }
            Refused::Removed => {
                "This device was removed from the group. Leave the group here, then use the recovery key again."
            }
            Refused::Other => {
                "This device is in another group, or it has heard of a move of the group that this copy knows nothing \
                 of. Use a device that was off since before that move, or a new one."
            }
            Refused::Damaged => "The copy of the group is damaged.",
            Refused::Changed => "The group has changed. Look at its devices again.",
        }
    }

    fn error(self, cause: impl Into<String>) -> Error {
        Error::NotMoved { why: self, cause: cause.into() }
    }
}

/// A recovery key that the person gave.
#[derive(Clone)]
pub struct Key {
    /// Its seed.
    pub seed: Seed,
    /// The YubiKey it was read from, if it was on one.
    pub place: Option<Place>,
}

impl Key {
    /// How a YubiKey names it ([`Recovery::tag`]).
    pub fn tag(&self) -> Result<String, Error> {
        Ok(mark_tag(&mark(OwnerKey::of_seed(&self.seed)?.public_key())))
    }

    /// The name by which the copies of a group know it.
    pub fn name(&self) -> [u8; NAME] {
        Opens::of(&self.seed).name()
    }
}

/// What the core aside is given.
pub struct Means {
    /// The key of this device.
    pub key: DeviceKey,
    /// The log. The lines of the core aside begin with `move:`.
    pub log: Log,
    /// How much it says.
    pub diagnostics: Diagnostics,
    /// What this device says of itself.
    pub says: Says,
}

/// How a YubiKey names the recovery key of the group that `kept`, the records
/// of a device of it, are of ([`Recovery::tag`]); None without a group, and
/// before its host gave the settings.
pub fn tag(kept: &[Stored]) -> Option<String> {
    let (_, bytes) = kept.iter().find(|(name, _)| *name == RecordName::Settings)?;
    let settings = Settings::restore(bytes).ok().filter(|s| s.number > 0)?;
    Some(mark_tag(&settings.recovery))
}

/// A core aside, on a copy of the records.
struct Bench<'m> {
    memory: Memory<'m>,
    parts: Parts,
    records: Aside,
}

impl<'m> Bench<'m> {
    /// `kept` are the records of this device, none when it is in no group.
    fn new(means: Means, kept: &[Stored], copy: &Held) -> Result<Bench<'m>, Error> {
        let records = Aside::of(kept);
        let mut log = means.log;
        let parts = Parts {
            records: Box::new(records.clone()),
            transport: Box::new(Nowhere),
            mail: Box::new(NoMail),
            key: means.key,
            log: Box::new(move |line| log(&format!("move: {line}"))),
            diagnostics: means.diagnostics,
        };
        // Nobody checked yet what the settings beside the copy say, but it has a
        // key of each device.
        let keys = copy.group().len().checked_div(SUITE.lengths().device_key).unwrap_or(0);
        let in_copy = copy.settings.devices.min(u32::try_from(keys).unwrap_or(u32::MAX));
        let most = devices(kept).max(in_copy);
        Ok(Bench { memory: parts.memory(Room::for_devices(most))?, parts, records })
    }
}

/// Starts the core in `memory` and gives it the group. The answer has the
/// state this device was in before.
fn begin<'m>(
    now: u64,
    memory: &'m mut Memory<'m>,
    parts: Parts,
    kept: &[Stored],
    copy: &Held,
    key: &[u8],
) -> Result<(Node<'m>, (u16, u32)), Error> {
    let mut node =
        if kept.is_empty() { Node::fresh(memory, parts, &[])? } else { Node::start(now, memory, parts, kept, &[])? };
    let standing = node.standing();
    match standing.role {
        Role::Host | Role::HostWithoutGroupState => return Err(Refused::Host.error("the host takes no copy")),
        Role::HostAfterClosure => return Err(Error::Rule { code: "group/closed", message: "The group is closed." }),
        _ => {}
    }
    node.take_copy(now, copy.group(), key)?;
    Ok((node, standing.group))
}

/// The error for a copy that the bus did not take.
pub(crate) fn refused(status: Status, last: Option<&LogRecord>) -> Error {
    let last = last.filter(|l| l.status == status);
    let why = match (status, last.map(|l| l.rule)) {
        (Status::Stopped, _) | (Status::Discarded, Some(Rule::LineNotHeld)) => Refused::Removed,
        (Status::Discarded, Some(Rule::RecoveryKey)) => Refused::Key,
        (Status::Discarded, Some(Rule::Epoch)) => Refused::Other,
        (Status::Discarded, _) => Refused::Damaged,
        _ => return Error::bus("take the copy of the group", status, last),
    };
    why.error(last.map(cause).unwrap_or_default())
}

/// A device in the copy of a group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    /// The device.
    pub id: DeviceId,
    /// Its name.
    pub name: String,
    /// It is this one, which cannot be left out.
    pub me: bool,
    /// It is the host in this copy of the group.
    pub host: bool,
}

/// A group that this device can take.
pub struct Offer {
    copy: Held,
    /// The settings that the group owner signed with this state of the group.
    settings: Option<Settings>,
    /// The local secret that came with the copy.
    local: Option<Present>,
    key: Key,
    listed: Hosted,
    me: Option<DeviceId>,
    /// The state of the group this device was in.
    held: (u16, u32),
    /// See [`Offer::can_alone`].
    can_alone: bool,
}

/// Checks that the recovery key `key` opens `copy`, and that
/// this device may take the group. `kept` are the records of this device, none when it is
/// in no group; they stay as they are.
pub fn look(now: u64, means: Means, kept: &[Stored], copy: Held, key: Key) -> Result<Offer, Error> {
    let recovery = OwnerKey::of_seed(&key.seed)?;
    let Bench { mut memory, parts, .. } = Bench::new(means, kept, &copy)?;
    let (node, held) = begin(now, &mut memory, parts, kept, &copy, recovery.public_key())?;
    let me = node.standing().me;
    // The bus checked every signature of it.
    let listed = node.taken()?;
    let own = kept.iter().find(|(n, _)| *n == RecordName::Settings).map(|(_, bytes)| Settings::restore(bytes));
    let all = [Some(copy.settings.clone()), own.and_then(Result::ok)];
    // Those of a copy that somebody changed on the way are not the signed ones.
    // Without any the group goes on with the first settings, and without admins.
    let signed = all.into_iter().flatten().filter(|s| s.hash() == listed.settings);
    let settings = signed.max_by_key(|s| s.number);
    Ok(Offer { settings, local: None, copy, key, listed, me, held, can_alone: true })
}

impl Offer {
    /// The same with the local secret that the device which gave the copy has:
    /// by that the devices of the group find this one on a local network.
    #[must_use]
    pub fn with_local(self, local: Option<Present>) -> Offer {
        Offer { local, ..self }
    }

    /// The devices of the group. The copy may be older than the group: then a
    /// device that was removed after it is in it again.
    pub fn devices(&self) -> Vec<Listed> {
        let Hosted { devices, names, host, .. } = &self.listed;
        let one = |(place, (id, name)): (usize, (&DeviceId, &String))| Listed {
            id: *id,
            name: name.clone(),
            me: Some(*id) == self.me,
            host: place == *host,
        };
        devices.iter().zip(names).enumerate().map(one).collect()
    }

    /// The epoch and the number of the group state in the copy.
    pub fn state(&self) -> (u16, u32) {
        self.listed.state
    }

    /// Whether the settings of the group came with it, as the group owner signed
    /// them.
    pub fn has_settings(&self) -> bool {
        self.settings.is_some()
    }

    /// Whether the group owner lets the host take in what admins bring without its
    /// person.
    pub fn is_alone(&self) -> bool {
        self.settings.as_ref().is_some_and(|s| s.alone)
    }

    /// Whether the new host can do that. When it cannot, the change that brings the
    /// group here ends the permission too.
    pub fn can_alone(&mut self, can: bool) {
        self.can_alone = can;
    }

    /// Whether this device knows a later state of the group than the copy has:
    /// its list of devices is not the last one.
    pub fn older(&self) -> bool {
        self.held > self.listed.state
    }

    /// Makes this device the host of the group, aside: `owner` is its new owner key,
    /// which never signed for this group, and `next` the new recovery key, which the
    /// person has already. The devices of `without` are not in the
    /// group any more; the former host stays unless it is one of them. A device that
    /// was not in the group comes in as `name`.
    ///
    /// `again` are the recovery keys that moves after this copy made, on devices
    /// that are lost since: the one of the move with the key of this offer first,
    /// then the one of the move with that. Those moves are repeated first, so that
    /// the devices which know them follow this one. Nothing here can tell whether
    /// there were such moves, nor whether these are their keys. The devices that a
    /// lost host let in are not in this copy.
    ///
    /// An error, and a [`Moved`] that is dropped, leave everything as it was.
    #[allow(clippy::too_many_arguments, reason = "each is of another kind")]
    pub fn take(
        &self,
        now: u64,
        means: Means,
        kept: &[Stored],
        again: &[Key],
        owner: Box<dyn Signer>,
        next: &Recovery,
        without: &[DeviceId],
        name: &str,
    ) -> Result<Moved, Error> {
        let unknown = |d: &DeviceId| !self.listed.devices.contains(d) || Some(*d) == self.me;
        if without.iter().any(unknown) {
            return Err(Error::Rule { code: "devices/unknown", message: "There is no such device in the group." });
        }
        // The keys in the order the group gets them, the new recovery key last.
        let given: Vec<&Key> = [&self.key].into_iter().chain(again).collect();
        let seeds = given.iter().map(|k| &k.seed).chain([&next.seed]);
        let signers = seeds.map(|seed| OwnerKey::of_seed(seed)).collect::<Result<Vec<_>, _>>()?;
        let keys: Vec<Vec<u8>> = signers.iter().map(|k| k.public_key().to_vec()).collect();
        let (Some(k1), Some(last)) = (keys.first(), keys.last()) else { return Err(Error::Broken("group/owner")) };
        if keys.iter().enumerate().any(|(at, key)| keys.iter().take(at).any(|k| k == key)) {
            return Err(Error::Rule { code: "move/same_key", message: SAME_KEY });
        }
        let says = means.says;
        let Bench { mut memory, parts, records } = Bench::new(means, kept, &self.copy)?;
        let (mut node, held) = begin(now, &mut memory, parts, kept, &self.copy, k1)?;
        if held != self.held {
            return Err(Refused::Changed.error(format!("{held:?} now, {:?} when it was shown", self.held)));
        }
        let me = node.standing().me.ok_or(Error::Broken("device/key"))?;
        let mut devices = self.listed.devices.clone();
        devices.retain(|d| !without.contains(d));
        let is_new = !devices.contains(&me);
        if is_new {
            if !device_ok(name) {
                return Err(Error::Rule { code: "devices/name", message: "A device cannot have this name." });
            }
            devices.push(me);
        }
        let count = u16::try_from(devices.len()).map_err(|_| Error::Broken("group/copy"))?;

        // Only the last copy of the group is kept, and it has every change: that is
        // why the core aside may be told that the one before it is saved.
        let mut signers: Vec<Box<dyn Signer>> =
            signers.into_iter().map(|k| -> Box<dyn Signer> { Box::new(k) }).collect();
        let owner_key = owner.public_key().to_vec();
        signers.push(owner);
        for (from, to) in keys.iter().zip(keys.iter().skip(1)) {
            node.owner_does(now, &mut signers, "update the owner key", |bus| bus.update_owner_key(now, from, to))?;
        }
        // Each update begins an epoch, and the settings are of the last one.
        let epoch = node.standing().group.0;
        let settings = Settings { recovery: mark(last), ..self.settings.clone().unwrap_or_default() };
        let settings = settings.with_alone(settings.alone && self.can_alone);
        let settings = settings.next(epoch, &devices, me, says)?;
        node.owner_approves(now, &mut signers, "approve the moved group", &owner_key, |bus| {
            bus.draft_begin()?;
            for device in self.listed.devices.iter().filter(|d| without.contains(d)) {
                bus.draft_remove_member(&device.0)?;
            }
            if is_new {
                bus.draft_add_member(None, name.as_bytes())?;
            }
            // The line of a host names no permissions, so that the former one
            // would have none as a member.
            for line in 0..count {
                bus.draft_set_permissions(line, 0, count, true)?;
            }
            bus.draft_set_application_data_hash(&settings.hash())
        })?;
        node.owner_does(now, &mut signers, "sign the closure", |bus| bus.sign_group_closure(last))?;
        let closure = node.made().ok_or(Error::Broken("group/closure"))?;
        let whole =
            |h: &&Hosted| h.devices == devices && h.state.0 > self.listed.state.0 && h.settings == settings.hash();
        let state = node.hosted().filter(whole).map(|h| h.state).ok_or(Error::Broken("group/state"))?;
        drop(node);

        let mut set = records.all();
        let mine = |name| kept.iter().find(|(n, _)| *n == name).map(|(_, bytes)| bytes.as_slice());
        let returns = Returns::of(&next.seed, given.iter().map(|k| &**k.seed));
        let secrets = local::inherited(mine(RecordName::Local), self.local.as_ref(), &returns)?;
        // The copy it kept is of the host before.
        let replaced = [RecordName::Local, RecordName::Settings, RecordName::Devices, RecordName::KeptCopy];
        set.retain(|(name, _)| !replaced.contains(name));
        set.push((RecordName::Local, secrets));
        set.push((RecordName::Settings, settings.keep()));
        let used = |known: Recoveries, k: &&Key| known.moved(&k.seed, k.place, Some(&next.seed));
        let recoveries = given.iter().fold(self.copy.recoveries.clone(), used).on_yubikey(next.place);
        let mut moved = Moved { closure, state: state.into(), set, from: sorted(kept.to_vec()) };
        moved.keep_copy(&recoveries)?;
        Ok(moved)
    }
}

fn sorted(mut records: Vec<Stored>) -> Vec<Stored> {
    records.sort_unstable_by_key(|(name, _)| *name);
    records
}

/// A group that this device takes, all signed and not yet kept. Nothing of it
/// may leave this device or get to its disk but by [`Moved::keep`].
pub struct Moved {
    /// The message that ends the group ([`crate::bus::group::Made::closure`]).
    pub closure: Zeroizing<Vec<u8>>,
    /// The first state of the group on this host.
    state: Edition,
    /// The records of the host.
    set: Vec<Stored>,
    /// The records it was made from.
    from: Vec<Stored>,
}

impl Moved {
    /// The new host keeps a copy of the group too, and gives it to the others.
    fn keep_copy(&mut self, recoveries: &Recoveries) -> Result<(), Error> {
        let held = Held::of_host(&self.set, self.state, 0, recoveries)?.ok_or(Error::Broken("group/copy"))?;
        self.set.retain(|(name, _)| *name != RecordName::KeptCopy);
        self.set.push((RecordName::KeptCopy, Zeroizing::new(held.record().to_vec())));
        Ok(())
    }

    /// The person kept no new recovery key: nobody gets a copy with it.
    pub fn without_recovery(&mut self) -> Result<(), Error> {
        let kept = self.set.iter().find(|(name, _)| *name == RecordName::KeptCopy);
        let Some((_, kept)) = kept else { return Err(Error::Broken("group/copy")) };
        let recoveries = Held::read(kept)?.recoveries.without();
        self.keep_copy(&recoveries)
    }

    /// The device was in no group: it uses the way over the internet from the start, as
    /// one that joins does.
    pub fn with_internet(&mut self) -> Result<(), Error> {
        self.set.retain(|(name, _)| *name != RecordName::Away);
        self.set.push((RecordName::Away, Away::joining()?.keep()));
        Ok(())
    }

    /// Puts the group in the place of the records, with `owner`, the sealed keys
    /// of the group owner: without the owner key that signed the group nobody could
    /// change it in this epoch, so both get to the disk in one step. From here on this
    /// device is the host.
    ///
    /// Records that are not the ones the group was made from are refused: the
    /// device went on in between, and what is signed does not follow from
    /// where it is. After any other error the records are the ones of before,
    /// or cannot be read now. This can be called again then, with the same `owner`.
    pub fn keep(&self, records: &mut dyn Records, owner: &[u8]) -> Result<(), Error> {
        let name = RecordName::GroupCopy;
        let failed = |error| Error::Record { name, error };
        let mut set = self.set.clone();
        set.push((RecordName::Owner, Zeroizing::new(owner.to_vec())));
        let set = sorted(set);
        let present = sorted(records.load().map_err(failed)?);
        if present == set {
            return Ok(());
        }
        if present != self.from {
            return Err(Refused::Changed.error("the records changed since the group was signed"));
        }
        let Err(error) = records.replace(&set) else { return Ok(()) };
        // The disk may have it all the same.
        if records.load().is_ok_and(|now| sorted(now) == set) { Ok(()) } else { Err(failed(error)) }
    }
}
