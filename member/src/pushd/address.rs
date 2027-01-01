// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The address of a phone: its token, sealed with a key that only the service has,
//! so that whoever has the address can ask for the phone and learns nothing of it.
//! The service keeps no list of phones: the address says it all.
//!
//! An address is a version (1), a nonce (12 bytes) and, encrypted with
//! AES-256-GCM, the platform (1 byte), the time it was given (8 bytes,
//! milliseconds) and the token.

use std::path::Path;

use aes_gcm::aead::{Aead as _, KeyInit as _, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use cbb_core::wake::Platform;
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::Zeroizing;

use crate::error::{Context as _, Error, Result};

const VERSION: u8 = 1;
const NONCE: usize = 12;

/// What an address says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    pub platform: Platform,
    pub given_ms: u64,
    pub token: Vec<u8>,
}

/// The keys of the service, made from the one in its folder.
pub struct Keys {
    seal: Zeroizing<[u8; 32]>,
    names: Zeroizing<[u8; 32]>,
}

impl Keys {
    fn of(secret: &[u8; 32]) -> Keys {
        let from = Hkdf::<Sha256>::new(None, secret);
        let key = |what: &[u8]| {
            let mut k = Zeroizing::new([0u8; 32]);
            // 32 bytes is never too long for HKDF.
            let _ = from.expand(what, k.as_mut_slice());
            k
        };
        Keys { seal: key(b"cbb-wake/1 address"), names: key(b"cbb-wake/1 name") }
    }

    /// The key in this file, which the first start makes.
    pub fn in_file(file: &Path) -> Result<Keys> {
        let there = match std::fs::read(file) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            r => Some(Zeroizing::new(r.context(format!("cannot read the key {}", file.display()))?)),
        };
        if let Some(there) = there {
            let wrong = |_| Error::msg(format!("the key {} is not of 32 bytes", file.display()));
            return Ok(Keys::of(<&[u8; 32]>::try_from(there.as_slice()).map_err(wrong)?));
        }
        let new = Zeroizing::new(cbb_core::bytes::random_bytes::<32>());
        crate::files::write_atomic(file, new.as_slice(), 0o600)?;
        Ok(Keys::of(&new))
    }

    /// What stands for a phone or for who asks in the service's tables and its file,
    /// so that none of them names anybody.
    pub fn name(&self, what: &[u8], of: &[u8]) -> [u8; 32] {
        super::budget::key(self.names.as_slice(), &[what, of])
    }

    fn cipher(&self) -> Aes256Gcm {
        Aes256Gcm::new(&(*self.seal).into())
    }

    pub fn seal(&self, a: &Address) -> Result<Vec<u8>> {
        let nonce = cbb_core::bytes::random_bytes::<NONCE>();
        let mut plain = vec![a.platform as u8];
        plain.extend_from_slice(&a.given_ms.to_be_bytes());
        plain.extend_from_slice(&a.token);
        let sealed = self
            .cipher()
            .encrypt(&Nonce::from(nonce), Payload { msg: &plain, aad: &[VERSION] })
            .map_err(|_| Error::msg("an address was not sealed"))?;
        Ok([&[VERSION], &nonce[..], &sealed].concat())
    }

    /// None for what this service did not seal.
    pub fn open(&self, address: &[u8]) -> Option<Address> {
        let (head, sealed) = address.split_first_chunk::<{ 1 + NONCE }>()?;
        let nonce = head.last_chunk::<NONCE>()?;
        let sealed = Payload { msg: sealed, aad: &head[..1] };
        let plain = self.cipher().decrypt(&Nonce::from(*nonce), sealed).ok()?;
        let (platform, rest) = plain.split_first()?;
        let (given, token) = rest.split_first_chunk::<8>()?;
        let platform = Platform::of((*platform).into())?;
        (head[0] == VERSION).then(|| Address { platform, given_ms: u64::from_be_bytes(*given), token: token.to_vec() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address() -> Address {
        Address { platform: Platform::Google, given_ms: 1_800_000_000_000, token: vec![7; cbb_core::wake::MAX_TOKEN] }
    }

    #[test]
    fn only_the_service_reads_an_address() {
        let (ours, other) = (Keys::of(&[1; 32]), Keys::of(&[2; 32]));
        let sealed = ours.seal(&address()).unwrap();
        assert_eq!(sealed.len(), cbb_core::wake::MAX_ADDRESS, "the longest token fits exactly");
        assert!(!sealed.windows(8).any(|w| w == [7; 8]));
        assert_eq!(ours.open(&sealed), Some(address()));
        assert_eq!(other.open(&sealed), None);
        assert_ne!(ours.seal(&address()).unwrap(), sealed, "two addresses of a phone do not look alike");
        for at in [0, 1, 12, 13, sealed.len() - 1] {
            let mut changed = sealed.clone();
            changed[at] ^= 1;
            assert_eq!(ours.open(&changed), None, "byte {at}");
        }
        for len in [0, 12, 13, 28, 29] {
            assert_eq!(ours.open(&sealed[..len]), None, "{len} bytes");
        }
    }

    #[test]
    fn a_name_is_of_this_service_and_of_one_kind() {
        let (ours, other) = (Keys::of(&[1; 32]), Keys::of(&[2; 32]));
        let name = ours.name(b"phone", b"t");
        assert_eq!(name, ours.name(b"phone", b"t"));
        for else_ in [ours.name(b"phone", b"u"), ours.name(b"source", b"t"), other.name(b"phone", b"t")] {
            assert_ne!(name, else_);
        }
    }

    #[test]
    fn the_key_is_made_once() {
        let dir = crate::pushd::tests::Folder::new();
        let file = dir.0.join("key");
        let sealed = Keys::in_file(&file).unwrap().seal(&address()).unwrap();
        assert_eq!(Keys::in_file(&file).unwrap().open(&sealed), Some(address()));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
        }
        std::fs::write(&file, b"short").unwrap();
        let e = Keys::in_file(&file).err().unwrap();
        assert!(e.for_log().contains("is not of 32 bytes"), "never another key in its place: {}", e.for_log());
    }
}
