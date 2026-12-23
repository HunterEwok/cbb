// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A server's address and the link of a hub (docs/mailbox.md, "A server's
//! address").

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::{self, Write};
use core::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use super::names::unhex;
use crate::bytes::hex;

/// What a link begins with.
pub const LINK: &str = "cbb://hub?";
/// The most that a reader takes of a link, in bytes.
pub const LINK_MAX: usize = 512;

/// Where a server is, and how a device knows it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Address {
    pub host: Host,
    pub port: u16,
    /// SHA-256 of its public key; None for a server whose certificate a
    /// public CA signed.
    pub key: Option<[u8; 32]>,
}

/// A name of the DNS, or an address.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Host {
    /// In lower case.
    Name(String),
    Ip(IpAddr),
}

/// Why a text is no address or no link: the rule that it breaks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bad(pub &'static str);

impl fmt::Display for Bad {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "breaks {}", self.0)
    }
}

impl core::error::Error for Bad {}

impl fmt::Display for Host {
    /// As a request names it: an IPv6 address in brackets.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Host::Name(n) => f.write_str(n),
            Host::Ip(IpAddr::V6(a)) => write!(f, "[{a}]"),
            Host::Ip(a) => write!(f, "{a}"),
        }
    }
}

/// A name of the DNS by its form (RFC 1123, 2.1). One whose last label is a
/// number is a mistyped IPv4 address.
fn is_name(s: &str) -> bool {
    let label = |l: &str| {
        (1..=63).contains(&l.len())
            && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            && !l.starts_with('-')
            && !l.ends_with('-')
    };
    let number = |l: &str| l.bytes().all(|b| b.is_ascii_digit());
    s.len() <= 253 && s.split('.').all(label) && !s.rsplit('.').next().is_some_and(number)
}

impl Host {
    fn read(s: &str) -> Option<Host> {
        if let Some(a) = s.strip_prefix('[') {
            return a.strip_suffix(']')?.parse::<Ipv6Addr>().ok().map(|a| Host::Ip(a.into()));
        }
        if let Ok(a) = s.parse::<Ipv4Addr>() {
            return Some(Host::Ip(a.into()));
        }
        is_name(s).then(|| Host::Name(s.to_ascii_lowercase()))
    }
}

/// `%` and two hexadecimal digits for every byte that a value of a link
/// does not hold as it is.
fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(char::from(b));
        } else {
            // Writing to a String does not fail.
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

fn decode(s: &str) -> Option<String> {
    let mut out = Vec::new();
    let mut rest = s.bytes();
    while let Some(b) = rest.next() {
        if b != b'%' {
            out.push(b);
            continue;
        }
        let two = [rest.next()?.to_ascii_lowercase(), rest.next()?.to_ascii_lowercase()];
        out.extend(unhex::<1>(core::str::from_utf8(&two).ok()?)?);
    }
    String::from_utf8(out).ok()
}

impl Address {
    /// The host and the port as a person types them, `host:port`, without a
    /// key: the certificate must be one of a public CA.
    pub fn typed(s: &str) -> Result<Address, Bad> {
        let bad = Bad("hub_link/addr");
        let (host, port) = s.trim().rsplit_once(':').ok_or(bad)?;
        // One spelling: no sign and no zero in front.
        let plain = port.bytes().all(|b| b.is_ascii_digit()) && !port.starts_with('0');
        let port = port.parse().ok().filter(|_| plain).ok_or(bad)?;
        Ok(Address { host: Host::read(host).ok_or(bad)?, port, key: None })
    }

    /// Reads the link of a hub, as a person pastes or scans it.
    pub fn from_link(s: &str) -> Result<Address, Bad> {
        let s = s.trim();
        if s.len() > LINK_MAX {
            return Err(Bad("hub_link/long"));
        }
        let fields = s.strip_prefix(LINK).ok_or(Bad("hub_link/start"))?;
        let mut seen: Vec<&str> = Vec::new();
        let (mut address, mut key) = (None, None);
        for field in fields.split('&') {
            let (name, value) = field.split_once('=').unwrap_or((field, ""));
            if seen.contains(&name) {
                return Err(Bad("hub_link/twice"));
            }
            seen.push(name);
            match name {
                "addr" => {
                    let text = decode(value).filter(|t| t.trim() == t).ok_or(Bad("hub_link/addr"))?;
                    address = Some(Address::typed(&text)?);
                }
                "fp" => key = Some(unhex(value).ok_or(Bad("hub_link/fp"))?),
                _ => {}
            }
        }
        address.map(|a| Address { key, ..a }).ok_or(Bad("hub_link/addr"))
    }

    /// The link of a hub at this address.
    pub fn link(&self) -> String {
        let fp = self.key.map(|k| format!("&fp={}", hex(&k))).unwrap_or_default();
        format!("{LINK}addr={}{fp}", encode(&self.to_string()))
    }
}

impl fmt::Display for Address {
    /// `host:port`, as a request names the server.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.host, self.port)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FP: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

    #[test]
    fn a_link_is_written_and_read() {
        for (addr, with_key, link) in [
            ("hub.example.org:8765", true, format!("cbb://hub?addr=hub.example.org%3A8765&fp={FP}")),
            ("192.0.2.7:443", false, "cbb://hub?addr=192.0.2.7%3A443".into()),
            ("[2001:db8::7]:443", true, format!("cbb://hub?addr=%5B2001%3Adb8%3A%3A7%5D%3A443&fp={FP}")),
        ] {
            let a = Address { key: with_key.then(|| unhex(FP).unwrap()), ..Address::typed(addr).unwrap() };
            assert_eq!((a.to_string().as_str(), a.link()), (addr, link.clone()));
            assert_eq!(Address::from_link(&format!(" {link}\n")), Ok(a));
        }
        // A colon may stand as it is in a link, and case says nothing in a
        // name; what this version does not know is skipped.
        let a = Address::from_link("cbb://hub?new&addr=Hub.Example.org:1&x=%zz").unwrap();
        assert_eq!((a.to_string().as_str(), a.key), ("hub.example.org:1", None));
    }

    #[test]
    fn what_is_no_link_says_which_rule() {
        let of = |s: &str| Address::from_link(s).unwrap_err().0;
        for (link, rule) in [
            ("https://hub?addr=a%3A1", "hub_link/start"),
            ("CBB://hub?addr=a%3A1", "hub_link/start"),
            ("cbb://hub?", "hub_link/addr"),
            ("cbb://hub?addr", "hub_link/addr"),
            ("cbb://hub?addr=a%3A1&addr=a%3A1", "hub_link/twice"),
            ("cbb://hub?addr=a%3A1&x=1&x=2", "hub_link/twice"),
            ("cbb://hub?addr=a%3A1&fp=", "hub_link/fp"),
            ("cbb://hub?addr=a%3A1&fp=00", "hub_link/fp"),
            ("cbb://hub?addr=%20a%3A1", "hub_link/addr"),
            ("cbb://hub?addr=a%3", "hub_link/addr"),
            ("cbb://hub?addr=%zz%3A1", "hub_link/addr"),
            ("cbb://hub?addr=%ff%3A1", "hub_link/addr"),
        ] {
            assert_eq!(of(link), rule, "{link}");
        }
        assert_eq!(of(&format!("cbb://hub?addr=a%3A1&fp={}", FP.to_uppercase())), "hub_link/fp");
        assert_eq!(of(&format!("cbb://hub?addr=a%3A1&x={}", "y".repeat(LINK_MAX))), "hub_link/long");
        assert_eq!(Bad("hub_link/fp").to_string(), "breaks hub_link/fp");
    }

    #[test]
    fn an_address_has_a_host_and_a_port() {
        for bad in [
            "a",
            "a:",
            ":1",
            "a:0",
            "a:01",
            "a:+1",
            "a:65536",
            "a:1:2",
            "2001:db8::7:1",
            "[192.0.2.7]:1",
            "[::1:1",
            "[fe80::1%eth0]:1",
            "192.0.2.256:1",
            "192.0.2:1",
            "a..b:1",
            ".a:1",
            "a.:1",
            "-a:1",
            "a-:1",
            "a_b:1",
            "éa:1",
            "a b:1",
            "a/b:1",
            "user@a:1",
        ] {
            assert_eq!(Address::typed(bad), Err(Bad("hub_link/addr")), "{bad}");
        }
        for long in [format!("{}:1", "a".repeat(64)), format!("{}:1", ["a"; 128].join("."))] {
            assert!(Address::typed(&long).is_err());
        }
        assert_eq!(Address::typed(" 3com.example:80 ").unwrap().host, Host::Name("3com.example".into()));
    }
}
