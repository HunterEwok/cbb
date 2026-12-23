// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The requests of a device (docs/mailbox.md, "Requests"): what the owner of
//! a mailbox asks, and what a sender does. An [`Ask`] is a request without
//! its body, which its program writes as HTTP/1.1 or gives to a system that
//! speaks HTTP.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use zeroize::Zeroizing;

use super::address::Address;
use super::names::{Id, Name, Tag, Token, name_of, put_token_of};
use super::place::Entry;
use super::tiers::Slot;
use crate::bytes::hex;

/// Where the paths begin; the number is the version of the format.
const ROOT: &str = "/cbb/1";
/// A body longer than this waits for the server's word: it may refuse it.
pub const WAITS: usize = 64 << 10;

/// One request, without its body.
pub struct Ask {
    pub method: &'static str,
    /// It holds the mailbox's name, so it goes into no log.
    pub path: String,
    /// They hold tokens, and are wiped.
    pub headers: Vec<(&'static str, Zeroizing<String>)>,
    /// Whether asking twice does what asking once does. A program asks again
    /// by itself only then.
    pub repeats: bool,
}

impl fmt::Debug for Ask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Ask({} ..)", self.method)
    }
}

/// An ID in a header.
pub(super) fn quoted(id: &Id) -> Zeroizing<String> {
    Zeroizing::new(format!("\"{}\"", hex(&id.0)))
}

impl Ask {
    pub(super) fn new(method: &'static str, path: String) -> Ask {
        Ask { method, path: format!("{ROOT}/{path}"), headers: Vec::new(), repeats: true }
    }

    pub(super) fn with(mut self, name: &'static str, value: Zeroizing<String>) -> Ask {
        self.headers.push((name, value));
        self
    }

    pub(super) fn token(self, token: &Token) -> Ask {
        let hex = Zeroizing::new(hex(&**token));
        self.with("Authorization", Zeroizing::new(format!("Bearer {}", *hex)))
    }

    /// What the server takes.
    pub fn about() -> Ask {
        Ask::new("GET", "server".into())
    }

    /// The text of the request in HTTP/1.1 before a body of so many bytes.
    /// Before a long one the client waits for the server's word
    /// ([`Ask::waits`]).
    pub fn head(&self, to: &Address, body: usize) -> Zeroizing<String> {
        // As long as it gets, so that no copy of a token stays behind.
        let mut s = Zeroizing::new(String::with_capacity(1024));
        let mut line = |parts: &[&str]| {
            parts.iter().for_each(|p| s.push_str(p));
            s.push_str("\r\n");
        };
        line(&[self.method, " ", &self.path, " HTTP/1.1"]);
        line(&["Host: ", &to.to_string()]);
        for (name, value) in &self.headers {
            line(&[name, ": ", value]);
        }
        if body > 0 {
            line(&["Content-Type: application/octet-stream"]);
            line(&["Content-Length: ", &body.to_string()]);
        }
        if Ask::waits(body) {
            line(&["Expect: 100-continue"]);
        }
        line(&[]);
        s
    }

    /// Whether a body of so many bytes waits until the server says that it
    /// takes it.
    pub fn waits(body: usize) -> bool {
        body > WAITS
    }
}

/// The owner of a mailbox: whoever has its secret.
#[derive(Clone)]
pub struct Owner {
    secret: Token,
    name: Name,
}

impl Owner {
    pub fn new(secret: Token) -> Owner {
        let name = name_of(&secret);
        Owner { secret, name }
    }

    /// What a sender needs, for the contact card.
    pub fn putter(&self) -> Putter {
        Putter { name: self.name, token: put_token_of(&self.secret) }
    }

    fn ask(&self, method: &'static str, rest: &str) -> Ask {
        Ask::new(method, format!("box/{}{rest}", hex(&self.name.0))).token(&self.secret)
    }

    fn item(&self, method: &'static str, slot: Slot, tag: &Tag) -> Ask {
        self.ask(method, &format!("/items/{}/{}", slot.text(), hex(&tag.0)))
    }

    /// Opens the mailbox or prolongs it; a hub wants its entry.
    pub fn open(&self, entry: Option<&Entry>) -> Ask {
        let ask = self.ask("PUT", "");
        match entry {
            Some(e) => ask.with("CBB-Entry", e.text()),
            None => ask,
        }
    }

    /// Closes it, with everything in it.
    pub fn close(&self) -> Ask {
        self.ask("DELETE", "")
    }

    /// The live connection.
    pub fn live(&self) -> Ask {
        self.ask("GET", "/live")
    }

    /// What is kept.
    pub fn list(&self) -> Ask {
        self.ask("GET", "/items")
    }

    /// One item: the whole, or the rest after the first bytes of the one
    /// with this ID.
    pub fn get(&self, slot: Slot, tag: &Tag, rest: Option<(u64, &Id)>) -> Ask {
        let ask = self.item("GET", slot, tag);
        match rest {
            Some((from, id)) => {
                ask.with("Range", Zeroizing::new(format!("bytes={from}-"))).with("If-Range", quoted(id))
            }
            None => ask,
        }
    }

    /// Drops an item, if it is still the one with this ID.
    pub fn drop_item(&self, slot: Slot, tag: &Tag, id: &Id) -> Ask {
        self.item("DELETE", slot, tag).with("If-Match", quoted(id))
    }
}

/// A sender: whoever has the name of a mailbox and its put token.
#[derive(Clone)]
pub struct Putter {
    pub name: Name,
    pub token: Token,
}

impl Putter {
    /// Passes one message to the owner, if it is connected. Asked twice, it
    /// comes twice.
    pub fn send(&self) -> Ask {
        let ask = Ask::new("POST", format!("box/{}/live", hex(&self.name.0))).token(&self.token);
        Ask { repeats: false, ..ask }
    }

    /// Keeps the body as this sender's item for so many seconds.
    pub fn put(&self, slot: Slot, tag: &Tag, life: u64) -> Ask {
        let path = format!("box/{}/items/{}/{}", hex(&self.name.0), slot.text(), hex(&tag.0));
        Ask::new("PUT", path).token(&self.token).with("CBB-Life", Zeroizing::new(life.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The secret of a mailbox in these tests, made as they run.
    fn secret() -> Zeroizing<[u8; 32]> {
        Zeroizing::new(core::array::from_fn(|i| i as u8))
    }

    #[test]
    fn a_request_is_written_as_the_page_says() {
        let owner = Owner::new(secret());
        let to = Address::typed("[::1]:443").unwrap();
        let name = hex(&name_of(&secret()).0);
        let token = hex(&*secret());
        let entry = Entry::Group(Zeroizing::new([1; 32]));
        assert_eq!(
            *owner.open(Some(&entry)).head(&to, 0),
            format!(
                "PUT /cbb/1/box/{name} HTTP/1.1\r\nHost: [::1]:443\r\nAuthorization: Bearer {token}\r\n\
                 CBB-Entry: {}\r\n\r\n",
                "01".repeat(32)
            )
        );
        let tag = Tag([2; 16]);
        let put = owner.putter().put(Slot::Card, &tag, 60).head(&to, 5);
        assert!(put.starts_with(&format!("PUT /cbb/1/box/{name}/items/card/{} HTTP/1.1\r\n", "02".repeat(16))));
        assert!(
            put.ends_with("\r\nCBB-Life: 60\r\nContent-Type: application/octet-stream\r\nContent-Length: 5\r\n\r\n")
        );
        assert!(put.contains(&hex(&*put_token_of(&secret()))) && !put.contains(&token));
        assert!(owner.putter().send().head(&to, WAITS + 1).ends_with("\r\nExpect: 100-continue\r\n\r\n"));
        let rest = owner.get(Slot::Copy, &tag, Some((9, &Id([3; 16])))).head(&to, 0);
        assert!(rest.contains(&format!("\r\nRange: bytes=9-\r\nIf-Range: \"{}\"\r\n", "03".repeat(16))));
    }

    #[test]
    fn only_a_message_is_not_asked_twice() {
        let owner = Owner::new(secret());
        let (tag, id) = (Tag([2; 16]), Id([3; 16]));
        for a in [
            Ask::about(),
            owner.open(None),
            owner.close(),
            owner.live(),
            owner.list(),
            owner.get(Slot::Copy, &tag, None),
            owner.drop_item(Slot::Copy, &tag, &id),
            owner.putter().put(Slot::Copy, &tag, 1),
        ] {
            assert!(a.repeats, "{} {}", a.method, a.path);
            assert_eq!(format!("{a:?}"), format!("Ask({} ..)", a.method));
        }
        assert!(!owner.putter().send().repeats);
    }
}
