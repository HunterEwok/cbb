// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Making and changing a group; another device takes it over in
//! [`crate::bus::moving`]. What CBB cannot do yet answers the error
//! `bus/not_built` with the cause, and changes nothing. This module is the
//! only place that knows it: a call CBB has learned loses its [`Missing`]
//! (docs/bus-owner.md, "Not built").

use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::net::SocketAddr;

use cpb::device::Core;
use cpb::device::names::Role;
use cpb::status::Status;
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::carried::{Stands, Why};
use crate::bus::error::Error;
use crate::bus::joining::{INVITE_MAX_S, Link};
use crate::bus::local::Returns;
use crate::bus::mark::Says;
use crate::bus::member::Member;
use crate::bus::memory::{Room, SUITE};
use crate::bus::node::{Node, Parts, Signer};
use crate::bus::owner::{OwnerKey, Seed, new_seed};
use crate::bus::records::RecordName;
use crate::bus::settings::Settings;
use crate::bytes::{hex, sha256};
use crate::gather;
use crate::mailbox::ask::Owner;
use crate::mailbox::names::Token;
use crate::mailbox::tiers::Tier;
use crate::names::device_ok;
use crate::sheet::yubikey::{self, TAG_LEN};

/// What CBB cannot do yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    /// The group owner cannot give a device another name.
    Rename,
}

impl Missing {
    /// All of them.
    pub const ALL: [Missing; 1] = [Missing::Rename];

    /// The error a caller gets: what was asked for, and why it is not there.
    pub fn error(self) -> Error {
        let (doing, cause) = match self {
            Missing::Rename => ("rename a device", "the bus has no function for it"),
        };
        Error::Bus { doing, status: Status::NotBuilt, cause: cause.into() }
    }
}

/// The seed of the recovery key: whoever has it can move the group to
/// another host. A device holds it only while it is made or used.
pub struct Recovery {
    /// The seed.
    pub seed: Seed,
    /// The start of its hash. The settings of the group have it too, so that each
    /// device of the group knows a key that is its own.
    pub mark: [u8; 16],
    /// Where the person has it on a YubiKey, if it is on one.
    pub place: Option<yubikey::Place>,
}

impl Recovery {
    /// A new recovery key, and the key it opens.
    pub fn random() -> Result<(Recovery, OwnerKey), Error> {
        let seed = new_seed()?;
        let key = OwnerKey::of_seed(&seed)?;
        let mark = mark(key.public_key());
        Ok((Recovery { seed, mark, place: None }, key))
    }

    /// How a YubiKey names the group whose recovery key it holds: the first
    /// half of [`Recovery::mark`] in hex. Phones and computers find each
    /// other's key by it.
    pub fn tag(&self) -> String {
        mark_tag(&self.mark)
    }
}

pub(crate) fn mark_tag(mark: &[u8; 16]) -> String {
    hex(&mark[..TAG_LEN / 2])
}

/// A new group, whose records are written.
pub struct Made {
    /// For the person to keep; no device does.
    pub recovery: Recovery,
    /// The message that ends the group for every device, whoever gives it to
    /// one. Only the recovery key can sign it, which is gone from here on, so
    /// it is kept under a key of its own that opens for the person alone.
    pub closure: Zeroizing<Vec<u8>>,
    /// The epoch and the number of the first group state.
    pub state: (u16, u32),
}

/// What stands before the recovery key where its mark is made.
const MARK_LABEL: &[u8] = b"cbb recovery key mark 1";
/// The name of a group on the bus. Nothing shows it.
const NAME: &[u8] = b"CBB";
/// How long a session lasts at the most, in seconds: so long a device that
/// does not hear the host goes on with one that was removed.
const SESSION: u32 = 24 * 60 * 60;

/// How a new device meets its group.
pub enum Meet<'a> {
    /// It shows a code and digits of its own, and listens at these addresses, the
    /// best one first.
    Show(Vec<SocketAddr>),
    /// It scanned the code that the host shows: its line.
    Link(&'a str),
}

/// The code of a new device, as it came to the host.
pub enum Came<'a> {
    /// The line of the QR code a person scanned.
    Link(&'a str),
    /// The digits a person typed.
    Digits(&'a str),
}

/// Makes a group with this device as its host and only member. `name` is
/// what the others see this device by, and `owner` the key that signs every
/// change of the group; it signs in [`Signer::begin`]. The records of `parts`
/// are those of a device that was never in a group, and its transport gets
/// nothing that somebody has to hear.
///
/// `says` is what this device says of itself; the group has its first settings
/// from here on.
///
/// An error leaves a group begun, which is of no use: nobody has its recovery
/// key. The caller drops its records, also after a power cut, unless the
/// person got the key.
pub fn create(now: u64, parts: Parts, owner: Box<dyn Signer>, name: &str, says: Says) -> Result<Made, Error> {
    let (recovery, key) = Recovery::random()?;
    // It confirms the owner key of the first epoch and nothing else. Nobody keeps
    // it: a group with one device has nothing yet to be restored from.
    let confirms = OwnerKey::random()?;
    let public = |key: &dyn Signer| key.public_key().to_vec();
    let (first, this, next) = (public(&confirms), public(&*owner), public(&key));
    let mut keys: Vec<Box<dyn Signer>> = vec![Box::new(confirms), owner, Box::new(key)];

    let mut memory = parts.memory(Room::of(&[]))?;
    let mut node = Node::fresh(&mut memory, parts, &[])?;
    node.owner_does(now, &mut keys, "create the group", |bus| bus.create_group(SUITE.value().into(), &first, &next))?;
    let me = node.standing().me.ok_or(Error::Broken("device/key"))?;
    let settings = Settings { recovery: recovery.mark, ..Settings::default() }.next(0, &[me], me, says)?;
    let hash = settings.hash();
    node.owner_approves(now, &mut keys, "approve the new group", &this, |bus| {
        bus.draft_begin()?;
        bus.draft_set_application_data_hash(&hash)?;
        bus.draft_add_member(None, name.as_bytes())?;
        bus.draft_set_session_lifetime(SESSION)?;
        bus.draft_set_group_name(NAME)
    })?;
    node.owner_does(now, &mut keys, "sign the closure", |bus| bus.sign_group_closure(&next))?;
    let closure = node.made().ok_or(Error::Broken("group/closure"))?;
    let made = node.hosted().filter(|h| h.settings == hash).map(|h| h.state);
    let state = made.ok_or(Error::Broken("group/state"))?;
    // Who takes the group over with the recovery key finds the devices by this.
    let returns = Returns::of(&recovery.seed, core::iter::empty()).first();
    for (name, secret, bytes) in
        [(RecordName::Settings, true, settings.keep().as_slice()), (RecordName::Local, true, returns.as_slice())]
    {
        node.records().write(name, secret, bytes).map_err(|error| Error::Record { name, error })?;
    }
    Ok(Made { recovery, closure, state })
}

/// The mark of the recovery key `public` ([`Recovery::mark`]).
pub(crate) fn mark(public: &[u8]) -> [u8; 16] {
    let hash = sha256(&[MARK_LABEL, public].concat());
    *hash.first_chunk().unwrap_or(&[0; 16])
}

/// A change of the group, by which the same one is known when it is asked for
/// again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Change {
    /// The admission of this device.
    Device(DeviceId),
    /// The removal of these.
    Removal(BTreeSet<DeviceId>),
    /// These settings.
    Settings(Settings),
}

/// A change that waits for the signature of an owner key that is away.
pub(super) struct Awaited {
    what: Change,
    /// The hash of the settings that are signed with it.
    hash: [u8; 32],
}

/// What a second change hears while one waits.
const ASKING: Error =
    Error::Rule { code: "owner/asking", message: "Another change of the group waits for your confirmation." };

/// What the group owner does on the host.
impl Member<'_> {
    /// Makes a code for one new device, good for `seconds`, and gives the line of
    /// its QR code with the addresses `addrs` this device listens at. How the
    /// joining goes on says [`Event::Joining`](crate::bus::member::Event). One
    /// that went on before ends.
    pub fn make_code(&mut self, now: u64, seconds: u32, addrs: Vec<SocketAddr>) -> Result<Zeroizing<String>, Error> {
        self.node.check_host()?;
        self.brought.ends(Stands::Closed(Why::Ended));
        let line = self.node.make_code(now, seconds, addrs)?;
        self.drive(now)?;
        Ok(line)
    }

    /// Makes the door for an invitation: a mailbox at the server of the group that
    /// serves nothing else, with the secret that opens it. Its owner opens it there
    /// with [`Away::door`], and [`Member::invite`] says who may come. A joining that
    /// went on ends.
    ///
    /// [`Away::door`]: crate::bus::away::Away::door
    pub fn open_door(&mut self, now: u64) -> Result<Token, Error> {
        self.node.check_host()?;
        self.stop_joining(now)?;
        let mut away = self.away().clone();
        away.open_door()?;
        // The new device puts its own mailbox where this one is too.
        if away.card().is_none() {
            let message = "This device has not reached the server yet. Try again in a moment.";
            return Err(Error::Rule { code: "away/not_yet", message });
        }
        let secret = away.door().ok_or(Error::Broken("away/door"))?.1.clone();
        self.keep_away(away)?;
        self.opens = true;
        Ok(secret)
    }

    /// Makes an invitation for one new device on another network, good for `seconds`,
    /// for the door that is open, which takes what `tier` says. It gives the line
    /// that the person sends, all of it secret. How the joining goes on says
    /// [`Event::Joining`](crate::bus::member::Event).
    pub fn invite(&mut self, now: u64, seconds: u32, tier: &Tier) -> Result<Zeroizing<String>, Error> {
        self.node.check_host()?;
        let seconds = seconds.clamp(1, INVITE_MAX_S);
        let wall = self.wall_at(now).ok_or(Error::Broken("join/clock"))? / 1000;
        let until = u32::try_from(wall).unwrap_or(u32::MAX).saturating_add(seconds);
        let (server, secret) = self.away().door().cloned().ok_or(Error::Broken("away/door"))?;
        let door = Owner::new(secret).putter(tier);
        let changes = self.settings().changes;
        let mut away = self.away().clone();
        away.names_door();
        self.keep_away(away)?;
        self.opens = false;
        let line = self.node.make_invite(now, (seconds, until), &door, (server, changes))?;
        self.drive(now)?;
        Ok(line)
    }

    /// Takes the code of a new device, good for `seconds`, and looks for the
    /// device, as [`Member::make_code`].
    pub fn take_code(&mut self, now: u64, seconds: u32, code: Came<'_>) -> Result<(), Error> {
        self.node.check_host()?;
        self.brought.ends(Stands::Closed(Why::Ended));
        self.let_in(now, seconds, code, None)?;
        self.drive(now)?;
        Ok(())
    }

    pub(super) fn let_in(&mut self, now: u64, seconds: u32, code: Came<'_>, by: Option<DeviceId>) -> Result<(), Error> {
        match code {
            Came::Link(line) => self.node.take_link(now, seconds, Link::read(line)?, by),
            Came::Digits(digits) => self.node.take_digits(now, seconds, digits, by),
        }
    }

    /// The person does not let in the device that asks: it hears so, and the
    /// admin that brought its code as well.
    pub fn refuse(&mut self, now: u64) -> Result<(), Error> {
        self.brought.ends(Stands::Refused);
        self.stop_joining(now)
    }

    /// The person closed the screen of a joining. A device that asks hears that
    /// it is refused.
    pub fn stop_joining(&mut self, now: u64) -> Result<(), Error> {
        self.brought.ends(Stands::Closed(Why::Ended));
        self.opens = false;
        self.node.close_door(now)?;
        self.drive(now)?;
        Ok(())
    }

    /// The person has this new device show other digits, for as long as the
    /// first ones.
    pub fn show_digits(&mut self, now: u64) -> Result<Zeroizing<String>, Error> {
        let digits = self.node.show_digits(now)?;
        self.drive(now)?;
        Ok(digits)
    }

    /// Admits the device that asks, under `name`; `owner` signs, in
    /// [`Signer::begin`]. Everybody may send it everything, and it everybody:
    /// what a device takes is its own to say. The errors are those of
    /// [`Member::remove`].
    pub fn admit(&mut self, now: u64, owner: Box<dyn Signer>, device: DeviceId, name: &str) -> Result<(), Error> {
        self.node.check_host()?;
        if !device_ok(name) {
            return Err(Error::Rule { code: "devices/name", message: "A device cannot have this name." });
        }
        let what = Change::Device(device);
        let late = self.go_on(now, |m| m.node.has(device))?;
        if !self.node.has(device) {
            let Some(number) = self.node.request_of(device) else {
                return Err(Error::Rule { code: "join/gone", message: "The device no longer asks to join." });
            };
            // What it said of itself at the door.
            let to = self.settings().with_says(device, self.node.said_by(device));
            self.sign(now, owner, late, what, "admit a device", &to, |bus| {
                let line = bus.draft_add_member(Some(&number), name.as_bytes())?.get();
                bus.draft_set_permissions(line, 0, line, true)?;
                for other in 0..line {
                    bus.draft_set_permissions(other, line, 1, true)?;
                }
                Ok(())
            })?;
        }
        self.is_admitted(now, device, name)
    }

    fn is_admitted(&mut self, now: u64, device: DeviceId, name: &str) -> Result<(), Error> {
        self.brought.ends(Stands::In { name: name.into(), device });
        self.node.admitted(now);
        self.drive(now)?;
        Ok(())
    }

    /// What the group owner is to sign: the last change ended with
    /// [`Error::Awaits`], and [`Member::owner_signs`] goes on with it.
    pub fn to_sign(&self) -> Option<&[u8]> {
        self.awaited.as_ref().and_then(|_| self.node.to_sign())
    }

    /// The `signature` over [`Member::to_sign`]; None when the person did not confirm it or
    /// the chip gave none. The change is made or not from here on: the errors are those of the call that
    /// began it.
    pub fn owner_signs(&mut self, now: u64, signature: Option<&[u8]>) -> Result<(), Error> {
        let Some(Awaited { what, hash }) = self.awaited.take() else {
            return Err(Error::Rule { code: "owner/no_change", message: "No change of the group waits." });
        };
        let done = self.node.owner_gives(now, signature);
        self.is_signed(now, what.clone(), hash, done)?;
        match what {
            Change::Device(device) => {
                let name = self.node.hosted().and_then(|h| h.name(device)).cloned().unwrap_or_default();
                self.is_admitted(now, device, &name)
            }
            Change::Removal(_) | Change::Settings(_) => self.drive(now).map(|_| ()),
        }
    }

    /// Goes on with an earlier change that is signed, before the next one, and with
    /// a closure of the group, after which there is none. What is left of it is given back: the bus says whether the next one can be
    /// signed all the same. When that earlier change is the one that is asked now, as
    /// `there` says, a record that fails behind it is no answer to the person:
    /// the next drive tries it again.
    fn go_on(&mut self, now: u64, there: impl Fn(&Self) -> bool) -> Result<Option<Error>, Error> {
        let mut late = self.node.finish_change(now).err();
        self.node.check_host()?;
        let settled = self.settle(now);
        match settled.and_then(|()| late.take_if(|_| self.node.cleans_up()).map_or(Ok(late), Err)) {
            Err(e) if there(self) => {
                self.problem(e);
                Ok(None)
            }
            left => left,
        }
    }

    /// Changes the group: what `draft` does with its next state, and the
    /// settings `to` with it. `owner` signs both at once, in [`Signer::begin`].
    /// `late` is what is left of an earlier change ([`Member::go_on`]).
    #[allow(clippy::too_many_arguments, reason = "each is of another kind")]
    fn sign(
        &mut self,
        now: u64,
        owner: Box<dyn Signer>,
        late: Option<Error>,
        what: Change,
        doing: &'static str,
        to: &Settings,
        draft: impl FnOnce(&mut Core<'_>) -> Result<(), Status>,
    ) -> Result<(), Error> {
        if self.awaited.is_some() {
            return Err(ASKING);
        }
        // The settings of an earlier change that waits stay the next ones: the
        // bus begins no draft then.
        let begun = self.node.owner_does(now, &mut Vec::new(), doing, |bus| bus.draft_begin());
        match (begun, late) {
            (Err(Error::Bus { status: Status::WrongState, .. }), Some(e)) if self.signed.as_ref() != Some(&what) => {
                return Err(e);
            }
            (Err(Error::Bus { status: Status::WrongState, .. }), Some(e)) => {
                return Err(Error::Unfinished(Box::new(e)));
            }
            (begun, _) => begun?,
        }
        let next = self.next_settings(to, &what)?;
        let hash = next.hash();
        let key = owner.public_key().to_vec();
        self.write_next(Some(next))?;
        let done = self.node.owner_approves(now, &mut vec![owner], doing, &key, |bus| {
            bus.draft_begin()?;
            draft(bus)?;
            bus.draft_set_application_data_hash(&hash)
        });
        if done == Err(Error::Awaits) {
            self.awaited = Some(Awaited { what, hash });
            return Err(Error::Awaits);
        }
        self.is_signed(now, what, hash, done)
    }

    /// The change `what`, with the settings of `hash`, ended with `done`.
    fn is_signed(&mut self, now: u64, what: Change, hash: [u8; 32], done: Result<(), Error>) -> Result<(), Error> {
        let done = match done {
            // What failed comes after the change, such as the certificate of
            // the new group state.
            Err(e) if self.node.settings_hash() == hash => {
                self.problem(e);
                Ok(())
            }
            Err(e @ Error::Record { .. }) if self.node.holds_change() => {
                self.signed = Some(what);
                return Err(Error::Unfinished(Box::new(e)));
            }
            done => done,
        };
        match done {
            // The next drive tries it again.
            Ok(()) => self.settle(now).or_else(|e| {
                self.problem(e);
                Ok(())
            }),
            Err(e) => {
                if let Err(e) = self.write_next(None) {
                    self.problem(e);
                }
                Err(e)
            }
        }
    }

    /// The person changed the settings to `to`, and nothing else of the group;
    /// `owner` signs. The errors are those of [`Member::remove`].
    pub(super) fn sign_settings(&mut self, now: u64, owner: Box<dyn Signer>, to: Settings) -> Result<(), Error> {
        // Signed and in force, though their record may fail still.
        let there = |m: &Self| {
            let next = m.next().filter(|next| next.hash() == m.node.settings_hash());
            next.unwrap_or(m.settings()).same(&to)
        };
        let late = self.go_on(now, there)?;
        if there(self) {
            return Ok(());
        }
        self.sign(now, owner, late, Change::Settings(to.clone()), "change the settings of the group", &to, |_| Ok(()))?;
        self.drive(now)?;
        Ok(())
    }

    /// Removes `devices` in one change, which `owner` signs, in
    /// [`Signer::begin`]. Every device that hears the host then knows of it,
    /// and the removed ones learn it from the host.
    ///
    /// With a key that is away ([`Signer::is_away`]) it ends with [`Error::Awaits`]
    /// ([`Member::to_sign`]). After [`Error::Unfinished`] the removal is signed and waits for its
    /// records: this device goes on with it by itself, and at once when it is asked
    /// again. A restart before the first of them is written leaves the group as it
    /// was, and after that the device goes on with the removal. Any other error means
    /// that it was not signed now, for example because an earlier change still waits.
    pub fn remove(&mut self, now: u64, owner: Box<dyn Signer>, devices: &[DeviceId]) -> Result<(), Error> {
        self.node.check_host()?;
        let me = self.node.standing().me;
        if devices.is_empty() || devices.iter().any(|d| !self.node.has(*d) || me == Some(*d)) {
            return Err(Error::Rule { code: "devices/unknown", message: "There is no such device in the group." });
        }
        let late = self.go_on(now, |m| !devices.iter().any(|d| m.node.has(*d)))?;
        let left = gather::set(devices.iter().copied().filter(|d| self.node.has(*d)));
        if left.is_empty() {
            return Ok(());
        }
        let to = self.settings().clone();
        self.sign(now, owner, late, Change::Removal(left.clone()), "remove devices", &to, |bus| {
            left.iter().try_for_each(|device| bus.draft_remove_member(&device.0))
        })
    }

    /// Gives a device another name; `owner` signs.
    pub fn rename(&mut self, _owner: &mut dyn Signer, _device: DeviceId, _name: &str) -> Result<(), Error> {
        Err(Missing::Rename.error())
    }

    /// Ends the group for every device, with the `closure` signed when it was
    /// made ([`Made::closure`]). The devices that hear the host erase the
    /// group. The host stays in it, also after a restart, and tells each
    /// other one that comes; the bus does not say which ones know.
    ///
    /// After [`Error::Unfinished`] the closure waits for its record: this
    /// device takes it again by itself until it is there. A restart before
    /// that leaves the group as it was, and so does any other error.
    pub fn close(&mut self, now: u64, closure: &[u8]) -> Result<(), Error> {
        if self.node.standing().role == Role::HostAfterClosure {
            return Ok(());
        }
        self.node.check_host()?;
        // Nobody signs another change of a group that ends.
        if self.awaited.is_some() {
            let _unsigned = self.owner_signs(now, None);
        }
        // A device that asks to join hears that it is refused.
        self.brought.ends(Stands::Closed(Why::Ended));
        self.node.close_door(now)?;
        // The bus takes no closure while an earlier change waits for its records.
        let late = self.node.finish_change(now).and_then(|()| self.settle(now)).err();
        if self.node.standing().role == Role::HostAfterClosure {
            return Ok(());
        }
        match self.node.take(now, "close the group", closure) {
            Err(e @ Error::Record { .. }) => Err(Error::Unfinished(Box::new(e))),
            Err(e) => Err(late.unwrap_or(e)),
            Ok(()) => Ok(()),
        }
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {

    use super::*;
    use crate::bus::mail::NoMail;
    use crate::bus::node::{DeviceKey, Diagnostics, Role};
    use crate::bus::owner::SEED;
    use crate::bus::records::{MemoryRecords, Records as _};
    use crate::bus::transport::Nowhere;
    use crate::sheet::secret;

    /// Phones and computers of every version look for this name on a YubiKey.
    #[test]
    fn a_yubikey_names_the_group_by_the_first_half_of_the_mark() {
        let recovery =
            Recovery { seed: secret(&[7; SEED]), mark: core::array::from_fn(|i| 0xa0 + i as u8), place: None };
        assert_eq!(recovery.tag(), "a0a1a2a3a4a5a6a7");
        assert!(crate::sheet::yubikey::is_tag(&recovery.tag()));
    }

    /// What the person keeps is enough for another device to take the group:
    /// the bus makes the recovery key of its seed again and takes the copy
    /// with it, and with no other key.
    #[test]
    fn the_seed_a_person_keeps_opens_the_copy_of_the_group() {
        let records = MemoryRecords::default();
        let parts = |records: &MemoryRecords| Parts {
            records: Box::new(records.clone()),
            transport: Box::new(Nowhere),
            mail: Box::new(NoMail),
            key: DeviceKey::InRecords,
            log: Box::new(|_| {}),
            diagnostics: Diagnostics::Release,
        };
        let made = create(1, parts(&records), Box::new(OwnerKey::random().unwrap()), "Mac", Says::default()).unwrap();
        let kept = records.clone().load().unwrap();
        let (_, copy) = kept.iter().find(|(n, _)| *n == RecordName::GroupCopy).unwrap();
        let length = u64::try_from(copy.len()).unwrap();

        let public = |seed: &[u8; SEED]| OwnerKey::of_seed(seed).unwrap().public_key().to_vec();
        let recovery = public(&made.recovery.seed);
        assert_eq!(mark(&recovery), made.recovery.mark);
        for (key, taken) in [(public(&[7; SEED]), Err(Status::Discarded)), (recovery, Ok(()))] {
            let parts = parts(&MemoryRecords::default());
            let mut memory = parts.memory(Room::group(4)).unwrap();
            let mut other = Node::fresh(&mut memory, parts, &[]).unwrap();
            let mut tried = None;
            other
                .owner_does(1, &mut Vec::new(), "take the copy", |bus| {
                    tried = Some(bus.take_group_copy(1, length, 0, copy, &key));
                    Ok(())
                })
                .unwrap();
            assert_eq!(tried, Some(taken));
            let role = if taken.is_ok() { Role::HostWithoutGroupState } else { Role::Outside };
            assert_eq!(other.standing().role, role);
        }
    }
}
