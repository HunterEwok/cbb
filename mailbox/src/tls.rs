// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The server's TLS (docs/mailbox.md, "A server's address"): its own key and
//! certificate, made at the first start, or those of a public CA from files,
//! which are read again when they change.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use cbb_core::certs::{Cert, new_key, self_signed, signing_key};
use cbb_core::error::{Error, Result, Wrap};
use cbb_core::secret::Zeroizing;
use cbb_core::tls::{TlsError, provider};
use rustls::ServerConfig;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, UnixTime};
use rustls::time_provider::TimeProvider;

use crate::disk::private_file;
use crate::{Log, lock};

/// Where the certificate and its key come from.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Keys {
    /// The server's own, in its folder.
    Own,
    /// PEM files of a public CA: the chain, and the PKCS #8 key.
    Files(PathBuf, PathBuf),
}

/// rustls asks the date for tickets, of which there are none.
#[derive(Debug)]
struct Date;

impl TimeProvider for Date {
    fn current_time(&self) -> Option<UnixTime> {
        let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
        Some(UnixTime::since_unix_epoch(since.unwrap_or(Duration::ZERO)))
    }
}

/// When a file changed and how long it is.
type Stamp = Option<(SystemTime, u64)>;

struct Now {
    config: Arc<ServerConfig>,
    key: [u8; 32],
    stamps: [Stamp; 2],
}

pub struct Tls {
    keys: Keys,
    now: Mutex<Now>,
}

fn stamps(keys: &Keys) -> [Stamp; 2] {
    let of = |p: &Path| fs::metadata(p).ok().and_then(|m| Some((m.modified().ok()?, m.len())));
    match keys {
        Keys::Own => [None; 2],
        Keys::Files(c, k) => [of(c), of(k)],
    }
}

fn config(chain: Vec<CertificateDer<'static>>, key: PrivateKeyDer<'static>) -> Result<(Arc<ServerConfig>, [u8; 32])> {
    let bad = |e| Error::with(cbb_core::en!("cannot use the certificate with its key"), TlsError(e));
    let leaf = chain.first().ok_or_else(|| Error::msg(cbb_core::en!("the certificate file holds no certificate")))?;
    let spki = Cert::parse(leaf).wrap(cbb_core::en!("cannot read the certificate"))?.key_hash();
    let mut cfg = ServerConfig::builder_with_details(Arc::new(provider()), Arc::new(Date))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(bad)?
        .with_no_client_auth()
        .with_single_cert(chain, key)
        .map_err(bad)?;
    cfg.alpn_protocols = vec![b"http/1.1".to_vec()];
    // Neither tickets nor early data: each connection stands for itself.
    cfg.send_tls13_tickets = 0;
    cfg.max_early_data_size = 0;
    Ok((Arc::new(cfg), spki))
}

/// Reads a file of the server's own, or makes it whole.
fn read_or_make(path: &Path, make: impl FnOnce() -> Result<Vec<u8>>) -> Result<Vec<u8>> {
    let at = |what: &str| cbb_core::en!("cannot {} {}", what, path.display());
    match fs::read(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        r => return r.map_err(|e| Error::with(at("read"), e)),
    }
    let b = make()?;
    let tmp = path.with_extension("new");
    let write = || {
        let _ = fs::remove_file(&tmp);
        let mut f = private_file(&tmp)?;
        f.write_all(&b)?;
        f.sync_all()?;
        fs::rename(&tmp, path)
    };
    write().map_err(|e| Error::with(at("write"), e))?;
    Ok(b)
}

fn load(keys: &Keys, dir: &Path) -> Result<(Arc<ServerConfig>, [u8; 32])> {
    match keys {
        Keys::Own => {
            let key = Zeroizing::new(read_or_make(&dir.join("key.p8"), new_key)?);
            let signer = signing_key(&key)?;
            let cert = read_or_make(&dir.join("cert.der"), || self_signed("cbb-mailbox", &signer))?;
            config(vec![cert.into()], PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.to_vec())))
        }
        Keys::Files(cert, key) => {
            let at = |p: &Path| cbb_core::en!("cannot read {}", p.display());
            let chain = CertificateDer::pem_file_iter(cert).and_then(Iterator::collect);
            let chain = chain.map_err(|e| Error::with(at(cert), e))?;
            let key = PrivatePkcs8KeyDer::from_pem_file(key).map_err(|e| Error::with(at(key), e))?;
            config(chain, key.into())
        }
    }
}

impl Tls {
    pub fn load(keys: Keys, dir: &Path) -> Result<Tls> {
        let stamps = stamps(&keys);
        let (config, key) = load(&keys, dir)?;
        Ok(Tls { keys, now: Mutex::new(Now { config, key, stamps }) })
    }

    pub fn config(&self) -> Arc<ServerConfig> {
        lock(&self.now).config.clone()
    }

    /// The SHA-256 of the public key, by which a device knows the server.
    pub fn key(&self) -> [u8; 32] {
        lock(&self.now).key
    }

    /// Takes a new certificate when its files changed. One that cannot be
    /// used leaves the old one in use, and says so once.
    pub fn renew(&self, log: &Log) {
        let new = stamps(&self.keys);
        if new == lock(&self.now).stamps {
            return;
        }
        let got = load(&self.keys, Path::new(""));
        let mut now = lock(&self.now);
        now.stamps = new;
        match got {
            Ok((config, key)) => {
                (now.config, now.key) = (config, key);
                log("mailbox: took the new certificate");
            }
            Err(e) => log(&cbb_core::said!("mailbox: kept the old certificate: {}", e.for_log())),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::disk::tests::Folder;

    fn pem(kind: &str, der: &[u8]) -> String {
        const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut s = String::new();
        for c in der.chunks(3) {
            let n = c.iter().fold(0u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - c.len()));
            for i in 0..4 {
                s.push(if i <= c.len() { DIGITS[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
            }
        }
        let lines: Vec<&str> = s.as_bytes().chunks(64).map(|l| std::str::from_utf8(l).unwrap()).collect();
        format!("-----BEGIN {kind}-----\n{}\n-----END {kind}-----\n", lines.join("\n"))
    }

    /// Writes a new key and its certificate as PEM files.
    pub fn files(dir: &Path) -> (PathBuf, PathBuf) {
        fs::create_dir_all(dir).unwrap();
        let key = new_key().unwrap();
        let cert = self_signed("a server", &signing_key(&key).unwrap()).unwrap();
        let (c, k) = (dir.join("chain.pem"), dir.join("key.pem"));
        fs::write(&c, pem("CERTIFICATE", &cert)).unwrap();
        fs::write(&k, pem("PRIVATE KEY", &key)).unwrap();
        (c, k)
    }

    #[test]
    fn the_own_key_stays() {
        let f = Folder::new();
        fs::create_dir_all(&f.0).unwrap();
        let first = Tls::load(Keys::Own, &f.0).unwrap().key();
        assert_eq!(Tls::load(Keys::Own, &f.0).unwrap().key(), first);
        fs::write(f.0.join("key.p8"), b"spoiled").unwrap();
        assert!(Tls::load(Keys::Own, &f.0).is_err(), "a spoiled key is never replaced by itself");
    }

    #[test]
    fn a_new_certificate_is_taken_without_a_restart() {
        let f = Folder::new();
        let (c, k) = files(&f.0);
        let t = Tls::load(Keys::Files(c.clone(), k.clone()), &f.0).unwrap();
        let said = Arc::new(Mutex::new(Vec::new()));
        let log: Log = {
            let said = said.clone();
            Arc::new(move |s: &str| lock(&said).push(s.to_string()))
        };
        let first = t.key();
        t.renew(&log);
        assert_eq!((t.key(), lock(&said).len()), (first, 0));
        // Half a change: the key of another certificate.
        let good = fs::read(&k).unwrap();
        fs::write(&k, b"-----BEGIN PRIVATE KEY-----\nAAAA\n-----END PRIVATE KEY-----\n").unwrap();
        t.renew(&log);
        t.renew(&log);
        assert_eq!((t.key(), lock(&said).len()), (first, 1));
        assert!(lock(&said)[0].contains("kept the old certificate"), "{:?}", lock(&said));
        drop(good);
        files(&f.0);
        t.renew(&log);
        assert_ne!(t.key(), first);
        fs::write(&c, b"nothing").unwrap();
        assert!(Tls::load(Keys::Files(c, k), &f.0).is_err());
    }
}
