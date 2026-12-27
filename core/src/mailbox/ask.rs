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
use super::names::{Name, Token, name_of, put_token_of};
use super::tiers::{PACKETS_MAX, Tier};
use super::unit::{UNITS_MAX, units_of};
use crate::bytes::hex;

/// Where the paths begin; the number is the version of the format.
const ROOT: &str = "/cbb/1";
/// A body longer than this waits for the server's word: it may refuse it.
pub const WAITS: usize = 64 << 10;

/// One request, without its body.
pub struct Ask {
    pub method: &'static str,
    /// Without the path of the server's own ([`Address::path`]). It holds the
    /// mailbox's name, so it goes into no log.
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

impl Ask {
    fn new(method: &'static str, path: String) -> Ask {
        Ask { method, path: format!("{ROOT}/{path}"), headers: Vec::new(), repeats: true }
    }

    fn with(mut self, name: &'static str, value: Zeroizing<String>) -> Ask {
        self.headers.push((name, value));
        self
    }

    fn token(self, token: &Token) -> Ask {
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
        let (slash, word) = to.path.as_ref().map_or(("", ""), |p| ("/", p.word()));
        line(&[self.method, " ", slash, word, &self.path, " HTTP/1.1"]);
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

    /// The mailbox's name.
    pub fn name(&self) -> Name {
        self.name
    }

    /// What a sender needs, for the contact card: the tier with which the
    /// server opened the mailbox says how much it keeps.
    pub fn putter(&self, tier: &Tier) -> Putter {
        Putter { name: self.name, token: put_token_of(&self.secret), packets: tier.packets }
    }

    fn ask(&self, method: &'static str, rest: &str) -> Ask {
        Ask::new(method, format!("box/{}{rest}", hex(&self.name.0))).token(&self.secret)
    }

    /// Opens the mailbox or prolongs it; a hub wants its entry.
    pub fn open(&self, entry: Option<&Token>) -> Ask {
        let ask = self.ask("PUT", "");
        match entry {
            Some(e) => ask.with("CBB-Entry", Zeroizing::new(hex(&**e))),
            None => ask,
        }
    }

    /// Closes it, with everything in it.
    pub fn close(&self) -> Ask {
        self.ask("DELETE", "")
    }

    /// The live connection, which brings what lies there and what comes.
    pub fn live(&self) -> Ask {
        self.ask("GET", "/live")
    }

    /// Erases what was taken: the unit of this number and all before it.
    pub fn erase(&self, number: u64) -> Ask {
        self.ask("DELETE", &format!("/units/{}", hex(&number.to_be_bytes())))
    }
}

/// A sender: whoever has the name of a mailbox and its put token.
#[derive(Clone)]
pub struct Putter {
    pub name: Name,
    pub token: Token,
    /// The longest transfer that the mailbox keeps, in data packets of the
    /// bus: the server's own number, which no sender knows by itself.
    pub packets: u64,
}

impl Putter {
    /// The most units with this life that the mailbox takes at once. A sender
    /// does not send more, and says so.
    pub fn most(&self, life: u64) -> u64 {
        if life == 0 { UNITS_MAX } else { units_of(self.packets.min(PACKETS_MAX)) }
    }

    /// Gives the units of the body to the owner and keeps them for so many
    /// seconds, or, with 0, only passes them on to an owner who is connected now.
    /// The server hears nothing else of them. Asked twice, the same bytes come
    /// twice, and the bus drops the second.
    pub fn put(&self, life: u64) -> Ask {
        let path = format!("box/{}/units", hex(&self.name.0));
        Ask::new("POST", path).token(&self.token).with("CBB-Life", Zeroizing::new(life.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mailbox::address::SecretPath;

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
        let entry = Zeroizing::new([1; 32]);
        assert_eq!(
            *owner.open(Some(&entry)).head(&to, 0),
            format!(
                "PUT /cbb/1/box/{name} HTTP/1.1\r\nHost: [::1]:443\r\nAuthorization: Bearer {token}\r\n\
                 CBB-Entry: {}\r\n\r\n",
                "01".repeat(32)
            )
        );
        let put = owner.putter(&Tier::HUB).put(60).head(&to, 5);
        assert!(put.starts_with(&format!("POST /cbb/1/box/{name}/units HTTP/1.1\r\n")));
        assert!(
            put.ends_with("\r\nCBB-Life: 60\r\nContent-Type: application/octet-stream\r\nContent-Length: 5\r\n\r\n")
        );
        assert!(put.contains(&hex(&*put_token_of(&secret()))) && !put.contains(&token));
        assert!(owner.putter(&Tier::HUB).put(0).head(&to, WAITS + 1).ends_with("\r\nExpect: 100-continue\r\n\r\n"));
        let behind = Address { path: SecretPath::read("a_Path-9"), ..to.clone() };
        assert!(
            Ask::about().head(&behind, 0).starts_with("GET /a_Path-9/cbb/1/server HTTP/1.1\r\nHost: [::1]:443\r\n")
        );
        let erase = owner.erase(0x0a0b).head(&to, 0);
        assert!(erase.starts_with(&format!("DELETE /cbb/1/box/{name}/units/0000000000000a0b HTTP/1.1\r\n")));
    }

    #[test]
    fn every_request_of_a_mailbox_may_be_asked_twice() {
        let owner = Owner::new(secret());
        let erase = owner.erase(3);
        for a in [Ask::about(), owner.open(None), owner.close(), owner.live(), erase, owner.putter(&Tier::HUB).put(1)] {
            assert!(a.repeats, "{} {}", a.method, a.path);
            assert_eq!(format!("{a:?}"), format!("Ask({} ..)", a.method));
        }
    }
}
