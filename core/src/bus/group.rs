// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Making and changing a group; another device takes it over in
//! [`crate::bus::moving`]. What CBB cannot do yet answers the error
//! `bus/not_built` with the cause, and changes nothing. This module is the
//! only place that knows it: a call CBB has learned loses its [`Missing`]
//! (docs/bus-owner.md, "Not built").

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::net::SocketAddr;

use cpb::codec::{Element as _, EncodeError, NextOwnerKey, Place, RefHashInput, RefHashValue, Sink, label};
use cpb::crypto::schedule::ref_hash;
use cpb::crypto::suite_crypto;
use cpb::device::names::{RecordKind, Role};
use cpb::status::Status;
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::carried::{Stands, Why};
use crate::bus::error::Error;
use crate::bus::joining::Link;
use crate::bus::member::Member;
use crate::bus::memory::{Room, SUITE};
use crate::bus::node::{Node, Parts, Signer};
use crate::bus::owner::{OwnerKey, SEED};
use crate::bus::records::RecordName;
use crate::bytes::hex;
use crate::names::device_ok;
use crate::sheet::yubikey::TAG_LEN;

/// What CBB cannot do yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    /// The group owner cannot give a device another name.
    Rename,
    /// A group moves to another host with the recovery key and its copy
    /// ([`crate::bus::moving`]), and nothing brings the copy there yet.
    Move,
}

impl Missing {
    /// All of them.
    pub const ALL: [Missing; 2] = [Missing::Rename, Missing::Move];

    /// The error a caller gets: what was asked for, and why it is not there.
    pub fn error(self) -> Error {
        let (doing, cause) = match self {
            Missing::Rename => ("rename a device", "the bus has no function for it"),
            Missing::Move => ("move the group to this device", "no other device has a copy of the group yet"),
        };
        Error::Bus { doing, status: Status::NotBuilt, cause: cause.into() }
    }
}

/// The seed of the recovery key: whoever has it can move the group to
/// another host. A device holds it only while it is made or used.
pub struct Recovery {
    /// The seed.
    pub seed: Zeroizing<[u8; SEED]>,
    /// The start of the hash by which the group names this key, so that each
    /// device of the group knows a key that is its own.
    pub mark: [u8; 16],
}

impl Recovery {
    /// A new recovery key, and the key it opens.
    pub fn random() -> Result<(Recovery, OwnerKey), Error> {
        let key = OwnerKey::random()?;
        let seed = key.seed().ok_or(Error::Broken("group/recovery"))?;
        let mark = mark(key.public_key())?;
        Ok((Recovery { seed, mark }, key))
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
}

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
/// An error leaves a group begun, which is of no use: nobody has its recovery
/// key. The caller drops its records, also after a power cut, unless the
/// person got the key.
pub fn create(now: u64, parts: Parts, owner: Box<dyn Signer>, name: &str) -> Result<Made, Error> {
    let (recovery, key) = Recovery::random()?;
    let (this, next) = (owner.public_key().to_vec(), key.public_key().to_vec());
    let mut keys: Vec<Box<dyn Signer>> = vec![owner, Box::new(key)];

    let mut memory = parts.memory(Room::of(&[]))?;
    let mut node = Node::fresh(&mut memory, parts, &[])?;
    node.owner_does(now, &mut keys, "create the group", |bus| bus.create_group(SUITE.value().into(), &this, &next))?;
    node.owner_does(now, &mut keys, "approve the new group", |bus| {
        bus.draft_begin()?;
        bus.draft_add_member(None, name.as_bytes())?;
        bus.draft_set_session_lifetime(SESSION)?;
        bus.draft_set_group_name(NAME)?;
        bus.approve_draft(now)
    })?;
    node.owner_does(now, &mut keys, "sign the closure", |bus| bus.sign_group_closure(&next))?;
    let closure = node.made().ok_or(Error::Broken("group/closure"))?;
    if node.hosted().is_none() {
        return Err(Error::Broken("group/state"));
    }
    Ok(Made { recovery, closure })
}

/// The mark of the recovery key `public` ([`Recovery::mark`]).
fn mark(public: &[u8]) -> Result<[u8; 16], Error> {
    let broken = Error::Broken("group/recovery");
    let key = NextOwnerKey { cipher_suite: SUITE, owner_key: public };
    let mut bytes = Bytes(Vec::new());
    key.write(SUITE, &mut bytes).map_err(|_| broken.clone())?;
    let input = RefHashInput { label: label::NEXT_OWNER_KEY, value: RefHashValue::Bytes(&bytes.0) };
    let mut hash = [0; 32];
    let crypto = suite_crypto(SUITE).ok_or_else(|| broken.clone())?;
    ref_hash(crypto, &input, &mut hash).map_err(|_| broken.clone())?;
    hash.first_chunk().copied().ok_or(broken)
}

/// Collects what the bus encodes.
struct Bytes(Vec<u8>);

impl Sink for Bytes {
    fn put(&mut self, bytes: &[u8], _: Place) -> Result<(), EncodeError> {
        self.0.extend_from_slice(bytes);
        Ok(())
    }
}

/// What the group owner does on the host.
impl Member<'_> {
    /// Makes a code for one new device, good for `seconds`, and gives the line of
    /// its QR code with the addresses `addrs` this device listens at. How the
    /// joining goes on says [`Event::Joining`](crate::bus::member::Event). One
    /// that went on before ends.
    pub fn make_code(&mut self, now: u64, seconds: u32, addrs: Vec<SocketAddr>) -> Result<Zeroizing<String>, Error> {
        self.node.check_host()?;
        self.check_room()?;
        self.brought.ends(Stands::Closed(Why::Ended));
        let line = self.node.make_code(now, seconds, addrs)?;
        self.drive(now)?;
        Ok(line)
    }

    /// Takes the code of a new device, good for `seconds`, and looks for the
    /// device, as [`Member::make_code`].
    pub fn take_code(&mut self, now: u64, seconds: u32, code: Came<'_>) -> Result<(), Error> {
        self.node.check_host()?;
        self.check_room()?;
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
        // The bus takes no other change before one that is signed.
        let mut late = self.node.finish_change(now).err();
        if !self.node.has(device) {
            if let Some(e) = late.take_if(|_| self.node.cleans_up()) {
                return Err(e);
            }
            let Some(number) = self.node.request_of(device) else {
                return Err(Error::Rule { code: "join/gone", message: "The device no longer asks to join." });
            };
            self.check_room()?;
            let before = self.note(device)?;
            let done = self.node.owner_does(now, &mut vec![owner], "admit a device", |bus| {
                bus.draft_begin()?;
                let line = bus.draft_add_member(Some(&number), name.as_bytes())?;
                bus.draft_set_permissions(line, 0, line, true)?;
                for other in 0..line {
                    bus.draft_set_permissions(other, line, 1, true)?;
                }
                bus.approve_draft(now)
            });
            let done = self.unfinished(device, done, late, |node| node.has(device));
            if done.as_ref().is_err_and(|e| !matches!(e, Error::Unfinished(_))) {
                self.forget(before);
            }
            done?;
        }
        self.brought.ends(Stands::In { name: name.into(), device });
        self.node.admitted(now);
        self.drive(now)?;
        Ok(())
    }

    /// The outcome `done` of a change that is about `device`, before which
    /// `late` was still not finished; `made` says whether the group has it.
    fn unfinished(
        &mut self,
        device: DeviceId,
        done: Result<(), Error>,
        late: Option<Error>,
        made: impl FnOnce(&Node<'_>) -> bool,
    ) -> Result<(), Error> {
        let approval = RecordName::Bus { kind: RecordKind::ApprovedChange.value(), index: 0 };
        match (done, late) {
            // What failed comes after the change, such as the certificate of
            // the new group state.
            (Err(e), _) if made(&self.node) => {
                self.problem(e);
                Ok(())
            }
            // An earlier change waits, and nobody signed this one unless it is that.
            (Err(Error::Bus { status: Status::WrongState, .. }), Some(e)) if self.signed != Some(device) => Err(e),
            (Err(Error::Bus { status: Status::WrongState, .. }), Some(e)) => Err(Error::Unfinished(Box::new(e))),
            (Err(e @ Error::Record { name, .. }), _) if name != approval => {
                self.signed = Some(device);
                Err(Error::Unfinished(Box::new(e)))
            }
            (done, _) => done,
        }
    }

    /// Removes a device; `owner` signs, in [`Signer::begin`]. Every device
    /// that hears the host then knows of it, and the removed one learns it
    /// from the host.
    ///
    /// After [`Error::Unfinished`] the removal is signed and waits for its
    /// records: this device goes on with it by itself, also after a restart,
    /// and at once when it is asked again. Any other error means that it was
    /// not signed now, for example because an earlier change still waits.
    pub fn remove(&mut self, now: u64, owner: Box<dyn Signer>, device: DeviceId) -> Result<(), Error> {
        self.node.check_host()?;
        if !self.node.has(device) || self.node.standing().me == Some(device) {
            return Err(Error::Rule { code: "devices/unknown", message: "There is no such device in the group." });
        }
        // The bus takes no other change before one that is signed.
        let mut late = self.node.finish_change(now).err();
        if !self.node.has(device) {
            return Ok(());
        }
        if let Some(e) = late.take_if(|_| self.node.cleans_up()) {
            return Err(e);
        }
        let done = self.node.owner_does(now, &mut vec![owner], "remove a device", |bus| {
            bus.draft_begin()?;
            bus.draft_remove_member(&device.0)?;
            bus.approve_draft(now)
        });
        self.unfinished(device, done, late, |node| !node.has(device))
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
        // A device that asks to join hears that it is refused.
        self.brought.ends(Stands::Closed(Why::Ended));
        self.node.close_door(now)?;
        match self.node.take(now, "close the group", closure) {
            Err(e @ Error::Record { .. }) => Err(Error::Unfinished(Box::new(e))),
            done => done,
        }
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use cpb::crypto::Signer as Whose;

    use super::*;
    use crate::bus::node::{DeviceKey, Diagnostics, Role};
    use crate::bus::records::{MemoryRecords, Records as _};
    use crate::bus::transport::Nowhere;

    /// Phones and computers of every version look for this name on a YubiKey.
    #[test]
    fn a_yubikey_names_the_group_by_the_first_half_of_the_mark() {
        let recovery = Recovery { seed: [7; SEED].into(), mark: core::array::from_fn(|i| 0xa0 + i as u8) };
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
            key: DeviceKey::InRecords,
            log: Box::new(|_| {}),
            diagnostics: Diagnostics::Release,
        };
        let made = create(1, parts(&records), Box::new(OwnerKey::random().unwrap()), "Mac").unwrap();
        let kept = records.clone().load().unwrap();
        let (_, copy) = kept.iter().find(|(n, _)| *n == RecordName::GroupCopy).unwrap();
        let length = u64::try_from(copy.len()).unwrap();

        let crypto = suite_crypto(SUITE).unwrap();
        let public = |seed: &[u8]| {
            let mut private = vec![0; crypto.private_lengths().signature(Whose::Owner).private_key];
            let mut public = vec![0; SUITE.lengths().owner_key];
            crypto.signature_key_pair(Whose::Owner, seed, &mut private, &mut public).unwrap();
            public
        };
        let recovery = public(made.recovery.seed.as_slice());
        assert_eq!(mark(&recovery).unwrap(), made.recovery.mark);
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
