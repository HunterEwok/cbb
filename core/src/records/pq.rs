// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The recovery key as a pair (E-6): K1, ES256 as every other key, and K2,
//! SLH-DSA-SHA2-128s (FIPS 205, algorithm 4 of the registry), both made
//! from one 32-byte recovery secret under two labels, so the sheet and
//! what the user types stay one secret. Every recovery head carries both
//! signatures and both are required; the verifier is the core's one
//! (`crate::slhdsa`), the signer is here.
//!
//! The second signer signs first, over the body; the first signature then
//! covers the body and the SHA-256 of the second (audit Q-1), so a second
//! signature cannot be swapped on the way.

use alloc::vec::Vec;

use sha2::{Digest, Sha256, Sha512};
use slh_dsa::{Sha2_128s, SigningKey};
use zeroize::Zeroize;

use super::key::{ALG_SLH_DSA, Key};
use crate::error::{Error, Result};

/// The label K1's scalar is made under from the recovery secret.
pub const LABEL_K1: &str = "cbb recovery key es256 v1";
/// The label K2's three seeds are made under from the recovery secret;
/// the parameter set is in the label.
pub const LABEL_K2: &str = "cbb recovery key slh-dsa-sha2-128s v1";
/// The context of every SLH-DSA signature on a record: each use of the
/// one verifier passes its own, so a signature of one never stands for
/// another.
pub const CONTEXT_RECORD: &[u8] = b"cbb record v3";
/// The context of the recovery key's second signature on a fetch proof.
pub const CONTEXT_FETCH: &[u8] = b"cbb recovery fetch v3";

/// The stack, in bytes, that verifying one change of root's two
/// signatures needs in any release profile. Measured: 23.8 KiB on
/// riscv32imac and 28 KiB on x86-64 under the workspace's profile (opt-level
/// s, LTO, one codegen unit); 36 to 40 KiB on x86-64 without LTO at s, 2 or
/// 3, and 44 to 48 KiB at z, a valid signature or not; Xtensa not measured.
/// A debug build needs over 96 KiB and is not supported on a board. The
/// test `the_stack_a_verify_needs` runs it in release with and without LTO
/// and holds this within a factor two. A board gives the task less only
/// from its own measured number. Heads are verified one at a time, never
/// recursively over a chain.
pub const VERIFY_STACK: usize = 48 * 1024;

/// The group simulator's stand-in for K2's signing (feature `sim`, and
/// the core's own tests). While a [`StandIn`] lives on a thread, K2 signs
/// there with a cheap signature of the same length, the marker and the
/// SHA-256 of the key, the context and the message, and `verify` accepts
/// exactly that signature, so a simulated change of root costs no
/// SLH-DSA (most of a run's time) and every rule about records stays as
/// it is. ES256 stays real; a signature it verified once on the thread is
/// remembered until the guard ends (members verify the same records again
/// at each restore and exchange). Without a guard nothing changes, and
/// the real verifier refuses a stand-in signature. No release builds it.
#[cfg(any(test, feature = "sim"))]
pub(crate) mod stand_in {
    use alloc::vec::Vec;
    use core::cell::Cell;

    use sha2::{Digest, Sha256};

    /// The length of an SLH-DSA-SHA2-128s signature (FIPS 205, table 2),
    /// which a stand-in signature keeps.
    pub(crate) const SIG_LEN: usize = 7856;

    std::thread_local! {
        static ON: Cell<bool> = const { Cell::new(false) };
        static VERIFIED: core::cell::RefCell<alloc::collections::BTreeSet<[u8; 32]>> =
            const { core::cell::RefCell::new(alloc::collections::BTreeSet::new()) };
    }

    /// The first bytes of a stand-in signature.
    const MARKER: &[u8; 16] = b"cbb sim stand-in";

    /// The stand-in on this thread while it lives.
    pub struct StandIn(());

    /// Turns the stand-in on for this thread.
    pub fn on() -> StandIn {
        ON.with(|c| c.set(true));
        StandIn(())
    }

    impl Drop for StandIn {
        fn drop(&mut self) {
            ON.with(|c| c.set(false));
            VERIFIED.with(|v| v.borrow_mut().clear());
        }
    }

    /// ES256's verdict on sig of data under label by public: verify's own,
    /// remembered while the stand-in is on when it was a pass.
    pub fn es256<E>(
        public: &[u8],
        label: &str,
        data: &[u8],
        sig: &[u8],
        verify: impl FnOnce() -> Result<(), E>,
    ) -> Result<(), E> {
        if !active() {
            return verify();
        }
        let mut h = Sha256::new();
        for part in [public, label.as_bytes(), data, sig] {
            h.update((part.len() as u64).to_le_bytes());
            h.update(part);
        }
        let key: [u8; 32] = h.finalize().into();
        if VERIFIED.with(|v| v.borrow().contains(&key)) {
            return Ok(());
        }
        verify()?;
        VERIFIED.with(|v| v.borrow_mut().insert(key));
        Ok(())
    }

    /// Whether the stand-in is on on this thread.
    pub fn active() -> bool {
        ON.with(Cell::get)
    }

    /// The stand-in signature of msg under ctx by the key of public.
    pub fn sig(public: &[u8], msg: &[u8], ctx: &[u8]) -> Vec<u8> {
        let mut h = Sha256::new();
        h.update(public);
        h.update([u8::try_from(ctx.len()).unwrap_or(u8::MAX)]);
        h.update(ctx);
        h.update(msg);
        let mut out = Vec::with_capacity(SIG_LEN);
        out.extend_from_slice(MARKER);
        out.extend_from_slice(&h.finalize());
        out.resize(SIG_LEN, 0);
        out
    }
}

#[cfg(test)]
static SIGNED: std::sync::Mutex<alloc::collections::BTreeMap<[u8; 32], Vec<u8>>> =
    std::sync::Mutex::new(alloc::collections::BTreeMap::new());

/// K2: the recovery key's SLH-DSA half. Deterministic signing (FIPS 205's
/// randomizer is the public seed), so a head signed twice is one head.
pub struct PqKey(SigningKey<Sha2_128s>);

impl PqKey {
    /// The key of three 16-byte seeds (FIPS 205 `slh_keygen_internal`).
    pub fn from_seeds(sk_seed: &[u8; 16], sk_prf: &[u8; 16], pk_seed: &[u8; 16]) -> PqKey {
        PqKey(SigningKey::slh_keygen_internal(sk_seed, sk_prf, pk_seed))
    }

    /// The public key's 32 bytes.
    pub fn public(&self) -> Vec<u8> {
        self.0.as_ref().to_bytes().to_vec()
    }

    /// The public key as the format writes it: `[4, pub]`.
    pub fn key(&self) -> Key {
        Key::new(ALG_SLH_DSA, self.public())
    }

    /// The signature of msg under the context ctx (at most 255 bytes).
    pub fn sign(&self, msg: &[u8], ctx: &[u8]) -> Result<Vec<u8>> {
        #[cfg(any(test, feature = "sim"))]
        if stand_in::active() {
            return Ok(stand_in::sig(&self.public(), msg, ctx));
        }
        // Signing is deterministic and slow; the unit tests sign the same
        // heads many times, so they keep what they signed.
        #[cfg(test)]
        let key = {
            let mut h = Sha256::new();
            h.update(self.public());
            h.update([u8::try_from(ctx.len()).unwrap_or(u8::MAX)]);
            h.update(ctx);
            h.update(msg);
            let key: [u8; 32] = h.finalize().into();
            if let Some(sig) = SIGNED.lock().ok().and_then(|m| m.get(&key).cloned()) {
                return Ok(sig);
            }
            key
        };
        let sig = self
            .0
            .try_sign_with_context(msg, ctx, None)
            .map_err(|_| Error::msg(crate::en!("the context is too long")))?;
        let sig = sig.to_bytes().to_vec();
        #[cfg(test)]
        if let Ok(mut m) = SIGNED.lock() {
            m.insert(key, sig.clone());
        }
        Ok(sig)
    }
}

/// The recovery key's two halves from its 32-byte secret: K1's P-256
/// scalar is SHA-256 over [`LABEL_K1`], a zero byte, the secret and a
/// counter byte, the first counter that gives a valid scalar; K2's seeds are
/// the first 48 bytes of SHA-512 over [`LABEL_K2`], a zero byte and the
/// secret, in the order sk_seed, sk_prf, pk_seed.
pub fn recovery_keys(secret: &[u8; 32]) -> Result<(p256::SecretKey, PqKey)> {
    let mut k1 = None;
    for counter in 0u8..=255 {
        let mut h = Sha256::new();
        h.update(LABEL_K1.as_bytes());
        h.update([0]);
        h.update(secret);
        h.update([counter]);
        let mut d: [u8; 32] = h.finalize().into();
        let key = p256::SecretKey::from_bytes(&d.into()).ok();
        d.zeroize();
        if key.is_some() {
            k1 = key;
            break;
        }
    }
    let k1 = k1.ok_or_else(|| Error::msg(crate::en!("no scalar came of the recovery secret")))?;
    let mut h = Sha512::new();
    h.update(LABEL_K2.as_bytes());
    h.update([0]);
    h.update(secret);
    let mut d: [u8; 64] = h.finalize().into();
    let mut seeds = [[0u8; 16]; 3];
    for (s, chunk) in seeds.iter_mut().zip(d.as_chunks::<16>().0) {
        *s = *chunk;
    }
    let k2 = PqKey::from_seeds(&seeds[0], &seeds[1], &seeds[2]);
    d.zeroize();
    seeds.zeroize();
    Ok((k1, k2))
}

/// Whether sig is K2's signature of msg under ctx.
pub fn verify(k2: &Key, msg: &[u8], sig: &[u8], ctx: &[u8]) -> bool {
    #[cfg(any(test, feature = "sim"))]
    if stand_in::active() {
        return k2.alg() == ALG_SLH_DSA && sig == stand_in::sig(k2.public(), msg, ctx).as_slice();
    }
    k2.alg() == ALG_SLH_DSA && crate::slhdsa::verify(k2.public(), msg, sig, ctx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stand_in_signature_counts_only_under_its_guard() {
        let k2 = crate::testkit::rk2();
        let real = k2.sign(b"head", CONTEXT_RECORD).unwrap();
        assert_eq!(real.len(), stand_in::SIG_LEN, "SIG_LEN is SLH-DSA-SHA2-128s's signature length");
        let fake = {
            let _g = stand_in::on();
            let fake = k2.sign(b"head", CONTEXT_RECORD).unwrap();
            assert_eq!(fake.len(), stand_in::SIG_LEN);
            assert!(verify(&k2.key(), b"head", &fake, CONTEXT_RECORD));
            assert!(!verify(&k2.key(), b"head!", &fake, CONTEXT_RECORD));
            assert!(!verify(&k2.key(), b"head", &fake, CONTEXT_FETCH));
            fake
        };
        assert!(!verify(&k2.key(), b"head", &fake, CONTEXT_RECORD), "the real verifier refuses a stand-in");
        assert!(verify(&k2.key(), b"head", &real, CONTEXT_RECORD));
    }
}
