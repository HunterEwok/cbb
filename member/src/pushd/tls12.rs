// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! TLS 1.2 for one server: Huawei's push service refuses 1.3. Only what 1.3 is made of
//! too: an ephemeral key exchange (X25519, P-256, P-384) and AES-128-GCM (RFC 5288), on the
//! core's TLS. Everything else of `cbb` has no suite of 1.2 and so never speaks it.

use std::sync::LazyLock;

use aes_gcm::aead::AeadInOut;
use aes_gcm::{Aes128Gcm, KeyInit as _};
use hmac::{Hmac, Mac};
use rustls::crypto::cipher::{
    AeadKey, InboundOpaqueMessage, InboundPlainMessage, KeyBlockShape, MessageDecrypter, MessageEncrypter, Nonce,
    OutboundOpaqueMessage, OutboundPlainMessage, PrefixedPayload, Tls12AeadAlgorithm, UnsupportedOperationError,
    make_tls12_aad,
};
use rustls::crypto::tls12::Prf;
use rustls::crypto::{ActiveKeyExchange, CipherSuiteCommon, CryptoProvider, KeyExchangeAlgorithm};
use rustls::{CipherSuite, ConnectionTrafficSecrets, Error, SignatureScheme, SupportedCipherSuite, Tls12CipherSuite};
use sha2::Sha256;

const TAG: usize = 16;
/// The part of the nonce that each record carries.
const EXPLICIT: usize = 8;
/// The fixed part, which the handshake gives.
const FIXED: usize = 4;

/// The web's provider with the suites of TLS 1.2 behind those of 1.3.
pub fn provider() -> CryptoProvider {
    let mut p = cbb_core::tls::web::provider();
    p.cipher_suites.extend(SUITES.iter().map(SupportedCipherSuite::Tls12));
    p
}

static SUITES: LazyLock<Vec<Tls12CipherSuite>> = LazyLock::new(|| {
    use SignatureScheme as S;
    let suites = cbb_core::tls::web::provider().cipher_suites;
    // The SHA-256 of the suite of TLS 1.3 with the same cipher.
    let same = suites.iter().filter_map(SupportedCipherSuite::tls13);
    let sha256 = same.map(|s| &s.common).find(|c| c.suite == CipherSuite::TLS13_AES_128_GCM_SHA256);
    let suite = |hash_provider, suite, sign| Tls12CipherSuite {
        common: CipherSuiteCommon { suite, hash_provider, confidentiality_limit: 1 << 24 },
        prf_provider: &PrfSha256,
        kx: KeyExchangeAlgorithm::ECDHE,
        sign,
        aead_alg: &Gcm,
    };
    let both = |h| {
        [
            suite(
                h,
                CipherSuite::TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256,
                &[S::ECDSA_NISTP256_SHA256, S::ECDSA_NISTP384_SHA384][..],
            ),
            suite(
                h,
                CipherSuite::TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256,
                &[S::RSA_PSS_SHA256, S::RSA_PSS_SHA384, S::RSA_PSS_SHA512],
            ),
        ]
    };
    sha256.into_iter().flat_map(|c| both(c.hash_provider)).collect()
});

/// The pseudorandom function of TLS 1.2 (RFC 5246, section 5) with SHA-256.
struct PrfSha256;

fn mac(key: &[u8], parts: &[&[u8]]) -> [u8; 32] {
    #[allow(clippy::expect_used, reason = "HMAC takes a key of any length")]
    let mut m = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes a key of any length");
    parts.iter().for_each(|p| m.update(p));
    m.finalize().into_bytes().into()
}

impl Prf for PrfSha256 {
    fn for_key_exchange(
        &self,
        output: &mut [u8; 48],
        kx: Box<dyn ActiveKeyExchange>,
        peer: &[u8],
        label: &[u8],
        seed: &[u8],
    ) -> Result<(), Error> {
        let secret = kx.complete_for_tls_version(peer, &rustls::version::TLS12)?;
        self.for_secret(output, secret.secret_bytes(), label, seed);
        Ok(())
    }

    fn for_secret(&self, output: &mut [u8], secret: &[u8], label: &[u8], seed: &[u8]) {
        let mut a = mac(secret, &[label, seed]);
        for chunk in output.chunks_mut(a.len()) {
            let block = mac(secret, &[&a, label, seed]);
            chunk.iter_mut().zip(block).for_each(|(to, from)| *to = from);
            a = mac(secret, &[&a]);
        }
    }
}

/// AES-128-GCM for the records of TLS 1.2.
struct Gcm;

struct Way {
    key: Aes128Gcm,
    /// The fixed part of the nonce, and for the records of this side where the counted
    /// part begins.
    iv: [u8; FIXED + EXPLICIT],
}

impl Way {
    fn new(key: &AeadKey, fixed: &[u8], explicit: &[u8]) -> Box<Way> {
        #[allow(clippy::expect_used, reason = "the key_block_shape below says the length")]
        let key = Aes128Gcm::new_from_slice(key.as_ref()).expect("a key of 16 bytes");
        Box::new(Way { key, iv: nonce(fixed, explicit) })
    }
}

fn nonce(fixed: &[u8], explicit: &[u8]) -> [u8; FIXED + EXPLICIT] {
    let mut n = [0; FIXED + EXPLICIT];
    n.iter_mut().zip(fixed.iter().take(FIXED).chain(explicit)).for_each(|(to, from)| *to = *from);
    n
}

impl Tls12AeadAlgorithm for Gcm {
    fn encrypter(&self, key: AeadKey, iv: &[u8], explicit: &[u8]) -> Box<dyn MessageEncrypter> {
        Way::new(&key, iv, explicit)
    }

    fn decrypter(&self, key: AeadKey, iv: &[u8]) -> Box<dyn MessageDecrypter> {
        Way::new(&key, iv, &[])
    }

    fn key_block_shape(&self) -> KeyBlockShape {
        KeyBlockShape { enc_key_len: 16, fixed_iv_len: FIXED, explicit_nonce_len: EXPLICIT }
    }

    fn extract_keys(
        &self,
        _: AeadKey,
        _: &[u8],
        _: &[u8],
    ) -> Result<ConnectionTrafficSecrets, UnsupportedOperationError> {
        Err(UnsupportedOperationError)
    }
}

impl MessageEncrypter for Way {
    fn encrypt(&mut self, msg: OutboundPlainMessage<'_>, seq: u64) -> Result<OutboundOpaqueMessage, Error> {
        let len = msg.payload.len();
        let mut payload = PrefixedPayload::with_capacity(self.encrypted_payload_len(len));
        let nonce = Nonce::new(&self.iv.into(), seq).0;
        let (_, explicit) = nonce.split_at(FIXED);
        payload.extend_from_slice(explicit);
        payload.extend_from_chunks(&msg.payload);
        let (_, text) = payload.as_mut().split_at_mut(EXPLICIT);
        let aad = make_tls12_aad(seq, msg.typ, msg.version, len);
        let tag = self.key.encrypt_inout_detached(&nonce.into(), &aad, text.into()).map_err(|_| Error::EncryptError)?;
        payload.extend_from_slice(&tag);
        Ok(OutboundOpaqueMessage::new(msg.typ, msg.version, payload))
    }

    fn encrypted_payload_len(&self, len: usize) -> usize {
        len.saturating_add(EXPLICIT + TAG)
    }
}

impl MessageDecrypter for Way {
    fn decrypt<'a>(&mut self, mut msg: InboundOpaqueMessage<'a>, seq: u64) -> Result<InboundPlainMessage<'a>, Error> {
        let payload = &mut msg.payload;
        let len = payload.len().checked_sub(EXPLICIT + TAG).ok_or(Error::DecryptError)?;
        let (explicit, rest) = payload.split_at_mut(EXPLICIT);
        let (text, tag) = rest.split_at_mut(len);
        let nonce = nonce(&self.iv, explicit);
        let tag = <[u8; TAG]>::try_from(&*tag).map_err(|_| Error::DecryptError)?;
        let aad = make_tls12_aad(seq, msg.typ, msg.version, len);
        self.key
            .decrypt_inout_detached(&nonce.into(), &aad, text.into(), &tag.into())
            .map_err(|_| Error::DecryptError)?;
        // RFC 5246, section 6.2.1: a record holds 16 KiB at most.
        if len > 1 << 14 {
            return Err(Error::PeerSentOversizedRecord);
        }
        // The text moves to the front, where the record is read from.
        payload.copy_within(EXPLICIT..EXPLICIT + len, 0);
        payload.truncate(len);
        Ok(msg.into_plain_message())
    }
}

#[cfg(test)]
mod tests {
    use rustls::{ContentType, ProtocolVersion};

    use super::*;

    /// The known answer that the working group of TLS gives for P_SHA256
    /// (https://mailarchive.ietf.org/arch/msg/tls/fzVCzk-z3FShgGJ6DOXqM1ydxms/).
    #[test]
    fn the_prf_is_the_one_of_tls() {
        let hex = |s: &str| -> Vec<u8> {
            (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
        };
        let mut out = [0; 100];
        let (secret, seed) = (hex("9bbe436ba940f017b17652849a71db35"), hex("a0ba9f936cda311827a6f796ffd5198c"));
        PrfSha256.for_secret(&mut out, &secret, b"test label", &seed);
        let want = "e3f229ba727be17b8d122620557cd453c2aab21d07c3d495329b52d4e61edb5a6b301791e90d35c9c9a46b4e14baf9af0fa022f7077def17abfd3797c0564bab4fbc91666e9def9b97fce34f796789baa48082d122ee42c5a72e5a5110fff70187347b66";
        assert_eq!(out.to_vec(), hex(want));
    }

    /// RFC 5246, section 6.2.1: a record holds 16 KiB at most, and the peer that sends more
    /// is refused.
    #[test]
    fn a_record_holds_16_kib() {
        let random = || getrandom::u64().unwrap().to_ne_bytes();
        let (key, fixed, explicit) = ([random(), random()].concat(), random(), random());
        let way = || Way { key: Aes128Gcm::new_from_slice(&key).unwrap(), iv: nonce(&fixed[..FIXED], &explicit) };
        let sent = |len: usize| {
            let (text, kind, version) = (vec![5; len], ContentType::ApplicationData, ProtocolVersion::TLSv1_2);
            let msg = OutboundPlainMessage { typ: kind, version, payload: text.as_slice().into() };
            let mut wire = way().encrypt(msg, 3).unwrap().encode();
            // Behind the kind, the version and the length of the record.
            let (_, payload) = wire.split_at_mut(5);
            way().decrypt(InboundOpaqueMessage::new(kind, version, payload), 3).map(|m| m.payload == text)
        };
        assert_eq!(sent(1 << 14), Ok(true));
        assert_eq!(sent((1 << 14) + 1), Err(Error::PeerSentOversizedRecord));
    }

    /// Only this provider has suites of TLS 1.2.
    #[test]
    fn nothing_else_speaks_tls_1_2() {
        let old = |p: CryptoProvider| p.cipher_suites.iter().filter(|s| s.tls13().is_none()).count();
        assert_eq!(old(provider()), 2);
        assert_eq!(old(cbb_core::tls::web::provider()), 0);
    }
}
