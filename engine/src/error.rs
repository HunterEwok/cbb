// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The API's errors (docs/api.md, "Errors"): a stable `area/rule` code, a
//! kind, a short English message the app replaces with its translation, and
//! the details under it in debug mode.

use std::io::ErrorKind;

use cbb_api::v1::{self as api, error::Kind};
#[cfg(feature = "cpb")]
use cbb_core::bus::error::{FULL, FULL_SAYS};
use cbb_core::mailbox::address::Address;

/// Adds details to an error.
pub trait Details {
    fn details(self, details: impl Into<String>) -> api::Error;
}

impl Details for api::Error {
    fn details(mut self, details: impl Into<String>) -> api::Error {
        self.details = details.into();
        self
    }
}

fn new(code: &str, kind: Kind, message: &str) -> api::Error {
    api::Error { code: code.into(), kind: kind as i32, message: message.into(), details: String::new() }
}

/// A rule forbids it; trying again does not help.
pub fn refused(code: &str, message: &str) -> api::Error {
    new(code, Kind::Refused, message)
}

/// The network, a card or a timeout: it may work when tried again.
pub fn failed(code: &str, message: &str) -> api::Error {
    new(code, Kind::Failed, message)
}

/// The disk has no room for what this device keeps.
#[cfg(feature = "cpb")]
pub fn full(details: impl Into<String>) -> api::Error {
    failed(FULL, FULL_SAYS).details(details)
}

/// Whether an error of a file is that the disk has no room ([`full`]).
pub fn no_room(e: &std::io::Error) -> bool {
    matches!(e.kind(), ErrorKind::StorageFull | ErrorKind::QuotaExceeded)
}

/// This engine cannot do it on this device; `what` names it in the details.
pub fn unavailable(what: &str) -> api::Error {
    new("engine/unavailable", Kind::Unavailable, "This device cannot do this.").details(what)
}

/// CBB has not written `what` on the bus yet (docs/bus.md, "Not built").
#[cfg(feature = "cpb")]
pub fn not_written(what: &str) -> api::Error {
    new("engine/not_written", Kind::Refused, "CBB cannot do this yet.")
        .details(format!("not written on the bus yet: {what}"))
}

/// Something unexpected: shown with its details and offered for a bug report.
pub fn bug(code: &str, details: impl Into<String>) -> api::Error {
    new(code, Kind::Bug, "Something unexpected happened in cbb.").details(details)
}

/// The text of a caught panic.
pub fn panic_text(panic: &Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = panic.downcast_ref::<&str>() {
        format!("panic: {s}")
    } else if let Some(s) = panic.downcast_ref::<String>() {
        format!("panic: {s}")
    } else {
        "panic".into()
    }
}

/// The main device alone may do it.
pub fn not_root() -> api::Error {
    refused("rights/not_root", "Only the main device can do this.")
}

/// The main device or an admin may do it.
pub fn not_admin() -> api::Error {
    refused("rights/not_admin", "Only the main device or an admin can do this.")
}

/// The code of [`closed`].
pub const CLOSED: &str = "engine/closed";

/// The engine is closed, and with it the group.
pub fn closed() -> api::Error {
    refused(CLOSED, "The engine stopped.")
}

/// The device is in no group.
pub fn no_group() -> api::Error {
    refused("group/none", "This device is in no group.")
}

/// A command the target device refused for the word `word` of the
/// message catalogue (`cbb_core::refusal`): the code `command/<word>`,
/// the catalogue's English, and the target's own reason as the details.
/// A word the catalogue does not know is `command/refused`.
///
/// A refusal without a word of the catalogue says its reason in the message
/// itself: nobody else has one for the person.
pub fn command_refused(word: &str, reason: &str) -> api::Error {
    match cbb_core::refusal::advice(word) {
        Some(text) => refused(&format!("command/{word}"), text).details(reason.to_string()),
        None if reason.is_empty() => refused("command/refused", "The device did not do it and gave no reason."),
        None => refused("command/refused", &format!("The device did not do it: {reason}")).details(reason.to_string()),
    }
}

/// A command that did not reach the target device, or that it did not take
/// in time: another try may help.
pub fn command_not_done(why: &str) -> api::Error {
    failed("commands/not_done", "The device is not connected.").details(why.to_string())
}

/// The main device's leave without `close` while the group has other
/// devices, which the details name, one per line (docs/api.md,
/// "group.leave").
pub fn root_leaves(others: &[String]) -> api::Error {
    refused("group/root_leaves", "The main device cannot leave while other devices are in the group.")
        .details(others.join("\n"))
}

/// Reads the link to a server that a person gave. The error says which part of
/// the link is wrong and shows nothing of it: the link has the secret path.
pub fn server_link(link: &str) -> Result<Address, api::Error> {
    Address::from_link(link).map_err(|e| {
        let message = match e.0 {
            "server_link/start" => cbb_core::en!("This is no link to a server. One begins with cbb://server?"),
            "server_link/addr" => cbb_core::en!("The link has no address of a server, or a wrong one."),
            "server_link/path" => cbb_core::en!("The path in the link is wrong. Copy the whole link once more."),
            "server_link/fp" => cbb_core::en!("The fingerprint in the link is wrong. Copy the whole link once more."),
            "server_link/twice" => cbb_core::en!("The link says the same thing twice."),
            _ => cbb_core::en!("The link is too long."),
        };
        refused(e.0, message)
    })
}

/// A change of a group that is closed.
pub fn group_closed() -> api::Error {
    refused("group/closed", "The group is closed.")
}
