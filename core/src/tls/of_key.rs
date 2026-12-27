// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The connection to a server that is known by its key, with no certificate
//! authority (docs/mailbox.md, "A server's address").

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};

use super::provider::SCHEME;
use super::{Clock, TlsError, no_tls12, tls_err, verify_sig};
use crate::certs::Cert;
use crate::error::{Error, Result};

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
        vec![SCHEME]
    }
}

/// The configuration of a client of the server whose public key (its
/// SubjectPublicKeyInfo) has this SHA-256 (docs/mailbox.md, "A server's
/// address"): the handshake fails with any other, before the client has said
/// anything. The client shows no certificate.
pub fn client_of_key(key: [u8; 32], protocol: &[u8], clock: &Clock) -> Result<rustls::ClientConfig> {
    let mut cfg = rustls::ClientConfig::builder_with_details(Arc::new(super::web::provider()), clock.clone())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| Error::with(crate::en!("cannot set up TLS"), TlsError(e)))?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(OfKey(key)))
        .with_no_client_auth();
    cfg.alpn_protocols = vec![protocol.to_vec()];
    cfg.resumption = rustls::client::Resumption::disabled();
    Ok(cfg)
}
