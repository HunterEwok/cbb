// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The errors of the server (docs/mailbox.md, "Errors"): a code of the
//! format, and the cause under it, which only debug mode shows.

use std::panic::Location;

use cbb_core::cbor::Encoder;
use cbb_core::error::Error;
pub use cbb_core::mailbox::code::Code;

/// A request that was not done: its code, when to try again, and the cause.
#[derive(Debug)]
pub struct Fail {
    pub code: Code,
    /// After how many seconds to try again.
    pub wait: Option<u32>,
    /// The cause and its chain, for debug mode and, of a bug, for the log.
    pub details: String,
    /// The number under which a bug stands in the log.
    pub report: Option<u32>,
    /// The lowest tier that allows what this mailbox's does not.
    pub tier: Option<u8>,
    /// Where in the source a bug was met, or a disk without room.
    pub place: Option<&'static Location<'static>>,
}

pub type Result<T, E = Fail> = std::result::Result<T, E>;

impl Fail {
    pub fn new(code: Code) -> Fail {
        Fail { code, wait: None, details: String::new(), report: None, tier: None, place: None }
    }

    /// The failure with why it came to it.
    pub fn why(code: Code, details: impl Into<String>) -> Fail {
        Fail { details: details.into(), ..Fail::new(code) }
    }

    /// What only a higher tier allows, and the lowest that does.
    pub fn tier(number: u8) -> Fail {
        Fail { tier: Some(number), ..Fail::new(Code::Tier) }
    }

    pub fn after(mut self, seconds: u32) -> Fail {
        self.wait = Some(seconds);
        self
    }

    /// A failure that nobody expected, with its cause, the place in the
    /// source and a number that finds it in the log.
    #[track_caller]
    pub fn broken(e: Error) -> Fail {
        let n = u32::from_be_bytes(cbb_core::bytes::random_bytes());
        Fail { report: Some(n), place: Some(Location::caller()), ..Fail::why(Code::Broken, e.for_log()) }
    }

    /// An error of the disk: one without room is the server's lack of room,
    /// and everything else a bug.
    #[track_caller]
    pub fn disk(what: &str, e: std::io::Error) -> Fail {
        if e.kind() == std::io::ErrorKind::StorageFull || e.kind() == std::io::ErrorKind::QuotaExceeded {
            let place = Some(Location::caller());
            return Fail { place, ..Fail::why(Code::ServerFull, format!("{what}: {e}")).after(60) };
        }
        Fail::broken(Error::with(what, e))
    }

    /// The line of a bug for the log.
    pub fn log_line(&self) -> Option<String> {
        let (n, place) = (self.report?, self.place?);
        Some(cbb_core::said!(
            "mailbox: report {n}: {} at {}:{}: {}",
            self.code.text(),
            place.file(),
            place.line(),
            self.details
        ))
    }

    /// The line of a disk without room: the refusal looks like that of a
    /// limit, and only the log can say which it was.
    pub fn full_disk_line(&self) -> Option<String> {
        let place = self.place.filter(|_| self.report.is_none())?;
        Some(cbb_core::said!("mailbox: the disk has no room, at {}:{}: {}", place.file(), place.line(), self.details))
    }

    /// The map that an answer carries; the details only with debug.
    pub fn body(&self, debug: bool) -> Vec<u8> {
        let details = debug && !self.details.is_empty();
        let mut e = Encoder::new();
        let more = [details, self.wait.is_some(), self.report.is_some(), self.tier.is_some()];
        e.map(3 + more.iter().filter(|m| **m).count());
        e.uint(0).text(self.code.text());
        e.uint(1).uint(self.code.kind() as u64);
        e.uint(2).text(self.code.message());
        if details {
            e.uint(3).text(&self.details);
        }
        if let Some(w) = self.wait {
            e.uint(4).uint(w.into());
        }
        if let Some(n) = self.report {
            e.uint(5).uint(n.into());
        }
        if let Some(t) = self.tier {
            e.uint(6).uint(t.into());
        }
        e.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cbb_core::cbor::decode;

    #[test]
    fn details_show_in_debug_mode_only() {
        let f = Fail::broken(Error::with("cannot write", std::io::Error::other("the cause"))).after(3);
        for debug in [true, false] {
            let body = f.body(debug);
            let v = decode(&body).unwrap();
            assert_eq!(v.get(0).unwrap().as_text(), Some("server/broken"));
            assert_eq!(v.get(1).unwrap().as_uint(), Some(4));
            assert_eq!(v.get(3).is_some_and(|d| d.as_text().unwrap().contains("the cause")), debug);
            assert_eq!(v.get(4).unwrap().as_uint(), Some(3));
            assert_eq!(v.get(5).unwrap().as_uint(), f.report.map(u64::from));
        }
        let line = f.log_line().unwrap();
        assert!(line.contains(&f.report.unwrap().to_string()) && line.contains("fail.rs:"), "{line}");
        assert!(line.contains("the cause"), "{line}");
        assert!(Fail::new(Code::Away).log_line().is_none());
        assert_eq!(decode(&Fail::tier(3).body(false)).unwrap().get(6).unwrap().as_uint(), Some(3));
    }

    #[test]
    fn a_full_disk_is_no_bug() {
        let full = std::io::Error::from(std::io::ErrorKind::StorageFull);
        let f = Fail::disk("cannot write", full);
        assert_eq!((f.code, f.log_line()), (Code::ServerFull, None));
        let line = f.full_disk_line().unwrap();
        assert!(line.contains("fail.rs:") && line.contains("cannot write: "), "{line}");
        assert!(Fail::new(Code::ServerFull).full_disk_line().is_none());
        let f = Fail::disk("cannot write", std::io::Error::other("x"));
        assert_eq!((f.code, f.full_disk_line()), (Code::Broken, None));
    }
}
