// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A server's address and its link (docs/mailbox.md, "A server's address").

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::{self, Write};
use core::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use zeroize::Zeroizing;

use super::names::unhex;
use crate::bytes::hex;
use crate::secret::ct_eq;

/// What a link begins with.
pub const LINK: &str = "cbb://server?";
/// The most that a reader takes of a link, in bytes.
pub const LINK_MAX: usize = 512;

/// Where a server is, and how a device knows it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Address {
    pub host: Host,
    pub port: u16,
    /// What the paths of its requests begin with; None for a server that
    /// answers anyone.
    pub path: Option<SecretPath>,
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

/// The word in front of every path of a server that serves only those who have
/// its link. Whoever knows it may use the server, so it goes into no log and
/// onto no screen but in the link itself.
#[derive(Clone)]
pub struct SecretPath(Zeroizing<String>);

impl SecretPath {
    /// The length of one, in characters.
    pub const LENGTH: core::ops::RangeInclusive<usize> = 8..=64;

    /// The word, if it has the form of one.
    pub fn read(s: &str) -> Option<SecretPath> {
        let of_path = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
        (Self::LENGTH.contains(&s.len()) && s.bytes().all(of_path)).then(|| SecretPath(Zeroizing::new(s.into())))
    }

    /// The word for these random bytes.
    pub fn of(random: &[u8; 16]) -> SecretPath {
        SecretPath(Zeroizing::new(hex(random)))
    }

    /// For the link, the request line and the server's own file.
    pub fn word(&self) -> &str {
        &self.0
    }

    /// What follows the word in the path of a request, from the next slash on;
    /// None when it is another word.
    pub fn strip<'p>(&self, path: &'p str) -> Option<&'p str> {
        let first = path.strip_prefix('/')?;
        let (word, _) = first.split_once('/')?;
        ct_eq(word.as_bytes(), self.0.as_bytes()).then(|| first.get(word.len()..)).flatten()
    }
}

impl PartialEq for SecretPath {
    fn eq(&self, other: &SecretPath) -> bool {
        ct_eq(self.0.as_bytes(), other.0.as_bytes())
    }
}

impl Eq for SecretPath {}

impl fmt::Debug for SecretPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretPath(..)")
    }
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

/// The project's own server.
const PROJECT: &str = "cbb.tools";

impl Address {
    /// The project's own server, which answers everybody. A group uses it unless
    /// its owner names another.
    pub fn project() -> Address {
        Address { host: Host::Name(PROJECT.into()), port: 443, path: None, key: None }
    }

    /// Reads a link that a program wrote: in its one spelling.
    pub fn from_own_link(s: &str) -> Option<Address> {
        Address::from_link(s).ok().filter(|a| a.link() == s)
    }

    /// The host and the port as a person types them, `host:port`, without a
    /// path or a key: the certificate must be one of a public CA.
    pub fn typed(s: &str) -> Result<Address, Bad> {
        let bad = Bad("server_link/addr");
        let (host, port) = s.trim().rsplit_once(':').ok_or(bad)?;
        // One spelling: no sign and no zero in front.
        let plain = port.bytes().all(|b| b.is_ascii_digit()) && !port.starts_with('0');
        let port = port.parse().ok().filter(|_| plain).ok_or(bad)?;
        Ok(Address { host: Host::read(host).ok_or(bad)?, port, path: None, key: None })
    }

    /// Reads the link of a server, as a person pastes or scans it.
    pub fn from_link(s: &str) -> Result<Address, Bad> {
        let s = s.trim();
        if s.len() > LINK_MAX {
            return Err(Bad("server_link/long"));
        }
        let fields = s.strip_prefix(LINK).ok_or(Bad("server_link/start"))?;
        let mut seen: Vec<&str> = Vec::new();
        let (mut address, mut path, mut key) = (None, None, None);
        for field in fields.split('&') {
            let (name, value) = field.split_once('=').unwrap_or((field, ""));
            if seen.contains(&name) {
                return Err(Bad("server_link/twice"));
            }
            seen.push(name);
            match name {
                "addr" => {
                    let text = decode(value).filter(|t| t.trim() == t).ok_or(Bad("server_link/addr"))?;
                    address = Some(Address::typed(&text)?);
                }
                "path" => path = Some(SecretPath::read(value).ok_or(Bad("server_link/path"))?),
                "fp" => key = Some(unhex(value).ok_or(Bad("server_link/fp"))?),
                _ => {}
            }
        }
        address.map(|a| Address { path, key, ..a }).ok_or(Bad("server_link/addr"))
    }

    /// The name or the address of its host, as the system takes it.
    pub fn host_name(&self) -> String {
        match &self.host {
            Host::Name(n) => n.clone(),
            Host::Ip(a) => a.to_string(),
        }
    }

    /// The link of this server. With a path it is a secret.
    pub fn link(&self) -> String {
        let path = self.path.as_ref().map(|p| format!("&path={}", p.word())).unwrap_or_default();
        let fp = self.key.map(|k| format!("&fp={}", hex(&k))).unwrap_or_default();
        format!("{LINK}addr={}{path}{fp}", encode(&self.to_string()))
    }
}

impl fmt::Display for Address {
    /// `host:port`, as a request names the server. The path is not in it.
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
            ("hub.example.org:8765", true, format!("cbb://server?addr=hub.example.org%3A8765&fp={FP}")),
            ("192.0.2.7:443", false, "cbb://server?addr=192.0.2.7%3A443".into()),
            ("[2001:db8::7]:443", true, format!("cbb://server?addr=%5B2001%3Adb8%3A%3A7%5D%3A443&fp={FP}")),
        ] {
            let a = Address { key: with_key.then(|| unhex(FP).unwrap()), ..Address::typed(addr).unwrap() };
            assert_eq!((a.to_string().as_str(), a.link()), (addr, link.clone()));
            assert_eq!(Address::from_link(&format!(" {link}\n")), Ok(a));
        }
        let path = SecretPath::read("a_Path-9");
        let a = Address { path, key: Some(unhex(FP).unwrap()), ..Address::typed("a:1").unwrap() };
        assert_eq!(a.link(), format!("cbb://server?addr=a%3A1&path=a_Path-9&fp={FP}"));
        assert_eq!(Address::from_link(&a.link()).as_ref(), Ok(&a));
        // Only the link shows it.
        assert!(!format!("{a} {a:?}").contains("a_Path-9"));
        // A colon may stand as it is in a link, and case says nothing in a
        // name; what this version does not know is skipped.
        let a = Address::from_link("cbb://server?new&addr=Hub.Example.org:1&x=%zz").unwrap();
        assert_eq!((a.to_string().as_str(), a.key), ("hub.example.org:1", None));
    }

    #[test]
    fn what_is_no_link_says_which_rule() {
        let of = |s: &str| Address::from_link(s).unwrap_err().0;
        for (link, rule) in [
            ("https://hub?addr=a%3A1", "server_link/start"),
            ("CBB://hub?addr=a%3A1", "server_link/start"),
            ("cbb://server?", "server_link/addr"),
            ("cbb://server?addr", "server_link/addr"),
            ("cbb://server?addr=a%3A1&addr=a%3A1", "server_link/twice"),
            ("cbb://server?addr=a%3A1&x=1&x=2", "server_link/twice"),
            ("cbb://server?addr=a%3A1&path=", "server_link/path"),
            ("cbb://server?addr=a%3A1&path=1234567", "server_link/path"),
            ("cbb://server?addr=a%3A1&path=12345%36789", "server_link/path"),
            ("cbb://server?addr=a%3A1&path=1234/5678", "server_link/path"),
            ("cbb://server?addr=a%3A1&fp=", "server_link/fp"),
            ("cbb://server?addr=a%3A1&fp=00", "server_link/fp"),
            ("cbb://server?addr=%20a%3A1", "server_link/addr"),
            ("cbb://server?addr=a%3", "server_link/addr"),
            ("cbb://server?addr=%zz%3A1", "server_link/addr"),
            ("cbb://server?addr=%ff%3A1", "server_link/addr"),
        ] {
            assert_eq!(of(link), rule, "{link}");
        }
        assert_eq!(of(&format!("cbb://server?addr=a%3A1&fp={}", FP.to_uppercase())), "server_link/fp");
        assert_eq!(of(&format!("cbb://server?addr=a%3A1&x={}", "y".repeat(LINK_MAX))), "server_link/long");
        assert_eq!(Bad("server_link/fp").to_string(), "breaks server_link/fp");
    }

    #[test]
    fn a_path_opens_what_is_behind_it_alone() {
        let p = SecretPath::of(&[0xab; 16]);
        let word = "ab".repeat(16);
        assert_eq!((p.word(), Some(&p)), (word.as_str(), SecretPath::read(&word).as_ref()));
        assert_eq!(p.strip(&format!("/{word}/cbb/1/server")), Some("/cbb/1/server"));
        assert_eq!(p.strip(&format!("/{word}/")), Some("/"));
        for other in [
            "",
            "/",
            "/cbb/1/server",
            &format!("/{word}"),
            &format!("{word}/a"),
            &format!("//{word}/a"),
            &format!("/{word}a/b"),
        ] {
            assert_eq!(p.strip(other), None, "{other}");
        }
        assert!(SecretPath::read(&"a".repeat(64)).is_some() && SecretPath::read(&"a".repeat(65)).is_none());
        assert_ne!(p, SecretPath::of(&[0xac; 16]));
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
            assert_eq!(Address::typed(bad), Err(Bad("server_link/addr")), "{bad}");
        }
        for long in [format!("{}:1", "a".repeat(64)), format!("{}:1", ["a"; 128].join("."))] {
            assert!(Address::typed(&long).is_err());
        }
        assert_eq!(Address::typed(" 3com.example:80 ").unwrap().host, Host::Name("3com.example".into()));
    }
}
