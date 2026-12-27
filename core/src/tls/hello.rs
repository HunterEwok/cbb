// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The first message of a TLS connection laid out as a browser's
//! (docs/cryptography.md, "A hello like a browser's"). A template (chrome.rs)
//! says as data what the browser names and in which order; what differs from
//! one connection to the next is drawn here as BoringSSL draws it. rustls
//! makes the keys and runs the handshake, and a server that picks something
//! that is only named ends it.

mod chrome;
#[cfg(test)]
mod tests;

use alloc::sync::Arc;
use alloc::vec::Vec;

use chacha20::ChaCha20Rng;
use chacha20::rand_core::{Rng, SeedableRng};
use rustls::client::danger::ServerCertVerifier;
use rustls::client::{ClientHelloLayout, LaidOutClientHello, OwnClientHello, Resumption};
use rustls::crypto::{CryptoProvider, SupportedKxGroup};

use super::{Clock, TlsError};
use crate::error::{Error, Result};

/// The protocols that a browser offers a web server.
const PROTOCOLS: [&[u8]; 2] = [b"h2", b"http/1.1"];

/// The configuration of a client whose hello is the one of Chrome on a
/// computer. The client offers HTTP/2 and HTTP/1.1, shows no certificate and
/// resumes no connection.
pub fn like_chrome(verifier: Arc<dyn ServerCertVerifier>, clock: &Clock) -> Result<rustls::ClientConfig> {
    let web = super::web::provider();
    // Chrome's two key shares have an X25519 key each.
    let apart = |group: &'static dyn SupportedKxGroup| match group.name() {
        rustls::NamedGroup::X25519MLKEM768 => &super::hybrid::APART as &dyn SupportedKxGroup,
        _ => group,
    };
    let provider = CryptoProvider { kx_groups: web.kx_groups.into_iter().map(apart).collect(), ..web };
    let mut cfg = rustls::ClientConfig::builder_with_details(Arc::new(provider), clock.clone())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| Error::with(crate::en!("cannot set up TLS"), TlsError(e)))?
        .dangerous()
        .with_custom_certificate_verifier(verifier)
        .with_no_client_auth();
    cfg.alpn_protocols = PROTOCOLS.map(<[u8]>::to_vec).to_vec();
    cfg.resumption = Resumption::disabled();
    cfg.cert_decompressors = Vec::from([&super::brotli::Brotli as _]);
    cfg.hello_layout = Some(Arc::new(&chrome::CHROME));
    Ok(cfg)
}

/// A browser's hello as data.
#[derive(Debug)]
struct Template {
    ciphers: &'static [Value],
    /// The extensions between the two of GREASE, which open and close the list;
    /// each connection has them in an order of its own.
    extensions: &'static [Extension],
}

/// A number in a list: a real one, or one that a server must pass over (GREASE,
/// RFC 8701), drawn for each connection.
#[derive(Debug, Clone, Copy)]
enum Value {
    Is(u16),
    Grease(Slot),
}

/// The places of GREASE. One place has one number in the whole connection.
#[derive(Debug, Clone, Copy)]
enum Slot {
    Cipher,
    Group,
    Version,
    Signature,
    First,
    Last,
}

#[derive(Debug)]
struct Extension {
    kind: u16,
    body: Body,
    /// Whether the server may answer it: the answer is taken, or passed over if
    /// it says nothing about this connection.
    answerable: bool,
}

#[derive(Debug)]
enum Body {
    /// The one that rustls made. Without it (a server known by its IP address
    /// has no name) the extension is left out.
    Own,
    Fixed(&'static [u8]),
    /// Numbers, behind their length in one byte.
    Short(&'static [Value]),
    /// Numbers, behind their length in two bytes.
    Long(&'static [Value]),
    /// The key shares of rustls behind one of GREASE.
    KeyShares,
    /// An encrypted hello that nobody can read, as a browser sends to a server
    /// that has published no key for one.
    EncryptedHello,
}

/// What differs from connection to connection. All of it comes from the seed, so
/// that the hello that answers a HelloRetryRequest repeats it.
struct Drawn {
    grease: [u8; 6],
    order: Vec<usize>,
    encrypted_hello: Vec<u8>,
}

impl Drawn {
    fn new(seed: &[u8; 32], extensions: usize) -> Drawn {
        let mut rng = ChaCha20Rng::from_seed(*seed);
        let mut grease = [0; 6];
        rng.fill_bytes(&mut grease);
        let mut order: Vec<usize> = (0..extensions).collect();
        for i in (1..extensions).rev() {
            // At most i, so it fits.
            let j = rng.next_u32().checked_rem(i.saturating_add(1) as u32).unwrap_or_default();
            order.swap(i, j as usize);
        }
        Drawn { grease, order, encrypted_hello: encrypted_hello(&mut rng) }
    }

    fn value(&self, v: Value) -> u16 {
        let slot = match v {
            Value::Is(v) => return v,
            Value::Grease(slot) => slot,
        };
        let number = |slot: Slot| {
            let b = self.grease.get(slot as usize).copied().unwrap_or_default() & 0xf0 | 0x0a;
            u16::from_be_bytes([b, b])
        };
        match slot {
            // An extension comes once.
            Slot::Last if number(Slot::Last) == number(Slot::First) => number(Slot::Last) ^ 0x1010,
            _ => number(slot),
        }
    }

    fn list(&self, values: &[Value]) -> Vec<u8> {
        values.iter().flat_map(|v| self.value(*v).to_be_bytes()).collect()
    }
}

/// The body of an encrypted_client_hello that hides nothing (RFC 9849, section
/// 6.2): an outer hello for HKDF-SHA256 and AES-128-GCM, any configuration, a
/// true X25519 key and random bytes as long as a small hello with its tag.
fn encrypted_hello(rng: &mut ChaCha20Rng) -> Vec<u8> {
    let mut one = [0; 2];
    rng.fill_bytes(&mut one);
    let [configuration, size] = one;
    let mut secret = [0; 32];
    rng.fill_bytes(&mut secret);
    let key = x25519_dalek::PublicKey::from(&x25519_dalek::StaticSecret::from(secret));
    let mut payload = [0; 240];
    rng.fill_bytes(&mut payload);
    let payload = match size & 3 {
        0 => payload.get(..144),
        1 => payload.get(..176),
        2 => payload.get(..208),
        _ => payload.get(..),
    };
    let mut out = Vec::from([0, 0x00, 0x01, 0x00, 0x01, configuration]);
    put(&mut out, key.as_bytes());
    put(&mut out, payload.unwrap_or_default());
    out
}

/// Writes `bytes` behind their length in two bytes. All that comes here is
/// shorter than a hello, which has 64 KiB at most.
fn put(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u16).to_be_bytes());
    out.extend_from_slice(bytes);
}

impl ClientHelloLayout for &'static Template {
    fn lay_out(&self, own: &OwnClientHello<'_>) -> core::result::Result<LaidOutClientHello, rustls::Error> {
        let drawn = Drawn::new(own.seed, self.extensions.len());
        let mut extensions = Vec::new();
        let mut put_extension = |kind: u16, body: &[u8]| {
            extensions.extend_from_slice(&kind.to_be_bytes());
            put(&mut extensions, body);
        };
        put_extension(drawn.value(Value::Grease(Slot::First)), &[]);
        let mut answerable = Vec::new();
        for extension in drawn.order.iter().filter_map(|i| self.extensions.get(*i)) {
            let Some(body) = extension.body.write(extension.kind, own, &drawn) else { continue };
            put_extension(extension.kind, &body);
            if extension.answerable {
                answerable.push(extension.kind);
            }
        }
        put_extension(drawn.value(Value::Grease(Slot::Last)), &[0]);

        let mut body = Vec::from([0x03, 0x03]);
        body.extend_from_slice(own.random);
        body.push(own.session_id.len() as u8);
        body.extend_from_slice(own.session_id);
        put(&mut body, &drawn.list(self.ciphers));
        body.extend_from_slice(&[1, 0]);
        put(&mut body, &extensions);
        Ok(LaidOutClientHello { body, answerable })
    }
}

impl Body {
    fn write(&self, kind: u16, own: &OwnClientHello<'_>, drawn: &Drawn) -> Option<Vec<u8>> {
        let made = || own.extensions.iter().find(|(k, _)| *k == kind).map(|(_, body)| body.as_slice());
        let mut out = Vec::new();
        match self {
            Body::Own => out.extend_from_slice(made()?),
            Body::Fixed(bytes) => out.extend_from_slice(bytes),
            Body::Short(values) => {
                let list = drawn.list(values);
                out.push(list.len() as u8);
                out.extend_from_slice(&list);
            }
            Body::Long(values) => put(&mut out, &drawn.list(values)),
            Body::KeyShares => {
                // The shares behind the length of their list.
                let shares = made()?.get(2..)?;
                let mut list = Vec::new();
                // Asked for one group, a browser sends its share alone.
                if own.requested_group.is_none() {
                    list.extend_from_slice(&drawn.value(Value::Grease(Slot::Group)).to_be_bytes());
                    put(&mut list, &[0]);
                }
                list.extend_from_slice(shares);
                put(&mut out, &list);
            }
            Body::EncryptedHello => out.extend_from_slice(&drawn.encrypted_hello),
        }
        Some(out)
    }
}
