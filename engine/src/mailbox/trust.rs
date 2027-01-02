// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Which server a connection takes (docs/mailbox.md, "A server's address"):
//! the one with the key of the address, or, without a key, one whose
//! certificate a public CA signed for the host, by the trust of the system.
//! The handshake fails with any other, so no request is ever sent to it.

use std::sync::Arc;

use cbb_core::error::{Error, Result};
use cbb_core::mailbox::address::{Address, Host};
use cbb_core::tls::rustls::ClientConfig;
use cbb_core::tls::rustls::client::danger::ServerCertVerifier;
use cbb_core::tls::rustls::pki_types::{CertificateDer, ServerName};
use cbb_core::tls::{TlsError, verifier_of_key, web};

use crate::cpb::lan::tls_clock;

/// What both ends speak, as ALPN names it.
pub const PROTOCOL: &[u8] = b"h2";

fn verifier(to: &Address) -> Result<Arc<dyn ServerCertVerifier>> {
    to.key.map_or_else(of_system, |key| Ok(verifier_of_key(key)))
}

/// The TLS of a connection to the server at an address.
pub fn config(to: &Address) -> Result<ClientConfig> {
    web::client(verifier(to)?, PROTOCOL, &tls_clock())
}

/// The same check where the system does the handshake, which proves that the server
/// has the key of the first of these certificates.
pub fn is_server(to: &Address, certificates: &[Vec<u8>]) -> Result<()> {
    let all: Vec<_> = certificates.iter().map(|c| CertificateDer::from(c.as_slice())).collect();
    let (own, rest) = all.split_first().ok_or_else(|| Error::msg("the server showed no certificate"))?;
    let now = tls_clock().current_time().ok_or_else(|| Error::msg("this device has no clock"))?;
    let is = verifier(to)?.verify_server_cert(own, rest, &name(to)?, &[], now);
    is.map(drop).map_err(|e| Error::with("the certificate is not the one of this server", TlsError(e)))
}

/// The name that the server's certificate must have.
pub fn name(to: &Address) -> Result<ServerName<'static>> {
    match &to.host {
        Host::Ip(a) => Ok(ServerName::IpAddress((*a).into())),
        Host::Name(n) => {
            ServerName::try_from(n.clone()).map_err(|e| Error::with(cbb_core::en!("cannot use the server's name"), e))
        }
    }
}

/// The CA file that SSL_CERT_FILE names; else the system's own check on
/// Apple's systems and Windows, which keep no CA file that every app may
/// read; else the system's CA files.
fn of_system() -> Result<Arc<dyn ServerCertVerifier>> {
    if let Some(p) = std::env::var_os("SSL_CERT_FILE") {
        return files::verifier(files::read(p.as_ref())?);
    }
    #[cfg(any(target_vendor = "apple", windows))]
    {
        let v = rustls_platform_verifier::Verifier::new(Arc::new(web::provider()));
        Ok(Arc::new(v.map_err(|e| Error::with(cbb_core::en!("cannot use the system's CA certificates"), e))?))
    }
    #[cfg(not(any(target_vendor = "apple", windows)))]
    files::verifier(files::of_system(files::BUNDLES, files::DIRS)?)
}

/// The CAs of the system as the TLS of another client takes them, where the
/// system keeps them in files.
#[cfg(not(any(target_vendor = "apple", windows)))]
pub fn roots() -> Result<cbb_core::tls::rustls::RootCertStore> {
    let all = match std::env::var_os("SSL_CERT_FILE") {
        Some(p) => files::read(p.as_ref())?,
        None => files::of_system(files::BUNDLES, files::DIRS)?,
    };
    let mut roots = cbb_core::tls::rustls::RootCertStore::empty();
    roots.add_parsable_certificates(all);
    if roots.is_empty() {
        return Err(Error::msg(cbb_core::en!("this device has no CA certificates")));
    }
    Ok(roots)
}

mod files {
    use std::path::Path;
    use std::sync::Arc;

    use cbb_core::error::{Error, Result};
    use cbb_core::tls::rustls::RootCertStore;
    use cbb_core::tls::rustls::client::WebPkiServerVerifier;
    use cbb_core::tls::rustls::client::danger::ServerCertVerifier;
    use cbb_core::tls::rustls::pki_types::CertificateDer;
    use cbb_core::tls::rustls::pki_types::pem::PemObject;
    use cbb_core::tls::web;

    /// The CA bundles of the common Linux systems, FreeBSD and HarmonyOS.
    #[cfg(not(any(target_vendor = "apple", windows)))]
    pub const BUNDLES: &[&str] = &[
        "/etc/ssl/certs/ca-certificates.crt",
        "/etc/pki/tls/certs/ca-bundle.crt",
        "/etc/ssl/ca-bundle.pem",
        "/etc/ssl/cert.pem",
        "/etc/ssl/certs/cacert.pem",
    ];

    /// The folders of Android and HarmonyOS, with a file for each CA: the one
    /// the system updates first.
    #[cfg(not(any(target_vendor = "apple", windows)))]
    pub const DIRS: &[&str] =
        &["/apex/com.android.conscrypt/cacerts", "/system/etc/security/cacerts", "/etc/security/certificates"];

    /// A certificate that does not read is left out: the others still count.
    pub fn read(path: &Path) -> Result<Vec<CertificateDer<'static>>> {
        let all = CertificateDer::pem_file_iter(path)
            .map_err(|e| Error::with(cbb_core::en!("cannot read {}", path.display()), e))?;
        Ok(all.filter_map(|c| c.ok()).collect())
    }

    /// The first bundle that exists, else the first folder with a CA in it.
    #[cfg(not(any(target_vendor = "apple", windows)))]
    pub fn of_system(bundles: &[&str], dirs: &[&str]) -> Result<Vec<CertificateDer<'static>>> {
        if let Some(p) = bundles.iter().map(Path::new).find(|p| p.exists()) {
            return read(p);
        }
        for dir in dirs {
            let Ok(entries) = std::fs::read_dir(dir) else { continue };
            let all: Vec<_> = entries.flatten().flat_map(|e| read(&e.path()).unwrap_or_default()).collect();
            if !all.is_empty() {
                return Ok(all);
            }
        }
        Ok(Vec::new())
    }

    pub fn verifier(certs: Vec<CertificateDer<'static>>) -> Result<Arc<dyn ServerCertVerifier>> {
        let mut roots = RootCertStore::empty();
        roots.add_parsable_certificates(certs);
        let v = WebPkiServerVerifier::builder_with_provider(Arc::new(roots), Arc::new(web::provider())).build();
        // An empty store is refused too.
        v.map(|v| v as Arc<dyn ServerCertVerifier>)
            .map_err(|e| Error::with(cbb_core::en!("this device has no CA certificates"), e))
    }
}

#[cfg(test)]
mod tests {
    use cbb_core::certs::testing::{issued, point};
    use cbb_core::certs::{new_key, self_signed, signing_key};
    use cbb_core::tls::rustls::pki_types::CertificateDer;
    use cbb_core::tls::rustls::pki_types::UnixTime;

    use super::*;

    #[test]
    fn a_certificate_must_be_of_a_known_ca_and_for_the_host() {
        let keys = [new_key().unwrap(), new_key().unwrap()].map(|k| signing_key(&k).unwrap());
        let ca = CertificateDer::from(self_signed("a CA", &keys[0]).unwrap());
        let leaf = CertificateDer::from(issued("a CA", &keys[0], &["one.example"], &point(&keys[1])));
        let of = |ca: CertificateDer<'static>, host: &str| {
            let to = Address::typed(&format!("{host}:1")).unwrap();
            let now = UnixTime::since_unix_epoch(std::time::Duration::from_secs(1_800_000_000));
            files::verifier(vec![ca]).unwrap().verify_server_cert(&leaf, &[], &name(&to).unwrap(), &[], now)
        };
        assert!(of(ca.clone(), "one.example").is_ok());
        assert!(of(ca, "two.example").is_err());
        let other = CertificateDer::from(self_signed("a CA", &keys[1]).unwrap());
        assert!(of(other, "one.example").is_err());
        assert!(files::verifier(Vec::new()).is_err());
    }

    /// The bundle first, then the folders; what is no certificate is left
    /// out.
    #[cfg(not(any(target_vendor = "apple", windows)))]
    #[test]
    fn the_cas_of_a_system_are_found() {
        let pem = |der: &[u8]| {
            let b = cbb_core::bytes::b64::encode(der);
            format!("-----BEGIN CERTIFICATE-----\n{b}\n-----END CERTIFICATE-----\n")
        };
        let key = signing_key(&new_key().unwrap()).unwrap();
        let ca = pem(&self_signed("a CA", &key).unwrap());
        let dir = std::env::temp_dir()
            .join(format!("cbb-trust-{}", cbb_core::bytes::hex(&cbb_core::bytes::random_bytes::<8>())));
        std::fs::create_dir_all(dir.join("empty")).unwrap();
        std::fs::create_dir_all(dir.join("cas")).unwrap();
        std::fs::write(dir.join("bundle"), format!("{ca}{ca}")).unwrap();
        std::fs::write(dir.join("cas/1.0"), &ca).unwrap();
        std::fs::write(dir.join("cas/2.0"), "no certificate").unwrap();
        let at = |n: &str| dir.join(n).to_str().unwrap().to_string();
        let (none, bundle, empty, cas) = (at("none"), at("bundle"), at("empty"), at("cas"));
        let count = |b: &[&str], d: &[&str]| files::of_system(b, d).unwrap().len();
        assert_eq!(count(&[&none, &bundle], &[&cas]), 2);
        assert_eq!(count(&[&none], &[&none, &empty, &cas]), 1);
        assert_eq!(count(&[&none], &[&empty]), 0);
        assert!(files::read(none.as_ref()).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
