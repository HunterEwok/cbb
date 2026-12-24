// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Making and changing a group. CBB makes one; every other call here has the
//! form its callers keep and answers the error `bus/not_built`, whose cause
//! names the function of the bus it will call, and changes nothing. This
//! module is the only place that knows it: a call CBB has learned loses its
//! [`Missing`] and gets its body here (docs/bus-owner.md, "Not built").

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use cpb::codec::{Element as _, EncodeError, NextOwnerKey, Place, RefHashInput, RefHashValue, Sink, label};
use cpb::crypto::schedule::ref_hash;
use cpb::crypto::suite_crypto;
use cpb::device::names::RecordKind;
use cpb::status::Status;
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::bus::member::Member;
use crate::bus::memory::{Room, SUITE};
use crate::bus::node::{Node, Parts, Role, Signer};
use crate::bus::owner::{OwnerKey, SEED};
use crate::bus::records::RecordName;
use crate::bytes::hex;
use crate::sheet::yubikey::TAG_LEN;

/// What CBB cannot do yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    /// A new device cannot make a code or begin with one.
    Join,
    /// The host cannot make or take the code of a new device.
    Code,
    /// The group owner cannot admit a device.
    Change,
    /// The group owner cannot give a device another name.
    Rename,
    /// The group cannot go to another host with the recovery key.
    Move,
}

impl Missing {
    /// All of them.
    pub const ALL: [Missing; 5] = [Missing::Join, Missing::Code, Missing::Change, Missing::Rename, Missing::Move];

    /// What was asked for, and the function of the bus it will call; None
    /// where the bus has none.
    fn words(self) -> (&'static str, Option<&'static str>) {
        match self {
            Missing::Join => ("join a group", Some("cpb_core_start_bootstrapping")),
            Missing::Code => ("add a device", Some("cpb_core_issue_bootstrapping_code")),
            Missing::Change => ("admit a device", Some("cpb_core_approve_draft")),
            Missing::Rename => ("rename a device", None),
            Missing::Move => ("move the group to this device", Some("cpb_core_take_group_copy")),
        }
    }

    /// The error a caller gets.
    pub fn error(self) -> Error {
        let (doing, function) = self.words();
        let cause = match function {
            Some(f) => format!("CBB does not call {f} yet"),
            None => "the bus has no function for it".into(),
        };
        Error::Bus { doing, status: Status::NotBuilt, cause }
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
    /// How a YubiKey names the group whose recovery key it holds: the first
    /// half of [`Recovery::mark`] in hex. Phones and computers find each
    /// other's key by it.
    pub fn tag(&self) -> String {
        hex(&self.mark[..TAG_LEN / 2])
    }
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
    /// It shows a code of its own, which the group's side scans.
    ShowCode,
    /// It shows digits, which a person types on the group's side.
    ShowDigits,
    /// It scanned the code the host made.
    Code(&'a [u8]),
}

/// What a new device shows, while it waits to be admitted.
pub enum Shown {
    /// The bytes of its code.
    Code(Zeroizing<Vec<u8>>),
    /// Its digits.
    Digits(Zeroizing<String>),
    /// Nothing: it began with the host's code.
    Nothing,
}

/// The code of a new device, as it came to the group's side.
pub enum Came<'a> {
    /// The bytes a person scanned.
    Code(&'a [u8]),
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
    let recovery = OwnerKey::random()?;
    let seed = recovery.seed().ok_or(Error::Broken("group/recovery"))?;
    let (this, next) = (owner.public_key().to_vec(), recovery.public_key().to_vec());
    let mark = mark(&next)?;
    let again = OwnerKey::of(recovery.private(), &next).ok_or(Error::Broken("group/recovery"))?;

    let mut memory = parts.memory(Room::of(&[]))?;
    let mut node = Node::fresh(&mut memory, parts)?;
    node.owner_does(now, vec![Box::new(recovery)], "create the group", |bus| {
        bus.create_group(SUITE.value().into(), &this, &next)
    })?;
    node.owner_does(now, vec![owner], "approve the new group", |bus| {
        bus.draft_begin()?;
        bus.draft_add_member(None, name.as_bytes())?;
        bus.draft_set_session_lifetime(SESSION)?;
        bus.draft_set_group_name(NAME)?;
        bus.approve_draft(now)
    })?;
    node.owner_does(now, vec![Box::new(again)], "sign the closure", |bus| bus.sign_group_closure(&next))?;
    let closure = node.made().ok_or(Error::Broken("group/closure"))?;
    if node.hosted().is_none() {
        return Err(Error::Broken("group/state"));
    }
    Ok(Made { recovery: Recovery { seed, mark }, closure })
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

/// Begins to join a group as the new device `name`.
pub fn join(_parts: &mut Parts, _now: u64, _name: &str, _by: Meet<'_>) -> Result<Shown, Error> {
    Err(Missing::Join.error())
}

/// Moves the group of `copy`, the copy of the group its host gave out, to
/// this device: it becomes the host under the new key `owner`, and the
/// devices of `without` leave. The answer is the new recovery key.
pub fn move_here(
    _parts: &mut Parts,
    _owner: &mut dyn Signer,
    _copy: &[u8],
    _recovery: &Recovery,
    _without: &[DeviceId],
) -> Result<Recovery, Error> {
    Err(Missing::Move.error())
}

const NOT_ROOT: Error = Error::Rule { code: "rights/not_root", message: "Only the main device can do this." };
const CLOSED: Error = Error::Rule { code: "group/closed", message: "The group is closed." };

/// What the group owner does on the host.
impl Member<'_> {
    /// Makes a code for one new device, good for `seconds`.
    pub fn make_code(&mut self, _now: u64, _seconds: u32) -> Result<Zeroizing<Vec<u8>>, Error> {
        Err(Missing::Code.error())
    }

    /// Takes the code of a new device, good for `seconds`.
    pub fn take_code(&mut self, _now: u64, _seconds: u32, _code: Came<'_>) -> Result<(), Error> {
        Err(Missing::Code.error())
    }

    /// Admits the device that asks, under `name`; `owner` signs.
    pub fn admit(&mut self, _owner: &mut dyn Signer, _device: DeviceId, _name: &str) -> Result<(), Error> {
        Err(Missing::Change.error())
    }

    /// Removes a device; `owner` signs, in [`Signer::begin`]. Every device
    /// that hears the host then knows of it, and the removed one learns it
    /// from the host.
    ///
    /// After [`Error::Unfinished`] a change that is signed waits for its
    /// records, this removal or an earlier change: this device goes on with it
    /// by itself, also after a restart, and at once when it is asked again.
    /// Any other error leaves the group as it was.
    pub fn remove(&mut self, now: u64, owner: Box<dyn Signer>, device: DeviceId) -> Result<(), Error> {
        let standing = self.node.standing();
        match standing.role {
            Role::Host => {}
            Role::HostAfterClosure => return Err(CLOSED),
            _ => return Err(NOT_ROOT),
        }
        if !self.node.has(device) || standing.me == Some(device) {
            return Err(Error::Rule { code: "devices/unknown", message: "There is no such device in the group." });
        }
        // The bus takes no other change before one that is signed.
        let late = self.node.finish_change(now).err();
        if !self.node.has(device) {
            return Ok(());
        }
        let done = self.node.owner_does(now, vec![owner], "remove a device", |bus| {
            bus.draft_begin()?;
            bus.draft_remove_member(&device.0)?;
            bus.approve_draft(now)
        });
        let approval = RecordName::Bus { kind: RecordKind::ApprovedChange.value(), index: 0 };
        match (done, late) {
            // What failed comes after the removal, such as the certificate of
            // the new group state.
            (Err(e), _) if !self.node.has(device) => {
                self.problem(e);
                Ok(())
            }
            (Err(Error::Bus { status: Status::WrongState, .. }), Some(e)) => Err(Error::Unfinished(Box::new(e))),
            (Err(e @ Error::Record { name, .. }), _) if name != approval => Err(Error::Unfinished(Box::new(e))),
            (done, _) => done,
        }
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
        match self.node.standing().role {
            Role::HostAfterClosure => return Ok(()),
            Role::Host => {}
            _ => return Err(NOT_ROOT),
        }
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
    use crate::bus::node::{DeviceKey, Diagnostics};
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
            let mut other = Node::fresh(&mut memory, parts).unwrap();
            let mut tried = None;
            other
                .owner_does(1, Vec::new(), "take the copy", |bus| {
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
