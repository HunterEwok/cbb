// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The way over the internet, as a device keeps it: whether it uses that way,
//! the secret of its own mailbox, and the hubs of the group; on a hub, what
//! it gives the others (docs/bus-group.md, "The hub"). The connections are
//! the engine's (docs/mailbox-client.md).

use alloc::collections::BTreeMap;
use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::card::Card;
use crate::bus::error::Error;
use crate::bus::local::DAY_MS;
use crate::cbor::{self, Value};
use crate::mailbox::address::Address;
use crate::mailbox::ask::Owner;
use crate::mailbox::names::{Token, hash};
use crate::mailbox::tiers::Tier;

/// The most hubs that a device knows. For one more it forgets the one that it
/// heard of the longest ago.
pub const MAX_HUBS: usize = 16;
/// How long a hub is known that says nothing any more.
const KNOWN_MS: u64 = 35 * DAY_MS;

/// A hub, as it tells the others of itself.
#[derive(Clone, PartialEq, Eq)]
pub struct Hub {
    /// Where its server is.
    pub address: Address,
    /// What opens a mailbox there.
    pub entry: Token,
}

impl fmt::Debug for Hub {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Hub(..)")
    }
}

impl Hub {
    /// The hub of its two fields: the link, in its one spelling, and the
    /// entry.
    pub fn read(link: Option<&Value<'_>>, entry: Option<&Value<'_>>) -> Option<Hub> {
        let link = link.and_then(Value::as_text)?;
        let address = Address::from_link(link).ok().filter(|a| a.link() == link)?;
        Some(Hub { address, entry: token(entry?)? })
    }
}

fn token(v: &Value<'_>) -> Option<Token> {
    v.as_bytes().and_then(|b| b.try_into().ok()).map(Zeroizing::new)
}

/// The key under which the others wrap what they put into the mailbox of the
/// owner of `secret`.
fn wrapper(secret: &Token) -> Token {
    let mut key = Zeroizing::new([0; 32]);
    // It fails for more than 255 hashes only.
    let _ = Hkdf::<Sha256>::new(None, secret.as_slice()).expand(b"cbb mailbox card", key.as_mut_slice());
    key
}

fn random() -> Result<Token, Error> {
    let mut t = Zeroizing::new([0; 32]);
    crate::random::fill(t.as_mut_slice()).map_err(|e| Error::Random(e.to_string()))?;
    Ok(t)
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Known {
    hub: Hub,
    /// When it was last heard of, by the time of day; 0 where that is not
    /// known.
    heard: u64,
}

/// This device is a hub.
#[derive(Clone)]
struct Serves {
    entry: Token,
    /// The group state that the entry was made for: a device that is not in
    /// it never hears this one.
    state: (u16, u32),
    /// What the others hear: where the server is, and the entry that it
    /// takes. After a change of the group that is the one before, until the
    /// server has the new one.
    says: Option<Hub>,
}

/// What a device keeps of the way over the internet.
#[derive(Clone, Default)]
pub struct Away {
    on: bool,
    secret: Option<Token>,
    /// Where its mailbox was last, as the others hear of it.
    card: Option<Card>,
    hubs: BTreeMap<DeviceId, Known>,
    serves: Option<Serves>,
}

impl Away {
    /// What the record holds.
    pub fn restore(record: &[u8]) -> Result<Away, Error> {
        let v = cbor::decode(record).map_err(|_| Error::Broken("away/cbor"))?;
        let broken = || Error::Broken("away/form");
        if v.get(0).and_then(Value::as_uint) != Some(1) {
            return Err(Error::Broken("away/version"));
        }
        let mut a = Away { on: v.get(1).and_then(Value::as_uint) == Some(1), ..Away::default() };
        a.secret = v.get(2).map(|s| token(s).ok_or_else(broken)).transpose()?;
        for h in v.get(3).and_then(Value::as_array).ok_or_else(broken)? {
            let device = h.get(0).and_then(Value::as_bytes).and_then(DeviceId::from_reference).ok_or_else(broken)?;
            let hub = Hub::read(h.get(1), h.get(2)).ok_or_else(broken)?;
            a.hubs.insert(device, Known { hub, heard: h.get(3).and_then(Value::as_uint).ok_or_else(broken)? });
        }
        let card = |c: &Value<'_>| c.as_bytes().and_then(Card::read);
        a.card = v.get(4).map(|c| card(c).ok_or_else(broken)).transpose()?;
        Ok(a)
    }

    /// The record. It is secret.
    pub fn keep(&self) -> Zeroizing<Vec<u8>> {
        let links: Vec<_> = self.hubs.iter().map(|(d, k)| (d, k.hub.address.link(), k)).collect();
        let mut m = vec![(0, Value::Uint(1)), (1, Value::Uint(self.on.into()))];
        m.extend(self.secret.as_ref().map(|s| (2, Value::Bytes(s.as_slice()))));
        let hubs = links.iter().map(|(d, link, k)| {
            Value::Map(vec![
                (0, Value::Bytes(&d.0)),
                (1, Value::Text(link)),
                (2, Value::Bytes(k.hub.entry.as_slice())),
                (3, Value::Uint(k.heard)),
            ])
        });
        m.push((3, Value::Array(hubs.collect())));
        let card = self.card.as_ref().map(Card::encode);
        m.extend(card.as_ref().map(|c| (4, Value::Bytes(c))));
        Zeroizing::new(Value::Map(m).encode())
    }

    /// Whether this device uses the way over the internet.
    pub fn on(&self) -> bool {
        self.on
    }

    /// Turns it on or off. The mailbox gets its secret with the first time.
    pub fn turn(&mut self, on: bool) -> Result<(), Error> {
        if on && self.secret.is_none() {
            self.secret = Some(random()?);
        }
        self.on = on;
        Ok(())
    }

    /// The secret of this device's mailbox, while it uses this way.
    pub fn secret(&self) -> Option<&Token> {
        self.secret.as_ref().filter(|_| self.on)
    }

    /// The mailbox of this device, while it uses this way: where it was open
    /// last. The others put things there also while it sleeps.
    pub fn card(&self) -> Option<&Card> {
        self.card.as_ref().filter(|_| self.on)
    }

    /// The mailbox is open at `address`, and takes what `tier` says. False when
    /// the card says so already.
    pub fn opened(&mut self, address: &Address, tier: &Tier) -> bool {
        let Some(secret) = self.secret() else { return false };
        let putter = Owner::new(secret.clone()).putter(tier);
        let number = self.card.as_ref().map_or(0, |c| c.number);
        let card = Card {
            number,
            address: address.clone(),
            name: putter.name,
            token: putter.token,
            packets: putter.packets,
            key: wrapper(secret),
            push: self.card.as_ref().map(|c| c.push.clone()).unwrap_or_default(),
        };
        if self.card.as_ref() == Some(&card) {
            return false;
        }
        self.card = Some(Card { number: number.saturating_add(1), ..card });
        true
    }

    /// The hubs of the others that this device knows, by their devices.
    pub fn hubs(&self) -> impl Iterator<Item = (DeviceId, &Hub)> {
        self.hubs.iter().map(|(d, k)| (*d, &k.hub))
    }

    /// `device` says at the time of day `wall` that it is a hub. False when
    /// that is nothing new since a day: the record can stay as it is.
    pub fn heard(&mut self, device: DeviceId, hub: Hub, wall: Option<u64>) -> bool {
        let heard = wall.unwrap_or(0);
        if self.hubs.get(&device).is_some_and(|k| k.hub == hub && heard.saturating_sub(k.heard) < DAY_MS) {
            return false;
        }
        self.hubs.insert(device, Known { hub, heard });
        while self.hubs.len() > MAX_HUBS {
            let others = self.hubs.iter().filter(|(d, _)| **d != device);
            let Some(oldest) = others.min_by_key(|(_, k)| k.heard).map(|(d, _)| *d) else { break };
            self.hubs.remove(&oldest);
        }
        true
    }

    /// `device` is no hub, or has left. False when it was none before.
    pub fn forget(&mut self, device: DeviceId) -> bool {
        self.hubs.remove(&device).is_some()
    }

    /// Forgets the hubs that said nothing for 35 days: a removed one says
    /// nothing any more. False when there is none.
    pub fn forget_old(&mut self, wall: u64) -> bool {
        let was = self.hubs.len();
        self.hubs.retain(|_, k| k.heard == 0 || wall.saturating_sub(k.heard) < KNOWN_MS);
        self.hubs.len() != was
    }

    /// This device is a hub from now on, in the group state `state`, or is
    /// none. A hub says it to the others once its server takes the entry
    /// ([`Away::serving`]).
    pub fn serve(&mut self, on: bool, state: (u16, u32)) -> Result<(), Error> {
        self.serves = if on { Some(Serves { entry: random()?, state, says: None }) } else { None };
        Ok(())
    }

    /// The group is in the state `state`. A hub makes a new entry for each: a
    /// removed device has the old one. False when nothing changed.
    pub fn group(&mut self, state: (u16, u32)) -> Result<bool, Error> {
        let Some(s) = self.serves.as_mut().filter(|s| s.state != state) else { return Ok(false) };
        s.entry = random()?;
        s.state = state;
        Ok(true)
    }

    /// What the server of this hub gets of its entry.
    pub fn entry(&self) -> Option<[u8; 32]> {
        self.serves.as_ref().map(|s| hash(&s.entry))
    }

    /// The server at `address` takes the entry with this hash. False when
    /// that is not the present one, or nothing new.
    pub fn serving(&mut self, address: Address, entry: [u8; 32]) -> bool {
        let Some(s) = self.serves.as_mut().filter(|s| hash(&s.entry) == entry) else { return false };
        let says = Some(Hub { address, entry: s.entry.clone() });
        if s.says == says {
            return false;
        }
        s.says = says;
        true
    }

    /// What this hub tells the others; None while it is no hub, or not ready.
    pub fn says(&self) -> Option<&Hub> {
        self.serves.as_ref()?.says.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn device(n: u8) -> DeviceId {
        DeviceId([n; 32])
    }

    fn hub(n: u8) -> Hub {
        let address = Address { key: Some([n; 32]), ..Address::typed("hub.example.org:8765").unwrap() };
        Hub { address, entry: Zeroizing::new([n; 32]) }
    }

    #[test]
    fn the_record_keeps_the_switch_the_secret_and_the_hubs() {
        let mut a = Away::default();
        let again = |a: &Away| Away::restore(&a.keep()).unwrap();
        assert!(!again(&a).on() && again(&a).secret().is_none());
        a.turn(true).unwrap();
        a.heard(device(1), hub(1), Some(7));
        a.heard(device(2), Hub { address: Address { key: None, ..hub(2).address }, ..hub(2) }, None);
        a.serve(true, (1, 1)).unwrap();
        let b = again(&a);
        assert_eq!((b.on(), b.secret(), &b.hubs), (true, a.secret(), &a.hubs));
        assert!(b.says().is_none() && b.entry().is_none(), "the server starts anew with the program");
        // The mailbox stays the same when the way is off for a while.
        let secret = a.secret().cloned();
        a.turn(false).unwrap();
        assert!(a.secret().is_none() && again(&a).secret().is_none());
        a.turn(true).unwrap();
        assert_eq!(a.secret().cloned(), secret);
    }

    #[test]
    fn a_record_that_does_not_read_says_so() {
        let of = |m: Vec<(u16, Value<'_>)>| Away::restore(&Value::Map(m).encode()).err();
        assert_eq!(Away::restore(b"\xff").err(), Some(Error::Broken("away/cbor")));
        assert_eq!(of(vec![(0, Value::Uint(2))]), Some(Error::Broken("away/version")));
        let form = Some(Error::Broken("away/form"));
        assert_eq!(of(vec![(0, Value::Uint(1))]), form);
        assert_eq!(of(vec![(0, Value::Uint(1)), (2, Value::Bytes(&[1; 31])), (3, Value::Array(vec![]))]), form);
        let link = "cbb://server?addr=a%3A1";
        let hub = |device, link, entry| {
            let hub =
                [(0, Value::Bytes(device)), (1, Value::Text(link)), (2, Value::Bytes(entry)), (3, Value::Uint(0))];
            of(vec![(0, Value::Uint(1)), (3, Value::Array(vec![Value::Map(hub.into())]))])
        };
        assert_eq!(hub(&[1; 32], link, &[1; 32]), None);
        assert_eq!(hub(&[1; 31], link, &[1; 32]), form);
        assert_eq!(hub(&[1; 32], link, &[1; 31]), form);
        assert_eq!(hub(&[1; 32], "cbb://server?addr=a:1", &[1; 32]), form, "another spelling");
    }

    #[test]
    fn a_hub_that_says_nothing_for_long_is_forgotten() {
        let mut a = Away::default();
        assert!(a.heard(device(1), hub(1), Some(1)) && !a.heard(device(1), hub(1), Some(DAY_MS)), "nothing new");
        assert!(a.heard(device(2), hub(1), Some(DAY_MS)) && a.heard(device(2), hub(2), Some(DAY_MS)), "another entry");
        a.heard(device(3), hub(3), None);
        assert!(!a.forget_old(KNOWN_MS) && a.forget_old(KNOWN_MS + 1));
        assert_eq!(a.hubs().map(|(d, _)| d).collect::<Vec<_>>(), [device(2), device(3)]);
        assert!(a.forget(device(3)) && !a.forget(device(3)));
        // One more than the most: the one not heard of for the longest goes.
        for n in 10..10 + MAX_HUBS as u8 {
            a.heard(device(n), hub(n), Some(2 * DAY_MS));
        }
        assert_eq!(a.hubs().count(), MAX_HUBS);
        assert!(a.hubs().all(|(d, _)| d != device(2)));
    }

    #[test]
    fn a_hub_gives_an_entry_out_once_its_server_takes_it() {
        let mut a = Away::default();
        assert!(!a.group((1, 1)).unwrap() && a.entry().is_none());
        a.serve(true, (1, 1)).unwrap();
        let first = a.entry().unwrap();
        assert!(a.says().is_none());
        assert!(!a.serving(hub(1).address, [0; 32]), "another entry");
        assert!(a.serving(hub(1).address, first) && !a.serving(hub(1).address, first));
        let says = a.says().cloned().unwrap();
        assert_eq!((hash(&says.entry), says.address.clone()), (first, hub(1).address));
        // Another group state, another entry; the others hear of it once the
        // server has it.
        assert!(!a.group((1, 1)).unwrap() && a.group((1, 2)).unwrap());
        assert_eq!(a.says(), Some(&says));
        let second = a.entry().unwrap();
        assert_ne!(first, second);
        assert!(!a.serving(hub(1).address, first), "the server speaks of the old one");
        assert!(a.serving(hub(1).address, second));
        assert_eq!(a.says().map(|h| hash(&h.entry)), Some(second));
        a.serve(false, (1, 2)).unwrap();
        assert!(a.says().is_none() && a.entry().is_none());
        assert_eq!(alloc::format!("{:?}", hub(1)), "Hub(..)");
    }
}
