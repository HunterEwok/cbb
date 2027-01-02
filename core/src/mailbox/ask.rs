// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The requests of a device (docs/mailbox.md, "Requests"): what the owner of
//! a mailbox asks, and what a sender does. An [`Ask`] is a request without
//! its body, which its program sends with HTTP/2 ([`crate::http2`]) or gives to a
//! system that speaks HTTP.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use zeroize::Zeroizing;

use super::address::Address;
use super::names::{Name, Token, name_of, put_token_of};
use super::pad;
use super::tiers::{PACKETS_MAX, Tier};
use super::unit::{UNITS_MAX, units_of};
use crate::bytes::hex;

/// Where the paths begin; the number is the version of the format.
const ROOT: &str = "/cbb/1";

/// One request, without its body.
pub struct Ask {
    pub method: &'static str,
    /// Without the path of the server's own ([`Address::path`]). It holds the
    /// mailbox's name, so it goes into no log.
    pub path: String,
    /// They hold tokens, and are wiped.
    pub headers: Vec<(&'static str, Zeroizing<String>)>,
    /// Its body is units, and what follows them hides its length. Any other body goes as it
    /// is, and a field hides its length.
    pub units: bool,
}

impl fmt::Debug for Ask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Ask({} ..)", self.method)
    }
}

impl Ask {
    fn new(method: &'static str, path: String) -> Ask {
        Ask { method, path: format!("{ROOT}/{path}"), headers: Vec::new(), units: false }
    }

    /// A request of another service at the server, with its whole path.
    pub fn post(path: &str) -> Ask {
        Ask { method: "POST", path: path.into(), headers: Vec::new(), units: false }
    }

    fn with(mut self, name: &'static str, value: Zeroizing<String>) -> Ask {
        self.headers.push((name, value));
        self
    }

    fn token(self, token: &Token) -> Ask {
        let hex = Zeroizing::new(hex(&**token));
        self.with("authorization", Zeroizing::new(format!("Bearer {}", *hex)))
    }

    /// What the server takes.
    pub fn about() -> Ask {
        Ask::new("GET", "server".into())
    }

    /// The path at a server, with the one of its own before it.
    pub fn path_at(&self, to: &Address) -> Zeroizing<String> {
        let own = to.path.as_ref().map(|p| format!("/{}", p.word())).unwrap_or_default();
        Zeroizing::new(format!("{own}{}", self.path))
    }

    /// The fields of the request before a body of so many bytes, their names in
    /// lower case. One without units has some that hide its length.
    pub fn fields(&self, body: usize) -> Vec<(&'static str, Zeroizing<String>)> {
        let mut all = self.headers.clone();
        if body > 0 {
            all.push(("content-type", Zeroizing::new("application/octet-stream".into())));
            all.push(("content-length", Zeroizing::new(body.to_string())));
        }
        if !self.units {
            all.push((pad::FIELD, Zeroizing::new(pad::text())));
        }
        all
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

    /// Opens the mailbox or prolongs it.
    pub fn open(&self) -> Ask {
        self.ask("PUT", "")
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
        let ask = Ask::new("POST", path).token(&self.token).with("cbb-life", Zeroizing::new(life.to_string()));
        Ask { units: true, ..ask }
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
        let bearer = |token: &Token| ("authorization", format!("Bearer {}", hex(&**token)));
        let plain = |ask: &Ask, body| {
            let all = ask.fields(body).into_iter().map(|(n, v)| (n, v.to_string()));
            all.filter(|(n, v)| *n != pad::FIELD || v.len() > pad::MOST).collect::<Vec<_>>()
        };
        let open = owner.open();
        assert_eq!((open.method, &**open.path_at(&to)), ("PUT", &*format!("/cbb/1/box/{name}")));
        assert_eq!(plain(&open, 0), [bearer(&secret())]);
        assert!(open.fields(0).iter().any(|(n, _)| *n == pad::FIELD), "nothing hides its length");
        let put = owner.putter(&Tier::OWN).put(60);
        assert_eq!((put.method, &**put.path_at(&to)), ("POST", &*format!("/cbb/1/box/{name}/units")));
        let life = ("cbb-life", "60".into());
        let kind = ("content-type", "application/octet-stream".into());
        let length = ("content-length", "5".into());
        assert_eq!(plain(&put, 5), [bearer(&put_token_of(&secret())), life, kind, length]);
        let other = Ask::post("/other");
        assert!(other.fields(5).iter().any(|(n, _)| *n == pad::FIELD) && !other.units && put.units);
        assert_eq!(plain(&other, 5), plain(&put, 5)[2..]);
        let behind = Address { path: SecretPath::read("a_Path-9"), ..to };
        assert_eq!(*Ask::about().path_at(&behind), "/a_Path-9/cbb/1/server");
        let erase = owner.erase(0x0a0b);
        assert_eq!((erase.method, erase.path), ("DELETE", format!("/cbb/1/box/{name}/units/0000000000000a0b")));
        assert_eq!(format!("{open:?}"), "Ask(PUT ..)");
    }
}
