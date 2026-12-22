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

fn clock() -> Clock {
    Arc::new(SystemClock)
}

/// A device's self-signed certificate and its key.
fn device() -> (Vec<u8>, Vec<u8>) {
    let key = new_key().unwrap();
    let cert = self_signed("a device", &signing_key(&key).unwrap()).unwrap();
    (cert, key)
}

/// Moves the bytes between two sessions until neither has any to send.
fn shuttle(a: &mut Session, b: &mut Session) {
    loop {
        let (x, y) = (a.take_outgoing(), b.take_outgoing());
        if x.is_empty() && y.is_empty() {
            return;
        }
        b.feed(&x).unwrap();
        a.feed(&y).unwrap();
    }
}

fn read_all(s: &mut Session) -> Vec<u8> {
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
