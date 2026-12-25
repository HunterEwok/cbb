// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What comes back from the server (docs/mailbox.md), and why something did
//! not: the server's own errors, and those of the device's side beside them.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use super::code::{Code, Kind};
use super::tiers::Tier;
use crate::cbor::{Value, decode};
use crate::http;

/// The largest body of an answer: the tiers, an error.
pub const SMALL: usize = 64 << 10;
/// The most of a server's words that a log or a screen shows.
const WORDS: usize = 1000;

/// Why a request was not done. The server says it, or the device's side of
/// the connection.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Failure {
    /// A code of the format ([`Code`]), one of a later server, or one of the
    /// device's side.
    pub code: String,
    pub kind: Kind,
    /// A short English sentence.
    pub message: String,
    /// The cause: for debug mode and the log.
    pub details: String,
    /// After how many seconds to try again.
    pub wait: Option<u32>,
    /// The lowest tier that allows it.
    pub tier: Option<u8>,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)?;
        if !self.details.is_empty() {
            write!(f, " ({})", self.details)?;
        }
        Ok(())
    }
}

impl core::error::Error for Failure {}

/// A server's words as one line of bounded length.
fn line(s: &str) -> String {
    s.chars().take(WORDS).map(|c| if c.is_control() { ' ' } else { c }).collect()
}

impl Failure {
    fn own(code: &str, kind: Kind, message: &str, details: &str) -> Failure {
        let (code, message, details) = (code.into(), message.into(), details.into());
        Failure { code, kind, message, details, wait: None, tier: None }
    }

    /// No connection to the server came about.
    pub fn unreachable(details: &str) -> Failure {
        Failure::own("server/unreachable", Kind::Failed, "The server cannot be reached.", details)
    }

    /// The server's key or certificate is not the one that it must have.
    pub fn another(details: &str) -> Failure {
        Failure::own("server/another", Kind::Refused, "This is not the right server.", details)
    }

    /// The connection broke off before the answer was there.
    pub fn cut(details: &str) -> Failure {
        Failure::own("server/cut", Kind::Failed, "The connection to the server broke off.", details)
    }

    /// The answer does not read.
    pub fn unread(details: &str) -> Failure {
        Failure::own("server/unread", Kind::Failed, "The server answered something that cbb does not know.", details)
    }

    /// The thing has more units than the receiver's server takes, so nothing was
    /// sent.
    pub fn too_long(units: u64, most: u64) -> Failure {
        let details = format!("{units} units, and the server takes {most}");
        let m = "This is too long for the server of the device.";
        Failure::own("unit/too_long", Kind::Refused, m, &details)
    }

    /// The device's side was told to stop.
    pub fn stopped() -> Failure {
        Failure::own("server/stopped", Kind::Failed, "cbb ended the connection to the server.", "")
    }

    /// The error that an answer with this status carries. One without the
    /// format's map comes from something in between, such as a web server.
    pub fn of(status: u16, retry_after: Option<u32>, body: &[u8]) -> Failure {
        let between = || {
            let m = "Something between cbb and the server refused the request.";
            Failure {
                wait: retry_after,
                ..Failure::own("server/between", Kind::Failed, m, &format!("status {status}"))
            }
        };
        let Ok(v) = decode(body) else { return between() };
        let text = |k| v.get(k).and_then(Value::as_text).map(line);
        let small = |k| v.get(k).and_then(Value::as_uint);
        let form = |c: &String| c.len() <= 64 && c.bytes().all(|b| b.is_ascii_lowercase() || b"/_".contains(&b));
        let (Some(code), Some(kind)) = (text(0).filter(form), small(1).and_then(Kind::of)) else { return between() };
        let mut details = text(3).unwrap_or_default();
        if let Some(n) = small(5) {
            details = format!("report {n} in the server's log; {details}");
        }
        Failure {
            code,
            kind,
            message: text(2).unwrap_or_default(),
            details,
            wait: small(4).and_then(|n| n.try_into().ok()).or(retry_after),
            tier: small(6).and_then(|n| n.try_into().ok()),
        }
    }

    /// Whether this is the failure of a code of the format.
    pub fn is(&self, code: Code) -> bool {
        self.code == code.text()
    }
}

/// The first part of an answer.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Head {
    pub http: http::Head,
    /// After how many seconds to try again.
    retry_after: Option<u32>,
}

impl Head {
    /// Reads the head at the start of what came; None while it has not all
    /// come.
    pub fn read(b: &[u8]) -> Result<Option<Head>, Failure> {
        let Some(http) = http::parse_head(b).map_err(|e| Failure::unread(&e.for_log()))? else { return Ok(None) };
        let head = b.get(..http.len).unwrap_or_default();
        Ok(Some(Head::of(http, |name| http::header(head, name))))
    }

    /// The head from a system that speaks HTTP itself: the value of a header
    /// by its name.
    pub fn of<'a>(http: http::Head, header: impl Fn(&str) -> Option<&'a str>) -> Head {
        let retry = header("retry-after").filter(|v| v.bytes().all(|b| b.is_ascii_digit()));
        Head { http, retry_after: retry.and_then(|v| v.parse().ok()) }
    }

    /// Whether the request was done; an error's body reads with
    /// [`Head::failure`].
    pub fn done(&self) -> bool {
        (200..300).contains(&self.http.status)
    }

    /// The error that the body of an answer carries.
    pub fn failure(&self, body: &[u8]) -> Failure {
        Failure::of(self.http.status, self.retry_after, body)
    }
}

/// What a server takes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct About {
    /// Whether opening a mailbox needs an entry.
    pub entry: bool,
    /// Its tiers, the lowest first.
    pub tiers: Vec<Tier>,
}

/// The value of a body, read by `f`, which gives None for one that lacks
/// something.
fn body<T>(b: &[u8], what: &str, f: impl FnOnce(&Value<'_>) -> Option<T>) -> Result<T, Failure> {
    let v = decode(b).map_err(|r| Failure::unread(&format!("{what}: {}", r.name())))?;
    f(&v).ok_or_else(|| Failure::unread(what))
}

/// The answer to [`super::ask::Ask::about`].
pub fn about(b: &[u8]) -> Result<About, Failure> {
    body(b, "what the server takes", |v| {
        let tiers = v.get(1)?.as_array()?.iter().map(Tier::decode).collect::<Option<_>>()?;
        Some(About { entry: v.get(0).and_then(Value::as_uint) == Some(1), tiers })
    })
}

/// The answer to an opening.
pub fn opened(b: &[u8]) -> Result<Tier, Failure> {
    body(b, "a tier", Tier::decode)
}

/// The answer to a *put*: whether the owner is connected now, so that it
/// needs no push.
pub fn put(b: &[u8]) -> Result<bool, Failure> {
    body(b, "what a put did", |v| match v {
        Value::Map(_) => Some(v.get(0).and_then(Value::as_uint) == Some(1)),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cbor::Encoder;

    fn map(n: usize, f: impl FnOnce(&mut Encoder)) -> Vec<u8> {
        let mut e = Encoder::new();
        e.map(n);
        f(&mut e);
        e.finish()
    }

    #[test]
    fn an_error_says_what_the_server_said() {
        let b = map(7, |e| {
            e.uint(0).text("server/broken").uint(1).uint(4).uint(2).text("It broke.").uint(3).text("a\r\nb");
            e.uint(4).uint(9).uint(5).uint(77).uint(6).uint(2);
        });
        let f = Failure::of(500, None, &b);
        assert!(f.is(Code::Broken) && f.kind == Kind::Bug && !f.is(Code::Away));
        assert_eq!((f.wait, f.tier), (Some(9), Some(2)));
        assert_eq!(f.to_string(), "server/broken: It broke. (report 77 in the server's log; a  b)");
        assert_eq!(Failure::stopped().to_string(), "server/stopped: cbb ended the connection to the server.");
        // A code of a later server stays as it is.
        let b = map(2, |e| {
            e.uint(0).text("mailbox/new").uint(1).uint(1);
        });
        assert_eq!(
            (Failure::of(400, Some(3), &b).code.as_str(), Failure::of(400, Some(3), &b).wait),
            ("mailbox/new", Some(3))
        );
    }

    #[test]
    fn an_error_without_the_map_comes_from_between() {
        let odd = map(2, |e| {
            e.uint(0).text("Bad Code").uint(1).uint(1);
        });
        let kind = map(2, |e| {
            e.uint(0).text("a/b").uint(1).uint(9);
        });
        for b in [&b"<html>"[..], b"", &odd, &kind] {
            let f = Failure::of(502, Some(5), b);
            assert_eq!((f.code.as_str(), f.kind, f.wait), ("server/between", Kind::Failed, Some(5)));
            assert_eq!(f.details, "status 502");
        }
    }

    #[test]
    fn a_head_says_whether_it_was_done() {
        let h = Head::read(b"HTTP/1.1 200 OK\r\nRetry-After: 4\r\nContent-Length: 1\r\n\r\nx").unwrap().unwrap();
        assert_eq!((h.done(), h.failure(b"").wait), (true, Some(4)));
        let h = Head::read(b"HTTP/1.1 404 No\r\nRetry-After: -1\r\n\r\n").unwrap().unwrap();
        assert_eq!((h.done(), h.failure(b"").wait), (false, None));
        assert_eq!(Head::read(b"HTTP/1.1 200 OK\r\n").unwrap(), None);
        assert_eq!(Head::read(b"what\r\n\r\n").unwrap_err().code, "server/unread");
    }

    #[test]
    fn answers_read_and_what_lacks_something_does_not() {
        let b = map(2, |e| {
            e.uint(0).uint(1).uint(1).array(1);
            Tier::HUB.encode(e);
        });
        assert_eq!(about(&b).unwrap(), About { entry: true, tiers: [Tier::HUB].into() });
        let mut e = Encoder::new();
        Tier::NO_PASS.encode(&mut e);
        assert_eq!(opened(&e.finish()).unwrap(), Tier::NO_PASS);
        let number = |n| {
            map(1, |e| {
                e.uint(0).uint(n);
            })
        };
        assert_eq!([number(1), number(2), map(0, |_| {})].map(|b| put(&b).unwrap()), [true, false, false]);
        let short = map(1, |e| {
            e.uint(0).bytes(b"short");
        });
        for lacks in [&map(0, |_| {})[..], b"\xff", &short] {
            for code in [about(lacks).err(), opened(lacks).err()] {
                assert_eq!(code.unwrap().code, "server/unread");
            }
        }
        for none in [&b"\xff"[..], b"\x01"] {
            assert_eq!(put(none).unwrap_err().code, "server/unread");
        }
    }
}
