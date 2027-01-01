// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! UnifiedPush: one byte, whether the push is loud, posted to the endpoint the
//! phone's distributor gave (RFC 8030), encrypted to the phone's keys (RFC 8291,
//! `aes128gcm`). The endpoint is a URL a phone named, so beside its shape
//! (`target.rs`) the sender:
//!
//! - resolves the name once per send and connects to that address only,
//!   and only when it is global (`target.rs`), so no name leads it to a private,
//!   loopback, link-local or reserved address, however its DNS answers
//!   later;
//! - follows no redirect: an answer of 3xx is a failure;
//! - sends at most one message, reads at most 4 KiB of the answer, and
//!   gives the whole send (the lookup included) 8 s;
//! - budgets per asker (`Push::source`) and host (a name lowercased); per asker
//!   and address dialed; and per address for every asker together, which
//!   refuses only the askers that already sent there most, so that neither
//!   a stranger's sends to a distributor's host nor many names at one
//!   address starve the others;
//! - a host that answered 429 waits as long as it asked (at most a day),
//!   for the asker that was told so only; that name at that address waits for
//!   everyone only when three askers were told so within ten minutes, and
//!   then at most five minutes; no other name at the address ever waits
//!   for it, so names of a stranger's own never close the address of the
//!   phone's distributor;
//! - keeps its tables bounded (`shares.rs`), each
//!   asker a share: when one is full, the asker with the most entries
//!   loses its oldest, and no one is refused for it.
//!
//! With a VAPID key (RFC 8292) every post carries
//! `Authorization: vapid t=…, k=…`: a token signed with that key (ES256)
//! for the endpoint's origin, valid 12 hours and made again after one, and
//! the key's public point. A phone that registered with its distributor
//! under the key (keys.json lists it with `use` `vapid`) gets posts only
//! from the holder of the key; one that registered without it takes them
//! either way.

use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes128Gcm, Nonce};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hkdf::Hkdf;
use p256::elliptic_curve::sec1::ToSec1Point;
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, StreamOwned};
use sha2::Sha256;

use super::budget::{Bucket, Rate, key, share, take};
use super::shares::{Payer, Shared};
use super::{Done, Outcome, Push, Way};

/// The record size the header names: one record holds the whole body.
const RS: u32 = 4096;
/// The whole send, the lookup included.
const DEADLINE: Duration = Duration::from_secs(8);
/// The most of an answer read.
const MAX_ANSWER: usize = 4096;
/// Sends an hour and the burst: per asker and host, per asker and
/// address, and per address for every asker.
const PER_ASKER_HOST: Rate = Rate { per_hour: 300.0, burst: 30.0 };
const PER_ASKER_ADDRESS: Rate = Rate { per_hour: 300.0, burst: 30.0 };
const PER_ADDRESS: Rate = Rate { per_hour: 6000.0, burst: 600.0 };
/// Entries held at most in each table.
const TABLE_MAX: usize = 65_536;
/// How long a name at an address waits for everyone at most, and how many
/// askers' 429s from it within the window it takes.
const ADDRESS_WAIT_MAX: Duration = Duration::from_secs(300);
const ADDRESS_WAIT_ASKERS: usize = 3;
const ADDRESS_WAIT_WINDOW: Duration = Duration::from_secs(600);
/// How long a VAPID token is valid, and how long one is used (RFC 8292
/// allows at most 24 hours).
const VAPID_LIFE: Duration = Duration::from_secs(12 * 3600);
const VAPID_REUSE: Duration = Duration::from_secs(3600);
/// The origins whose tokens are kept; the table starts over when full.
const VAPID_ORIGINS: usize = 1024;
/// RFC 8291's encryption of `plain` to the phone's `ua_public` (65 bytes)
/// and `auth`, with the sender's ephemeral key `as_secret` and `salt`: the
/// header (salt, record size, the sender's public key) and one record.
pub fn encrypt(
    plain: &[u8],
    ua_public: &[u8; 65],
    auth: &[u8; 16],
    as_secret: &p256::SecretKey,
    salt: &[u8; 16],
) -> Option<Vec<u8>> {
    let ua = p256::PublicKey::from_sec1_bytes(ua_public).ok()?;
    let as_public = as_secret.public_key().to_sec1_point(false);
    let as_public = as_public.as_bytes();
    let shared = p256::ecdh::diffie_hellman(as_secret.to_nonzero_scalar(), ua.as_affine());
    let mut key_info = b"WebPush: info\0".to_vec();
    key_info.extend_from_slice(ua_public);
    key_info.extend_from_slice(as_public);
    let mut ikm = [0u8; 32];
    Hkdf::<Sha256>::new(Some(auth), shared.raw_secret_bytes()).expand(&key_info, &mut ikm).ok()?;
    let prk = Hkdf::<Sha256>::new(Some(salt), &ikm);
    // HKDF writes the whole key and nonce into the buffers it is given.
    let mut cek = aes_gcm::Key::<Aes128Gcm>::default();
    let mut nonce = Nonce::default();
    prk.expand(b"Content-Encoding: aes128gcm\0", &mut cek).ok()?;
    prk.expand(b"Content-Encoding: nonce\0", &mut nonce).ok()?;
    let mut record = plain.to_vec();
    // The last record's delimiter, no padding.
    record.push(2);
    let sealed = Aes128Gcm::new(&cek).encrypt(&nonce, Payload { msg: &record, aad: &[] }).ok()?;
    let mut out = Vec::with_capacity(21 + as_public.len() + sealed.len());
    out.extend_from_slice(salt);
    out.extend_from_slice(&RS.to_be_bytes());
    out.push(as_public.len() as u8);
    out.extend_from_slice(as_public);
    out.extend_from_slice(&sealed);
    Some(out)
}

/// The first global address of a name's answer, or None.
pub fn pick(addrs: impl IntoIterator<Item = SocketAddr>, allowed: &dyn Fn(IpAddr) -> bool) -> Option<SocketAddr> {
    addrs.into_iter().find(|a| allowed(a.ip()))
}

/// The request's head for `path` on `host`, a body of `len` bytes kept for
/// `ttl_s`, with the VAPID authorization when there is one.
pub fn request(host: &str, path: &str, len: usize, ttl_s: u64, vapid: Option<&str>) -> String {
    let auth = vapid.map(|v| format!("Authorization: {v}\r\n")).unwrap_or_default();
    format!(
        "POST {path} HTTP/1.1\r\nHost: {host}\r\n{auth}Content-Type: application/octet-stream\r\nContent-Encoding: aes128gcm\r\nContent-Length: {len}\r\nTTL: {ttl_s}\r\nUrgency: high\r\nConnection: close\r\n\r\n"
    )
}

/// The service's VAPID key (RFC 8292) and the tokens made with it, by
/// origin.
pub struct Vapid {
    key: p256::ecdsa::SigningKey,
    /// The public point, uncompressed, in base64url: the `k` of the header.
    public: String,
    /// The `sub` of the tokens: how the distributor reaches the service's
    /// operator.
    subject: String,
    tokens: Mutex<std::collections::HashMap<String, (String, Instant)>>,
}

impl Vapid {
    /// The key from a PKCS #8 P-256 key in PEM, and the contact (an
    /// `https:` or `mailto:` URL).
    pub fn from_pem(pem: &str, subject: &str) -> crate::error::Result<Vapid> {
        use crate::error::Error;
        let b64: String = pem.lines().filter(|l| !l.starts_with("-----")).map(str::trim).collect();
        let der = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .map_err(|_| Error::msg("the VAPID key is not a PEM file"))?;
        let key = cbb_core::certs::signing_key(&der).map_err(|_| Error::msg("the VAPID key is not a P-256 key"))?;
        let ok = (subject.starts_with("https://") || subject.starts_with("mailto:"))
            && subject.len() <= 256
            && subject.bytes().all(|b| b.is_ascii_graphic() && b != b'"' && b != b'\\');
        if !ok {
            return Err(Error::msg("the VAPID contact is an https: or mailto: URL"));
        }
        let public = URL_SAFE_NO_PAD.encode(p256::PublicKey::from(key.verifying_key()).to_sec1_point(false).as_bytes());
        Ok(Vapid { key, public, subject: subject.into(), tokens: Mutex::new(Default::default()) })
    }

    /// A token for `aud` (the endpoint's origin) that expires at `exp`
    /// (seconds).
    pub fn token(&self, aud: &str, exp: u64) -> String {
        use p256::ecdsa::{Signature, signature::Signer};
        let head = URL_SAFE_NO_PAD.encode(r#"{"typ":"JWT","alg":"ES256"}"#);
        let claims = URL_SAFE_NO_PAD.encode(format!(r#"{{"aud":"{aud}","exp":{exp},"sub":"{}"}}"#, self.subject));
        let signing = format!("{head}.{claims}");
        let sig: Signature = self.key.sign(signing.as_bytes());
        format!("{signing}.{}", URL_SAFE_NO_PAD.encode(sig.to_bytes()))
    }

    /// The header's value for a post to `host`: a token kept for an hour.
    fn authorization(&self, host: &str) -> String {
        let aud = format!("https://{host}");
        let mut t = self.tokens.lock().unwrap_or_else(|e| e.into_inner());
        let fresh = t.get(&aud).filter(|(_, at)| at.elapsed() < VAPID_REUSE).map(|(tok, _)| tok.clone());
        let tok = fresh.unwrap_or_else(|| {
            let tok = self.token(&aud, super::now_s() + VAPID_LIFE.as_secs());
            if t.len() >= VAPID_ORIGINS {
                t.clear();
            }
            t.insert(aud, (tok.clone(), Instant::now()));
            tok
        });
        format!("vapid t={tok}, k={}", self.public)
    }
}

/// What an answer's status line and head mean. No redirect is followed.
pub fn outcome(answer: &[u8]) -> Done {
    let text = String::from_utf8_lossy(answer);
    let mut lines = text.split("\r\n");
    // Exactly three digits, then a space or the end of the line.
    let status = lines
        .next()
        .and_then(|l| l.strip_prefix("HTTP/1.1 ").or_else(|| l.strip_prefix("HTTP/1.0 ")))
        .filter(|l| l.len() == 3 || l.as_bytes().get(3) == Some(&b' '))
        .and_then(|l| l.get(..3))
        .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse::<u16>().ok());
    let retry = lines
        .take_while(|l| !l.is_empty())
        .find_map(|l| {
            let (k, v) = l.split_once(':')?;
            k.trim().eq_ignore_ascii_case("retry-after").then(|| v.trim().parse::<u64>().ok()).flatten()
        })
        .map(|s| Duration::from_secs(s.clamp(1, 86_400)));
    let outcome = match status {
        Some(200..=299) => return Done::new(Outcome::Sent, ""),
        Some(404 | 410) => Outcome::Gone,
        Some(429) => Outcome::Later(retry.unwrap_or(Duration::from_secs(60))),
        Some(500..=599) => Outcome::Later(retry.unwrap_or(Duration::from_secs(30))),
        // A redirect, a refusal of the request, or no answer that reads.
        _ => Outcome::NoPath,
    };
    Done::new(
        outcome,
        format!("the distributor's server answered {}", status.map_or("nothing known".into(), |s| s.to_string())),
    )
}

/// A name's recent 429s at one address: by which askers, and when.
#[derive(Clone, Default)]
struct Told {
    by: Vec<(Payer, Instant)>,
}

/// How the service reaches an endpoint: TLS with the system's roots, or for
/// the tests plain TCP to a loopback server.
enum Dial {
    Tls(Arc<ClientConfig>),
    #[cfg(test)]
    Plain,
}

/// How a host name becomes its addresses.
type Resolve = Arc<dyn Fn(&str) -> Vec<SocketAddr> + Send + Sync>;

/// The UnifiedPush path.
pub struct UnifiedPush {
    dial: Dial,
    allowed: Box<dyn Fn(IpAddr) -> bool + Send + Sync>,
    resolve: Resolve,
    budgets: Mutex<Budgets>,
    vapid: Option<Vapid>,
}

/// The budgets and waits, each table shared by the askers (each has a share
/// of it).
struct Budgets {
    /// By (asker, host).
    hosts: Shared<Bucket>,
    /// By (asker, address).
    shares: Shared<Bucket>,
    /// By address, for every asker.
    addresses: Shared<Bucket>,
    /// Until when an asker leaves a host alone, by (asker, host).
    waits: Shared<Instant>,
    /// Until when everyone leaves a name at an address alone, by (address,
    /// host).
    closed: Shared<Instant>,
    /// The recent 429s by (address, host).
    told: Shared<Told>,
}

impl Default for Budgets {
    fn default() -> Budgets {
        Budgets {
            hosts: Shared::new(TABLE_MAX),
            shares: Shared::new(TABLE_MAX),
            addresses: Shared::new(TABLE_MAX),
            waits: Shared::new(TABLE_MAX),
            closed: Shared::new(TABLE_MAX),
            told: Shared::new(TABLE_MAX),
        }
    }
}

fn ip_bytes(ip: IpAddr) -> [u8; 16] {
    match ip.to_canonical() {
        IpAddr::V4(v4) => v4.to_ipv6_mapped().octets(),
        IpAddr::V6(v6) => v6.octets(),
    }
}

/// The wait left under k in t, if any.
fn waiting(t: &mut Shared<Instant>, k: &[u8; 32], now: Instant) -> Option<Duration> {
    match t.get(k).copied() {
        Some(until) if until > now => Some(until - now),
        Some(_) => {
            t.remove(k);
            None
        }
        None => None,
    }
}

fn system_resolve(host: &str) -> Vec<SocketAddr> {
    (host, 443).to_socket_addrs().map(|a| a.collect()).unwrap_or_default()
}

/// Looks host up within `limit`; nothing when the lookup takes longer
/// (the system's resolver has no limit of ours, so it runs aside).
fn resolve_within(resolve: &Resolve, host: &str, limit: Duration) -> Vec<SocketAddr> {
    let (tx, rx) = std::sync::mpsc::channel();
    let (r, h) = (resolve.clone(), host.to_string());
    if std::thread::Builder::new()
        .name("cbb-wake lookup".into())
        .spawn(move || {
            let _ = tx.send(r(&h));
        })
        .is_err()
    {
        return Vec::new();
    }
    rx.recv_timeout(limit).unwrap_or_default()
}

impl UnifiedPush {
    pub fn new(roots: rustls::RootCertStore, vapid: Option<Vapid>) -> crate::error::Result<UnifiedPush> {
        use crate::error::Context;
        let cfg = ClientConfig::builder_with_provider(Arc::new(cbb_core::tls::web::provider()))
            .with_safe_default_protocol_versions()
            .context("cannot set up the TLS toward UnifiedPush servers")?
            .with_root_certificates(roots)
            .with_no_client_auth();
        Ok(UnifiedPush {
            dial: Dial::Tls(Arc::new(cfg)),
            allowed: Box::new(super::target::public_ip),
            resolve: Arc::new(system_resolve),
            budgets: Mutex::new(Budgets::default()),
            vapid,
        })
    }

    #[cfg(test)]
    fn plain(
        allowed: impl Fn(IpAddr) -> bool + Send + Sync + 'static,
        resolve: impl Fn(&str) -> Vec<SocketAddr> + Send + Sync + 'static,
    ) -> UnifiedPush {
        UnifiedPush {
            dial: Dial::Plain,
            allowed: Box::new(allowed),
            resolve: Arc::new(resolve),
            budgets: Mutex::new(Budgets::default()),
            vapid: None,
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Budgets> {
        self.budgets.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Takes one send from the asker's budget at host, unless a 429 told
    /// the asker to leave it alone; the wait.
    fn budget(&self, source: &[u8; 32], host: &str) -> Option<Duration> {
        let now = Instant::now();
        let host = host.to_ascii_lowercase();
        let k = key(b"host", &[source, host.as_bytes()]);
        let mut b = self.lock();
        if let Some(w) = waiting(&mut b.waits, &k, now) {
            return Some(w);
        }
        take(&mut b.hosts, k, share(source), PER_ASKER_HOST, now)
    }

    /// Takes one send from the asker's share of the address and from the
    /// address's budget, unless host at the address is closed for
    /// everyone; the wait. When the address's budget is spent, only the
    /// askers that sent there most (half their share spent or more) wait
    /// for it.
    fn address(&self, source: &[u8; 32], host: &str, ip: IpAddr) -> Option<Duration> {
        let now = Instant::now();
        let ipb = ip_bytes(ip);
        let ka = key(b"address", &[&ipb]);
        let kc = key(b"closed", &[&ipb, host.to_ascii_lowercase().as_bytes()]);
        let ks = key(b"share", &[source, &ipb]);
        let payer = share(source);
        let mut b = self.lock();
        if let Some(w) = waiting(&mut b.closed, &kc, now) {
            return Some(w);
        }
        if let Some(w) = take(&mut b.shares, ks, payer, PER_ASKER_ADDRESS, now) {
            return Some(w);
        }
        let light =
            b.shares.get_mut(&ks).is_some_and(|s| s.fill(PER_ASKER_ADDRESS, now) >= PER_ASKER_ADDRESS.burst / 2.0);
        match take(&mut b.addresses, ka, payer, PER_ADDRESS, now) {
            Some(w) if !light => Some(w),
            _ => None,
        }
    }

    /// The host at ip answered the asker 429 with wait d: the asker leaves
    /// the host alone that long; that name at that address closes for
    /// everyone (five minutes at most) once three askers were told so
    /// within ten minutes. Other names at the address go on.
    fn told_to_wait(&self, source: &[u8; 32], host: &str, ip: IpAddr, d: Duration) {
        let now = Instant::now();
        let ipb = ip_bytes(ip);
        let payer = share(source);
        let host = host.to_ascii_lowercase();
        let kw = key(b"host", &[source, host.as_bytes()]);
        let ka = key(b"closed", &[&ipb, host.as_bytes()]);
        let mut b = self.lock();
        b.waits.insert(kw, now + d, payer, |u| *u <= now);
        if b.told.get(&ka).is_none() {
            b.told.insert(ka, Told::default(), payer, |t| {
                t.by.iter().all(|(_, at)| now.saturating_duration_since(*at) >= ADDRESS_WAIT_WINDOW)
            });
        }
        let Some(t) = b.told.get_mut(&ka) else { return };
        t.by.retain(|(p, at)| *p != payer && now.saturating_duration_since(*at) < ADDRESS_WAIT_WINDOW);
        t.by.push((payer, now));
        if t.by.len() >= ADDRESS_WAIT_ASKERS {
            t.by.clear();
            b.closed.insert(ka, now + d.min(ADDRESS_WAIT_MAX), payer, |u| *u <= now);
        }
    }

    fn post(
        &self,
        addr: SocketAddr,
        host: &str,
        head: &str,
        body: &[u8],
        until: Instant,
    ) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let left = until.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()).ok_or("no time left")?;
        let tcp = TcpStream::connect_timeout(&addr, left)?;
        match &self.dial {
            Dial::Tls(cfg) => {
                let conn = ClientConnection::new(cfg.clone(), ServerName::try_from(host.to_string())?)?;
                exchange(Timed { s: StreamOwned::new(conn, tcp.try_clone()?), tcp, until }, head, body)
            }
            #[cfg(test)]
            Dial::Plain => exchange(Timed { s: tcp.try_clone()?, tcp, until }, head, body),
        }
        .map_err(Into::into)
    }
}

/// A stream whose every read and write waits only for what is left of
/// the send's deadline, so a peer that answers a byte at a time still ends
/// at the deadline.
struct Timed<S> {
    s: S,
    tcp: TcpStream,
    until: Instant,
}

impl<S> Timed<S> {
    fn arm(&self) -> std::io::Result<()> {
        let left = self
            .until
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::TimedOut))?;
        self.tcp.set_read_timeout(Some(left))?;
        self.tcp.set_write_timeout(Some(left))
    }
}

impl<S: Read> Read for Timed<S> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.arm()?;
        self.s.read(buf)
    }
}

impl<S: Write> Write for Timed<S> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.arm()?;
        self.s.write(buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.arm()?;
        self.s.flush()
    }
}

fn exchange(mut s: impl Read + Write, head: &str, body: &[u8]) -> std::io::Result<Vec<u8>> {
    s.write_all(head.as_bytes())?;
    s.write_all(body)?;
    s.flush()?;
    let mut answer = Vec::new();
    let mut buf = [0u8; 1024];
    while answer.len() < MAX_ANSWER {
        match s.read(&mut buf) {
            Ok(0) => break,
            // What came is read, whatever ended it.
            Err(e) if answer.is_empty() => return Err(e),
            Err(_) => break,
            Ok(n) => answer.extend_from_slice(&buf[..n.min(MAX_ANSWER - answer.len())]),
        }
        // The status line and the head are all that is read of it.
        if answer.windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
    }
    Ok(answer)
}

/// The endpoint's host and path; the shape was checked by `up_url`.
fn split(url: &str) -> Option<(String, String)> {
    let rest = url.strip_prefix("https://")?;
    let (authority, path) = match rest.find(['/', '?']) {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let host = authority.strip_suffix(":443").unwrap_or(authority);
    let path = if path.starts_with('?') { format!("/{path}") } else { path.to_string() };
    Some((host.to_string(), path))
}

impl Way for UnifiedPush {
    fn send(&self, p: &Push<'_>) -> Done {
        let until = Instant::now() + DEADLINE;
        let Some(up) = super::UnifiedPush::read(p.token) else { return Done::no_path("the token has no form of ours") };
        let Some((host, path)) = split(up.url) else { return Done::no_path("the endpoint is no URL of ours") };
        let host = host.to_ascii_lowercase();
        let waits = |w, why: &str| Done::new(Outcome::Later(w), why);
        if let Some(w) = self.budget(&p.source, &host) {
            return waits(w, "the asker's budget at the distributor's server is spent");
        }
        // Resolved once: the address checked is the one connected to.
        let addrs = resolve_within(&self.resolve, &host, DEADLINE / 2);
        if addrs.is_empty() {
            return Done::later(30, "the name of the distributor's server gives no address");
        }
        let Some(addr) = pick(addrs, &*self.allowed) else {
            return Done::no_path("the distributor's server has no public address");
        };
        if let Some(w) = self.address(&p.source, &host, addr.ip()) {
            return waits(w, "the budget of the distributor's address is spent");
        }
        let secret = p256::SecretKey::from_bytes(&cbb_core::bytes::random_bytes::<32>().into());
        let Ok(secret) = secret else { return Done::later(1, "no key was made") };
        let Some(sealed) = encrypt(&[p.loud.into()], up.p256dh, up.auth, &secret, &cbb_core::bytes::random_bytes())
        else {
            return Done::no_path("the phone's keys do not encrypt");
        };
        let auth = self.vapid.as_ref().map(|v| v.authorization(&host));
        let ttl = p.expires_s.saturating_sub(super::now_s()).max(1);
        let head = request(&host, &path, sealed.len(), ttl, auth.as_deref());
        let answer = match self.post(addr, &host, &head, &sealed, until) {
            Ok(answer) => answer,
            Err(e) => return Done::later(30, format!("the distributor's server cannot be reached: {e}")),
        };
        let done = outcome(&answer);
        if let (Outcome::Later(w), true) =
            (&done.outcome, answer.starts_with(b"HTTP/1.1 429") || answer.starts_with(b"HTTP/1.0 429"))
        {
            self.told_to_wait(&p.source, &host, addr.ip(), *w);
        }
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
    use p256::elliptic_curve::sec1::ToSec1Point;
    use std::net::TcpListener;

    fn b(s: &str) -> Vec<u8> {
        B64.decode(s).unwrap()
    }

    /// RFC 8291, appendix A.
    #[test]
    fn the_encryption_gives_rfc_8291s_example() {
        let plain = b"When I grow up, I want to be a watermelon";
        let as_secret = p256::SecretKey::from_slice(&b("yfWPiYE-n46HLnH0KqZOF1fJJU3MYrct3AELtAQ-oRw")).unwrap();
        let ua_public: [u8; 65] =
            b("BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4")
                .try_into()
                .unwrap();
        let auth: [u8; 16] = b("BTBZMqHH6r4Tts7J_aSIgg").try_into().unwrap();
        let salt: [u8; 16] = b("DGv6ra1nlYgDCS1FRnbzlw").try_into().unwrap();
        let got = encrypt(plain, &ua_public, &auth, &as_secret, &salt).unwrap();
        let want = b(
            "DGv6ra1nlYgDCS1FRnbzlwAAEABBBP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A_yl95bQpu6cVPTpK4Mqgkf1CXztLVBSt2Ks3oZwbuwXPXLWyouBWLVWGNWQexSgSxsj_Qulcy4a-fN",
        );
        assert_eq!(B64.encode(&got), B64.encode(&want));
    }

    #[test]
    fn only_a_global_address_is_dialed_and_no_redirect_is_followed() {
        use crate::pushd::target::public_ip;
        let a = |s: &str| -> SocketAddr { s.parse().unwrap() };
        for bad in [
            "127.0.0.1:443",
            "10.1.2.3:443",
            "192.168.0.1:443",
            "100.64.0.1:443",
            "169.254.1.1:443",
            "[::1]:443",
            "[fd00::1]:443",
            "[fe80::1]:443",
            "[::ffff:10.0.0.1]:443",
            "[::127.0.0.1]:443",
            "[::808:808]:443",
            "[64:ff9b:1::a01:203]:443",
            "[2001:0:4136:e378:8000:63bf:f5fe:fdfc]:443",
            "192.0.0.8:443",
            "198.18.0.1:443",
        ] {
            assert_eq!(pick([a(bad)], &public_ip), None, "{bad}");
        }
        let outcome = |a: &[u8]| outcome(a).outcome;
        assert_eq!(pick([a("10.0.0.1:443"), a("93.184.216.34:443")], &public_ip), Some(a("93.184.216.34:443")));
        assert_eq!(outcome(b"HTTP/1.1 201 Created\r\n\r\n"), Outcome::Sent);
        assert_eq!(outcome(b"HTTP/1.1 410 Gone\r\n\r\n"), Outcome::Gone);
        assert_eq!(outcome(b"HTTP/1.1 301 Moved\r\nLocation: https://10.0.0.1/\r\n\r\n"), Outcome::NoPath);
        assert_eq!(outcome(b"HTTP/1.1 429 Slow\r\nRetry-After: 120\r\n\r\n"), Outcome::Later(Duration::from_secs(120)));
        assert_eq!(outcome(b"HTTP/1.1 503 Busy\r\n\r\n"), Outcome::Later(Duration::from_secs(30)));
        assert_eq!(outcome(b"garbage"), Outcome::NoPath);
        // The status is three digits and nothing more.
        assert_eq!(outcome(b"HTTP/1.1 2000 odd\r\n\r\n"), Outcome::NoPath);
        assert_eq!(outcome(b"HTTP/1.1 20x\r\n\r\n"), Outcome::NoPath);
        assert_eq!(outcome(b"HTTP/1.1 204\r\n\r\n"), Outcome::Sent);
        assert_eq!(outcome(b"HTTP/2 200\r\n\r\n"), Outcome::NoPath);
        assert_eq!(
            split("https://up.example.org:443/push/abc?x=1"),
            Some(("up.example.org".into(), "/push/abc?x=1".into()))
        );
        assert_eq!(split("https://up.example.org"), Some(("up.example.org".into(), "/".into())));
    }

    fn token(url: &str) -> Vec<u8> {
        let ua = p256::SecretKey::from_slice(&[7; 32]).unwrap().public_key().to_sec1_point(false);
        let p256dh: [u8; 65] = ua.as_bytes().try_into().unwrap();
        crate::pushd::UnifiedPush { url, p256dh: &p256dh, auth: &[1; 16] }.write()
    }

    #[test]
    fn a_send_posts_once_to_the_resolved_address_within_the_hosts_budget() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut got = vec![0u8; 8192];
            let mut n = 0;
            while let Ok(k) = s.read(&mut got[n..]) {
                if k == 0 {
                    break;
                }
                n += k;
                if got[..n].windows(4).position(|w| w == b"\r\n\r\n").is_some_and(|at| n >= at + 4 + 104) {
                    break;
                }
            }
            s.write_all(b"HTTP/1.1 201 Created\r\nContent-Length: 0\r\n\r\n").unwrap();
            got.truncate(n);
            got
        });
        let resolved = Arc::new(Mutex::new(0));
        let r = resolved.clone();
        let up = UnifiedPush::plain(
            |ip| ip.is_loopback(),
            move |_| {
                *r.lock().unwrap() += 1;
                vec![addr]
            },
        );
        let t = token("https://up.example.org/push/abc");
        let push =
            |token: &'static [u8]| Push { token, loud: true, expires_s: super::super::now_s() + 600, source: [1; 32] };
        let t: &'static [u8] = Box::leak(t.into_boxed_slice());
        assert_eq!(up.send(&push(t)).outcome, Outcome::Sent);
        let got = server.join().unwrap();
        let text = String::from_utf8_lossy(&got);
        assert!(text.starts_with("POST /push/abc HTTP/1.1\r\nHost: up.example.org\r\n"), "{text}");
        // The header of the record, one byte, its delimiter and its tag.
        assert!(text.contains("Content-Encoding: aes128gcm") && text.contains("Content-Length: 104"), "{text}");
        assert_eq!(*resolved.lock().unwrap(), 1, "resolved once");
        // Not a global address: nothing is dialed.
        let up2 = UnifiedPush::plain(|_| false, move |_| vec![addr]);
        assert_eq!(up2.send(&push(t)).outcome, Outcome::NoPath);
        let up3 = UnifiedPush::plain(|_| true, |_| vec![]);
        let done = up3.send(&push(t));
        assert_eq!(done.outcome, Outcome::Later(Duration::from_secs(30)), "{}", done.why);
        assert_eq!(up.send(&push(b"junk")).outcome, Outcome::NoPath, "a broken token");
        // The asker's burst of 30 at that host is spent (one went above),
        // in any case of its name; the rest of its sends wait. Another
        // asker's are its own.
        for _ in 0..29 {
            assert!(up.budget(&[1; 32], "UP.example.org").is_none());
        }
        assert!(matches!(up.send(&push(t)).outcome, Outcome::Later(_)));
        assert!(up.budget(&[2; 32], "up.example.org").is_none());
    }

    fn vapid() -> (Vapid, p256::ecdsa::VerifyingKey) {
        let der = cbb_core::certs::new_key().unwrap();
        let pem = format!(
            "-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n",
            base64::engine::general_purpose::STANDARD.encode(&der)
        );
        let v = Vapid::from_pem(&pem, "https://cbb.tools").unwrap();
        let public = *v.key.verifying_key();
        (v, public)
    }

    /// RFC 8292: an ES256 token for the endpoint's origin, with an expiry
    /// within a day and the contact, beside the key's public point.
    #[test]
    fn a_vapid_key_signs_a_token_for_the_endpoints_origin() {
        use p256::ecdsa::{Signature, signature::Verifier};
        let (v, public) = vapid();
        let header = v.authorization("up.example.org:8443");
        let (t, k) = header.strip_prefix("vapid t=").unwrap().split_once(", k=").unwrap();
        assert_eq!(B64.decode(k).unwrap(), p256::PublicKey::from(&public).to_sec1_point(false).as_bytes());
        let parts: Vec<&str> = t.split('.').collect();
        assert_eq!(B64.decode(parts[0]).unwrap(), br#"{"typ":"JWT","alg":"ES256"}"#);
        let claims: serde_json::Value = serde_json::from_slice(&B64.decode(parts[1]).unwrap()).unwrap();
        assert_eq!(claims["aud"], "https://up.example.org:8443");
        assert_eq!(claims["sub"], "https://cbb.tools");
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        let exp = claims["exp"].as_u64().unwrap();
        assert!(exp > now && exp <= now + 24 * 3600, "{exp}");
        let sig = Signature::from_slice(&B64.decode(parts[2]).unwrap()).unwrap();
        public.verify(format!("{}.{}", parts[0], parts[1]).as_bytes(), &sig).unwrap();
        // The same origin's token is used again; another origin has its own.
        assert_eq!(v.authorization("up.example.org:8443"), header);
        assert_ne!(v.authorization("ntfy.example.net"), header);
        // The head carries it; without a key it has no Authorization.
        let head = request("up.example.org", "/p", 10, 60, Some(&header));
        assert!(head.contains(&format!("\r\nAuthorization: {header}\r\n")), "{head}");
        assert!(!request("up.example.org", "/p", 10, 60, None).contains("Authorization"));
        // A key that is not one, or a contact that is no URL, is refused.
        assert!(Vapid::from_pem("x", "https://cbb.tools").is_err());
        let der = cbb_core::certs::new_key().unwrap();
        let pem = format!(
            "-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n",
            base64::engine::general_purpose::STANDARD.encode(&der)
        );
        assert!(Vapid::from_pem(&pem, "admin").is_err());
        assert!(Vapid::from_pem(&pem, "mailto:a\"b@example.org").is_err());
        assert!(Vapid::from_pem(&pem, "mailto:admin@example.org").is_ok());
    }

    #[test]
    fn a_send_ends_at_its_deadline_however_slowly_the_endpoint_answers() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut got = vec![0u8; 8192];
            let _ = s.read(&mut got);
            // One byte every second, never the end of the head.
            for _ in 0..60 {
                if s.write_all(b"H").is_err() {
                    break;
                }
                std::thread::sleep(Duration::from_secs(1));
            }
        });
        let up = UnifiedPush::plain(|ip| ip.is_loopback(), move |_| vec![addr]);
        let t = token("https://up.example.org/push/abc");
        let started = Instant::now();
        let _ = up.send(&Push { token: &t, loud: false, expires_s: u64::MAX / 2, source: [1; 32] });
        assert!(started.elapsed() < DEADLINE + Duration::from_secs(2), "{:?}", started.elapsed());
    }

    #[test]
    fn one_asker_never_spends_an_address_for_the_others() {
        let up = UnifiedPush::plain(|_| true, |_| vec![]);
        let ip: IpAddr = "93.184.216.34".parse().unwrap();
        // One asker's share of the address: its burst, then it waits.
        for _ in 0..PER_ASKER_ADDRESS.burst as usize {
            assert!(up.address(&[1; 32], "up.example.org", ip).is_none());
        }
        assert!(up.address(&[1; 32], "up.example.org", ip).is_some());
        // Enough askers to spend the address's budget for every asker...
        let askers = (PER_ADDRESS.burst / PER_ASKER_ADDRESS.burst) as u8;
        for g in 2..2 + askers {
            for _ in 0..PER_ASKER_ADDRESS.burst as usize {
                let _ = up.address(&[g; 32], "up.example.org", ip);
            }
        }
        // ...and an asker that has not sent there still goes, while one that
        // sent most waits.
        assert!(up.address(&[200; 32], "up.example.org", ip).is_none());
        let mut heavy = [7u8; 32];
        heavy[0] = 201;
        for _ in 0..(PER_ASKER_ADDRESS.burst / 2.0) as usize + 1 {
            let _ = up.address(&heavy, "up.example.org", ip);
        }
        assert!(up.address(&heavy, "up.example.org", ip).is_some());
    }

    #[test]
    fn one_names_429_closes_neither_the_address_nor_another_askers_host() {
        let up = UnifiedPush::plain(|_| true, |_| vec![]);
        let ip: IpAddr = "93.184.216.34".parse().unwrap();
        // Another asker's own name there answered 429 for a day.
        up.told_to_wait(&[9; 32], "mine.example", ip, Duration::from_secs(86_400));
        assert!(up.budget(&[9; 32], "MINE.example").is_some_and(|w| w > Duration::from_secs(86_000)));
        // One who wakes a phone, at its distributor's name at that address: goes.
        assert!(up.budget(&[1; 32], "up.example.org").is_none());
        assert!(up.address(&[1; 32], "up.example.org", ip).is_none());
        // Even at that same name, another asker goes.
        assert!(up.budget(&[2; 32], "mine.example").is_none());
        // Three askers of one maker, each told 429 by a name of its own at
        // that address: the phone's distributor's name there goes on.
        up.told_to_wait(&[10; 32], "a.example", ip, Duration::from_secs(86_400));
        up.told_to_wait(&[11; 32], "b.example", ip, Duration::from_secs(86_400));
        assert!(up.address(&[1; 32], "up.example.org", ip).is_none());
        assert!(up.address(&[1; 32], "a.example", ip).is_none(), "two askers at a name close nothing");
        // Three askers told by the same name within ten minutes close that
        // name at that address for everyone, for five minutes at most.
        up.told_to_wait(&[13; 32], "a.example", ip, Duration::from_secs(86_400));
        up.told_to_wait(&[14; 32], "a.example", ip, Duration::from_secs(86_400));
        let w = up.address(&[1; 32], "a.example", ip).expect("closed");
        assert!(w <= ADDRESS_WAIT_MAX && w > ADDRESS_WAIT_MAX - Duration::from_secs(5), "{w:?}");
        assert!(up.address(&[1; 32], "up.example.org", ip).is_none(), "another name is not closed");
        // One asker told three times is one asker.
        let other: IpAddr = "93.184.216.35".parse().unwrap();
        for _ in 0..3 {
            up.told_to_wait(&[12; 32], "c.example", other, Duration::from_secs(86_400));
        }
        assert!(up.address(&[1; 32], "c.example", other).is_none());
    }

    #[test]
    fn full_tables_make_room_from_the_asker_with_most_entries() {
        let up = UnifiedPush::plain(|_| true, |_| vec![]);
        // One asker sends to as many names as the table holds, and to as
        // many addresses.
        for i in 0..TABLE_MAX as u32 {
            assert!(up.budget(&[1; 32], &format!("n{i}.example")).is_none());
            let ip = IpAddr::from(std::net::Ipv4Addr::from(0x5d00_0000 + i));
            assert!(up.address(&[1; 32], "up.example.org", ip).is_none());
        }
        // An asker that has not sent in this hour goes, to a name and an
        // address not among them.
        assert!(up.budget(&[2; 32], "up.example.org").is_none());
        assert!(up.address(&[2; 32], "up.example.org", "203.0.113.200".parse().unwrap()).is_none());
        let b = up.lock();
        assert_eq!((b.hosts.len(), b.shares.len(), b.addresses.len()), (TABLE_MAX, TABLE_MAX, TABLE_MAX));
    }
}
