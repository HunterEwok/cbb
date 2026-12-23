// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What comes back from the server (docs/mailbox.md), and why something did
//! not: the server's own errors, and those of the device's side beside them.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use super::code::{Code, Kind};
use super::names::{Id, Tag, unhex};
use super::tiers::{Slot, Tier};
use crate::cbor::{Value, decode};
use crate::http;

/// The largest body of an answer that is no item: a list, a tier, an error.
pub const SMALL: usize = 512 << 10;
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
    /// The ID of the item that comes.
    pub id: Option<Id>,
    /// How long it lay, in milliseconds.
    pub lay: Option<u64>,
    /// The byte of the item with which a part of it begins.
    pub from: Option<u64>,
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
        let id = header("etag").and_then(|v| v.strip_prefix('"')?.strip_suffix('"')).and_then(unhex);
        let number = |name: &str| header(name).filter(|v| v.bytes().all(|b| b.is_ascii_digit()));
        Head {
            http,
            id: id.map(Id),
            lay: number("cbb-lay").and_then(|v| v.parse().ok()),
            from: header("content-range").and_then(|v| v.strip_prefix("bytes ")?.split_once('-')?.0.parse().ok()),
            retry_after: number("retry-after").and_then(|v| v.parse().ok()),
        }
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
    /// The largest copy of a group, in bytes.
    pub group: u64,
}

/// What a *put* did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Kept {
    pub id: Id,
    /// The owner is connected now, so it needs no push.
    pub connected: bool,
}

/// One item that the server keeps.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Item {
    pub slot: Slot,
    pub tag: Tag,
    pub id: Id,
    /// In bytes.
    pub size: u64,
    /// How long it lay, in milliseconds.
    pub lay: u64,
    /// How long it is still kept, in milliseconds.
    pub left: u64,
}

/// What is kept, the item put last first.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct List {
    pub items: Vec<Item>,
    /// There are older ones, which the list shows once some of these are
    /// dropped.
    pub more: bool,
}

/// Something that lies in the place of a group, and its ID.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Lies {
    pub id: Id,
    pub bytes: Vec<u8>,
}

/// What lies in the place of a group.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Group {
    pub copy: Option<Lies>,
    /// How long the copy lay, in seconds.
    pub lay: u64,
    pub began: Option<Lies>,
    pub used: Option<Lies>,
}

impl Group {
    /// The most bytes of the answer around a copy.
    pub const AROUND: usize = 16 << 10;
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
        Some(About { entry: v.get(0).and_then(Value::as_uint) == Some(1), tiers, group: v.get(2)?.as_uint()? })
    })
}

/// The answer to an opening.
pub fn opened(b: &[u8]) -> Result<Tier, Failure> {
    body(b, "a tier", Tier::decode)
}

/// The answer to a *put*.
pub fn kept(b: &[u8]) -> Result<Kept, Failure> {
    body(b, "what a put did", |v| {
        let id = Id(v.get(0)?.as_bytes()?.try_into().ok()?);
        Some(Kept { id, connected: v.get(1).and_then(Value::as_uint) == Some(1) })
    })
}

/// The answer to a *get* of the list. An item in a slot that this version
/// does not know is left out.
pub fn list(b: &[u8]) -> Result<List, Failure> {
    body(b, "the list of the items", |v| {
        let mut items = Vec::new();
        for i in v.get(0)?.as_array()? {
            let number = |k| i.get(k).and_then(Value::as_uint);
            let Some(slot) = Slot::of(i.get(0)?.as_text()?) else { continue };
            items.push(Item {
                slot,
                tag: Tag(i.get(1)?.as_bytes()?.try_into().ok()?),
                id: Id(i.get(2)?.as_bytes()?.try_into().ok()?),
                size: number(3)?,
                lay: number(4)?,
                left: number(5)?,
            });
        }
        Some(List { items, more: v.get(1).and_then(Value::as_uint) == Some(1) })
    })
}

/// The answer to a put of a copy or of a note.
pub fn changed(b: &[u8]) -> Result<Id, Failure> {
    kept(b).map(|k| k.id)
}

/// The answer to a *get* of the place of a group.
pub fn group(b: &[u8]) -> Result<Group, Failure> {
    body(b, "the copy of the group", |v| {
        // One without its ID, or an ID alone, is no answer.
        let lies = |k: u16, id: u16| match (v.get(k), v.get(id)) {
            (None, None) => Some(None),
            (Some(b), Some(id)) => {
                Some(Some(Lies { id: Id(id.as_bytes()?.try_into().ok()?), bytes: b.as_bytes()?.to_vec() }))
            }
            _ => None,
        };
        let (copy, began, used) = (lies(0, 1)?, lies(3, 4)?, lies(5, 6)?);
        let lay = v.get(2).and_then(Value::as_uint);
        if copy.is_some() != lay.is_some() {
            return None;
        }
        Some(Group { copy, lay: lay.unwrap_or(0), began, used })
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
    fn a_head_has_the_id_and_the_time() {
        let h = Head::read(
            b"HTTP/1.1 206 Partial Content\r\nETag: \"0303030303030303030303030303030a\"\r\nCBB-Lay: 12\r\n\
              Content-Range: bytes 7-7/8\r\nRetry-After: 4\r\nContent-Length: 1\r\n\r\nx",
        );
        let h = h.unwrap().unwrap();
        assert_eq!((h.id.map(|i| i.0[15]), h.lay, h.from, h.done()), (Some(10), Some(12), Some(7), true));
        assert_eq!(h.failure(b"").wait, Some(4));
        let h = Head::read(b"HTTP/1.1 404 No\r\nETag: W/\"03\"\r\nCBB-Lay: -1\r\n\r\n").unwrap().unwrap();
        assert_eq!((h.id, h.lay, h.from, h.done()), (None, None, None, false));
        assert_eq!(Head::read(b"HTTP/1.1 200 OK\r\n").unwrap(), None);
        assert_eq!(Head::read(b"what\r\n\r\n").unwrap_err().code, "server/unread");
    }

    #[test]
    fn answers_read_and_what_lacks_something_does_not() {
        let b = map(3, |e| {
            e.uint(0).uint(1).uint(1).array(1);
            Tier::HUB.encode(e);
            e.uint(2).uint(16);
        });
        assert_eq!(about(&b).unwrap(), About { entry: true, tiers: [Tier::HUB].into(), group: 16 });
        let b = map(2, |e| {
            e.uint(0).bytes(&[4; 16]).uint(1).uint(1);
        });
        assert_eq!(kept(&b).unwrap(), Kept { id: Id([4; 16]), connected: true });
        let mut e = Encoder::new();
        Tier::NO_PASS.encode(&mut e);
        assert_eq!(opened(&e.finish()).unwrap(), Tier::NO_PASS);
        let item = |e: &mut Encoder, slot: &str| {
            e.map(6).uint(0).text(slot).uint(1).bytes(&[1; 16]).uint(2).bytes(&[2; 16]);
            e.uint(3).uint(3).uint(4).uint(4).uint(5).uint(5);
        };
        let b = map(2, |e| {
            e.uint(0).array(2);
            item(e, "card");
            item(e, "later");
            e.uint(1).uint(1);
        });
        let l = list(&b).unwrap();
        let card = Item { slot: Slot::Card, tag: Tag([1; 16]), id: Id([2; 16]), size: 3, lay: 4, left: 5 };
        assert_eq!((l.items.as_slice(), l.more), (&[card][..], true));
        let b = map(5, |e| {
            e.uint(0)
                .bytes(b"copy")
                .uint(1)
                .bytes(&[1; 16])
                .uint(2)
                .uint(9)
                .uint(5)
                .bytes(b"used")
                .uint(6)
                .bytes(&[2; 16]);
        });
        let lies = |b: &[u8], id| Some(Lies { id: Id([id; 16]), bytes: b.to_vec() });
        let all = Group { copy: lies(b"copy", 1), lay: 9, began: None, used: lies(b"used", 2) };
        assert_eq!(group(&b).unwrap(), all);
        assert_eq!(group(&map(0, |_| {})).unwrap(), Group { copy: None, lay: 0, began: None, used: None });
        for half in [
            map(1, |e| {
                e.uint(0).bytes(b"copy");
            }),
            map(2, |e| {
                e.uint(0).bytes(b"copy").uint(1).bytes(&[1; 16]);
            }),
            map(1, |e| {
                e.uint(4).bytes(&[1; 16]);
            }),
            map(2, |e| {
                e.uint(3).bytes(b"began").uint(4).bytes(b"1");
            }),
        ] {
            assert_eq!(group(&half).unwrap_err().code, "server/unread");
        }
        let short = map(1, |e| {
            e.uint(0).bytes(b"short");
        });
        for lacks in [&map(0, |_| {})[..], b"\xff", &short] {
            for code in
                [about(lacks).err(), kept(lacks).err(), opened(lacks).err(), list(lacks).err(), changed(lacks).err()]
            {
                assert_eq!(code.unwrap().code, "server/unread");
            }
        }
    }
}
