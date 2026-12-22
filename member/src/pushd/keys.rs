// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The push service's own key and its certificate, whose key members pin,
//! in one PEM file.

use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use p256::ecdsa::{Signature, VerifyingKey, signature::Signer};

use cbb_core::certs;

use crate::error::{Error, Result};

/// The service's key.
pub struct Keys {
    /// Its certificate, DER, and the PKCS #8 P-256 key of it.
    pub cert: Vec<u8>,
    pub key: Vec<u8>,
}

impl Keys {
    /// Makes a new key with a self-signed P-256 certificate, which only its
    /// pin names.
    pub fn new() -> Result<Keys> {
        let der = cbb_core::identity::new_key()?;
        let key = cbb_core::identity::signing_key(&der)?;
        let point = VerifyingKey::from(&key).to_sec1_point(false);
        let cert = certs::server_cert_by(point.as_bytes(), &mut |tbs| {
            let sig: Signature = key.sign(tbs);
            Ok(sig.to_der().as_bytes().to_vec())
        })?;
        Ok(Keys { cert, key: der })
    }

    /// The pin of the service's key, which members are given with its
    /// address: the SHA-256 of its SubjectPublicKeyInfo, in base64.
    pub fn pin(&self) -> Result<String> {
        let c = certs::Cert::parse(&self.cert)?;
        Ok(STANDARD.encode(c.key_hash()))
    }

    /// The keys as the key file holds them.
    fn to_pem(&self) -> String {
        [("PRIVATE KEY", &self.key[..]), ("CERTIFICATE", &self.cert[..])].iter().map(|(t, b)| pem(t, b)).collect()
    }

    /// Reads the keys from a key file.
    fn from_pem(data: &str) -> Result<Keys> {
        let (mut key, mut cert) = (None, None);
        for (t, b) in blocks(data)? {
            match t.as_str() {
                "PRIVATE KEY" if key.is_none() => key = Some(b),
                "CERTIFICATE" if cert.is_none() => cert = Some(b),
                _ => {}
            }
        }
        let (Some(key), Some(cert)) = (key, cert) else {
            return Err(Error::msg("it holds no key and certificate"));
        };
        let signing = cbb_core::identity::signing_key(&key)?;
        let c = certs::Cert::parse(&cert)?;
        if c.public_key() != VerifyingKey::from(&signing).to_sec1_point(false).as_bytes() {
            return Err(Error::msg("its key is not the one of its certificate"));
        }
        Ok(Keys { cert, key })
    }

    /// Reads the keys from path, and makes them first if the file does not
    /// exist.
    pub fn load(path: &Path) -> Result<Keys> {
        match std::fs::read_to_string(path) {
            Ok(data) => Keys::from_pem(&data).map_err(|e| Error::msg(format!("{}: {e}", path.display()))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let k = Keys::new()?;
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir)
                        .map_err(|e| Error::with(format!("cannot make {}", dir.display()), e))?;
                }
                crate::files::write_atomic(path, k.to_pem().as_bytes(), 0o600)?;
                Ok(k)
            }
            Err(e) => Err(Error::with(format!("cannot read {}", path.display()), e)),
        }
    }
}

fn pem(t: &str, b: &[u8]) -> String {
    let body = STANDARD.encode(b);
    let lines: Vec<&str> = body.as_bytes().chunks(64).map(|c| std::str::from_utf8(c).unwrap_or("")).collect();
    format!("-----BEGIN {t}-----\n{}\n-----END {t}-----\n", lines.join("\n"))
}

/// The PEM blocks of data, with their types.
fn blocks(data: &str) -> Result<Vec<(String, Vec<u8>)>> {
    let mut out = Vec::new();
    let mut cur: Option<(String, String)> = None;
    for line in data.lines().map(str::trim) {
        if let Some(t) = line.strip_prefix("-----BEGIN ").and_then(|l| l.strip_suffix("-----")) {
            cur = Some((t.to_string(), String::new()));
        } else if let Some(t) = line.strip_prefix("-----END ").and_then(|l| l.strip_suffix("-----")) {
            match cur.take() {
                Some((open, body)) if open == t => {
                    let b = STANDARD.decode(body).map_err(|_| Error::msg(format!("a {t} block is not base64")))?;
                    out.push((open, b));
                }
                _ => return Err(Error::msg("a PEM block does not end")),
            }
        } else if let Some((_, body)) = cur.as_mut() {
            body.push_str(line);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn made_once_then_read() {
        let dir = std::env::temp_dir().join(format!("cbb-push-keys-{}", certs::random_id()));
        let path = dir.join("push.pem");
        let k = Keys::load(&path).unwrap();
        let again = Keys::load(&path).unwrap();
        assert_eq!((&k.cert, &k.key), (&again.cert, &again.key));
        assert_eq!(k.pin().unwrap().len(), 44);
        // Another block in the file is none of the service's business.
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path, format!("{text}{}", pem("OTHER", &[7; 32]))).unwrap();
        assert_eq!(Keys::load(&path).unwrap().key, k.key);
        // A key that is not the certificate's, or no certificate, is refused.
        let other = Keys::new().unwrap();
        std::fs::write(&path, format!("{}{}", pem("PRIVATE KEY", &other.key), pem("CERTIFICATE", &k.cert))).unwrap();
        assert!(Keys::load(&path).is_err(), "another certificate's key is taken");
        std::fs::write(&path, pem("PRIVATE KEY", &k.key)).unwrap();
        assert!(Keys::load(&path).is_err(), "a file without a certificate is taken");
        let _ = std::fs::remove_dir_all(dir);
    }
}
