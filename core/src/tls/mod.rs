// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The TLS 1.3 of connections, on rustls without an operating system: the
//! crypto provider (provider.rs), the configurations of a connection between
//! two devices, a connection without I/O (session.rs) and its exporter
//! (exporter.rs). Between devices
//! TLS hides from listeners what the bus says in the clear; each end shows a
//! throw-away certificate and takes any, and the bus proves the devices. What
//! a connection to a web server needs is in web.rs.
//!
//! rustls takes the time from the TimeProvider each configuration is
//! given: the system clock on Linux, the clock a microcontroller set from
//! the network.

mod exporter;
mod hybrid;
mod provider;
mod session;
#[cfg(feature = "web")]
pub mod web;

use alloc::string::ToString;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

pub use provider::provider;
/// The rustls this TLS is built on, for its types.
pub use rustls;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::time_provider::TimeProvider;
use rustls::{DigitallySignedStruct, DistinguishedName, SignatureScheme};
pub use session::Session;

use crate::certs::Cert;
use crate::error::{Error, Result};

/// The clock of the TLS configurations.
pub type Clock = Arc<dyn TimeProvider>;

/// A rustls error as a cause of this crate's errors (rustls's own error
/// type is an error only with the standard library).
pub struct TlsError(pub rustls::Error);

impl fmt::Display for TlsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl fmt::Debug for TlsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

impl core::error::Error for TlsError {}

fn tls_err(msg: &str) -> rustls::Error {
    rustls::Error::General(msg.to_string())
}

/// Verifies the TLS 1.3 handshake signature with the key of the
/// certificate, ECDSA P-256 with SHA-256.
fn verify_sig(
    message: &[u8],
    cert: &CertificateDer<'_>,
    dss: &DigitallySignedStruct,
) -> Result<HandshakeSignatureValid, rustls::Error> {
    if dss.scheme != provider::SCHEME {
        return Err(rustls::PeerMisbehaved::SignedHandshakeWithUnadvertisedSigScheme.into());
    }
    let c = Cert::parse(cert).map_err(|e| tls_err(e.message()))?;
    if !c.verifies(message, dss.signature()) {
        return Err(rustls::Error::InvalidCertificate(rustls::CertificateError::BadSignature));
    }
    Ok(HandshakeSignatureValid::assertion())
}

fn no_tls12() -> Result<HandshakeSignatureValid, rustls::Error> {
    Err(tls_err("devices use TLS 1.3 only"))
}

fn client_builder(clock: &Clock) -> Result<rustls::ConfigBuilder<rustls::ClientConfig, rustls::WantsVerifier>> {
    rustls::ClientConfig::builder_with_details(Arc::new(provider::hybrid()), clock.clone())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| Error::with(crate::en!("cannot set up TLS"), TlsError(e)))
}

fn server_builder(clock: &Clock) -> Result<rustls::ConfigBuilder<rustls::ServerConfig, rustls::WantsVerifier>> {
    rustls::ServerConfig::builder_with_details(Arc::new(provider::hybrid()), clock.clone())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| Error::with(crate::en!("cannot set up TLS"), TlsError(e)))
}

/// Takes any certificate of the peer that signed the handshake with its
/// key: the bus proves who it is.
#[derive(Debug)]
struct AnyPeer;

impl ServerCertVerifier for AnyPeer {
    fn verify_server_cert(
        &self,
        _: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        no_tls12()
    }

    fn verify_tls13_signature(
        &self,
        m: &[u8],
        c: &CertificateDer<'_>,
        d: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_sig(m, c, d)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![provider::SCHEME]
    }
}

impl ClientCertVerifier for AnyPeer {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }

    fn verify_client_cert(
        &self,
        _: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: UnixTime,
    ) -> Result<ClientCertVerified, rustls::Error> {
        Ok(ClientCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        no_tls12()
    }

    fn verify_tls13_signature(
        &self,
        m: &[u8],
        c: &CertificateDer<'_>,
        d: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_sig(m, c, d)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![provider::SCHEME]
    }
}

fn own_identity(cert: &[u8], key: &[u8]) -> (Vec<CertificateDer<'static>>, PrivateKeyDer<'static>) {
    (vec![CertificateDer::from(cert.to_vec())], PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.to_vec())))
}

/// The configuration of the end that is dialed: TLS 1.3 and X25519MLKEM768
/// only, ALPN protocol, its certificate with its PKCS #8 key, any client certificate
/// required, and no session tickets.
pub fn server(cert: &[u8], key: &[u8], protocol: &[u8], clock: &Clock) -> Result<rustls::ServerConfig> {
    let (chain, key) = own_identity(cert, key);
    let mut cfg = server_builder(clock)?
        .with_client_cert_verifier(Arc::new(AnyPeer))
        .with_single_cert(chain, key)
        .map_err(|e| Error::with(crate::en!("cannot use this device's certificate"), TlsError(e)))?;
    cfg.alpn_protocols = vec![protocol.to_vec()];
    cfg.send_tls13_tickets = 0;
    Ok(cfg)
}

/// The configuration of the end that dials, to a [`server`].
pub fn client(cert: &[u8], key: &[u8], protocol: &[u8], clock: &Clock) -> Result<rustls::ClientConfig> {
    let (chain, key) = own_identity(cert, key);
    let mut cfg = client_builder(clock)?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(AnyPeer))
        .with_client_auth_cert(chain, key)
        .map_err(|e| Error::with(crate::en!("cannot use this device's certificate"), TlsError(e)))?;
    cfg.alpn_protocols = vec![protocol.to_vec()];
    cfg.resumption = rustls::client::Resumption::disabled();
    Ok(cfg)
}

/// Takes the one server whose public key has this SHA-256, whatever name,
/// dates and signer its certificate has.
#[derive(Debug)]
struct OfKey([u8; 32]);

impl ServerCertVerifier for OfKey {
    fn verify_server_cert(
        &self,
        cert: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let hash = Cert::parse(cert).map_err(|e| tls_err(e.message()))?.key_hash();
        if hash != self.0 {
            return Err(rustls::Error::InvalidCertificate(rustls::CertificateError::ApplicationVerificationFailure));
        }
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        no_tls12()
    }

    fn verify_tls13_signature(
        &self,
        m: &[u8],
        c: &CertificateDer<'_>,
        d: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_sig(m, c, d)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![provider::SCHEME]
    }
}

/// The configuration of a client of the server whose public key (its
/// SubjectPublicKeyInfo) has this SHA-256 (docs/mailbox.md, "A server's
/// address"): the handshake fails with any other, before the client has said
/// anything. The client shows no certificate.
pub fn client_of_key(key: [u8; 32], protocol: &[u8], clock: &Clock) -> Result<rustls::ClientConfig> {
    let mut cfg = rustls::ClientConfig::builder_with_details(Arc::new(provider()), clock.clone())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| Error::with(crate::en!("cannot set up TLS"), TlsError(e)))?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(OfKey(key)))
        .with_no_client_auth();
    cfg.alpn_protocols = vec![protocol.to_vec()];
    cfg.resumption = rustls::client::Resumption::disabled();
    Ok(cfg)
}

/// The name a [`client`] gives for the other end, which has none that TLS
/// checks.
#[allow(clippy::expect_used, reason = "a fixed, valid DNS name")]
pub fn server_name() -> ServerName<'static> {
    ServerName::try_from("cbb.invalid").expect("a valid DNS name")
}

#[cfg(test)]
mod tests;
