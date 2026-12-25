// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A YubiKey 5 for the tests, of this crate and of the phones' library.

use std::collections::HashMap;

use p256::elliptic_curve::sec1::ToSec1Point as _;

use super::*;

pub(super) const GENERATE: u8 = 0x47;
pub(super) const PUT_DATA: u8 = 0xdb;
pub(super) const DELETE_KEY: u8 = 0xf6;

pub(super) fn ok(mut data: Vec<u8>) -> Vec<u8> {
    data.extend_from_slice(&[0x90, 0x00]);
    data
}

pub(super) fn sw(w: u16) -> Vec<u8> {
    w.to_be_bytes().to_vec()
}

/// The serial number of a new one.
pub const SERIAL: u32 = 11_223_344;

/// A YubiKey 5 as far as cbb talks to it: GET VERSION, GET METADATA of
/// the retired slots and 9B (an empty slot answers 6A88, as firmware 5.x
/// does), the PIN, GET DATA (PRINTED needs the PIN, the certificate
/// objects do not) and PUT DATA, chained commands (CLA 10), the management
/// key's challenge and response, GENERATE in a retired slot and ECDH with
/// its key after a touch, GET SERIAL and, from 5.7 on, DELETE KEY. writes lists the INS of every command that
/// changed the card.
pub struct Yubi {
    pub(super) version: Option<[u8; 3]>,
    pub(super) serial: u32,
    pub(super) slots: HashMap<u8, Slot>,
    pub(super) objects: HashMap<[u8; 3], Vec<u8>>,
    pub(super) mgmt: (u8, Vec<u8>, bool),
    /// GENERATE takes these policies whatever it is asked (a card that
    /// ignores them); None follows the command.
    pub(super) forced_policy: Option<(u8, u8)>,
    /// The status word of an empty slot's metadata.
    pub(super) empty_sw: u16,
    pub(super) verified: bool,
    pub(super) authed: bool,
    witness: Option<Vec<u8>>,
    pub(super) writes: Vec<u8>,
    /// The objects PUT DATA wrote, in order.
    pub(super) put: Vec<[u8; 3]>,
    /// The slots GENERATE made a key in, in order.
    pub(super) generated: Vec<u8>,
    /// The data of a chain so far.
    chain: Vec<u8>,
    /// PUT DATA fails without effect, as a card pulled out mid-way.
    pub(super) fail_put: bool,
    /// The slot whose key and object may go; a write over anything else is a
    /// bug.
    pub(super) erasing: Option<u8>,
    /// It is pulled out after so many more changes.
    pub(super) pulled_after: Option<usize>,
    pub(super) touches: u32,
    pub(super) made: u8,
}

#[derive(Clone)]
pub(super) struct Slot {
    pub(super) key: p256::SecretKey,
    pub(super) policy: (u8, u8),
    pub(super) origin: u8,
}

pub(super) fn scalar(n: u8) -> p256::SecretKey {
    let mut b = [0x42u8; 32];
    b[31] = n;
    p256::SecretKey::from_bytes(&b.into()).unwrap()
}

pub(super) fn point(k: &p256::SecretKey) -> Vec<u8> {
    k.public_key().to_sec1_point(false).as_bytes().to_vec()
}

impl Yubi {
    /// The key and the object of this slot may go from here on.
    pub fn may_erase(&mut self, slot: u8) {
        self.erasing = Some(slot);
    }

    /// An empty one with this firmware, the factory management key and the PIN
    /// 123456.
    pub fn new(version: [u8; 3]) -> Yubi {
        let alg = if version >= [5, 7, 0] { ALG_AES192 } else { ALG_3DES };
        Yubi {
            version: Some(version),
            serial: SERIAL,
            slots: HashMap::new(),
            objects: HashMap::new(),
            mgmt: (alg, super::super::factory_management_key().to_vec(), true),
            forced_policy: None,
            empty_sw: 0x6a88,
            verified: false,
            authed: false,
            witness: None,
            writes: Vec::new(),
            put: Vec::new(),
            generated: Vec::new(),
            chain: Vec::new(),
            fail_put: false,
            erasing: None,
            pulled_after: None,
            touches: 0,
            made: 1,
        }
    }

    fn slot_metadata(&self, slot: u8) -> Vec<u8> {
        let Some(s) = self.slots.get(&slot) else { return sw(self.empty_sw) };
        let p = point(&s.key);
        ok([
            tlv(0x01, &[ALG_P256]),
            tlv(0x02, &[s.policy.0, s.policy.1]),
            tlv(0x03, &[s.origin]),
            tlv(0x04, &tlv(0x86, &p)),
        ]
        .concat())
    }

    /// The person lets cbb erase the recovery key in this slot. A write to
    /// another one stays a bug.
    pub fn lets_erase(&mut self, slot: u8) {
        self.erasing = Some(slot);
    }

    /// Whether the slot holds nothing.
    pub fn is_empty(&self, slot: u8) -> bool {
        !self.slots.contains_key(&slot) && !self.objects.contains_key(&super::super::cert_object(slot))
    }

    /// What it answers to a command, the status word last.
    pub fn handle(&mut self, apdu: &[u8]) -> Vec<u8> {
        let (cla, ins, p1, p2) = (apdu[0], apdu[1], apdu[2], apdu[3]);
        let part = if apdu.len() > 5 { &apdu[5..5 + usize::from(apdu[4])] } else { &[][..] };
        if cla == 0x10 {
            self.chain.extend_from_slice(part);
            return ok(vec![]);
        }
        let mut data = std::mem::take(&mut self.chain);
        data.extend_from_slice(part);
        let data = data.as_slice();
        if matches!(ins, GENERATE | PUT_DATA | DELETE_KEY) {
            match &mut self.pulled_after {
                Some(0) => return sw(0x6f00),
                Some(n) => *n -= 1,
                None => {}
            }
        }
        match ins {
            0xf8 => ok(self.serial.to_be_bytes().to_vec()),
            DELETE_KEY if self.version >= Some([5, 7, 0]) => {
                if !self.authed {
                    return sw(0x6982);
                }
                assert_eq!((p1, self.erasing), (0xff, Some(p2)), "DELETE KEY of another slot");
                self.writes.push(ins);
                if self.slots.remove(&p2).is_some() { ok(vec![]) } else { sw(0x6a88) }
            }
            0xa4 => ok(vec![]),
            0xfd => match self.version {
                Some(v) => ok(v.to_vec()),
                None => sw(0x6d00),
            },
            0xf7 => match p2 {
                0x82..=0x95 => self.slot_metadata(p2),
                SLOT_MGMT => ok([tlv(0x01, &[self.mgmt.0]), tlv(0x05, &[u8::from(self.mgmt.2)])].concat()),
                _ => sw(0x6a82),
            },
            0x20 => {
                if data == b"123456\xff\xff" {
                    self.verified = true;
                    ok(vec![])
                } else {
                    sw(0x63c2)
                }
            }
            0xcb => {
                let tag: [u8; 3] = data[2..5].try_into().unwrap();
                if tag == PRINTED && !self.verified {
                    return sw(0x6982);
                }
                match self.objects.get(&tag) {
                    Some(v) => ok(tlv(0x53, v)),
                    None => sw(0x6a82),
                }
            }
            0x87 if p2 == SLOT_MGMT => self.challenge(p1, data),
            0x87 if p1 == ALG_P256 => {
                let Some(s) = self.slots.get(&p2) else { return sw(0x6a82) };
                if !self.verified {
                    return sw(0x6982);
                }
                self.touches += 1;
                let (outer, _) = read_tlv(data, 0x7c).unwrap();
                let (_, rest) = read_tlv(outer, 0x82).unwrap();
                let (e, _) = read_tlv(rest, 0x85).unwrap();
                let z = yk::ecdh(&s.key, e).unwrap();
                ok(tlv(0x7c, &tlv(0x82, z.as_ref())))
            }
            GENERATE => {
                if !self.authed {
                    return sw(0x6982);
                }
                assert!((0x82..=0x95).contains(&p2), "GENERATE outside the retired slots");
                assert!(
                    self.erasing == Some(p2) || !self.slots.contains_key(&p2),
                    "GENERATE over a key in slot {p2:02x}"
                );
                self.writes.push(ins);
                self.generated.push(p2);
                let (spec, _) = read_tlv(data, 0xac).unwrap();
                let asked = (spec[5], spec[8]);
                self.made += 1;
                let key = scalar(self.made);
                let p = point(&key);
                self.slots
                    .insert(p2, Slot { key, policy: self.forced_policy.unwrap_or(asked), origin: ORIGIN_GENERATED });
                let mut out = vec![0x7f];
                out.extend(tlv(0x49, &tlv(0x86, &p)));
                ok(out)
            }
            PUT_DATA => {
                if !self.authed {
                    return sw(0x6982);
                }
                let (tag, rest) = read_tlv(data, 0x5c).unwrap();
                let tag: [u8; 3] = tag.try_into().unwrap();
                let erased = self.erasing.map(super::super::cert_object) == Some(tag);
                assert!(erased || !self.objects.contains_key(&tag), "PUT DATA over {tag:02x?}");
                if self.fail_put {
                    return sw(0x6581);
                }
                self.writes.push(ins);
                self.put.push(tag);
                let (v, _) = read_tlv(rest, 0x53).unwrap();
                if v.is_empty() {
                    self.objects.remove(&tag);
                } else {
                    self.objects.insert(tag, v.to_vec());
                }
                ok(vec![])
            }
            _ => sw(0x6d00),
        }
    }

    fn challenge(&mut self, alg: u8, data: &[u8]) -> Vec<u8> {
        if alg != self.mgmt.0 {
            return sw(0x6a86);
        }
        let n = block(alg).unwrap();
        let (outer, _) = read_tlv(data, 0x7c).unwrap();
        let (first, rest) = read_tlv(outer, 0x80).unwrap();
        if first.is_empty() {
            let w: Vec<u8> = (0..n as u8).map(|i| i.wrapping_mul(37).wrapping_add(self.made)).collect();
            let enc = cipher(alg, &self.mgmt.1, &w, true).unwrap();
            self.witness = Some(w);
            return ok(tlv(0x7c, &tlv(0x80, &enc)));
        }
        if self.witness.take().as_deref() != Some(first) {
            return sw(0x6982);
        }
        let (chal, _) = read_tlv(rest, 0x81).unwrap();
        self.authed = true;
        ok(tlv(0x7c, &tlv(0x82, &cipher(alg, &self.mgmt.1, chal, true).unwrap())))
    }
}
