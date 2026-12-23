// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! P-256 keys and the certificates of connections: a certificate read, and
//! the self-signed one a device makes for its connections. Who the other end
//! is, the bus proves, not a certificate.

use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use der::asn1::ObjectIdentifier;
use der::{Decode, Encode, Tagged};
use p256::ecdsa::signature::{Signer, Verifier};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use p256::pkcs8::{DecodePrivateKey, EncodePrivateKey};
use x509_cert::certificate::{CertificateInner, Raw};
use zeroize::Zeroize;

use crate::bytes::{random_bytes, sha256};
use crate::error::{Error, Result};

/// Makes a new P-256 key, PKCS #8.
pub fn new_key() -> Result<Vec<u8>> {
    let key = loop {
        let mut b = [0u8; 32];
        getrandom::fill(&mut b)
            .map_err(|_| Error::msg(crate::en!("cannot make a key: the system has no randomness")))?;
        // Almost every 32 bytes are a valid scalar.
        let k = SigningKey::from_slice(&b);
        b.zeroize();
        if let Ok(k) = k {
            break k;
        }
    };
    let doc = key.to_pkcs8_der().map_err(|e| Error::msg(crate::en!("cannot encode the new key ({})", e)))?;
    Ok(doc.as_bytes().to_vec())
}

/// Reads a PKCS #8 P-256 key.
pub fn signing_key(pkcs8: &[u8]) -> Result<SigningKey> {
    SigningKey::from_pkcs8_der(pkcs8).map_err(|e| Error::msg(crate::en!("the key is not a P-256 key ({})", e)))
}

/// The SubjectPublicKeyInfo of a P-256 key up to its point, which follows
/// uncompressed (`0x04`, X, Y), as Go's x509 and the phone kits take it.
const P256_SPKI_PREFIX: [u8; 27] = [
    0x30, 0x59, 0x30, 0x13, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06, 0x08, 0x2a, 0x86, 0x48, 0xce,
    0x3d, 0x03, 0x01, 0x07, 0x03, 0x42, 0x00, 0x04,
];

/// The SubjectPublicKeyInfo of a P-256 key from its uncompressed point.
pub fn p256_spki_of(point: &[u8]) -> Vec<u8> {
    let mut spki = P256_SPKI_PREFIX[..26].to_vec();
    spki.extend_from_slice(point);
    spki
}

/// The P-256 key in spki, a SubjectPublicKeyInfo with an uncompressed
/// point; a compressed point is refused, as Go refuses it.
pub fn p256_spki(spki: &[u8]) -> Option<VerifyingKey> {
    if spki.len() != 91 || spki.get(..27)? != P256_SPKI_PREFIX {
        return None;
    }
    VerifyingKey::from_sec1_bytes(spki.get(26..)?).ok()
}

/// The hash that names a key: SHA-256 over its
/// SubjectPublicKeyInfo.
pub type KeyHash = [u8; 32];

pub(crate) const OID_P256: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.3.1.7");
pub(crate) const OID_EC_PUBLIC_KEY: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.2.1");
pub(crate) const OID_ECDSA_SHA256: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.4.3.2");
pub(crate) const OID_COMMON_NAME: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.5.4.3");

/// A certificate, read: what its reader needs of it.
#[derive(Clone)]
pub struct Cert {
    pub common_name: Option<String>,
    spki: Vec<u8>,
    p256: bool,
    point: Vec<u8>, // the uncompressed public key
}

impl fmt::Debug for Cert {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Cert({:?})", self.common_name)
    }
}

impl Cert {
    /// Parses a DER certificate.
    pub fn parse(der: &[u8]) -> Result<Cert> {
        let c =
            CertificateInner::<Raw>::from_der(der).map_err(|e| Error::msg(crate::en!("not a certificate: {}", e)))?;
        let tbs = c.tbs_certificate();
        let spki = tbs.subject_public_key_info();
        let p256 = spki.algorithm.oid == OID_EC_PUBLIC_KEY
            && spki.algorithm.parameters.as_ref().and_then(|p| p.decode_as::<ObjectIdentifier>().ok())
                == Some(OID_P256);
        let common_name =
            tbs.subject().iter().filter(|a| a.oid == OID_COMMON_NAME).last().and_then(|a| directory_string(&a.value));
        Ok(Cert {
            common_name,
            spki: spki.to_der().map_err(|e| Error::msg(crate::en!("not a certificate: {}", e)))?,
            p256,
            point: spki.subject_public_key.raw_bytes().to_vec(),
        })
    }

    /// The hash of the certificate's public key.
    pub fn key_hash(&self) -> KeyHash {
        sha256(&self.spki)
    }

    /// The certificate's public key, uncompressed.
    pub fn public_key(&self) -> &[u8] {
        &self.point
    }

    /// Reports whether data carries a valid signature by this
    /// certificate's key (ECDSA P-256 with SHA-256, DER).
    pub fn verifies(&self, data: &[u8], sig: &[u8]) -> bool {
        if !self.p256 {
            return false;
        }
        let (Ok(key), Ok(sig)) = (VerifyingKey::from_sec1_bytes(&self.point), Signature::from_der(sig)) else {
            return false;
        };
        key.verify(data, &sig).is_ok()
    }
}

/// The text of a directory string (UTF8String, PrintableString or
/// IA5String), as a CN carries it.
fn directory_string(v: &der::Any) -> Option<String> {
    match v.tag() {
        der::Tag::Utf8String | der::Tag::PrintableString | der::Tag::Ia5String => {
            core::str::from_utf8(v.value()).ok().map(str::to_string)
        }
        _ => None,
    }
}

/// Makes the self-signed certificate a device shows on a connection, with
/// cn as its name: valid from 1970 to 9999, key usage digital signature, and
/// empty basic constraints. It proves nothing but that its key is there.
pub fn self_signed(cn: &str, key: &SigningKey) -> Result<Vec<u8>> {
    let point = VerifyingKey::from(key).to_sec1_point(false);
    let basic = seq(&[&oid(&ObjectIdentifier::new_unwrap("2.5.29.19")), &[0x01, 0x01, 0xff], &tagged(0x04, &seq(&[]))]);
    self_signed_cert(cn, point.as_bytes(), &basic, &mut |tbs| {
        let sig: Signature = key.sign(tbs);
        Ok(sig.to_der().as_bytes().to_vec())
    })
}

/// A self-signed P-256 certificate with cn as its subject and issuer, key
/// usage digital signature and the extension ext.
pub(crate) fn self_signed_cert(
    cn: &str,
    point: &[u8],
    ext: &[u8],
    sign: &mut dyn FnMut(&[u8]) -> Result<Vec<u8>>,
) -> Result<Vec<u8>> {
    let alg = seq(&[&oid(&OID_ECDSA_SHA256)]);
    let name = seq(&[&set(&[&seq(&[&oid(&OID_COMMON_NAME), &tagged(0x0c, cn.as_bytes())])])]);
    let spki = seq(&[&seq(&[&oid(&OID_EC_PUBLIC_KEY), &oid(&OID_P256)]), &bit_string(point)]);
    let mut serial = random_bytes::<16>();
    serial[0] = (serial[0] & 0x7f) | 0x01; // positive, and 16 bytes long
    let key_usage = seq(&[
        &oid(&ObjectIdentifier::new_unwrap("2.5.29.15")),
        &[0x01, 0x01, 0xff],
        &tagged(0x04, &bit_string_bits(0x80, 7)),
    ]);
    let tbs = seq(&[
        &tagged(0xa0, &tagged(0x02, &[2])), // v3
        &tagged(0x02, &serial),
        &alg,
        &name,
        &seq(&[&tagged(0x17, b"700101000000Z"), &tagged(0x18, b"99991231235959Z")]),
        &name,
        &spki,
        &tagged(0xa3, &seq(&[&key_usage, ext])),
    ]);
    let sig = sign(&tbs)?;
    Ok(seq(&[&tbs, &alg, &bit_string(&sig)]))
}

/// A DER element with the given tag.
pub(crate) fn tagged(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    let n = content.len();
    if n < 0x80 {
        out.push(n as u8);
    } else {
        let len = (n as u32).to_be_bytes();
        let used: &[u8] = len.iter().position(|b| *b != 0).and_then(|i| len.get(i..)).unwrap_or(&len);
        out.push(0x80 | used.len() as u8);
        out.extend_from_slice(used);
    }
    out.extend_from_slice(content);
    out
}

pub(crate) fn seq(parts: &[&[u8]]) -> Vec<u8> {
    tagged(0x30, &parts.concat())
}

pub(crate) fn set(parts: &[&[u8]]) -> Vec<u8> {
    tagged(0x31, &parts.concat())
}

pub(crate) fn oid(o: &ObjectIdentifier) -> Vec<u8> {
    tagged(0x06, o.as_bytes())
}

pub(crate) fn bit_string(b: &[u8]) -> Vec<u8> {
    tagged(0x03, &[&[0u8][..], b].concat())
}

pub(crate) fn bit_string_bits(bits: u8, unused: u8) -> Vec<u8> {
    tagged(0x03, &[unused, bits])
}

/// Certificates of a CA that exists in a test only.
#[cfg(any(test, feature = "testkit"))]
pub mod testing {
    use super::*;

    /// A certificate for `names` (of the DNS) and for the key `point`, signed
    /// by the CA whose [`self_signed`] certificate has the name `ca`.
    pub fn issued(ca: &str, ca_key: &SigningKey, names: &[&str], point: &[u8]) -> Vec<u8> {
        let alg = seq(&[&oid(&OID_ECDSA_SHA256)]);
        let issuer = seq(&[&set(&[&seq(&[&oid(&OID_COMMON_NAME), &tagged(0x0c, ca.as_bytes())])])]);
        let spki = seq(&[&seq(&[&oid(&OID_EC_PUBLIC_KEY), &oid(&OID_P256)]), &bit_string(point)]);
        let names: Vec<u8> = names.iter().flat_map(|n| tagged(0x82, n.as_bytes())).collect();
        let san = seq(&[&oid(&ObjectIdentifier::new_unwrap("2.5.29.17")), &tagged(0x04, &tagged(0x30, &names))]);
        let tbs = seq(&[
            &tagged(0xa0, &tagged(0x02, &[2])),
            &tagged(0x02, &[1]),
            &alg,
            &issuer,
            &seq(&[&tagged(0x17, b"700101000000Z"), &tagged(0x18, b"99991231235959Z")]),
            &seq(&[]),
            &spki,
            &tagged(0xa3, &seq(&[&san])),
        ]);
        let sig: Signature = ca_key.sign(&tbs);
        seq(&[&tbs, &alg, &bit_string(sig.to_der().as_bytes())])
    }

    /// The public point of a key, as [`issued`] takes it.
    pub fn point(key: &SigningKey) -> Vec<u8> {
        VerifyingKey::from(key).to_sec1_point(false).as_bytes().to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_self_signed_certificate_reads_back() {
        let key = signing_key(&new_key().unwrap()).unwrap();
        let der = self_signed("a device", &key).unwrap();
        let cert = Cert::parse(&der).unwrap();
        assert_eq!(cert.common_name.as_deref(), Some("a device"));
        let point = VerifyingKey::from(&key).to_sec1_point(false);
        assert_eq!(cert.public_key(), point.as_bytes());
        assert_eq!(cert.key_hash(), sha256(&p256_spki_of(point.as_bytes())));
        let sig: Signature = key.sign(b"hello");
        assert!(cert.verifies(b"hello", sig.to_der().as_bytes()));
        assert!(!cert.verifies(b"other", sig.to_der().as_bytes()));
        assert!(!cert.verifies(b"hello", b"no signature"));
        assert!(Cert::parse(&der[..der.len() - 1]).is_err());
        assert!(signing_key(b"no key").is_err());
    }
}
