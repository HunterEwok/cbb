// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The messages of the bus as a server carries them (docs/bus-exchange.md, "Over a
//! server"): each packet goes as it is in a unit of its own, under a wrapper with
//! the key of the receiver's card.
//!
//! The wrapper hides from the server whose messages they are, and which. It proves
//! nothing: every device of the group has the key. Who sent a message and what is
//! in it, the bus says.
//!
//! Short messages that leave together share a unit. One that is longer than a unit,
//! such as the announcement of a session, goes in shares, and the receiver gives the
//! bus nothing of it before it has them all.

use alloc::boxed::Box;
use alloc::string::ToString;
use alloc::vec::Vec;

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::card::Card;
use crate::bus::error::Error;
use crate::bus::limits::{HALF_MS, HALVES, SHARES};
use crate::mailbox::names::Token;
use crate::mailbox::unit::{UNIT, UNITS_MAX, filled};

/// The version of the wrapper, its first byte.
const VERSION: u8 = 2;
const SALT: usize = 32;
/// The key and the nonce of one unit.
const DERIVED: usize = 32 + 12;
const INFO: &[u8] = b"cbb mailbox unit";
/// The mark of the seal.
const MARK: usize = 16;

/// What a unit seals: the sender, what kind of unit it is, and its content.
const INSIDE: usize = UNIT - 1 - SALT - MARK;
const CONTENT: usize = INSIDE - 32 - 1;
/// The kinds: records, or a share of some.
const WHOLE: u8 = 0;
const PART: u8 = 1;
/// The head of a share: which thing it is of, its place, and how many there are.
const HEAD: usize = 8 + 1 + 1;
const SHARE: usize = CONTENT - HEAD;

/// A record is its kind, its length and its bytes. Zeros follow the last one.
const MESSAGE: u8 = 1;
const CARD: u8 = 2;
const RECORD: usize = 1 + 4;

/// At most how many units a message of `length` bytes needs.
pub fn units(length: usize) -> u64 {
    let record = length.saturating_add(RECORD);
    if record <= CONTENT { 1 } else { u64::try_from(record.div_ceil(SHARE)).unwrap_or(u64::MAX) }
}

/// Wraps `messages` of `from` in units for the mailbox of `to`, one after another.
/// `mine` is the card of the sender, for a receiver that does not know it. Empty
/// units follow what is `kept` there. None when the mailbox does not take so many.
pub fn wrap(
    to: &Card,
    from: DeviceId,
    mine: Option<&Card>,
    messages: &[Vec<u8>],
    kept: bool,
) -> Result<Option<Vec<u8>>, Error> {
    let random = |b: &mut [u8]| crate::random::fill(b).map_err(|e| Error::Random(e.to_string()));
    let mine = mine.map(Card::encode);
    let all = mine.iter().map(|c| (CARD, c.as_slice())).chain(messages.iter().map(|m| (MESSAGE, m.as_slice())));
    // The kind and the content of each unit.
    let mut plain: Vec<(u8, Zeroizing<Vec<u8>>)> = Vec::new();
    let mut now = Zeroizing::new(Vec::new());
    for (kind, bytes) in all {
        let length = bytes.len().saturating_add(RECORD);
        if length <= CONTENT && now.len().saturating_add(length) > CONTENT {
            plain.push((WHOLE, core::mem::take(&mut now)));
        }
        now.push(kind);
        now.extend_from_slice(&u32::try_from(bytes.len()).unwrap_or(u32::MAX).to_be_bytes());
        now.extend_from_slice(bytes);
        if now.len() > CONTENT {
            let mut thing = [0; 8];
            random(&mut thing)?;
            let long = core::mem::take(&mut now);
            let (Ok(count), true) = (u8::try_from(long.len().div_ceil(SHARE)), long.len() <= SHARE * SHARES) else {
                return Ok(None);
            };
            for (at, share) in (0..count).zip(long.chunks(SHARE)) {
                plain.push((PART, Zeroizing::new([&thing[..], &[at, count], share].concat())));
            }
        }
    }
    if !now.is_empty() {
        plain.push((WHOLE, now));
    }
    let n = u64::try_from(plain.len()).unwrap_or(u64::MAX);
    let n = if kept { filled(n, to.packets) } else { Some(n).filter(|n| *n <= UNITS_MAX) };
    let Some(n) = n.and_then(|n| usize::try_from(n).ok()) else { return Ok(None) };
    plain.resize(n, (WHOLE, Zeroizing::default()));
    let mut out = Vec::with_capacity(n.saturating_mul(UNIT));
    for (kind, content) in plain {
        let mut inside = Zeroizing::new(Vec::with_capacity(INSIDE));
        inside.extend_from_slice(&from.0);
        inside.push(kind);
        inside.extend_from_slice(&content);
        inside.resize(INSIDE, 0);
        let mut salt = [0; SALT];
        random(&mut salt)?;
        let (cipher, nonce) = keys(&to.key, &salt);
        // It fails for a message of 256 GiB only.
        let Ok(sealed) = cipher.encrypt(&nonce, Payload { msg: &inside, aad: &[VERSION] }) else { return Ok(None) };
        out.push(VERSION);
        out.extend_from_slice(&salt);
        out.extend(sealed);
    }
    Ok(Some(out))
}

fn keys(key: &Token, salt: &[u8]) -> (ChaCha20Poly1305, Nonce) {
    let mut out = Zeroizing::new([0; DERIVED]);
    // It fails for more than 255 hashes only.
    let _ = Hkdf::<Sha256>::new(Some(salt), key.as_slice()).expand(INFO, out.as_mut_slice());
    let mut k = Zeroizing::new([0; 32]);
    let mut n = [0; 12];
    for (to, from) in k.iter_mut().chain(n.iter_mut()).zip(out.iter()) {
        *to = *from;
    }
    (ChaCha20Poly1305::new(&Key::from(*k)), Nonce::from(n))
}

/// What a unit brought. Any device of the group can have made it, so it only says
/// where to look: the bus proves the rest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// Who sent it, as it says.
    pub from: DeviceId,
    /// The card of that device.
    pub card: Option<Card>,
    /// The messages of the bus, in their order; an empty unit has none.
    pub messages: Vec<Vec<u8>>,
}

/// What came of a unit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opened {
    /// All of what it brought is there.
    Item(Box<Item>),
    /// The other shares of a thing are still on their way.
    Waits,
    /// It is for another key, or of another form.
    Unread,
}

/// A thing whose shares did not all come yet.
struct Half {
    from: DeviceId,
    thing: [u8; 8],
    shares: Vec<Option<Zeroizing<Vec<u8>>>>,
    /// When the last share came.
    last: u64,
}

/// Opens the units of this device's mailbox, and holds what came of things in shares.
#[derive(Default)]
pub struct Units {
    halves: Vec<Half>,
}

impl Units {
    /// Drops what waited for its other shares for too long.
    pub fn sweep(&mut self, now: u64) {
        self.halves.retain(|h| now < h.last.saturating_add(HALF_MS));
    }

    /// Opens a unit with the key of this device's own card.
    pub fn open(&mut self, now: u64, key: &Token, unit: &[u8]) -> Opened {
        self.read(now, key, unit).unwrap_or(Opened::Unread)
    }

    fn read(&mut self, now: u64, key: &Token, unit: &[u8]) -> Option<Opened> {
        let (version, rest) = unit.split_first().filter(|_| unit.len() == UNIT)?;
        let (salt, sealed) = rest.split_at_checked(SALT)?;
        if *version != VERSION {
            return None;
        }
        let (cipher, nonce) = keys(key, salt);
        let inside = Zeroizing::new(cipher.decrypt(&nonce, Payload { msg: sealed, aad: &[VERSION] }).ok()?);
        let (from, rest) = inside.split_first_chunk::<32>()?;
        let from = DeviceId(*from);
        match rest.split_first()? {
            (&WHOLE, records) => item(from, records).map(|i| Opened::Item(i.into())),
            (&PART, rest) => {
                let (thing, rest) = rest.split_first_chunk::<8>()?;
                let ([at, count], share) = rest.split_first_chunk::<2>()?;
                self.share(now, from, *thing, usize::from(*at), usize::from(*count), share)
            }
            _ => None,
        }
    }

    /// Takes a share. Whoever is in the group can send one that nothing follows, so
    /// few things wait, and of two devices the one with more of them gives way.
    fn share(
        &mut self,
        now: u64,
        from: DeviceId,
        thing: [u8; 8],
        at: usize,
        count: usize,
        share: &[u8],
    ) -> Option<Opened> {
        if count > SHARES || at >= count {
            return None;
        }
        let place = match self.halves.iter().position(|h| h.from == from && h.thing == thing) {
            Some(i) => i,
            None => {
                if self.halves.len() >= HALVES {
                    let of = |d: DeviceId| self.halves.iter().filter(|h| h.from == d).count();
                    let most = self.halves.iter().map(|h| of(h.from)).max()?;
                    let first = self.halves.iter().position(|h| of(h.from) == most)?;
                    self.halves.remove(first);
                }
                self.halves.push(Half { from, thing, shares: alloc::vec![None; count], last: now });
                self.halves.len().checked_sub(1)?
            }
        };
        let half = self.halves.get_mut(place).filter(|h| h.shares.len() == count)?;
        half.last = now;
        half.shares.get_mut(at)?.get_or_insert_with(|| Zeroizing::new(share.to_vec()));
        if half.shares.iter().any(Option::is_none) {
            return Some(Opened::Waits);
        }
        let half = self.halves.remove(place);
        let mut records = Zeroizing::new(Vec::with_capacity(count.saturating_mul(SHARE)));
        half.shares.iter().flatten().for_each(|s| records.extend_from_slice(s));
        item(from, &records).map(|i| Opened::Item(i.into()))
    }
}

/// Reads records up to the zeros, or to the end.
fn item(from: DeviceId, mut rest: &[u8]) -> Option<Item> {
    let mut item = Item { from, card: None, messages: Vec::new() };
    while let Some((&kind, after)) = rest.split_first().filter(|(kind, _)| **kind != 0) {
        let (length, after) = after.split_first_chunk::<4>()?;
        let (bytes, after) = after.split_at_checked(usize::try_from(u32::from_be_bytes(*length)).ok()?)?;
        match kind {
            MESSAGE => item.messages.push(bytes.to_vec()),
            CARD => item.card = Some(Card::read(bytes)?),
            _ => return None,
        }
        rest = after;
    }
    Some(item)
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;
    use crate::bus::card::tests::card;

    const FROM: DeviceId = DeviceId([5; 32]);
    /// A full data packet, the packet before the first one, and the longest line.
    const DATA: usize = 1073;
    const SETUP: usize = 50;
    const LINE: usize = 3174;

    fn message(n: u8, length: usize) -> Vec<u8> {
        vec![n; length]
    }

    fn wrapped(to: &Card, mine: Option<&Card>, messages: &[Vec<u8>], kept: bool) -> Option<Vec<u8>> {
        wrap(to, FROM, mine, messages, kept).unwrap()
    }

    fn transfer(packets: usize) -> Vec<Vec<u8>> {
        let data = (0..packets).map(|n| message(n as u8 + 1, DATA));
        [message(200, SETUP)].into_iter().chain(data).collect()
    }

    /// What the units bring to a device with this key, one after another.
    fn come(to: &Card, units: &[u8]) -> Vec<Opened> {
        let mut u = Units::default();
        units.chunks(UNIT).map(|one| u.open(0, &to.key, one)).collect()
    }

    fn messages(came: &[Opened]) -> Vec<Vec<u8>> {
        came.iter()
            .flat_map(|o| match o {
                Opened::Item(i) => i.messages.clone(),
                Opened::Waits => Vec::new(),
                Opened::Unread => panic!("a unit does not open"),
            })
            .collect()
    }

    #[test]
    fn the_messages_come_as_they_are() {
        let to = card(1, 64);
        for sent in
            [transfer(1), transfer(64), vec![message(9, 40_000)], [vec![message(8, LINE)], transfer(3)].concat()]
        {
            for mine in [None, Some(card(2, 128))] {
                let units = wrapped(&to, mine.as_ref(), &sent, true).unwrap();
                let came = come(&to, &units);
                assert_eq!(messages(&came), sent);
                let named: Vec<_> =
                    came.iter().filter_map(|o| if let Opened::Item(i) = o { i.card.clone() } else { None }).collect();
                assert_eq!(named, Vec::from_iter(mine));
            }
        }
    }

    /// A word is one unit, a transfer has as many as it has data packets, and the
    /// longest line with the longest card fits beside the longest transfer.
    #[test]
    fn a_transfer_has_a_unit_for_each_packet() {
        let n =
            |to: &Card, mine: Option<&Card>, m: &[Vec<u8>], kept| wrapped(to, mine, m, kept).map(|u| u.len() / UNIT);
        let long = Card { push: Zeroizing::new(vec![6; 512]), ..card(2, 64) };
        for packets in [1, 16, 64, 128] {
            let to = card(1, packets as u64);
            assert_eq!(n(&to, None, &transfer(packets), true), Some(packets));
            assert_eq!(n(&to, None, &transfer(packets), false), Some(packets));
            let line = [vec![message(8, LINE)], transfer(packets)].concat();
            assert_eq!(n(&to, Some(&long), &line, true), Some(packets + 4));
            assert_eq!(n(&to, None, &transfer(packets + 5), true), None, "it is longer than the mailbox takes");
        }
        let to = card(1, 64);
        assert_eq!(n(&to, None, &transfer(5), true), Some(8), "empty units follow what lies there");
        assert_eq!(n(&to, None, &transfer(5), false), Some(5), "and nothing that is passed on");
        assert_eq!(n(&to, None, &transfer(100), false), Some(100), "its limit is for what lies there");
        assert_eq!(n(&to, None, &transfer(133), false), None);
        assert_eq!(n(&to, Some(&long), &[message(1, 6642)], false), Some(7));
        assert_eq!(n(&to, Some(&card(2, 64)), &[message(1, 6642)], false), Some(6));
        for length in [1, 1193, 1194, 6642, 131_072] {
            let found = n(&to, None, &[message(1, length)], false).unwrap() as u64;
            assert_eq!(found, units(length), "{length}");
        }
        assert_eq!(n(&to, None, &[message(1, SHARE * SHARES)], false), None, "more shares than the limit");
    }

    #[test]
    fn a_changed_unit_does_not_open() {
        let to = card(1, 64);
        let unit = wrapped(&to, None, &[message(1, 9)], true).unwrap();
        assert_eq!(come(&card(2, 64), &unit), [Opened::Unread], "the key of another card");
        for at in [0, 1, 40, UNIT - 1] {
            let mut other = unit.clone();
            other[at] ^= 1;
            assert_eq!(come(&to, &other), [Opened::Unread], "{at}");
        }
        assert_eq!(come(&to, &unit[..UNIT - 1]), [Opened::Unread]);
        assert_ne!(wrapped(&to, None, &[message(1, 9)], true).unwrap(), unit, "none is like another");
    }

    /// Whatever the shares come like, the bus gets the message whole or not at all.
    #[test]
    fn a_long_message_comes_whole_or_not_at_all() {
        let to = card(1, 64);
        let units = |n: u8| wrapped(&to, None, &[message(n, 5000)], false).unwrap();
        let (one, two) = (units(1), units(2));
        let (one, two): (Vec<_>, Vec<_>) = (one.chunks(UNIT).collect(), two.chunks(UNIT).collect());
        assert_eq!(one.len(), 5);
        let whole = |n| Opened::Item(Item { from: FROM, card: None, messages: vec![message(n, 5000)] }.into());
        let mut u = Units::default();
        let mut open = |now, unit: &[u8]| u.open(now, &to.key, unit);
        // Mixed with another one, backwards, and twice.
        for unit in [one[4], two[0], one[3], one[3], two[1], one[2], one[1], two[2], two[3]] {
            assert_eq!(open(0, unit), Opened::Waits);
        }
        assert_eq!([open(0, one[0]), open(0, two[4])], [whole(1), whole(2)]);
        // One share is lost: nothing comes of the rest, and later it is gone.
        one.iter().skip(1).for_each(|unit| assert_eq!(open(0, unit), Opened::Waits));
        u.sweep(HALF_MS - 1);
        assert_eq!(u.halves.len(), 1);
        u.sweep(HALF_MS);
        assert_eq!(u.halves.len(), 0);
        assert_eq!(u.open(HALF_MS, &to.key, one[0]), Opened::Waits);
    }

    /// Shares that nothing follows, of a device that fills the places with them, do
    /// not push out what another one sends.
    #[test]
    fn foreign_shares_take_few_places() {
        let to = card(1, 64);
        let mut u = Units::default();
        let long = |from: u8| wrap(&to, DeviceId([from; 32]), None, &[message(from, 3000)], false).unwrap().unwrap();
        let mine = long(1);
        assert_eq!(u.open(0, &to.key, &mine[..UNIT]), Opened::Waits);
        for _ in 0..3 * HALVES {
            assert_eq!(u.open(0, &to.key, &long(2)[..UNIT]), Opened::Waits);
            assert!(u.halves.len() <= HALVES);
        }
        assert_eq!(u.open(0, &to.key, &mine[UNIT..2 * UNIT]), Opened::Waits);
        assert!(matches!(u.open(0, &to.key, &mine[2 * UNIT..]), Opened::Item(i) if i.messages == [message(1, 3000)]));
        // The same thing under another name is another thing.
        let (a, b) = (long(3), long(3));
        let mut u = Units::default();
        for unit in [&a[..UNIT], &b[UNIT..2 * UNIT], &b[2 * UNIT..]] {
            assert_eq!(u.open(0, &to.key, unit), Opened::Waits);
        }
    }

    #[test]
    fn a_share_of_no_form_is_refused() {
        let mut u = Units::default();
        let most = SHARES;
        for (at, count) in [(0, 0), (1, 1), (0, most + 1), (most, most)] {
            assert_eq!(u.share(0, FROM, [1; 8], at, count, &[0; SHARE]), None, "{at} of {count}");
        }
        assert_eq!(u.share(0, FROM, [1; 8], 0, 2, &[0; SHARE]), Some(Opened::Waits));
        assert_eq!(u.share(0, FROM, [1; 8], 1, 3, &[0; SHARE]), None, "the number of shares does not change");
        assert_eq!(item(FROM, &[MESSAGE, 0, 0, 0, 9, 1]), None, "a record longer than what is there");
        assert_eq!(item(FROM, &[7, 0, 0, 0, 0]), None, "a kind of record that nobody knows");
        assert_eq!(item(FROM, &[]), Some(Item { from: FROM, card: None, messages: vec![] }));
    }
}
