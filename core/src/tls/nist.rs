// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The key exchanges secp256r1 and secp384r1 (RFC 8446, section 4.2.8.2) for
//! the web servers that have no X25519. A client offers them without a share,
//! so a server that wants one asks for it (HelloRetryRequest).

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::fmt;
use core::marker::PhantomData;

use p256::elliptic_curve::sec1::{FromSec1Point, ModulusSize, ToSec1Point, UncompressedPoint};
use p256::elliptic_curve::{AffinePoint, CurveArithmetic, FieldBytesSize, PublicKey, SecretKey};
use p256::{NistP256, elliptic_curve};
use p384::NistP384;
use rustls::crypto::{ActiveKeyExchange, SharedSecret, SupportedKxGroup};
use rustls::{Error, NamedGroup, PeerMisbehaved};
use zeroize::Zeroizing;

pub(super) static P256: Group<NistP256> = Group(PhantomData);
pub(super) static P384: Group<NistP384> = Group(PhantomData);

pub(super) struct Group<C>(PhantomData<C>);

/// A curve that TLS has a name for.
pub(super) trait Named {
    const GROUP: NamedGroup;
}

impl Named for NistP256 {
    const GROUP: NamedGroup = NamedGroup::secp256r1;
}

impl Named for NistP384 {
    const GROUP: NamedGroup = NamedGroup::secp384r1;
}

impl<C: Named> fmt::Debug for Group<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&C::GROUP, f)
    }
}

impl<C> SupportedKxGroup for Group<C>
where
    C: Named + CurveArithmetic + Send + Sync + 'static,
    AffinePoint<C>: FromSec1Point<C> + ToSec1Point<C>,
    FieldBytesSize<C>: ModulusSize,
{
    fn start(&self) -> Result<Box<dyn ActiveKeyExchange>, Error> {
        let secret = loop {
            let mut b = Zeroizing::new(elliptic_curve::FieldBytes::<C>::default());
            crate::random::fill(b.as_mut_slice()).map_err(|_| Error::FailedToGetRandomBytes)?;
            // Almost every value is a valid scalar.
            if let Ok(secret) = SecretKey::<C>::from_bytes(&b) {
                break secret;
            }
        };
        let public = secret.public_key().to_sec1_point(false).as_bytes().to_vec();
        Ok(Box::new(Exchange { secret, public }))
    }

    fn name(&self) -> NamedGroup {
        C::GROUP
    }
}

struct Exchange<C: CurveArithmetic> {
    secret: SecretKey<C>,
    public: Vec<u8>,
}

impl<C> ActiveKeyExchange for Exchange<C>
where
    C: Named + CurveArithmetic + Send + Sync + 'static,
    AffinePoint<C>: FromSec1Point<C> + ToSec1Point<C>,
    FieldBytesSize<C>: ModulusSize,
{
    fn complete(self: Box<Self>, peer: &[u8]) -> Result<SharedSecret, Error> {
        let bad = || Error::from(PeerMisbehaved::InvalidKeyShare);
        // TLS 1.3 has the uncompressed form alone. Reading it checks that the point
        // is on the curve, and no other point of these curves has a small order.
        if peer.first() != Some(&4) || peer.len() != size_of::<UncompressedPoint<C>>() {
            return Err(bad());
        }
        let peer = PublicKey::<C>::from_sec1_bytes(peer).map_err(|_| bad())?;
        let shared = self.secret.diffie_hellman(&peer);
        Ok(SharedSecret::from(&shared.raw_secret_bytes()[..]))
    }

    fn pub_key(&self) -> &[u8] {
        &self.public
    }

    fn group(&self) -> NamedGroup {
        C::GROUP
    }
}

#[cfg(test)]
mod tests {
    use alloc::format;

    use p256::elliptic_curve::FieldBytes;

    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
    }

    /// One side of an example: its secret, the public value of the other, and what
    /// comes of them.
    fn exchange<C>(secret: &str, own: &str, peer: &str, shared: &str)
    where
        C: Named + CurveArithmetic + Send + Sync + 'static,
        AffinePoint<C>: FromSec1Point<C> + ToSec1Point<C>,
        FieldBytesSize<C>: ModulusSize,
    {
        let secret = FieldBytes::<C>::try_from(&hex(secret)[..]).unwrap();
        let side = || {
            let secret = SecretKey::<C>::from_bytes(&secret).unwrap();
            let public = secret.public_key().to_sec1_point(false).as_bytes().to_vec();
            Box::new(Exchange { secret, public })
        };
        assert_eq!(side().pub_key(), hex(&format!("04{own}")));
        let peer = hex(&format!("04{peer}"));
        assert_eq!(side().complete(&peer).unwrap().secret_bytes(), hex(shared));

        let refused = |share: &[u8]| {
            let e = side().complete(share).err();
            assert_eq!(e, Some(PeerMisbehaved::InvalidKeyShare.into()), "{share:02x?}");
        };
        let half = peer.len() / 2;
        // Its short form names the same point, which TLS 1.3 does not take.
        let short = [&[2 + (peer.last().unwrap() & 1)], &peer[1..=half]].concat();
        assert!(PublicKey::<C>::from_sec1_bytes(&short).is_ok());
        refused(&short);
        // The point at infinity, nothing, one byte less and one more.
        refused(&[0]);
        refused(&[]);
        refused(&peer[..peer.len() - 1]);
        refused(&[&peer[..], &[0]].concat());
        // Not on the curve.
        let mut off = peer.clone();
        *off.last_mut().unwrap() ^= 1;
        refused(&off);
    }

    /// The examples of RFC 5903, sections 8.1 and 8.2, from both sides.
    #[test]
    fn the_examples_of_rfc_5903() {
        let (i, r) = (
            "c88f01f510d9ac3f70a292daa2316de544e9aab8afe84049c62a9c57862d1433",
            "c6ef9c5d78ae012a011164acb397ce2088685d8f06bf9be0b283ab46476bee53",
        );
        let gi = "dad0b65394221cf9b051e1feca5787d098dfe637fc90b9ef945d0c3772581180\
                  5271a0461cdb8252d61f1c456fa3e59ab1f45b33accf5f58389e0577b8990bb3";
        let gr = "d12dfb5289c8d4f81208b70270398c342296970a0bccb74c736fc7554494bf63\
                  56fbf3ca366cc23e8157854c13c58d6aac23f046ada30f8353e74f33039872ab";
        let shared = "d6840f6b42f6edafd13116e0e12565202fef8e9ece7dce03812464d04b9442de";
        exchange::<NistP256>(i, gi, gr, shared);
        exchange::<NistP256>(r, gr, gi, shared);

        let i = "099f3c7034d4a2c699884d73a375a67f7624ef7c6b3c0f160647b67414dce655\
                 e35b538041e649ee3faef896783ab194";
        let r = "41cb0779b4bdb85d47846725fbec3c9430fab46cc8dc5060855cc9bda0aa2942\
                 e0308312916b8ed2960e4bd55a7448fc";
        let gi = "667842d7d180ac2cde6f74f37551f55755c7645c20ef73e31634fe72b4c55ee6\
                  de3ac808acb4bdb4c88732aee95f41aa9482ed1fc0eeb9cafc4984625ccfc23f\
                  65032149e0e144ada024181535a0f38eeb9fcff3c2c947dae69b4c634573a81c";
        let gr = "e558dbef53eecde3d3fccfc1aea08a89a987475d12fd950d83cfa41732bc509d\
                  0d1ac43a0336def96fda41d0774a3571dcfbec7aacf3196472169e838430367f\
                  66eebe3c6e70c416dd5f0c68759dd1fff83fa40142209dff5eaad96db9e6386c";
        let shared = "11187331c279962d93d604243fd592cb9d0a926f422e47187521287e7156c5c4\
                      d603135569b9e9d09cf5d4a270f59746";
        exchange::<NistP384>(i, gi, gr, shared);
        exchange::<NistP384>(r, gr, gi, shared);
    }

    /// Each connection has a key of its own.
    #[test]
    fn a_key_for_each_connection() {
        for group in [&P256 as &dyn SupportedKxGroup, &P384] {
            let (a, b) = (group.start().unwrap(), group.start().unwrap());
            assert_eq!(a.group(), group.name());
            assert_ne!(a.pub_key(), b.pub_key());
            let (pa, pb) = (a.pub_key().to_vec(), b.pub_key().to_vec());
            assert_eq!(a.complete(&pb).unwrap().secret_bytes(), b.complete(&pa).unwrap().secret_bytes());
        }
    }
}
