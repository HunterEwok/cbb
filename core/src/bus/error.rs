// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Errors with their cause (docs/api.md, "Errors and logs"): a stable code,
//! a short polite message, and the details that say what happened and where.
//! Nothing here holds a key, the text of a copy or a device's name.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use core::ffi::CStr;
use core::fmt;

use cpb::device::failure::Failure;
use cpb::device::log::LogRecord;
use cpb::device::names::StopReason;
use cpb::status::{ErrorClass, Status};
use cpb_application_protocols::Refusal;

use crate::bus::moving::Refused;
use crate::bus::records::{RecordError, RecordName};

/// What an error lets the caller do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A rule forbids it; trying again does not help.
    Refused,
    /// It may work later.
    Failed,
    /// Something unexpected.
    Bug,
}

/// Why something did not work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The bus refused a call.
    Bus {
        /// What the core asked for.
        doing: &'static str,
        /// The status of the bus.
        status: Status,
        /// The rule, the section of the specification, the code underneath
        /// and the place in the bus's source; empty when it gave none.
        cause: String,
    },
    /// The application protocols of the bus refused a call.
    Protocols {
        /// What the core asked for.
        doing: &'static str,
        /// Why.
        refusal: Refusal,
    },
    /// The device takes no further step in its group.
    Stopped(StopReason),
    /// A record could not be written or read.
    Record {
        /// The record.
        name: RecordName,
        /// The store's own error.
        error: RecordError,
    },
    /// The system gave no random bytes; its own words.
    Random(String),
    /// A record of the core does not read: the rule it breaks.
    Broken(&'static str),
    /// An earlier version of CBB made the group, whose settings this one does
    /// not read.
    Older,
    /// A copy is longer than a message holds.
    TooLong {
        /// Its length in bytes.
        length: usize,
        /// The most it may have.
        limit: usize,
    },
    /// The only way to the other devices is over a server that takes no text of
    /// this length. The copy is on this device, and nowhere else.
    OverLimit {
        /// Its length in bytes.
        length: usize,
        /// The most that server takes.
        limit: usize,
    },
    /// The only way to the device is over a server with a limit, and no images or
    /// files go there.
    NoFiles,
    /// No device that is here has the images or files of a copy.
    Away,
    /// What came is not what the copy lists.
    Damaged,
    /// What came could not be kept.
    Keep(RecordError),
    /// A list of images or files that other devices cannot save.
    Unsaved,
    /// The owner key did not sign a change of the group, which stays undone.
    Unsigned,
    /// The owner key is in a chip that asks the person first, and the change waits
    /// for that ([`Member::to_sign`](crate::bus::member::Member::to_sign)).
    Awaits,
    /// The owner key signed a change of the group, this one or an earlier one,
    /// and this device could not save all of it: for this reason. It goes on
    /// with that change by itself.
    Unfinished(Box<Error>),
    /// This device does not take the group with the recovery key, and nothing
    /// changed.
    NotMoved {
        /// Why.
        why: Refused,
        /// The check that failed; empty when there is no more to say.
        cause: String,
    },
    /// A change of the group's settings that a rule forbids.
    Rule {
        /// Its code.
        code: &'static str,
        /// What the person hears.
        message: &'static str,
    },
}

/// In a group of CBB every device may send to every other one. The bus has no
/// such permission between a new group state and the line of the other device in
/// it, and on a new device until the host lets it in.
fn passes(refusal: Refusal) -> bool {
    refusal.may_pass() || matches!(refusal, Refusal::NotPermitted | Refusal::ResponseNotPermitted)
}

/// The code of a write that found no room on the disk.
pub const FULL: &str = "records/full";
/// What the person hears then.
pub const FULL_SAYS: &str =
    "This device's storage is full. Free up some space, then try again. If that does not help, restart this device.";
/// What the person hears of records that are there and do not read.
pub const DAMAGED_SAYS: &str = "The saved group of this device is damaged. Leave the group here, then join again.";

impl Error {
    /// The error of a call that made no core yet.
    pub(crate) fn failure(doing: &'static str, f: &Failure) -> Error {
        Error::Bus {
            doing,
            status: f.status,
            cause: format!(
                "check {}, {}, code {}, at {}",
                f.rule.name(),
                f.section.to_string_lossy(),
                f.underlying_code,
                place(f.source_location)
            ),
        }
    }

    /// The error of a call on a core, with what the core says of it.
    pub(crate) fn bus(doing: &'static str, status: Status, last: Option<&LogRecord>) -> Error {
        let cause = last.filter(|l| l.status == status).map(cause).unwrap_or_default();
        Error::Bus { doing, status, cause }
    }

    /// A stable `area/rule` code.
    pub fn code(&self) -> String {
        match self {
            Error::Bus { status, .. } => {
                let name = status.name();
                format!("bus/{}", name.strip_prefix("CPB_STATUS_").unwrap_or(name).to_ascii_lowercase())
            }
            Error::Protocols { .. } => "bus/protocols".into(),
            Error::Stopped(reason) => {
                let name = reason.name();
                format!("bus/stopped_{}", name.strip_prefix("CPB_STOP_").unwrap_or(name).to_ascii_lowercase())
            }
            Error::Record { error, .. } | Error::Keep(error) if error.full() => FULL.into(),
            Error::Record { .. } => "bus/record".into(),
            Error::Random(_) => "bus/random".into(),
            Error::Broken(_) => "bus/broken_record".into(),
            Error::Older => "records/older".into(),
            Error::TooLong { .. } => "clip/too_long".into(),
            Error::OverLimit { .. } => "clip/over_limit".into(),
            Error::NoFiles => "clip/no_files".into(),
            Error::Away => "clip/away".into(),
            Error::Damaged => "clip/damaged".into(),
            Error::Keep(_) => "clip/keep".into(),
            Error::Unsaved => "clip/names".into(),
            Error::Unsigned => "group/unsigned".into(),
            Error::Awaits => "group/awaits".into(),
            Error::Unfinished(_) => "group/unfinished".into(),
            Error::NotMoved { why, .. } => why.code().into(),
            Error::Rule { code, .. } => (*code).into(),
        }
    }

    /// What the caller can do about it.
    pub fn kind(&self) -> Kind {
        match self {
            Error::Bus { status: Status::NotBuilt, .. } => Kind::Refused,
            Error::Bus { status, .. } => match status.class() {
                ErrorClass::None | ErrorClass::Expected | ErrorClass::RetryLater => Kind::Failed,
                ErrorClass::NeedsPerson => Kind::Refused,
                ErrorClass::Unrecoverable => Kind::Bug,
            },
            Error::Protocols { refusal, .. } => {
                if passes(*refusal) {
                    Kind::Failed
                } else {
                    Kind::Bug
                }
            }
            Error::Stopped(_)
            | Error::Older
            | Error::TooLong { .. }
            | Error::OverLimit { .. }
            | Error::NoFiles
            | Error::Unsaved
            | Error::Unsigned
            | Error::Awaits
            | Error::NotMoved { .. }
            | Error::Rule { .. } => Kind::Refused,
            Error::Record { .. }
            | Error::Random(_)
            | Error::Away
            | Error::Damaged
            | Error::Keep(_)
            | Error::Unfinished(_) => Kind::Failed,
            Error::Broken(_) => Kind::Bug,
        }
    }

    /// Whether the bus did not take a request only for this moment: there is no
    /// session, no room, or this device just took a group state.
    pub fn may_pass(&self) -> bool {
        matches!(self, Error::Protocols { refusal, .. } if passes(*refusal))
    }

    /// The short message for a person.
    pub fn message(&self) -> String {
        match self {
            Error::Bus { status: Status::NotBuilt, .. } => "CBB cannot do this yet.".into(),
            Error::Bus { status, .. } => status.text().to_string_lossy().into_owned(),
            Error::Protocols { .. } => "This device could not ask the other one.".into(),
            Error::Stopped(_) => "This device no longer takes part in its group.".into(),
            Error::Record { error, .. } | Error::Keep(error) if error.full() => FULL_SAYS.into(),
            Error::Record { .. } => "This device could not save its state.".into(),
            Error::Random(_) => "This device has no random numbers now.".into(),
            Error::Broken(_) => DAMAGED_SAYS.into(),
            Error::Older => "An earlier version of CBB made this group. Leave it here, then make a new one.".into(),
            Error::TooLong { .. } => "This text is too long to send.".into(),
            Error::OverLimit { length, limit } => crate::en!(
                "Not sent: the text is {} KB, and the free server passes up to {} KB. More goes through your own server.",
                length.div_ceil(1024),
                limit.div_ceil(1024)
            ),
            Error::NoFiles => crate::en!(
                "Not sent: images and files do not go through the free server. They go inside one network or through your own server."
            )
            .into(),
            Error::Away => "The device that has these files is not here now.".into(),
            Error::Damaged => "The files did not come whole.".into(),
            Error::Keep(_) => "This device could not save the files.".into(),
            Error::Unsaved => "Files with these names cannot be sent.".into(),
            Error::Unsigned => "The change of the group was not confirmed.".into(),
            Error::Awaits => "The change of the group waits for your confirmation.".into(),
            Error::Unfinished(_) => "The change is not saved yet. CBB will finish it by itself.".into(),
            Error::NotMoved { why, .. } => why.message().into(),
            Error::Rule { message, .. } => (*message).into(),
        }
    }

    /// The cause, for debug mode and the log.
    pub fn details(&self) -> String {
        match self {
            Error::Bus { doing, status, cause } if cause.is_empty() => {
                format!("{doing}: {} ({})", status.name(), status.value())
            }
            Error::Bus { doing, status, cause } => format!("{doing}: {} ({}), {cause}", status.name(), status.value()),
            Error::Protocols { doing, refusal } => format!("{doing}: {refusal:?}"),
            Error::Stopped(reason) => format!("the bus stopped: {} ({})", reason.name(), reason.value()),
            Error::Record { name, error } => format!("{name}: {error}"),
            Error::Random(e) => e.clone(),
            Error::Broken(rule) => format!("breaks {rule}"),
            Error::Older => "the settings of the group are of an earlier version of the record".into(),
            Error::TooLong { length, limit } | Error::OverLimit { length, limit } => {
                format!("{length} bytes, at most {limit}")
            }
            Error::NoFiles => "the only way to the device is a server with a limit".into(),
            Error::Away => "no device near has the content of the copy".into(),
            Error::Damaged => "the SHA-256 of what came is another one".into(),
            Error::Keep(e) => format!("the content: {e}"),
            Error::Unsaved => "the list breaks the rules of a manifest (docs/bus.md, \"Images and files\")".into(),
            Error::Unsigned => "the owner key gave no signature that holds".into(),
            Error::Awaits => "the owner key signs once the person confirmed it".into(),
            Error::Unfinished(e) => format!("the change waits for its record; {}: {}", e.code(), e.details()),
            Error::NotMoved { cause, .. } => format!("move the group: {cause}"),
            Error::Rule { .. } => "a rule of the group's settings (docs/bus-group.md)".into(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {} ({})", self.code(), self.message(), self.details())
    }
}

impl core::error::Error for Error {}

/// The fields of a log record of the bus that say why.
pub(crate) fn cause(l: &LogRecord) -> String {
    let mut s = format!("check {}, {}", l.rule.name(), l.section.to_string_lossy());
    let mut put = |name: &str, n: u32| {
        if n != 0 {
            s.push_str(&format!(", {name} {n}"));
        }
    };
    put("message kind", l.message_kind);
    put("packet kind", l.packet_kind);
    put("transfer", l.transfer_number);
    put("packet", l.packet_number);
    if let Some(d) = crate::bus::DeviceId::from_reference(l.device.as_bytes()) {
        s.push_str(&format!(", device {d:?}"));
    }
    if l.underlying_code != 0 {
        s.push_str(&format!(", code {}", l.underlying_code));
    }
    s.push_str(", at ");
    s.push_str(place(l.source_location));
    s
}

/// A place in the bus's source without the folders of the computer that
/// built it.
fn place(location: &CStr) -> &str {
    let at = location.to_str().unwrap_or("");
    at.find("ciphered-private-bus").and_then(|i| at.get(i..)).unwrap_or(at)
}

#[cfg(test)]
mod tests {
    use cpb::device::config::{Config, Limits};
    use cpb::device::names::KeyLocation;

    use super::*;

    #[test]
    fn every_error_has_a_code_words_for_a_person_and_its_cause() {
        let stopped = StopReason::Removed;
        let full = RecordError { code: 28, doing: "write" };
        let failed = RecordError { code: 5, doing: "write" };
        let record = |error| Error::Record { name: RecordName::Copies, error };
        let cases = [
            (
                Error::bus("send a message", Status::UnknownTransfer, None),
                "bus/unknown_transfer",
                None,
                "send a message: ",
            ),
            (
                Error::Stopped(stopped),
                "bus/stopped_removed",
                Some(Kind::Refused),
                "the bus stopped: CPB_STOP_REMOVED (",
            ),
            (record(failed), "bus/record", Some(Kind::Failed), "record of the copies: write, code 5"),
            (record(full), "records/full", Some(Kind::Failed), "record of the copies: write, code 28"),
            (Error::Random("no entropy".into()), "bus/random", Some(Kind::Failed), "no entropy"),
            (Error::Broken("copies/seen"), "bus/broken_record", Some(Kind::Bug), "breaks copies/seen"),
            (Error::TooLong { length: 9, limit: 8 }, "clip/too_long", Some(Kind::Refused), "9 bytes, at most 8"),
            (Error::Away, "clip/away", Some(Kind::Failed), "no device near"),
            (Error::Damaged, "clip/damaged", Some(Kind::Failed), "the SHA-256"),
            (Error::Keep(failed), "clip/keep", Some(Kind::Failed), "the content: write, code 5"),
            (Error::Keep(full), "records/full", Some(Kind::Failed), "the content: write, code 28"),
            (Error::Unsaved, "clip/names", Some(Kind::Refused), "the list"),
            (Error::Unsigned, "group/unsigned", Some(Kind::Refused), "the owner key"),
            (Error::Awaits, "group/awaits", Some(Kind::Refused), "the owner key"),
            (
                Error::Unfinished(Box::new(Error::Away)),
                "group/unfinished",
                Some(Kind::Failed),
                "the change waits for its record; clip/away: ",
            ),
            (Error::Rule { code: "a/b", message: "No." }, "a/b", Some(Kind::Refused), "a rule"),
        ];
        for (e, code, kind, details) in cases {
            assert_eq!(e.code(), code);
            assert!(kind.is_none_or(|k| k == e.kind()), "{code}: {:?}", e.kind());
            assert!(e.details().starts_with(details), "{code}: {}", e.details());
            assert!(e.message().ends_with('.') && !e.message().contains("CPB_"), "{code}: {}", e.message());
            assert_eq!(e.to_string(), format!("{code}: {} ({})", e.message(), e.details()));
        }
    }

    /// What a person can put right says how.
    #[test]
    fn a_full_disk_and_damaged_records_say_what_to_do() {
        let error = RecordError { code: 28, doing: "write" };
        for e in [Error::Record { name: RecordName::Switch, error }, Error::Keep(error)] {
            assert!(e.message().contains("Free up some space"), "{e}");
        }
        assert!(Error::Broken("copies/seen").message().contains("Leave the group here"));
    }

    #[test]
    fn what_can_be_done_follows_the_class_of_the_status() {
        let mut seen = alloc::vec::Vec::new();
        for value in 0..256 {
            let Some(status) = Status::from_value(value) else { continue };
            let kind = Error::bus("ask", status, None).kind();
            if !seen.contains(&kind) {
                seen.push(kind);
            }
        }
        assert_eq!(seen.len(), 3, "{seen:?}");
    }

    #[test]
    fn a_core_that_cannot_be_made_says_why() {
        let f = Config::new(&[], Limits::default(), KeyLocation::InLibrary, 0).unwrap_err();
        let e = Error::failure("configure the bus", &f);
        assert_eq!(e.code(), "bus/invalid_argument");
        assert!(e.details().starts_with("configure the bus: CPB_STATUS_INVALID_ARGUMENT ("), "{}", e.details());
        assert!(e.details().contains(", at ciphered-private-bus-"), "{}", e.details());
    }

    #[test]
    fn a_place_says_nothing_of_the_computer_that_built_it() {
        let at = c"/home/somebody/.cargo/registry/src/x/ciphered-private-bus-1.0.0/src/device/core.rs:7";
        assert_eq!(place(at), "ciphered-private-bus-1.0.0/src/device/core.rs:7");
        assert_eq!(place(c"elsewhere.rs:1"), "elsewhere.rs:1");
    }
}
