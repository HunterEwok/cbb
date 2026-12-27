// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The hello against what `tools/clienthello` took from Chrome, and the
//! handshakes that follow it.

use std::collections::{BTreeMap, BTreeSet};
use std::string::String;
use std::sync::Mutex;
use std::{format, vec};

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified};
use rustls::compress::{CertCompressor, CompressionFailed, CompressionLevel};
use rustls::crypto::cipher::{
    AeadKey, Iv, MessageDecrypter, MessageEncrypter, OutboundOpaqueMessage, OutboundPlainMessage, Tls13AeadAlgorithm,
    UnsupportedOperationError,
};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::sign::{CertifiedKey, Signer, SigningKey, SingleCertAndKey};
use rustls::{
    CertificateCompressionAlgorithm, CipherSuite, ConnectionTrafficSecrets, DigitallySignedStruct, NamedGroup,
    SignatureAlgorithm, SignatureScheme, SupportedCipherSuite, Tls13CipherSuite,
};

use super::super::tests::{clock, device, read_all, shuttle};
use super::super::{Session, own_identity, server_name, web};
use super::*;

/// What a hello says, as chrome.json has it.
#[derive(Debug, PartialEq, serde::Deserialize)]
struct Said {
    version: String,
    session_id: usize,
    ciphers: Vec<String>,
    compression: String,
    first: String,
    last: String,
    extensions: BTreeMap<String, Vec<String>>,
}

#[derive(serde::Deserialize)]
struct Reference {
    hello: Said,
}

/// A hello with its numbers as they came.
struct Seen {
    random: Vec<u8>,
    session_id: Vec<u8>,
    ciphers: Vec<u16>,
    extensions: Vec<(u16, Vec<u8>)>,
}

struct Reading<'a>(&'a [u8]);

impl<'a> Reading<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        a
    }

    fn number(&mut self, bytes: usize) -> usize {
        self.take(bytes).iter().fold(0, |n, b| n << 8 | usize::from(*b))
    }

    /// A list behind its length in so many bytes.
    fn list(&mut self, bytes: usize) -> Reading<'a> {
        let n = self.number(bytes);
        Reading(self.take(n))
    }

    fn numbers(mut self) -> Vec<u16> {
        core::iter::from_fn(|| (!self.0.is_empty()).then(|| self.number(2) as u16)).collect()
    }
}

/// The hello in the records that a client sent, after the record that says
/// nothing (change_cipher_spec) if there is one.
fn seen(sent: &[u8]) -> Seen {
    let mut r = Reading(sent);
    let mut kind = r.number(1);
    r.take(2);
    let mut record = r.list(2);
    if kind == 20 {
        kind = r.number(1);
        r.take(2);
        record = r.list(2);
    }
    assert!(kind == 22 && r.0.is_empty(), "one handshake record");
    assert_eq!(record.number(1), 1, "a client's hello");
    let mut r = record.list(3);
    assert!(record.0.is_empty(), "one message");
    assert_eq!(r.take(2), [3, 3]);
    let random = r.take(32).to_vec();
    let session_id = r.list(1).0.to_vec();
    let ciphers = r.list(2).numbers();
    assert_eq!(r.take(2), [1, 0], "no compression");
    let mut list = r.list(2);
    assert!(r.0.is_empty());
    let mut extensions = Vec::new();
    while !list.0.is_empty() {
        extensions.push((list.number(2) as u16, list.list(2).0.to_vec()));
    }
    let kinds: BTreeSet<u16> = extensions.iter().map(|(kind, _)| *kind).collect();
    assert_eq!(kinds.len(), extensions.len(), "an extension comes once");
    Seen { random, session_id, ciphers, extensions }
}

fn is_grease(v: u16) -> bool {
    v & 0x0f0f == 0x0a0a && v >> 8 == v & 0xff
}

fn name(v: u16) -> String {
    if is_grease(v) { "GREASE".into() } else { format!("{v:04x}") }
}

fn names(list: Reading<'_>) -> Vec<String> {
    list.numbers().into_iter().map(name).collect()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

impl Seen {
    fn extension(&self, kind: u16) -> Option<&[u8]> {
        self.extensions.iter().find(|(k, _)| *k == kind).map(|(_, body)| body.as_slice())
    }

    fn shares(&self) -> Vec<(u16, Vec<u8>)> {
        let mut list = Reading(self.extension(0x33).unwrap()).list(2);
        let mut shares = Vec::new();
        while !list.0.is_empty() {
            shares.push((list.number(2) as u16, list.list(2).0.to_vec()));
        }
        shares
    }

    fn said(&self) -> Said {
        let mut extensions = BTreeMap::new();
        let [(first, first_body), between @ .., (last, last_body)] = self.extensions.as_slice() else {
            panic!("no extensions");
        };
        assert!(is_grease(*first) && is_grease(*last));
        for (kind, body) in between {
            assert!(!is_grease(*kind), "GREASE among the others");
            let mut r = Reading(body);
            let values = match kind {
                0x00 => {
                    let mut names = r.list(2);
                    let kind = names.number(1);
                    assert!(!names.list(2).0.is_empty() && names.0.is_empty());
                    vec![format!("a name of type {kind}")]
                }
                0x0a | 0x0d => names(r.list(2)),
                0x2b => names(r.list(1)),
                0x10 => {
                    let mut list = r.list(2);
                    core::iter::from_fn(|| {
                        (!list.0.is_empty()).then(|| String::from_utf8(list.list(1).0.to_vec()).unwrap())
                    })
                    .collect()
                }
                0x33 => {
                    r.take(body.len());
                    self.shares().iter().map(|(group, key)| format!("{}, {} bytes", name(*group), key.len())).collect()
                }
                0xfe0d => {
                    let (kind, kdf, aead) = (r.number(1), r.number(2), r.number(2));
                    r.take(1);
                    let (key, payload) = (r.list(2).0.len(), r.list(2).0.len());
                    assert!([144, 176, 208, 240].contains(&payload), "{payload}");
                    vec![format!(
                        "type {kind}, KDF {kdf:04x}, AEAD {aead:04x}, a key of {key} bytes, a hello of 128 to 224 bytes and a tag"
                    )]
                }
                _ => vec![hex(r.take(body.len()))],
            };
            assert!(r.0.is_empty(), "{kind:04x}");
            extensions.insert(name(*kind), values);
        }
        Said {
            version: "0303".into(),
            session_id: self.session_id.len(),
            ciphers: self.ciphers.iter().copied().map(name).collect(),
            compression: "00".into(),
            first: format!("GREASE {}", hex(first_body)),
            last: format!("GREASE {}", hex(last_body)),
            extensions,
        }
    }

    /// The numbers of GREASE, in the order of [`Slot`].
    fn grease(&self) -> [u16; 6] {
        let list = |kind, bytes| Reading(self.extension(kind).unwrap()).list(bytes).numbers()[0];
        let last = self.extensions.len() - 1;
        [self.ciphers[0], list(0x0a, 2), list(0x2b, 1), list(0x0d, 2), self.extensions[0].0, self.extensions[last].0]
    }

    fn order(&self) -> Vec<u16> {
        self.extensions.iter().map(|(kind, _)| *kind).collect()
    }
}

/// Takes any server that signed the handshake, as [`web::provider`] checks it.
#[derive(Debug)]
struct Any;

impl ServerCertVerifier for Any {
    fn verify_server_cert(
        &self,
        _: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> core::result::Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> core::result::Result<HandshakeSignatureValid, rustls::Error> {
        super::super::no_tls12()
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        signed: &DigitallySignedStruct,
    ) -> core::result::Result<HandshakeSignatureValid, rustls::Error> {
        let known = web::provider().signature_verification_algorithms;
        rustls::crypto::verify_tls13_signature(message, cert, signed, &known)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        web::provider().signature_verification_algorithms.supported_schemes()
    }
}

fn client_to(name: ServerName<'static>) -> Session {
    let cfg = like_chrome(Arc::new(Any), &clock()).unwrap();
    Session::client(Arc::new(cfg), name).unwrap()
}

/// The configuration of a web server with this provider.
fn web_server(provider: CryptoProvider) -> rustls::ServerConfig {
    let (cert, key) = device();
    let (chain, key) = own_identity(&cert, &key);
    let mut cfg = rustls::ServerConfig::builder_with_details(Arc::new(provider), clock())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(chain, key)
        .unwrap();
    cfg.alpn_protocols = vec![b"h2".to_vec()];
    cfg
}

/// Each of 200 hellos says what Chrome's says; the order of the extensions and
/// the numbers of GREASE are others each time, and the two X25519 keys are not
/// the same one, as neither are Chrome's.
#[test]
fn two_hundred_hellos_are_chromes() {
    let reference: Reference = serde_json::from_str(include_str!("chrome.json")).unwrap();
    let (mut orders, mut greases, mut places) = (BTreeSet::new(), vec![BTreeSet::new(); 6], BTreeSet::new());
    let mut sizes = BTreeSet::new();
    for _ in 0..200 {
        let sent = client_to(server_name()).take_outgoing();
        assert_eq!(sent[..3], [22, 3, 1], "the first record says TLS 1.0");
        let hello = seen(&sent);
        assert_eq!(hello.said(), reference.hello);
        for (all, one) in greases.iter_mut().zip(hello.grease()) {
            all.insert(one);
        }
        let [.., first, last] = hello.grease();
        assert_ne!(first, last);
        let shares = hello.shares();
        assert_eq!((shares[0].0, shares[0].1.as_slice()), (hello.grease()[1], &[0][..]));
        assert_ne!(shares[1].1[1184..], shares[2].1[..], "a key of its own");
        let order: Vec<u16> = hello.order().into_iter().filter(|kind| !is_grease(*kind)).collect();
        places.insert(order.iter().position(|kind| *kind == 0xfe0d));
        orders.insert(order);
        sizes.insert(sent.len());
    }
    assert!(orders.len() > 195, "{} orders", orders.len());
    assert_eq!(places.len(), 17, "the encrypted hello comes at every place");
    assert!(greases.iter().all(|all| all.len() == 16), "every number of GREASE");
    assert_eq!(sizes.len(), 4, "the four sizes of the encrypted hello");
}

/// A server known by its IP address gets no name (RFC 6066, section 3).
#[test]
fn an_address_is_no_name() {
    let with = seen(&client_to(server_name()).take_outgoing());
    let without = seen(&client_to("192.0.2.1".try_into().unwrap()).take_outgoing());
    let (mut with, mut without) = (with.said(), without.said());
    assert!(with.extensions.remove("0000").is_some() && without.extensions.remove("0000").is_none());
    assert_eq!(with, without);
}

/// Everything that is offered works, whichever a server picks. Asked for
/// another key share, the client repeats its hello with that share alone.
#[test]
fn whatever_is_offered_works() {
    let all = web::provider();
    for suite in &all.cipher_suites {
        for group in &all.kx_groups {
            let only = CryptoProvider { cipher_suites: vec![*suite], kx_groups: vec![*group], ..web::provider() };
            let mut s = Session::server(Arc::new(web_server(only))).unwrap();
            let mut c = client_to(server_name());
            let first = c.take_outgoing();
            s.feed(&first).unwrap();
            let first = seen(&first);
            c.feed(&s.take_outgoing()).unwrap();
            let next = c.take_outgoing();
            if matches!(group.name(), NamedGroup::secp256r1 | NamedGroup::secp384r1) {
                let second = seen(&next);
                assert!(first.random == second.random && first.session_id == second.session_id);
                assert_eq!(first.ciphers, second.ciphers);
                assert_eq!(first.order(), second.order());
                for (kind, body) in &first.extensions {
                    assert!(*kind == 0x33 || second.extension(*kind) == Some(body), "{kind:04x}");
                }
                let shares: Vec<u16> = second.shares().iter().map(|(group, _)| *group).collect();
                assert_eq!(shares, [u16::from(group.name())]);
            }
            s.feed(&next).unwrap();
            shuttle(&mut c, &mut s);
            c.write(b"ping").unwrap();
            s.write(b"pong").unwrap();
            shuttle(&mut c, &mut s);
            assert!(read_all(&mut s) == b"ping" && read_all(&mut c) == b"pong", "{:?}", (suite.suite(), group.name()));
            assert_eq!(c.alpn_protocol(), Some(&b"h2"[..]));
        }
    }
}

/// The second certificate of a chain, which [`Stored`] takes away for room.
const FILLER: [u8; 20] = [0; 20];

/// Compresses without compressing: one block of Brotli as it is. Before that it
/// puts extensions of these types into the certificate's entry, in place of the
/// second certificate, for rustls has already told the message's length.
#[derive(Debug)]
struct Stored(Vec<u16>);

impl CertCompressor for Stored {
    fn compress(&self, input: Vec<u8>, _: CompressionLevel) -> core::result::Result<Vec<u8>, CompressionFailed> {
        if self.0.is_empty() {
            return Ok(stored(&input));
        }
        // An entry is a certificate behind its length in three bytes and its
        // extensions (none) behind theirs in two.
        let room = 3 + FILLER.len() + 2;
        let mut out = input[..input.len() - room - 2].to_vec();
        let mut extensions = Vec::new();
        for kind in &self.0 {
            extensions.extend_from_slice(&kind.to_be_bytes());
            put(&mut extensions, &[]);
        }
        // The last one gets the bytes that are left.
        let left = room - extensions.len();
        let at = extensions.len() - 2;
        extensions.truncate(at);
        put(&mut extensions, &vec![9; left]);
        put(&mut out, &extensions);
        assert_eq!(out.len(), input.len());
        Ok(stored(&out))
    }

    fn algorithm(&self) -> CertificateCompressionAlgorithm {
        CertificateCompressionAlgorithm::Brotli
    }
}

/// `bytes` (up to 64 KiB) as Brotli without compression (RFC 7932, section 9).
fn stored(bytes: &[u8]) -> Vec<u8> {
    // The window of 16 bits (0), not the last block (0), a length of four
    // nibbles (00), the length less one, and that the block is as it is (1).
    let header = ((bytes.len() as u32 - 1) << 4) | 1 << 20;
    let mut out = header.to_le_bytes()[..3].to_vec();
    out.extend_from_slice(bytes);
    // An empty last block.
    out.push(3);
    out
}

/// Runs the handshake with a server and gives why the client ended it, which
/// then has sent nothing but an alert.
fn refused(cfg: rustls::ServerConfig) -> String {
    let mut s = Session::server(Arc::new(cfg)).unwrap();
    let mut c = client_to(server_name());
    s.feed(&c.take_outgoing()).unwrap();
    let e = c.feed(&s.take_outgoing()).unwrap_err();
    assert!(c.is_handshaking() && c.write(b"secret").is_err());
    // The record that says nothing, and an alert.
    let mut sent = c.take_outgoing();
    if sent.starts_with(&[20]) {
        sent.drain(..6);
    }
    assert!(sent.len() < 32, "{} bytes", sent.len());
    e.details()
}

/// A compressed certificate is taken, with the answers to what the hello asks
/// for; one that answers what nobody asked is not.
#[test]
fn a_compressed_certificate_is_unpacked() {
    let with = |kinds: &[u16]| {
        let mut cfg = web_server(web::provider());
        let compressor: &'static Stored = std::boxed::Box::leak(std::boxed::Box::new(Stored(kinds.to_vec())));
        cfg.cert_compressors = vec![compressor];
        let (cert, key) = device();
        let (mut chain, key) = own_identity(&cert, &key);
        chain.push(CertificateDer::from(FILLER.to_vec()));
        let key = web::provider().key_provider.load_private_key(key).unwrap();
        cfg.cert_resolver = Arc::new(SingleCertAndKey::from(CertifiedKey::new(chain, key)));
        cfg
    };
    for kinds in [&[][..], &[0x0012, 0xca34]] {
        let mut s = Session::server(Arc::new(with(kinds))).unwrap();
        let mut c = client_to(server_name());
        shuttle(&mut c, &mut s);
        assert!(!c.is_handshaking() && !s.is_handshaking());
    }
    for kind in [0x44cd, 0x1234, 0x0a0a] {
        assert!(refused(with(&[kind])).contains("UnknownCertificateExtension"), "{kind:04x}");
    }
}

/// What the decoder takes: a whole certificate message of the announced
/// length, within its memory.
#[test]
fn only_a_whole_message_is_unpacked() {
    let unpack = super::super::brotli::unpack;
    // `node -e` with zlib.brotliCompressSync of "a certificate " 5,000 times,
    // quality 11.
    let packed =
        [0x5b, 0x6f, 0x11, 0x81, 0x5f, 0x22, 0xac, 0x90, 0x39, 0xac, 0x1e, 0x78, 0xc7, 0x94, 0x1c, 0x09, 0x01, 0x00];
    let text = b"a certificate ".repeat(5000);
    let most = 1 << 20;
    let mut out = vec![0; text.len()];
    unpack(&packed, &mut out, most).unwrap();
    assert!(out == text);
    assert!(unpack(&packed, &mut out[1..], most).is_err(), "longer than announced");
    assert!(unpack(&packed, &mut vec![0; text.len() + 1], most).is_err(), "shorter than announced");
    assert!(unpack(&packed[..packed.len() - 1], &mut out, most).is_err(), "cut");
    assert!(unpack(&[&packed[..], &[0]].concat(), &mut out, most).is_err(), "more after the end");
    assert!(unpack(&[], &mut [], most).is_err());
    assert!(unpack(&packed, &mut out, 1 << 16).is_err(), "too little memory");
    let bytes: Vec<u8> = (0..65_536u32).map(|i| ((i * 7) >> 3) as u8).collect();
    let mut out = vec![0; bytes.len()];
    unpack(&stored(&bytes), &mut out, most).unwrap();
    assert!(out == bytes, "the largest chain");
    // A window of 16 MiB and a block that says it has as much.
    let huge = [0x0f, 0xf6, 0xff, 0xff, 0xff, 0xff];
    assert!(unpack(&huge, &mut out, most).is_err());
}

/// A key that signs with ECDSA and says it was ML-DSA, which the hello names.
#[derive(Debug)]
struct Pretends(Arc<dyn SigningKey>);

impl SigningKey for Pretends {
    fn choose_scheme(&self, offered: &[SignatureScheme]) -> Option<std::boxed::Box<dyn Signer>> {
        assert!(offered.contains(&SignatureScheme::Unknown(0x0905)) || offered.contains(&SignatureScheme::ML_DSA_65));
        Some(std::boxed::Box::new(PretendsToSign(self.0.choose_scheme(offered)?)))
    }

    fn algorithm(&self) -> SignatureAlgorithm {
        self.0.algorithm()
    }
}

#[derive(Debug)]
struct PretendsToSign(std::boxed::Box<dyn Signer>);

impl Signer for PretendsToSign {
    fn sign(&self, message: &[u8]) -> core::result::Result<Vec<u8>, rustls::Error> {
        self.0.sign(message)
    }

    fn scheme(&self) -> SignatureScheme {
        SignatureScheme::ML_DSA_65
    }
}

/// A server that signs with what the hello only names is refused.
#[test]
fn a_signature_that_is_only_named_is_refused() {
    let (cert, key) = device();
    let (chain, key) = own_identity(&cert, &key);
    let key = web::provider().key_provider.load_private_key(key).unwrap();
    let mut cfg = web_server(web::provider());
    cfg.cert_resolver = Arc::new(SingleCertAndKey::from(CertifiedKey::new(chain, Arc::new(Pretends(key)))));
    let why = refused(cfg);
    assert!(why.contains("SignedHandshakeWithUnadvertisedSigScheme"), "{why}");
}

/// A server that has TLS 1.2 alone, or picks one of its cipher suites, is
/// refused.
#[test]
fn an_older_tls_is_refused() {
    let picks = |suite: u16, extensions: &[u8]| {
        let mut c = client_to(server_name());
        let hello = seen(&c.take_outgoing());
        let mut body = vec![3, 3];
        body.extend_from_slice(&[7; 32]);
        body.push(32);
        body.extend_from_slice(&hello.session_id);
        body.extend_from_slice(&suite.to_be_bytes());
        body.push(0);
        put(&mut body, extensions);
        let mut message = vec![2, 0];
        put(&mut message, &body);
        let mut record = vec![22, 3, 3];
        put(&mut record, &message);
        let e = c.feed(&record).unwrap_err().details();
        assert!(c.take_outgoing().len() == 7 && c.write(b"secret").is_err(), "an alert alone");
        e
    };
    let why = picks(0xc02b, &[0xff, 0x01, 0, 1, 0]);
    assert!(why.contains("ServerTlsVersionIsDisabledByOurConfig"), "{why}");
    let why = picks(0xc02b, &[0, 0x2b, 0, 2, 3, 4]);
    assert!(why.contains("SelectedUnofferedCipherSuite"), "{why}");
}

/// Where a server puts an extension that rustls does not know.
#[derive(Clone, Copy)]
enum Place {
    EncryptedExtensions,
    Certificate,
}

/// Puts the bytes of an extension into the server's first flight.
fn add(flight: &mut Vec<u8>, extension: &[u8], into: Place) {
    let more = extension.len() as u8;
    let first = 4 + usize::from(flight[3]);
    let (end, lengths) = match into {
        Place::EncryptedExtensions => (first, vec![3, 5]),
        // The message, its list of certificates and the one entry's extensions.
        Place::Certificate => {
            assert_eq!(flight[first], 11, "the certificate comes next");
            let size = usize::from(flight[first + 2]) << 8 | usize::from(flight[first + 3]);
            let end = first + 4 + size;
            (end, vec![first + 3, first + 7, end - 1])
        }
    };
    for at in lengths {
        // The lengths have two bytes or three.
        let (sum, over) = flight[at].overflowing_add(more);
        flight[at] = sum;
        flight[at - 1] += u8::from(over);
    }
    flight.splice(end..end, extension.iter().copied());
}

/// The encryption of a server that adds an extension to the first messages that
/// it encrypts.
struct Adds {
    inner: &'static dyn Tls13AeadAlgorithm,
    extension: Mutex<Option<(Vec<u8>, Place)>>,
}

struct AddsOnce(std::boxed::Box<dyn MessageEncrypter>, Option<(Vec<u8>, Place)>);

impl MessageEncrypter for AddsOnce {
    fn encrypt(
        &mut self,
        m: OutboundPlainMessage<'_>,
        seq: u64,
    ) -> core::result::Result<OutboundOpaqueMessage, rustls::Error> {
        let mut plain = m.payload.to_vec();
        if plain.first() == Some(&8)
            && let Some((extension, into)) = self.1.take()
        {
            add(&mut plain, &extension, into);
        }
        self.0.encrypt(OutboundPlainMessage { typ: m.typ, version: m.version, payload: plain.as_slice().into() }, seq)
    }

    fn encrypted_payload_len(&self, payload_len: usize) -> usize {
        self.0.encrypted_payload_len(payload_len)
    }
}

impl Tls13AeadAlgorithm for Adds {
    fn encrypter(&self, key: AeadKey, iv: Iv) -> std::boxed::Box<dyn MessageEncrypter> {
        std::boxed::Box::new(AddsOnce(self.inner.encrypter(key, iv), self.extension.lock().unwrap().take()))
    }

    fn decrypter(&self, key: AeadKey, iv: Iv) -> std::boxed::Box<dyn MessageDecrypter> {
        self.inner.decrypter(key, iv)
    }

    fn key_len(&self) -> usize {
        self.inner.key_len()
    }

    fn extract_keys(
        &self,
        key: AeadKey,
        iv: Iv,
    ) -> core::result::Result<ConnectionTrafficSecrets, UnsupportedOperationError> {
        self.inner.extract_keys(key, iv)
    }
}

/// The configuration of a server that adds this extension.
fn adding(kind: u16, body: &[u8], into: Place) -> rustls::ServerConfig {
    let mut extension = kind.to_be_bytes().to_vec();
    put(&mut extension, body);
    let mut provider = web::provider();
    let aes = provider.cipher_suites[1].tls13().unwrap();
    assert_eq!(aes.common.suite, CipherSuite::TLS13_AES_128_GCM_SHA256);
    let adds = std::boxed::Box::leak(std::boxed::Box::new(Adds {
        inner: aes.aead_alg,
        extension: Mutex::new(Some((extension, into))),
    }));
    let common = rustls::crypto::CipherSuiteCommon { ..aes.common };
    let suite: &'static Tls13CipherSuite = std::boxed::Box::leak(std::boxed::Box::new(Tls13CipherSuite {
        common,
        hkdf_provider: aes.hkdf_provider,
        aead_alg: adds,
        quic: None,
    }));
    provider.cipher_suites = vec![SupportedCipherSuite::Tls13(suite)];
    web_server(provider)
}

/// A server that takes the settings of HTTP/2 in the handshake (ALPS), which
/// the hello only names, or answers GREASE, is refused at once. One that answers
/// the trust anchors, or tells the key for an encrypted hello, goes on: here to
/// the signature, which finds the message that this test changed.
#[test]
fn an_extension_that_is_only_named_is_refused() {
    for kind in [0x44cd, 0x0a0a, 0x1234] {
        let why = refused(adding(kind, &[0], Place::EncryptedExtensions));
        assert!(why.contains("UnsolicitedEncryptedExtension"), "{kind:04x}: {why}");
        let why = refused(adding(kind, &[0], Place::Certificate));
        assert!(why.contains("UnknownCertificateExtension"), "{kind:04x}: {why}");
    }
    // A list of one configuration, of a version that nobody has.
    let configurations = [0, 5, 0xfe, 0x0e, 0, 1, 0];
    for (kind, body) in [(0xca34, &[0, 0][..]), (0xfe0d, &configurations)] {
        let why = refused(adding(kind, body, Place::EncryptedExtensions));
        assert!(why.contains("BadSignature"), "{kind:04x}: {why}");
    }
    for kind in [0x0012, 0xca34] {
        let why = refused(adding(kind, &[0, 0], Place::Certificate));
        assert!(why.contains("BadSignature"), "{kind:04x}: {why}");
    }
}

/// A client with rustls's own hello asks for none of them and takes none.
#[test]
fn any_other_client_takes_no_new_extension() {
    for kind in [0x0012, 0xca34] {
        for (into, want) in [
            (Place::EncryptedExtensions, "UnsolicitedEncryptedExtension"),
            (Place::Certificate, "UnknownCertificateExtension"),
        ] {
            let mut cfg = like_chrome(Arc::new(Any), &clock()).unwrap();
            cfg.hello_layout = None;
            let mut c = Session::client(Arc::new(cfg), server_name()).unwrap();
            let mut s = Session::server(Arc::new(adding(kind, &[0], into))).unwrap();
            s.feed(&c.take_outgoing()).unwrap();
            let why = c.feed(&s.take_outgoing()).unwrap_err().details();
            assert!(why.contains(want), "{kind:04x}: {why}");
        }
    }
}
