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
use crate::bus::error::Error;
use crate::bus::mark::{DeviceKind, KeyPlace, Says};
use crate::bytes::sha256;
use crate::names::{device_ok, is_hidden};

/// How long a code is good, unless the caller says otherwise, in seconds; and
/// how long the digits of a new device are.
pub const CODE_S: u32 = 300;
/// The rounds of PBKDF2 for the digits, the most the bus takes (format 8.6 of
/// the bus).
pub(crate) const ROUNDS: u32 = 100_000;
/// The most digits the bus makes.
pub(crate) const MAX_DIGITS: usize = 16;
/// How long a new device that the host knows looks for the host after their
/// connection ended, and how long the host waits for one it admitted.
pub(crate) const LOST_MS: u64 = 120_000;

/// The start of the links.
const JOINER: &str = "cbb://joiner?";
const PAIR: &str = "cbb://pair?";
/// The version of what follows, in a link of either kind.
const VERSION: u8 = 1;
/// The secret of a code the host made.
pub(crate) const SECRET: usize = 32;
/// Where a code of the bus has it: after the version, the kind and the length
/// of the group's part (format 8.1 of the bus).
pub(crate) const SECRET_AT: Range<usize> = 7..39;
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
        /// Its addresses, the best one first.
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
}

/// The person showed or typed something else than a code of CBB.
fn unread() -> Error {
    Error::Rule { code: "join/not_code", message: "This is not a code of CBB." }
}

impl Link {
    /// The link of the code `code` that a host made.
    pub(crate) fn host(code: &[u8], addrs: Vec<SocketAddr>) -> Result<Link, Error> {
        let secret = code.get(SECRET_AT).and_then(|s| <[u8; SECRET]>::try_from(s).ok());
        let secret = Zeroizing::new(secret.ok_or(Error::Broken("join/code"))?);
        Ok(Link::Host { secret, hash: sha256(code), addrs })
    }

    /// The line of the QR code.
    pub fn text(&self) -> Zeroizing<String> {
        let mut bytes = Zeroizing::new(Vec::from([VERSION]));
        let (start, addrs) = match self {
            Link::Joiner { code, addrs } => {
                // A code of the bus from a new device has less than 256 bytes.
                bytes.push(u8::try_from(code.len()).unwrap_or(u8::MAX));
                bytes.extend_from_slice(code);
                (JOINER, addrs)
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
        let mut text = Zeroizing::new(String::with_capacity(MAX_LINK));
        text.push_str(start);
        URL_SAFE_NO_PAD.encode_string(bytes.as_slice(), &mut text);
        text
    }

    /// Whether a new device made it: the host takes no other one.
    pub(crate) fn is_joiner(&self) -> Result<(), Error> {
        let message = "This is the code of a group. Scan it with the new device.";
        let joiner = matches!(self, Link::Joiner { .. });
        if joiner { Ok(()) } else { Err(Error::Rule { code: "join/group_code", message }) }
    }

    /// Reads the line of a QR code.
    pub fn read(text: &str) -> Result<Link, Error> {
        let text = text.trim();
        let (joiner, rest) = match (text.strip_prefix(JOINER), text.strip_prefix(PAIR)) {
            (Some(rest), _) => (true, rest),
            (_, Some(rest)) => (false, rest),
            _ => return Err(unread()),
        };
        if text.len() > MAX_LINK {
            return Err(unread());
        }
        let bytes = Zeroizing::new(URL_SAFE_NO_PAD.decode(rest).map_err(|_| unread())?);
        let (version, rest) = bytes.split_first().ok_or_else(unread)?;
        if *version != VERSION {
            let message = "This code is of a newer version of CBB. Update CBB on this device.";
            return Err(Error::Rule { code: "join/newer", message });
        }
        if joiner {
            let (length, rest) = rest.split_first().ok_or_else(unread)?;
            let (code, rest) = rest.split_at_checked(usize::from(*length)).ok_or_else(unread)?;
            return Ok(Link::Joiner { code: Zeroizing::new(code.to_vec()), addrs: addrs(rest)? });
        }
        let (secret, rest) = rest.split_first_chunk::<SECRET>().ok_or_else(unread)?;
        let (hash, rest) = rest.split_first_chunk().ok_or_else(unread)?;
        Ok(Link::Host { secret: Zeroizing::new(*secret), hash: *hash, addrs: addrs(rest)? })
    }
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
    message.get(2).is_some_and(|k| kinds.iter().any(|a| a.value() == *k))
}

/// Whether `message` is one that a new device says to the host while it joins.
/// Nothing else of a guest reaches the bus of the host. The content of a packet
/// is sealed, and only one with the keys of a joining opens.
pub(crate) fn is_of_new(message: &[u8]) -> bool {
    is_one_of(
        message,
        &[
            MessageKind::NewDeviceAnnouncement,
            MessageKind::BootstrapDeviceAnnouncement,
            MessageKind::ShortCodeAnnouncement,
            MessageKind::ShortCodeDeviceAnnouncement,
            MessageKind::ShortCodeDeviceConfirmation,
            MessageKind::Packet,
        ],
    )
}

/// Whether `message` is one that the host says to a new device while it joins.
pub(crate) fn is_of_host(message: &[u8]) -> bool {
    is_one_of(
        message,
        &[
            MessageKind::BootstrapHostAnnouncement,
            MessageKind::ShortCodeHostAnnouncement,
            MessageKind::ShortCodeConfirmation,
            MessageKind::Packet,
        ],
    )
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
}

#[cfg(test)]
mod tests;
