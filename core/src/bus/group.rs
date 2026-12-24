// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Making and changing a group: every call here has the form its callers
//! keep. CBB does not do these yet, so each one answers the error
//! `bus/not_built`, whose cause names the function of the bus it will call,
//! and changes nothing. This module is the only place that knows it: a call
//! CBB has learned loses its [`Missing`] and gets its body here
//! (docs/bus.md, "Not built").

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use cpb::status::Status;
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::bus::member::Member;
use crate::bus::node::{Parts, Signer};

/// What CBB cannot do yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    /// A group cannot be made.
    Create,
    /// A new device cannot make a code or begin with one.
    Join,
    /// The host cannot make or take the code of a new device.
    Code,
    /// The group owner cannot admit or remove a device.
    Change,
    /// The group owner cannot give a device another name.
    Rename,
    /// The group cannot be closed for everybody.
    Close,
    /// The group cannot go to another host with the recovery key.
    Move,
}

impl Missing {
    /// All of them.
    pub const ALL: [Missing; 7] = [
        Missing::Create,
        Missing::Join,
        Missing::Code,
        Missing::Change,
        Missing::Rename,
        Missing::Close,
        Missing::Move,
    ];

    /// What was asked for, and the function of the bus it will call; None
    /// where the bus has none.
    fn words(self) -> (&'static str, Option<&'static str>) {
        match self {
            Missing::Create => ("create a group", Some("cpb_core_create_group")),
            Missing::Join => ("join a group", Some("cpb_core_start_bootstrapping")),
            Missing::Code => ("add a device", Some("cpb_core_issue_bootstrapping_code")),
            Missing::Change => ("change the group", Some("cpb_core_approve_draft")),
            Missing::Rename => ("rename a device", None),
            Missing::Close => ("close the group", Some("cpb_core_sign_group_closure")),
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
pub struct Recovery(pub Zeroizing<[u8; 32]>);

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
/// change of the group, which asks the person each time. The answer is the
/// recovery key, for the person to keep.
pub fn create(_parts: &mut Parts, _owner: &mut dyn Signer, _name: &str) -> Result<Recovery, Error> {
    Err(Missing::Create.error())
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

    /// Removes a device; `owner` signs.
    pub fn remove(&mut self, _owner: &mut dyn Signer, _device: DeviceId) -> Result<(), Error> {
        Err(Missing::Change.error())
    }

    /// Gives a device another name; `owner` signs.
    pub fn rename(&mut self, _owner: &mut dyn Signer, _device: DeviceId, _name: &str) -> Result<(), Error> {
        Err(Missing::Rename.error())
    }

    /// Ends the group for every device, with the closure signed when it was
    /// made.
    pub fn close(&mut self, _now: u64) -> Result<(), Error> {
        Err(Missing::Close.error())
    }
}
