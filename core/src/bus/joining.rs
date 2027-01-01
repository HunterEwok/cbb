// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! How a new device and the host of a group find each other
//! (docs/bus-joining.md): the links of the QR codes, and the words the two say
//! over a connection of the door ([`crate::bus::transport::Door`]) beside the
//! messages of the bus. Everything secret is the bus's: who the other end is
//! shows only by the code that a person carried from one screen to the other.

use alloc::string::String;
use alloc::vec::Vec;
use core::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use core::ops::Range;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use cpb::codec::MessageKind;
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::card::Card;
use crate::bus::error::Error;
use crate::bus::mark::{DeviceKind, KeyPlace, Says};
use crate::bytes::sha256;
use crate::mailbox::address::Address;
use crate::mailbox::names::{Name, Token};
use crate::mailbox::tiers::UNIT_LIFE;
use crate::names::{device_ok, is_hidden};

/// How long a code is good, unless the caller says otherwise, in seconds; and
/// how long the digits of a new device are.
pub const CODE_S: u32 = 300;
/// How long an invitation is good, unless the person says otherwise, and at most,
/// in seconds.
pub const INVITE_S: u32 = 3600;
pub const INVITE_MAX_S: u32 = 24 * 3600;
/// The rounds of PBKDF2 for the digits, the most the bus takes (format 8.6 of
/// the bus).
pub(crate) const ROUNDS: u32 = 100_000;
/// The most digits the bus makes.
pub(crate) const MAX_DIGITS: usize = 16;
/// How long a new device that the host knows looks for the host after their
/// connection ended, and how long the host waits for one it admitted.
pub(crate) const LOST_MS: u64 = 120_000;
/// The same where the two meet over a server: a phone leaves it whenever its app
/// leaves the screen, and finds there what the host said, for so long.
pub(crate) const LOST_FAR_MS: u64 = UNIT_LIFE * 1000;

/// The start of the links.
const JOINER: &str = "cbb://joiner?";
/// Of a new device without a network, which only its phone reaches.
const WATCH: &str = "cbb://watch?";
const PAIR: &str = "cbb://pair?";
const INVITE: &str = "cbb://join#";
/// So far the clocks of two devices may be apart.
const CLOCKS_MS: u64 = 5 * 60_000;
/// What a person hears whose invitation is over.
const ENDED: Error =
    Error::Rule { code: "join/invite_late", message: "The time of this invitation is over. Ask for a new one." };
/// The version of what follows, in a link of either kind.
const VERSION: u8 = 1;
/// The secret of a code the host made.
pub(crate) const SECRET: usize = 32;
/// Where a code of the bus has it: after the version, the kind and the length
/// of the group's part (format 8.1 of the bus).
pub(crate) const SECRET_AT: Range<usize> = 7..39;
/// Where the code of a new device has the name of its key, and what it ends with.
const DEVICE_AT: Range<usize> = 39..71;
/// The most addresses a link names.
const MAX_ADDRS: usize = 6;
/// The longest link anybody makes.
pub(crate) const MAX_LINK: usize = 1024;

/// What a QR code says, or the same line typed.
#[derive(Clone, PartialEq, Eq)]
pub enum Link {
    /// Of a new device: the code it made, and where it listens.
    Joiner {
        /// The bytes of the code for the bus.
        code: Zeroizing<Vec<u8>>,
        /// Its addresses, the best one first. None when an app carries the
        /// connection to it, as that of a phone does to its watch.
        addrs: Vec<SocketAddr>,
    },
    /// Of a host: too long for a QR code, its code is told over the network, all
    /// but the secret.
    Host {
        /// The secret.
        secret: Zeroizing<[u8; SECRET]>,
        /// The SHA-256 of the whole code, which names it.
        hash: [u8; 32],
        /// The addresses of the host, the best one first.
        addrs: Vec<SocketAddr>,
    },
    /// Of a host, for a device that meets it over the server of the group.
    Invite(Invite),
}

/// An invitation (docs/bus-joining.md, "From another network"). All of it is
/// secret: whoever has it may ask to join, and may use the server.
#[derive(Clone, PartialEq, Eq)]
pub struct Invite {
    /// The secret of the host's code, and the SHA-256 of the whole code.
    pub(crate) secret: Zeroizing<[u8; SECRET]>,
    pub(crate) hash: [u8; 32],
    /// The door: a mailbox that the host opened for this invitation alone.
    pub(crate) name: Name,
    pub(crate) token: Token,
    /// The key of the wrapper of what goes there.
    pub(crate) key: Token,
    /// How many packets the server keeps of one thing.
    pub(crate) packets: u8,
    /// Until when it is good, in seconds since 1970 by the clock of the host.
    pub(crate) until: u32,
    /// The server of the group, and how often the group changed it.
    pub server: Address,
    pub(crate) changes: u32,
}

impl Invite {
    /// Reads the invitation that a person has: the errors say what to ask for.
    pub fn read(text: &str, wall: u64) -> Result<Invite, Error> {
        let other = Error::Rule { code: "join/not_invite", message: "This is not an invitation of CBB." };
        match Link::read(text) {
            Ok(Link::Invite(i)) => i.left(wall).map(|_| i),
            Ok(Link::Joiner { .. } | Link::Host { .. }) => Err(other),
            Err(e) => Err(if e == unread() { other } else { e }),
        }
    }

    /// The door as a sender knows a mailbox.
    pub(crate) fn card(&self) -> Card {
        Card {
            number: 0,
            address: self.server.clone(),
            changes: self.changes.into(),
            name: self.name,
            token: self.token.clone(),
            next: (self.name, self.token.clone()),
            packets: self.packets.into(),
            key: self.key.clone(),
            push: Zeroizing::default(),
        }
    }

    /// How long it is still good by the clock of this device, `wall` milliseconds
    /// after 1970. A clock may go a little wrong; one that is far off reaches no
    /// server either.
    pub(crate) fn left(&self, wall: u64) -> Result<u64, Error> {
        let left = (u64::from(self.until) * 1000).saturating_add(CLOCKS_MS).saturating_sub(wall);
        let most = u64::from(INVITE_MAX_S) * 1000;
        if left > 0 { Ok(left.min(most)) } else { Err(ENDED) }
    }

    fn encode(&self) -> Zeroizing<Vec<u8>> {
        let mut b = Zeroizing::new(Vec::with_capacity(MAX_LINK));
        b.push(VERSION);
        for part in [self.secret.as_slice(), &self.hash, &self.name.0, self.token.as_slice(), self.key.as_slice()] {
            b.extend_from_slice(part);
        }
        b.push(self.packets);
        b.extend_from_slice(&self.until.to_be_bytes());
        b.extend_from_slice(&self.changes.to_be_bytes());
        // The project's server goes without saying.
        if self.server != Address::project() {
            b.extend_from_slice(Zeroizing::new(self.server.link()).as_bytes());
        }
        b
    }

    /// What follows the version.
    fn decode(b: &[u8]) -> Option<Invite> {
        let (secret, b) = b.split_first_chunk::<SECRET>()?;
        let (hash, b) = b.split_first_chunk::<32>()?;
        let (name, b) = b.split_first_chunk::<32>()?;
        let (token, b) = b.split_first_chunk::<32>()?;
        let (key, b) = b.split_first_chunk::<32>()?;
        let ([packets], b) = b.split_first_chunk::<1>()?;
        let (until, b) = b.split_first_chunk::<4>()?;
        let (changes, server) = b.split_first_chunk::<4>()?;
        let server = match server {
            [] => Address::project(),
            link => Address::from_link(core::str::from_utf8(link).ok()?).ok()?,
        };
        Some(Invite {
            secret: Zeroizing::new(*secret),
            hash: *hash,
            name: Name(*name),
            token: Zeroizing::new(*token),
            key: Zeroizing::new(*key),
            packets: Some(*packets).filter(|p| *p > 0)?,
            until: u32::from_be_bytes(*until),
            server,
            changes: u32::from_be_bytes(*changes),
        })
    }
}

/// The person showed or typed something else than a code of CBB.
fn unread() -> Error {
    Error::Rule { code: "join/not_code", message: "This is not a code of CBB." }
}

impl Link {
    /// The link of the code `code` that a host made.
    pub(crate) fn host(code: &[u8], addrs: Vec<SocketAddr>) -> Result<Link, Error> {
        let (secret, hash) = split(code)?;
        Ok(Link::Host { secret, hash, addrs })
    }

    /// The line of the QR code.
    pub fn text(&self) -> Zeroizing<String> {
        let mut bytes = Zeroizing::new(Vec::from([VERSION]));
        let (start, addrs) = match self {
            Link::Invite(i) => return line(INVITE, &i.encode()),
            Link::Joiner { code, addrs } => {
                // A code of the bus from a new device has less than 256 bytes.
                bytes.push(u8::try_from(code.len()).unwrap_or(u8::MAX));
                bytes.extend_from_slice(code);
                (if addrs.is_empty() { WATCH } else { JOINER }, addrs)
            }
            Link::Host { secret, hash, addrs } => {
                bytes.extend_from_slice(secret.as_slice());
                bytes.extend_from_slice(hash);
                (PAIR, addrs)
            }
        };
        for a in addrs.iter().take(MAX_ADDRS) {
            match a.ip() {
                IpAddr::V4(ip) => {
                    bytes.push(4);
                    bytes.extend_from_slice(&ip.octets());
                }
                IpAddr::V6(ip) => {
                    bytes.push(6);
                    bytes.extend_from_slice(&ip.octets());
                }
            }
            bytes.extend_from_slice(&a.port().to_be_bytes());
        }
        line(start, &bytes)
    }

    /// Whether a new device made it: the host takes no other one.
    pub(crate) fn is_joiner(&self) -> Result<(), Error> {
        let message = "This is the code of a group. Scan it with the new device.";
        let joiner = matches!(self, Link::Joiner { .. });
        if joiner { Ok(()) } else { Err(Error::Rule { code: "join/group_code", message }) }
    }

    /// Whether the host reaches the new device when an admin brings its code: only
    /// the app at the host itself carries a connection to one without an address.
    pub(crate) fn has_place(&self) -> Result<(), Error> {
        let watch = matches!(self, Link::Joiner { addrs, .. } if addrs.is_empty());
        let message = "Only the main device adds a watch.";
        if watch { Err(Error::Rule { code: "join/watch_main", message }) } else { Ok(()) }
    }

    /// The device whose code `line` is, when an app has to carry the connection
    /// to it: the key, which the device itself named there. None for every other
    /// line.
    pub fn watch(line: &str) -> Option<DeviceId> {
        let Ok(Link::Joiner { code, addrs }) = Link::read(line) else { return None };
        // The bus has nothing after it in a code of this kind.
        let named = code.get(DEVICE_AT).filter(|_| addrs.is_empty() && code.len() == DEVICE_AT.end)?;
        DeviceId::from_reference(named)
    }

    /// Reads the line of a QR code.
    pub fn read(text: &str) -> Result<Link, Error> {
        let text = text.trim();
        let starts = [JOINER, WATCH, PAIR, INVITE];
        let (start, rest) = starts.iter().find_map(|s| Some((*s, text.strip_prefix(s)?))).ok_or_else(unread)?;
        if text.len() > MAX_LINK {
            return Err(unread());
        }
        let bytes = Zeroizing::new(URL_SAFE_NO_PAD.decode(rest).map_err(|_| unread())?);
        let (version, rest) = bytes.split_first().ok_or_else(unread)?;
        if *version != VERSION {
            let message = "This code is of a newer version of CBB. Update CBB on this device.";
            return Err(Error::Rule { code: "join/newer", message });
        }
        if start == INVITE {
            return Invite::decode(rest).map(Link::Invite).ok_or_else(unread);
        }
        if start == JOINER || start == WATCH {
            let (length, rest) = rest.split_first().ok_or_else(unread)?;
            let (code, rest) = rest.split_at_checked(usize::from(*length)).ok_or_else(unread)?;
            let addrs = addrs(rest)?;
            if start == WATCH && !addrs.is_empty() {
                return Err(unread());
            }
            return Ok(Link::Joiner { code: Zeroizing::new(code.to_vec()), addrs });
        }
        let (secret, rest) = rest.split_first_chunk::<SECRET>().ok_or_else(unread)?;
        let (hash, rest) = rest.split_first_chunk().ok_or_else(unread)?;
        Ok(Link::Host { secret: Zeroizing::new(*secret), hash: *hash, addrs: addrs(rest)? })
    }
}

/// What a link has of the whole `code` of a host: its secret and its hash.
pub(crate) fn split(code: &[u8]) -> Result<(Zeroizing<[u8; SECRET]>, [u8; 32]), Error> {
    let secret = code.get(SECRET_AT).and_then(|s| <[u8; SECRET]>::try_from(s).ok());
    Ok((Zeroizing::new(secret.ok_or(Error::Broken("join/code"))?), sha256(code)))
}

fn line(start: &str, bytes: &[u8]) -> Zeroizing<String> {
    let mut text = Zeroizing::new(String::with_capacity(MAX_LINK));
    text.push_str(start);
    URL_SAFE_NO_PAD.encode_string(bytes, &mut text);
    text
}

fn addrs(mut rest: &[u8]) -> Result<Vec<SocketAddr>, Error> {
    let mut all = Vec::new();
    while let Some((kind, after)) = rest.split_first() {
        let (ip, after) = match kind {
            4 => after.split_first_chunk::<4>().map(|(ip, r)| (IpAddr::V4(Ipv4Addr::from(*ip)), r)),
            6 => after.split_first_chunk::<16>().map(|(ip, r)| (IpAddr::V6(Ipv6Addr::from(*ip)), r)),
            _ => None,
        }
        .ok_or_else(unread)?;
        let (port, after) = after.split_first_chunk().ok_or_else(unread)?;
        if all.len() >= MAX_ADDRS {
            return Err(unread());
        }
        all.push(SocketAddr::new(ip, u16::from_be_bytes(*port)));
        rest = after;
    }
    Ok(all)
}

/// The digits as a person typed them, without what is there for the eye.
pub(crate) fn typed(digits: &str) -> Result<Zeroizing<Vec<u8>>, Error> {
    let kept = Zeroizing::new(digits.chars().filter(|c| !matches!(c, ' ' | '-' | '\u{a0}')).collect::<String>());
    let ascii: Option<Vec<u8>> = kept.chars().map(ascii_digit).collect();
    let ascii = ascii.map(Zeroizing::new).filter(|d| (1..=MAX_DIGITS).contains(&d.len()));
    ascii.ok_or(NO_DIGITS)
}

/// The digit `c` as ASCII has it. A keyboard for Arabic, Persian or Hindi may
/// write the digits of its own script.
fn ascii_digit(c: char) -> Option<u8> {
    let starts = [0x30, 0x660, 0x6f0, 0x966];
    let digit = starts.iter().find_map(|s| u32::from(c).checked_sub(*s).filter(|d| *d < 10));
    digit.and_then(|d| u8::try_from(d).ok()).map(|d| b'0'.saturating_add(d))
}

/// What was typed cannot be the digits of a device: it has another length, or it
/// is a number like 12345678, which no device shows.
pub(crate) const NO_DIGITS: Error =
    Error::Rule { code: "join/digits", message: "These are not the digits of a new device. Type all that it shows." };

/// The name a new device gave itself, as the person is asked about it.
/// Anybody may have written it: what a list must not show goes, and what is
/// left has the length of a name.
pub(crate) fn clean(name: &str) -> String {
    let mut clean = String::new();
    for c in name.trim().chars().filter(|c| !is_hidden(*c)) {
        if clean.len().saturating_add(c.len_utf8()) > 64 {
            break;
        }
        clean.push(c);
    }
    if device_ok(&clean) { clean } else { String::from("?") }
}

/// What the two say beside the messages of the bus, whose first byte is its
/// version and never 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Word {
    /// The host has the code that the new device showed: its SHA-256.
    Code([u8; 32]),
    /// The host has digits, and looks for the device they are of.
    Digits,
    /// The new device wants the code of the host with this SHA-256.
    Ask([u8; 32]),
    /// That code, with zeros in place of the secret.
    Rest(Vec<u8>),
    /// The digits are not those of this new device.
    Wrong,
    /// The host does not admit this new device.
    Refused,
    /// What the new device is, right before its answer to the host.
    Says(Says),
    /// The digits of this new device are of no more use: another host tried
    /// them, or their time is over.
    Spent,
    /// Another device used the invitation.
    Used,
}

impl Word {
    pub(crate) fn encode(&self) -> Vec<u8> {
        let says;
        let (kind, rest): (u8, &[u8]) = match self {
            Word::Code(hash) => (1, hash),
            Word::Digits => (2, &[]),
            Word::Ask(hash) => (3, hash),
            Word::Rest(code) => (4, code),
            Word::Wrong => (5, &[]),
            Word::Refused => (6, &[]),
            Word::Says(s) => {
                says = [s.key.number(), s.kind.number()];
                (7, &says)
            }
            Word::Spent => (8, &[]),
            Word::Used => (9, &[]),
        };
        [&[0, kind], rest].concat()
    }

    /// None for a message of the bus and for a word nobody knows.
    pub(crate) fn decode(message: &[u8]) -> Option<Word> {
        let (head, rest) = message.split_first_chunk::<2>()?;
        match (head, rest) {
            ([0, 1], hash) => hash.try_into().ok().map(Word::Code),
            ([0, 2], []) => Some(Word::Digits),
            ([0, 3], hash) => hash.try_into().ok().map(Word::Ask),
            ([0, 4], code) => Some(Word::Rest(code.to_vec())),
            ([0, 5], []) => Some(Word::Wrong),
            ([0, 6], []) => Some(Word::Refused),
            ([0, 8], []) => Some(Word::Spent),
            ([0, 9], []) => Some(Word::Used),
            // What a later version names is nothing this one knows.
            ([0, 7], [key, kind]) => Some(Word::Says(Says {
                key: KeyPlace::from_number(*key).unwrap_or_default(),
                kind: DeviceKind::from_number(*kind).unwrap_or_default(),
            })),
            _ => None,
        }
    }
}

/// Whether the message is a word of the door, known or not, and none of the
/// bus.
pub(crate) fn is_word(message: &[u8]) -> bool {
    message.first() == Some(&0)
}

fn is_one_of(message: &[u8], kinds: &[MessageKind]) -> bool {
    MessageKind::of_message(message).is_some_and(|k| kinds.contains(&k))
}

/// Whether `message` begins the joining of a new device: everybody at its door
/// gets it.
pub(crate) fn hails(message: &[u8]) -> bool {
    is_one_of(message, &[MessageKind::NewDeviceAnnouncement, MessageKind::ShortCodeAnnouncement])
}

/// Whether `message` is the answer of a new device to the host, after which the
/// host shows that it knows the code.
pub(crate) fn is_answer(message: &[u8]) -> bool {
    is_one_of(message, &[MessageKind::BootstrapDeviceAnnouncement, MessageKind::ShortCodeDeviceAnnouncement])
}

/// How far a joining is, on the host or on the new device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// On the host: `device` has the code of this group, and the person
    /// decides about it. It calls itself `name`.
    Asks {
        /// The new device.
        device: DeviceId,
        /// Its own name for itself.
        name: String,
        /// What else it says of itself. Nothing proves it.
        says: Says,
        /// The admin that brought its code; None when the person at the host has
        /// it from the device itself.
        by: Option<DeviceId>,
    },
    /// On the new device: the host knows it, and the person there decides.
    Waits,
    /// The digits typed on the host are not those of the new device, on both.
    /// The person has the new device show other ones: the bus takes no second
    /// try with these. Nothing proves this word, so the device does nothing by
    /// it but tell the person.
    Wrong,
    /// Nobody came in with the digits of this new device, and they are over: the
    /// person has it show other ones. Its QR code is still good.
    Digits(Over),
    /// The code is over, and nobody came in with it. The person makes or types
    /// another one.
    Over(Over),
    /// On the new device: the person at the host refused it.
    Refused,
    /// The device is in the group and has all it needs; on the new device
    /// itself this is its own ID.
    In(DeviceId),
}

/// Why a code is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Over {
    /// Its time passed.
    Late,
    /// The digits were wrong too many times.
    Tried,
    /// The other device went away in the middle of it.
    Lost,
    /// The host could not save the request of the new device.
    Unsaved,
    /// On a new device with an invitation: another one came with it before.
    Used,
    /// The same: the server has no such door any more, so the host closed it.
    Closed,
    /// On the host: the group is closed, so nobody comes into it.
    Ended,
}

#[cfg(test)]
mod tests;
