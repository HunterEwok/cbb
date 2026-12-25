// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Where a device has its mailbox, as the others of the group hear of it
//! (docs/bus-exchange.md, "Over a server").

use alloc::vec::Vec;
use core::fmt;

use zeroize::Zeroizing;

use crate::cbor::{self, Value};
use crate::mailbox::address::Address;
use crate::mailbox::ask::Putter;
use crate::mailbox::names::{Name, Token};

/// The longest card, in bytes.
pub const CARD_MAX: usize = 1024;
/// The longest push address in one, in bytes.
const PUSH_MAX: usize = 512;

/// Where the mailbox of a device is, and what a sender needs for it.
#[derive(Clone, PartialEq, Eq)]
pub struct Card {
    /// Which card of the device it is: a later one has a greater number.
    pub number: u64,
    /// The server.
    pub address: Address,
    /// The mailbox there.
    pub name: Name,
    /// What opens it for a sender.
    pub token: Token,
    /// The longest transfer that it keeps, in packets, as the server said.
    pub packets: u64,
    /// The key of the wrapper.
    pub key: Token,
    /// Where the device gets its push messages, as the push service wrote it;
    /// empty for one that gets none.
    pub push: Zeroizing<Vec<u8>>,
}

impl fmt::Debug for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Card").field("number", &self.number).field("packets", &self.packets).finish_non_exhaustive()
    }
}

impl Card {
    /// The sender that the server knows.
    pub fn putter(&self) -> Putter {
        Putter { name: self.name, token: self.token.clone(), packets: self.packets }
    }

    /// Its bytes, the same ones for the same card.
    pub fn encode(&self) -> Zeroizing<Vec<u8>> {
        let link = self.address.link();
        let mut m = Vec::from([
            (0, Value::Uint(self.number)),
            (1, Value::Text(&link)),
            (2, Value::Bytes(&self.name.0)),
            (3, Value::Bytes(self.token.as_slice())),
            (4, Value::Uint(self.packets)),
            (5, Value::Bytes(self.key.as_slice())),
        ]);
        m.extend((!self.push.is_empty()).then(|| (6, Value::Bytes(&self.push))));
        Zeroizing::new(Value::Map(m).encode())
    }

    /// The card with these bytes, and with no other ones.
    pub fn read(bytes: &[u8]) -> Option<Card> {
        if bytes.len() > CARD_MAX {
            return None;
        }
        let v = cbor::decode(bytes).ok()?;
        let hash = |key| v.get(key).and_then(Value::as_bytes)?.try_into().ok();
        let card = Card {
            number: v.get(0)?.as_uint()?,
            address: Address::from_link(v.get(1)?.as_text()?).ok()?,
            name: Name(hash(2)?),
            token: Zeroizing::new(hash(3)?),
            packets: v.get(4)?.as_uint().filter(|p| *p > 0)?,
            key: Zeroizing::new(hash(5)?),
            push: Zeroizing::new(match v.get(6) {
                Some(push) => push.as_bytes().filter(|p| p.len() <= PUSH_MAX)?.to_vec(),
                None => Vec::new(),
            }),
        };
        (card.encode().as_slice() == bytes).then_some(card)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use alloc::vec;

    use super::*;

    /// The card of a mailbox that is nowhere.
    pub(crate) fn card(n: u8, packets: u64) -> Card {
        Card {
            number: n.into(),
            address: Address::typed("hub.example.org:8765").unwrap(),
            name: Name([n; 32]),
            token: Zeroizing::new([n; 32]),
            packets,
            key: Zeroizing::new([n; 32]),
            push: Zeroizing::default(),
        }
    }

    #[test]
    fn a_card_has_one_form() {
        let c = card(1, 64);
        assert_eq!(Card::read(&c.encode()), Some(c.clone()));
        assert_eq!(Card::read(&card(1, 0).encode()), None, "it takes nothing");
        for (length, reads) in [(1, true), (PUSH_MAX, true), (PUSH_MAX + 1, false)] {
            let with = Card { push: Zeroizing::new(vec![6; length]), ..c.clone() };
            assert_eq!(Card::read(&with.encode()), reads.then_some(with), "a push address of {length} bytes");
        }
        let mut bytes = c.encode().to_vec();
        bytes.push(0);
        assert_eq!(Card::read(&bytes), None);
        assert!(!alloc::format!("{c:?}").contains("[1, 1"), "a card in the log keeps its secrets");
    }
}
