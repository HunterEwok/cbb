// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What a device says to the service that wakes closed phones, `cbb-wake`
//! (docs/wake.md): the bodies of its two requests and of their answers. A phone
//! gives the service the token of its push platform and gets a sealed address; who
//! has the address asks the service to wake the phone. Nothing here names a group,
//! a device or a reason.

use alloc::vec::Vec;

use crate::cbor::{Encoder, Value, decode};
use crate::mailbox::code::{Kind, codes};

/// Where the two requests go, each with POST.
pub const REGISTER: &str = "/cbb/wake/1/address";
pub const WAKE: &str = "/cbb/wake/1/wake";
/// The longest address: a phone carries it in its card.
pub const MAX_ADDRESS: usize = crate::bus::card::PUSH_MAX;
/// The longest token of a platform that an address of that length holds.
pub const MAX_TOKEN: usize = MAX_ADDRESS - 1 - 12 - 1 - 8 - 16;
/// The longest body of a request.
pub const MAX_REQUEST: usize = 1 << 10;

codes! {
    Malformed "wake/malformed" 400 Refused "The request does not have the form of the format.";
    Unknown "wake/unknown" 404 Unavailable "The service has no such path, method or version.";
    Gone "wake/gone" 410 Refused "This address wakes no phone any more.";
    Often "wake/often" 429 Failed "This was asked too often.";
    NoWay "wake/no_way" 404 Unavailable "The service has no way to the push service of this phone.";
    NotTaken "wake/not_taken" 503 Failed "The push service of the phone did not take it.";
    Busy "wake/busy" 503 Failed "The service has no room now.";
    Broken "wake/broken" 500 Bug "The service failed at something it did not expect.";
}

/// The push platform of a phone.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Platform {
    /// Apple's, for the app of a store, and for one that a developer builds.
    Apple = 1,
    AppleSandbox = 2,
    /// Firebase Cloud Messaging.
    Google = 3,
    /// Where the distributor on the phone has its server.
    UnifiedPush = 4,
    /// Huawei's Push Kit, for HarmonyOS.
    Huawei = 5,
}

impl Platform {
    pub fn of(n: u64) -> Option<Platform> {
        use Platform::{Apple, AppleSandbox, Google, Huawei, UnifiedPush};
        [Apple, AppleSandbox, Google, UnifiedPush, Huawei].into_iter().find(|p| *p as u64 == n)
    }
}

/// A phone asks for an address.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Register {
    pub platform: Platform,
    pub token: Vec<u8>,
    /// No address that this phone got before works any more: a device that knows one
    /// was removed.
    pub voids: bool,
}

/// A device asks to wake the phone at an address.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Wake {
    pub address: Vec<u8>,
    /// The person sees a notification; without it only the app wakes, if its system
    /// lets it.
    pub loud: bool,
}

/// The token of UnifiedPush: the endpoint that the distributor on the phone gave, with the
/// phone's public key and its secret of RFC 8291.
pub fn unified_push(endpoint: &str, key: &[u8; 65], secret: &[u8; 16]) -> Vec<u8> {
    let mut e = Encoder::new();
    e.map(3).uint(1).text(endpoint).uint(2).bytes(key).uint(3).bytes(secret);
    e.finish()
}

/// The token of Huawei: what its Push Kit gave, with the language that the phone shows its
/// apps in, because Huawei shows a text as the service sends it.
pub fn huawei(token: &str, language: &str) -> Vec<u8> {
    let mut e = Encoder::new();
    e.map(2).uint(1).text(token).uint(2).text(language);
    e.finish()
}

/// Exactly these keys, from 1 on.
fn fields<const N: usize>(body: &[u8]) -> Option<[Value<'_>; N]> {
    let map = decode(body).ok()?;
    let map = map.as_map()?;
    let keys = map.iter().map(|(k, _)| usize::from(*k));
    if !keys.eq(1..=N) {
        return None;
    }
    let all: Vec<Value<'_>> = map.iter().map(|(_, v)| v.clone()).collect();
    all.try_into().ok()
}

fn flag(v: &Value<'_>) -> Option<bool> {
    match v.as_uint()? {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

impl Register {
    pub fn write(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        e.map(3).uint(1).uint(self.platform as u64).uint(2).bytes(&self.token).uint(3).uint(self.voids.into());
        e.finish()
    }

    pub fn read(body: &[u8]) -> Option<Register> {
        let [platform, token, voids] = fields(body)?;
        let token = token.as_bytes().filter(|t| (1..=MAX_TOKEN).contains(&t.len()))?;
        Some(Register { platform: Platform::of(platform.as_uint()?)?, token: token.to_vec(), voids: flag(&voids)? })
    }
}

impl Wake {
    pub fn write(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        e.map(2).uint(1).bytes(&self.address).uint(2).uint(self.loud.into());
        e.finish()
    }

    pub fn read(body: &[u8]) -> Option<Wake> {
        let [address, loud] = fields(body)?;
        let address = address.as_bytes().filter(|a| (1..=MAX_ADDRESS).contains(&a.len()))?;
        Some(Wake { address: address.to_vec(), loud: flag(&loud)? })
    }
}

/// The answer to [`Register`].
pub fn write_address(address: &[u8]) -> Vec<u8> {
    let mut e = Encoder::new();
    e.map(1).uint(1).bytes(address);
    e.finish()
}

/// The address in an answer.
pub fn read_address(body: &[u8]) -> Option<Vec<u8>> {
    let [address] = fields(body)?;
    address.as_bytes().filter(|a| (1..=MAX_ADDRESS).contains(&a.len())).map(<[u8]>::to_vec)
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;

    /// The codes are those of the page's table, with its statuses and kinds.
    #[test]
    fn the_codes_are_the_pages() {
        let page = include_str!("../../docs/wake.md");
        for c in Code::ALL {
            let kind = ["refused", "failed", "unavailable", "bug"][c.kind() as usize - 1];
            assert!(page.contains(&alloc::format!("| `{}` | {} | {kind} |", c.text(), c.status())), "{c:?}");
        }
        assert_eq!(page.matches("| `wake/").count(), Code::ALL.len());
    }

    #[test]
    fn each_body_comes_back_as_it_was() {
        for platform in
            [Platform::Apple, Platform::AppleSandbox, Platform::Google, Platform::UnifiedPush, Platform::Huawei]
        {
            for voids in [false, true] {
                let r = Register { platform, token: vec![7; MAX_TOKEN], voids };
                let body = r.write();
                assert!(body.len() <= MAX_REQUEST);
                assert_eq!(Register::read(&body), Some(r));
            }
        }
        for loud in [false, true] {
            let w = Wake { address: vec![9; MAX_ADDRESS], loud };
            assert!(w.write().len() <= MAX_REQUEST);
            assert_eq!(Wake::read(&w.write()), Some(w));
        }
        assert_eq!(read_address(&write_address(&[1, 2])), Some(vec![1, 2]));
    }

    #[test]
    fn what_is_not_of_the_format_is_nothing() {
        let r = Register { platform: Platform::Apple, token: vec![1], voids: false };
        let long = Register { token: vec![1; MAX_TOKEN + 1], ..r.clone() };
        let empty = Register { token: vec![], ..r.clone() };
        for body in [long.write(), empty.write(), Wake { address: vec![1], loud: true }.write(), vec![], vec![0xa0]] {
            assert_eq!(Register::read(&body), None, "{body:?}");
        }
        let mut body = r.write();
        body.push(0);
        assert_eq!(Register::read(&body), None, "something behind it");
        for (at, wrong) in [(2, 0), (2, 6), (6, 2)] {
            let mut body = r.write();
            body[at] = wrong;
            assert_eq!(Register::read(&body), None, "byte {at}");
        }
        for w in [Wake { address: vec![], loud: true }, Wake { address: vec![1; MAX_ADDRESS + 1], loud: true }] {
            assert_eq!(Wake::read(&w.write()), None);
            assert_eq!(read_address(&write_address(&w.address)), None);
        }
    }
}
