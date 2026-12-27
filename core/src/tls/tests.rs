// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The sans-I/O session, both ends in memory.

use std::sync::Arc;

use rustls::pki_types::UnixTime;
use rustls::time_provider::TimeProvider;

use super::*;
use crate::certs::{new_key, self_signed, signing_key};

const PROTOCOL: &[u8] = b"cbb-test/1";

#[derive(Debug)]
struct SystemClock;

impl TimeProvider for SystemClock {
    fn current_time(&self) -> Option<UnixTime> {
        Some(UnixTime::now())
    }
}

pub(super) fn clock() -> Clock {
    Arc::new(SystemClock)
}

/// A device's self-signed certificate and its key.
pub(super) fn device() -> (Vec<u8>, Vec<u8>) {
    let key = new_key().unwrap();
    let cert = self_signed("a device", &signing_key(&key).unwrap()).unwrap();
    (cert, key)
}

/// Moves the bytes between two sessions until neither has any to send.
pub(super) fn shuttle(a: &mut Session, b: &mut Session) {
    loop {
        let (x, y) = (a.take_outgoing(), b.take_outgoing());
        if x.is_empty() && y.is_empty() {
            return;
        }
        b.feed(&x).unwrap();
        a.feed(&y).unwrap();
    }
}

pub(super) fn read_all(s: &mut Session) -> Vec<u8> {
    let mut out = Vec::new();
    let mut buf = [0u8; 1000];
    loop {
        let n = s.read(&mut buf);
        if n == 0 {
            return out;
        }
        out.extend_from_slice(&buf[..n]);
    }
}

fn sessions() -> (Session, Session) {
    let ((sc, sk), (cc, ck)) = (device(), device());
    let scfg = server(&sc, &sk, PROTOCOL, &clock()).unwrap();
    let ccfg = client(&cc, &ck, PROTOCOL, &clock()).unwrap();
    (Session::client(Arc::new(ccfg), server_name()).unwrap(), Session::server(Arc::new(scfg)).unwrap())
}

#[test]
fn handshake_data_and_close() {
    let (mut c, mut s) = sessions();
    assert!(c.wants_write(), "the client hello is queued at once");
    assert!(c.write(b"early").is_err(), "no data before the handshake");
    shuttle(&mut c, &mut s);
    assert!(!c.is_handshaking() && !s.is_handshaking());
    assert_eq!(c.alpn_protocol(), Some(PROTOCOL));
    assert_eq!(s.protocol_version(), Some(rustls::ProtocolVersion::TLSv1_3));
    assert_eq!(s.peer_certificates().map(|c| c.len()), Some(1), "the client certificate");

    // Small and large writes (more than one record) both ways.
    let big: Vec<u8> = (0..100_000u32).map(|i| i as u8).collect();
    c.write(b"hello").unwrap();
    c.write(&big).unwrap();
    s.write(b"welcome").unwrap();
    shuttle(&mut c, &mut s);
    let got = read_all(&mut s);
    assert_eq!(&got[..5], b"hello");
    assert_eq!(&got[5..], &big[..]);
    assert_eq!(read_all(&mut c), b"welcome");

    // Bytes that arrive one at a time.
    s.write(b"slowly").unwrap();
    for byte in s.take_outgoing() {
        c.feed(&[byte]).unwrap();
    }
    assert_eq!(read_all(&mut c), b"slowly");

    c.close().unwrap();
    shuttle(&mut c, &mut s);
    assert!(s.peer_closed());
    assert!(!c.peer_closed());
}

/// A peer that does not speak TLS fails the session, and the failure
/// stays.
#[test]
fn garbage_fails() {
    let (_, mut s) = sessions();
    assert!(s.feed(b"GET / HTTP/1.1\r\n\r\n").is_err());
    assert!(s.feed(b"").is_err());
    assert!(s.write(b"x").is_err());
}

/// A client that offers only other ALPN protocols is refused, and told
/// so with an alert.
#[test]
fn wrong_protocol_fails() {
    let ((jc, jk), (mc, mk)) = (device(), device());
    let scfg = server(&jc, &jk, PROTOCOL, &clock()).unwrap();
    let mut ccfg = client(&mc, &mk, PROTOCOL, &clock()).unwrap();
    ccfg.alpn_protocols = vec![b"cbb-other/1".to_vec()];
    let mut c = Session::client(Arc::new(ccfg), server_name()).unwrap();
    let mut s = Session::server(Arc::new(scfg)).unwrap();
    assert!(s.feed(&c.take_outgoing()).is_err());
    // The alert follows the server hello, encrypted; the client learns why.
    let err = c.feed(&s.take_outgoing()).unwrap_err();
    assert!(err.details().contains("NoApplicationProtocol"), "{}", err.details());
    assert!(err.to_string().contains(session::OTHER_VERSION), "{err}");
}

/// A peer that offers a name this version does not know beside ours
/// connects on ours.
#[test]
fn an_unknown_name_beside_ours_is_ignored() {
    let ((jc, jk), (mc, mk)) = (device(), device());
    let scfg = server(&jc, &jk, PROTOCOL, &clock()).unwrap();
    let mut ccfg = client(&mc, &mk, PROTOCOL, &clock()).unwrap();
    ccfg.alpn_protocols = vec![b"cbb-test/9".to_vec(), PROTOCOL.to_vec(), b"h2".to_vec()];
    let mut c = Session::client(Arc::new(ccfg), server_name()).unwrap();
    let mut s = Session::server(Arc::new(scfg)).unwrap();
    shuttle(&mut c, &mut s);
    assert_eq!(c.alpn_protocol(), Some(PROTOCOL));
    assert_eq!(s.alpn_protocol(), Some(PROTOCOL));
}

/// Both cipher suites work, whichever the client prefers.
#[test]
fn both_cipher_suites() {
    for suite in provider().cipher_suites {
        let ((jc, jk), (mc, mk)) = (device(), device());
        let scfg = server(&jc, &jk, PROTOCOL, &clock()).unwrap();
        let mut p = provider();
        p.cipher_suites = vec![suite];
        let ccfg = rustls::ClientConfig::builder_with_details(Arc::new(p), clock())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(AnyPeer))
            .with_client_auth_cert(vec![CertificateDer::from(mc)], PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(mk)))
            .unwrap();
        let mut ccfg = ccfg;
        ccfg.alpn_protocols = vec![PROTOCOL.to_vec()];
        let mut c = Session::client(Arc::new(ccfg), server_name()).unwrap();
        let mut s = Session::server(Arc::new(scfg)).unwrap();
        shuttle(&mut c, &mut s);
        c.write(b"ping").unwrap();
        shuttle(&mut c, &mut s);
        assert_eq!(read_all(&mut s), b"ping", "{:?}", suite.suite());
    }
}

/// A server that refuses every client certificate, as a web
/// server may.
#[derive(Debug)]
struct NoPeer;

impl rustls::server::danger::ClientCertVerifier for NoPeer {
    fn root_hint_subjects(&self) -> &[rustls::DistinguishedName] {
        &[]
    }

    fn verify_client_cert(
        &self,
        _: &rustls::pki_types::CertificateDer<'_>,
        _: &[rustls::pki_types::CertificateDer<'_>],
        _: rustls::pki_types::UnixTime,
    ) -> Result<rustls::server::danger::ClientCertVerified, rustls::Error> {
        Err(rustls::Error::InvalidCertificate(rustls::CertificateError::UnknownIssuer))
    }

    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &rustls::pki_types::CertificateDer<'_>,
        _: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Err(rustls::Error::General("no TLS 1.2".into()))
    }

    fn verify_tls13_signature(
        &self,
        _: &[u8],
        _: &rustls::pki_types::CertificateDer<'_>,
        _: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        vec![super::provider::SCHEME]
    }
}

/// A client certificate the server refuses ends the handshake with an
/// error and an alert, never a panic: the alert's flush handed rustls an
/// empty buffer while it still pointed into the client's flight, and
/// brought the process down.
#[test]
fn a_refused_client_certificate_fails_without_a_panic() {
    let ((jc, jk), (mc, mk)) = (device(), device());
    let (chain, key) = super::own_identity(&jc, &jk);
    let mut scfg = super::server_builder(&clock())
        .unwrap()
        .with_client_cert_verifier(Arc::new(NoPeer))
        .with_single_cert(chain, key)
        .unwrap();
    scfg.alpn_protocols = vec![PROTOCOL.to_vec()];
    let ccfg = client(&mc, &mk, PROTOCOL, &clock()).unwrap();
    let mut c = Session::client(Arc::new(ccfg), server_name()).unwrap();
    let mut s = Session::server(Arc::new(scfg)).unwrap();
    s.feed(&c.take_outgoing()).unwrap();
    c.feed(&s.take_outgoing()).unwrap();
    // The client's flight in pieces, as TCP may bring it: the server keeps
    // part of it when it refuses the certificate.
    let flight = c.take_outgoing();
    let mut refused = false;
    for piece in flight.chunks(40) {
        if s.feed(piece).is_err() {
            refused = true;
            break;
        }
    }
    assert!(refused, "the server took a certificate it refuses");
    assert!(!s.take_outgoing().is_empty(), "the server tells the client why");
    assert!(s.feed(b"more").is_err(), "a failed session stays failed");
}

/// The verifiers offer the one scheme of the certificates and name
/// no authority.
#[test]
fn the_verifiers_offer_one_scheme() {
    assert_eq!(ServerCertVerifier::supported_verify_schemes(&AnyPeer), vec![provider::SCHEME]);
    assert_eq!(ClientCertVerifier::supported_verify_schemes(&AnyPeer), vec![provider::SCHEME]);
    assert!(ClientCertVerifier::root_hint_subjects(&AnyPeer).is_empty());
    assert!(no_tls12().is_err());
}

const LABEL: &[u8] = b"EXPORTER-cbb-test";

/// The exporter is rustls's own at both ends of a buffered connection, and
/// comes once.
#[test]
fn the_exporter_matches_rustls() {
    let ((jc, jk), (mc, mk)) = (device(), device());
    let mut scfg = server(&jc, &jk, PROTOCOL, &clock()).unwrap();
    let mut ccfg = client(&mc, &mk, PROTOCOL, &clock()).unwrap();
    let (sx, cx) = (Arc::new(exporter::Exporter::default()), Arc::new(exporter::Exporter::default()));
    (scfg.key_log, ccfg.key_log) = (sx.clone(), cx.clone());
    let mut client = rustls::ClientConnection::new(Arc::new(ccfg), server_name()).unwrap();
    let mut server = rustls::ServerConnection::new(Arc::new(scfg)).unwrap();
    while client.is_handshaking() || server.is_handshaking() || client.wants_write() || server.wants_write() {
        let mut buf = Vec::new();
        client.write_tls(&mut buf).unwrap();
        server.read_tls(&mut &buf[..]).unwrap();
        server.process_new_packets().unwrap();
        let mut buf = Vec::new();
        server.write_tls(&mut buf).unwrap();
        client.read_tls(&mut &buf[..]).unwrap();
        client.process_new_packets().unwrap();
    }
    let want = client.export_keying_material([0u8; 32], LABEL, None).unwrap();
    assert_eq!(want, server.export_keying_material([0u8; 32], LABEL, None).unwrap());
    for x in [sx, cx] {
        assert_eq!(x.take(LABEL).as_deref(), Some(&want));
        assert!(x.take(LABEL).is_none(), "the secret is gone");
    }
}

/// The key log takes the exporter's secret and no other. A rustls that calls
/// it otherwise gives none, which this test shows first.
#[test]
fn both_ends_export_the_same_once() {
    let mut values = Vec::new();
    for _ in 0..2 {
        let ((jc, jk), (mc, mk)) = (device(), device());
        let scfg = server(&jc, &jk, PROTOCOL, &clock()).unwrap();
        let ccfg = client(&mc, &mk, PROTOCOL, &clock()).unwrap();
        let mut c = Session::exporting_client(ccfg, server_name()).unwrap();
        let mut s = Session::exporting_server(scfg).unwrap();
        assert!(c.exported(LABEL).is_none(), "the handshake is not over");
        shuttle(&mut c, &mut s);
        let value = c.exported(LABEL).expect("the key log got the secret");
        assert_eq!(s.exported(LABEL), Some(value.clone()));
        assert!(c.exported(LABEL).is_none() && s.exported(LABEL).is_none(), "once");
        values.push(value);
    }
    assert_ne!(values[0], values[1], "every connection has another one");
    let log = exporter::Exporter::default();
    rustls::KeyLog::log(&log, "CLIENT_TRAFFIC_SECRET_0", &[], &[1; 32]);
    assert!(!rustls::KeyLog::will_log(&log, "CLIENT_TRAFFIC_SECRET_0") && log.take(LABEL).is_none());
    let (mut c, mut s) = sessions();
    shuttle(&mut c, &mut s);
    assert!(c.exported(LABEL).is_none(), "a connection without an exporter has none");
}

/// This stops compiling when rustls gives its unbuffered connection an
/// exporter: a method of its own comes before one of a trait. The key log
/// goes then.
#[test]
fn the_unbuffered_connection_has_no_exporter_of_its_own() {
    trait NoExporter {
        fn export_keying_material(&self) -> bool {
            true
        }
    }
    impl NoExporter for rustls::client::UnbufferedClientConnection {}
    impl NoExporter for rustls::server::UnbufferedServerConnection {}
    let ((jc, jk), (mc, mk)) = (device(), device());
    let scfg = Arc::new(server(&jc, &jk, PROTOCOL, &clock()).unwrap());
    let ccfg = Arc::new(client(&mc, &mk, PROTOCOL, &clock()).unwrap());
    assert!(rustls::client::UnbufferedClientConnection::new(ccfg, server_name()).unwrap().export_keying_material());
    assert!(rustls::server::UnbufferedServerConnection::new(scfg).unwrap().export_keying_material());
}

/// An end that offers X25519 alone is refused, on either side.
#[test]
fn a_connection_between_devices_is_hybrid_or_none() {
    let groups = provider().kx_groups;
    assert_eq!(groups.len(), 2, "a web server may get X25519 alone");
    let mut classic = provider();
    classic.kx_groups.remove(0);
    for old_client in [true, false] {
        let ((jc, jk), (mc, mk)) = (device(), device());
        let (mut scfg, mut ccfg) =
            (server(&jc, &jk, PROTOCOL, &clock()).unwrap(), client(&mc, &mk, PROTOCOL, &clock()).unwrap());
        let (chain, key) = super::own_identity(&jc, &jk);
        if old_client {
            let builder = rustls::ClientConfig::builder_with_details(Arc::new(classic.clone()), clock());
            ccfg = builder
                .with_protocol_versions(&[&rustls::version::TLS13])
                .unwrap()
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(AnyPeer))
                .with_client_auth_cert(chain, key)
                .unwrap();
            ccfg.alpn_protocols = vec![PROTOCOL.to_vec()];
        } else {
            let builder = rustls::ServerConfig::builder_with_details(Arc::new(classic.clone()), clock());
            scfg = builder
                .with_protocol_versions(&[&rustls::version::TLS13])
                .unwrap()
                .with_client_cert_verifier(Arc::new(AnyPeer))
                .with_single_cert(chain, key)
                .unwrap();
            scfg.alpn_protocols = vec![PROTOCOL.to_vec()];
        }
        let mut c = Session::client(Arc::new(ccfg), server_name()).unwrap();
        let mut s = Session::server(Arc::new(scfg)).unwrap();
        let e = s.feed(&c.take_outgoing()).unwrap_err();
        assert!(e.details().contains("NoKxGroupsInCommon"), "{}", e.details());
    }
}

/// A client of the server with this key, with the hello that rustls itself makes.
#[cfg(feature = "web")]
fn client_of_key(key: [u8; 32], protocol: &[u8], clock: &Clock) -> Result<rustls::ClientConfig> {
    let mut cfg = rustls::ClientConfig::builder_with_details(Arc::new(web::provider()), clock.clone())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| Error::with(crate::en!("cannot set up TLS"), TlsError(e)))?
        .dangerous()
        .with_custom_certificate_verifier(verifier_of_key(key))
        .with_no_client_auth();
    cfg.alpn_protocols = vec![protocol.to_vec()];
    cfg.resumption = rustls::client::Resumption::disabled();
    Ok(cfg)
}

/// A web server that has only one of the cipher suites and of the key
/// exchanges, and the client of [`client_of_key`].
#[cfg(feature = "web")]
fn to_web_server(suite: usize, group: usize) -> (Session, Session) {
    let (cert, key) = device();
    let known = Cert::parse(&cert).unwrap().key_hash();
    let mut only = web::provider();
    only.cipher_suites = vec![only.cipher_suites[suite]];
    only.kx_groups = vec![only.kx_groups[group]];
    let (chain, key) = super::own_identity(&cert, &key);
    let mut scfg = rustls::ServerConfig::builder_with_details(Arc::new(only), clock())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(chain, key)
        .unwrap();
    scfg.alpn_protocols = vec![PROTOCOL.to_vec()];
    let ccfg = client_of_key(known, PROTOCOL, &clock()).unwrap();
    (Session::client(Arc::new(ccfg), server_name()).unwrap(), Session::server(Arc::new(scfg)).unwrap())
}

/// Every cipher suite works with every key exchange, both ways and over many
/// records; a server that wants P-256 or P-384 asks for it first.
#[cfg(feature = "web")]
#[test]
fn whatever_a_web_server_picks_works() {
    let p = web::provider();
    let suites: Vec<_> = p.cipher_suites.iter().map(|s| s.suite()).collect();
    use rustls::CipherSuite as S;
    let want = [S::TLS13_CHACHA20_POLY1305_SHA256, S::TLS13_AES_128_GCM_SHA256, S::TLS13_AES_256_GCM_SHA384];
    assert_eq!(suites, want);
    use rustls::NamedGroup as G;
    let groups: Vec<_> = p.kx_groups.iter().map(|g| g.name()).collect();
    assert_eq!(groups, [G::X25519MLKEM768, G::X25519, G::secp256r1, G::secp384r1]);
    let big: Vec<u8> = (0..100_000u32).map(|i| (i % 251) as u8).collect();
    for (suite, picked) in suites.iter().enumerate() {
        for (group, name) in groups.iter().enumerate() {
            let (mut c, mut s) = to_web_server(suite, group);
            s.feed(&c.take_outgoing()).unwrap();
            // The hello has no share of the last two, so the server only asks.
            let answer = s.take_outgoing();
            let asks = answer.len() < 200;
            assert_eq!(asks, group > 1, "{name:?}: {} bytes", answer.len());
            c.feed(&answer).unwrap();
            shuttle(&mut c, &mut s);
            assert!(!c.is_handshaking() && !s.is_handshaking(), "{picked:?} with {name:?}");
            c.write(&big).unwrap();
            s.write(&big[1..]).unwrap();
            shuttle(&mut c, &mut s);
            assert!(read_all(&mut s) == big && read_all(&mut c) == big[1..], "{picked:?} with {name:?}");
        }
    }
}

/// A record that somebody changed on its way ends the connection.
#[cfg(feature = "web")]
#[test]
fn a_changed_record_is_refused() {
    for suite in 0..web::provider().cipher_suites.len() {
        let (mut c, mut s) = to_web_server(suite, 0);
        shuttle(&mut c, &mut s);
        c.write(b"hello").unwrap();
        let mut record = c.take_outgoing();
        record[7] ^= 1;
        let e = s.feed(&record).unwrap_err();
        assert!(e.details().contains("cannot decrypt"), "{}", e.details());
        assert!(read_all(&mut s).is_empty());
    }
}

/// A server with another key hears nothing after the handshake began.
#[cfg(feature = "web")]
#[test]
fn a_server_with_another_key_is_refused() {
    let (_, mut s) = to_web_server(0, 0);
    let ccfg = client_of_key([7; 32], PROTOCOL, &clock()).unwrap();
    let mut c = Session::client(Arc::new(ccfg), server_name()).unwrap();
    s.feed(&c.take_outgoing()).unwrap();
    let e = c.feed(&s.take_outgoing()).unwrap_err();
    assert!(e.details().contains("ApplicationVerificationFailure"), "{}", e.details());
}

/// Both ends' bytes of a whole connection whose random bytes come from a
/// number, as their SHA-256: with rustls as its authors publish it the same
/// ones were sent. A new version of rustls may send others.
#[cfg(feature = "testkit")]
fn sent(client: impl FnOnce() -> rustls::ClientConfig, server: rustls::ServerConfig) -> String {
    use std::fmt::Write as _;
    let _repeats = crate::random::testing::Repeats::from(7);
    let mut c = Session::client(Arc::new(client()), server_name()).unwrap();
    let mut s = Session::server(Arc::new(server)).unwrap();
    let mut all = Vec::new();
    for round in 0..8 {
        if round == 6 {
            c.write(b"ping").unwrap();
            s.write(b"pong").unwrap();
        }
        let (x, y) = (c.take_outgoing(), s.take_outgoing());
        all.extend_from_slice(&x);
        all.extend_from_slice(&y);
        s.feed(&x).unwrap();
        c.feed(&y).unwrap();
    }
    assert!(read_all(&mut s) == b"ping" && read_all(&mut c) == b"pong");
    crate::bytes::sha256(&all).iter().fold(String::new(), |mut text, b| {
        write!(text, "{b:02x}").unwrap();
        text
    })
}

/// The hello of a browser (hello.rs) changes nothing in any other connection:
/// between two devices, and to a server known by its key, whichever group it
/// asks for.
#[cfg(feature = "testkit")]
#[test]
fn every_other_connection_keeps_its_bytes() {
    use p256::pkcs8::EncodePrivateKey as _;

    use crate::certs::testing::{issued, point};
    let identity = |b: u8| {
        let key = p256::SecretKey::from_slice(&[b; 32]).unwrap().to_pkcs8_der().unwrap().as_bytes().to_vec();
        let signer = signing_key(&key).unwrap();
        (issued("a device", &signer, &[], &point(&signer)), key)
    };
    let ((jc, jk), (mc, mk)) = (identity(1), identity(2));
    let between = || client(&mc, &mk, PROTOCOL, &clock()).unwrap();
    assert_eq!(
        sent(between, server(&jc, &jk, PROTOCOL, &clock()).unwrap()),
        "4dab2cddd13ad13bc64451ceab660c46119f1ef9d380d25e0fbbc4665a54617f"
    );
    #[cfg(feature = "web")]
    for (group, want) in [
        "6cd353a59830c9f89de01a4b01694e32b6d07f2fe5a687291bace77e2db8f703",
        "d258d7cf1793714175fbfdcf63090229d811fcba108ea22a991160690b9b07c0",
        "9aa3f4ce5985cd59e4e3eb22bb3fac9437f00e9b46ea1c8a399305cd64e69932",
        "ea1882ef6ac2cff34f02b2cb93b5423b611213c764289f0d57b571fee54a04d7",
    ]
    .into_iter()
    .enumerate()
    {
        let mut only = web::provider();
        only.kx_groups = vec![only.kx_groups[group]];
        let (chain, key) = super::own_identity(&jc, &jk);
        let mut scfg = rustls::ServerConfig::builder_with_details(Arc::new(only), clock())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(chain, key)
            .unwrap();
        scfg.alpn_protocols = vec![PROTOCOL.to_vec()];
        let known = Cert::parse(&jc).unwrap().key_hash();
        assert_eq!(sent(|| client_of_key(known, PROTOCOL, &clock()).unwrap(), scfg), want, "group {group}");
    }
}
