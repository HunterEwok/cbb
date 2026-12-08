// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The way to Apple's push service (APNs) for the iPhone and the iPad:
//! HTTP/2 to `api.push.apple.com` (or the sandbox's for development builds),
//! a token signed with the team's key (ES256, renewed every 40 minutes, as
//! Apple asks between 20 and 60), and the request Apple takes: an alert
//! with `mutable-content` so that the app's notification extension opens
//! the body, the body itself in base64 under `c`, and the fixed
//! localization key of the text shown when the extension cannot run.
//! No `apns-collapse-id`, which would let Apple join two notifications.
//! A challenge of the service (24 bytes: the value and the hint of the
//! send key it is for) rides in base64 under `k`. A challenge alone, or a
//! body the member marked silent, goes as a background push
//! (`content-available`, priority 5), which wakes the app without showing
//! anything.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use p256::ecdsa::{Signature, SigningKey, signature::Signer};

use super::h2::{Answer, Pool, Reach};
use super::{Challenge, Delivery, Outcome, Platform};
use crate::error::{Error, Result};

/// Apple's hosts.
pub const PRODUCTION: &str = "api.push.apple.com";
pub const SANDBOX: &str = "api.sandbox.push.apple.com";
/// The app's bundle ID, the topic of its notifications.
pub const TOPIC: &str = "tools.cbb";
/// The localization key of the text shown when the extension cannot run:
/// the English text, which is the key of the app's String Catalog
/// (apps/l10n, place `ios`), so every language has it.
pub const LOC_KEY: &str = "New in your group. Open the app.";
/// How long a provider token is used.
const TOKEN_LIFE: Duration = Duration::from_secs(40 * 60);
/// Under the member's own wait for an answer (`member/src/push.rs`).
const TIMEOUT: Duration = Duration::from_secs(10);

/// The team's key and names.
pub struct Key {
    pub team: String,
    pub key_id: String,
    pub key: SigningKey,
}

impl Key {
    /// Reads Apple's `.p8` file (a PKCS #8 P-256 key in PEM).
    pub fn from_p8(pem: &str, team: &str, key_id: &str) -> Result<Key> {
        let b64: String = pem.lines().filter(|l| !l.starts_with("-----")).map(str::trim).collect::<Vec<_>>().concat();
        let der = STANDARD.decode(b64).map_err(|_| Error::msg("the APNs key is not a .p8 file"))?;
        let key = cbb_core::identity::signing_key(&der).map_err(|_| Error::msg("the APNs key is not a P-256 key"))?;
        let ok = |s: &str| s.len() == 10 && s.bytes().all(|b| b.is_ascii_alphanumeric());
        if !ok(team) || !ok(key_id) {
            return Err(Error::msg("the team ID and the key ID are 10 letters and digits each"));
        }
        Ok(Key { team: team.into(), key_id: key_id.into(), key })
    }

    /// A provider token issued at `iat` (seconds).
    pub fn token(&self, iat: u64) -> String {
        let head = URL_SAFE_NO_PAD.encode(format!(r#"{{"alg":"ES256","kid":"{}"}}"#, self.key_id));
        let claims = URL_SAFE_NO_PAD.encode(format!(r#"{{"iss":"{}","iat":{iat}}}"#, self.team));
        let signing = format!("{head}.{claims}");
        let sig: Signature = self.key.sign(signing.as_bytes());
        format!("{signing}.{}", URL_SAFE_NO_PAD.encode(sig.to_bytes()))
    }
}

/// The request's payload for a body, with the service's challenge when
/// there is one.
pub fn payload(body: &[u8], challenge: Option<&Challenge>) -> String {
    let k = challenge.map(|c| format!(r#","k":"{}""#, STANDARD.encode(c.bytes()))).unwrap_or_default();
    format!(r#"{{"aps":{{"alert":{{"loc-key":"{LOC_KEY}"}},"mutable-content":1}},"c":"{}"{k}}}"#, STANDARD.encode(body))
}

/// The payload of a background push: the body when there is one, and
/// the challenge when there is one, with nothing shown.
pub fn background(body: Option<&[u8]>, challenge: Option<&Challenge>) -> String {
    let c = body.map(|b| format!(r#","c":"{}""#, STANDARD.encode(b))).unwrap_or_default();
    let k = challenge.map(|c| format!(r#","k":"{}""#, STANDARD.encode(c.bytes()))).unwrap_or_default();
    format!(r#"{{"aps":{{"content-available":1}}{c}{k}}}"#)
}

/// What an answer from Apple means.
pub fn outcome(a: &Answer) -> Outcome {
    let reason = serde_json::from_slice::<serde_json::Value>(&a.body)
        .ok()
        .and_then(|v| v.get("reason").and_then(|r| r.as_str()).map(String::from))
        .unwrap_or_default();
    match (a.status, reason.as_str()) {
        (Some(200), _) => Outcome::Sent,
        (_, "Unregistered" | "BadDeviceToken" | "DeviceTokenNotForTopic" | "ExpiredToken") | (Some(410), _) => {
            Outcome::Gone
        }
        (_, "TooManyRequests") | (Some(429), _) => Outcome::Later(Duration::from_secs(60)),
        (_, "ExpiredProviderToken" | "InvalidProviderToken") => Outcome::Later(Duration::from_secs(5)),
        _ => Outcome::Later(Duration::from_secs(30)),
    }
}

/// APNs in one environment (`env` 1 production, 2 sandbox), with that
/// environment's key: the team's keys are made for one environment each.
pub struct Apns {
    env: u64,
    key: Key,
    token: Mutex<Option<(String, Instant)>>,
    pool: Pool,
}

impl Apns {
    pub fn new(env: u64, key: Key, roots: rustls::RootCertStore) -> Result<Apns> {
        let host = match env {
            cbb_core::push::ENV_APNS => PRODUCTION,
            cbb_core::push::ENV_APNS_SANDBOX => SANDBOX,
            _ => return Err(Error::msg("APNs has two environments only")),
        };
        let reach = Reach::web(roots, "APNs")?;
        Ok(Apns { env, key, token: Mutex::new(None), pool: Pool::new(reach, host, TIMEOUT) })
    }

    fn provider_token(&self) -> String {
        let mut t = self.token.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((tok, at)) = t.as_ref()
            && at.elapsed() < TOKEN_LIFE
        {
            return tok.clone();
        }
        let iat = u64::try_from(crate::uptime::wall_ms() / 1000).unwrap_or(0);
        let tok = self.key.token(iat);
        *t = Some((tok.clone(), Instant::now()));
        tok
    }
}

impl Platform for Apns {
    fn send(&self, d: &Delivery<'_>) -> Outcome {
        if d.env != self.env {
            return Outcome::NoPath;
        }
        // A device token is hex in the path.
        let hex: String = d.token.iter().map(|b| format!("{b:02x}")).collect();
        let path = format!("/3/device/{hex}");
        let auth = format!("bearer {}", self.provider_token());
        let exp = d.expires_s.to_string();
        let (kind, priority, body) = match (d.body, d.challenge.as_ref()) {
            (Some(b), c) if !d.silent => ("alert", "10", payload(b, c)),
            (None, None) => return Outcome::NoPath,
            (b, c) => ("background", "5", background(b, c)),
        };
        let headers = [
            ("authorization", auth.as_str()),
            ("apns-push-type", kind),
            ("apns-priority", priority),
            ("apns-topic", TOPIC),
            ("apns-expiration", exp.as_str()),
        ];
        match self.pool.post(&path, &headers, body.as_bytes()) {
            Ok(a) => outcome(&a),
            Err(_) => Outcome::Later(Duration::from_secs(30)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::{VerifyingKey, signature::Verifier};

    fn key() -> Key {
        let der = cbb_core::identity::new_key().unwrap();
        let pem = format!("-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n", STANDARD.encode(&der));
        Key::from_p8(&pem, "ABCDE12345", "KEY0000001").unwrap()
    }

    #[test]
    fn the_provider_token_is_es256_over_the_teams_names() {
        let k = key();
        let t = k.token(1_790_000_000);
        let parts: Vec<&str> = t.split('.').collect();
        assert_eq!(parts.len(), 3);
        assert_eq!(URL_SAFE_NO_PAD.decode(parts[0]).unwrap(), br#"{"alg":"ES256","kid":"KEY0000001"}"#);
        assert_eq!(URL_SAFE_NO_PAD.decode(parts[1]).unwrap(), br#"{"iss":"ABCDE12345","iat":1790000000}"#);
        let sig = Signature::from_slice(&URL_SAFE_NO_PAD.decode(parts[2]).unwrap()).unwrap();
        VerifyingKey::from(&k.key).verify(format!("{}.{}", parts[0], parts[1]).as_bytes(), &sig).unwrap();
        assert!(Key::from_p8("x", "ABCDE12345", "KEY0000001").is_err());
    }

    #[test]
    fn the_payload_fits_apples_limit_and_shows_nothing_of_the_body() {
        let c = Challenge { value: [1; 16], key: [2; 8] };
        let p = payload(&[0u8; cbb_core::push::MAX_BODY], Some(&c));
        assert!(p.len() <= 4096, "{}", p.len());
        assert!(p.contains(r#""mutable-content":1"#) && p.contains(LOC_KEY));
        let v: serde_json::Value = serde_json::from_str(&p).unwrap();
        assert_eq!(STANDARD.decode(v["k"].as_str().unwrap()).unwrap(), c.bytes());
        assert!(serde_json::from_str::<serde_json::Value>(&payload(&[0; 4], None)).unwrap().get("k").is_none());
        // A challenge alone wakes the app and shows nothing.
        let v: serde_json::Value = serde_json::from_str(&background(None, Some(&c))).unwrap();
        assert_eq!(v["aps"]["content-available"], 1);
        assert!(v["aps"].get("alert").is_none());
        assert!(v.get("c").is_none());
        // A silent body too, within the same limit.
        let p = background(Some(&[0u8; cbb_core::push::MAX_BODY]), Some(&c));
        assert!(p.len() <= 4096, "{}", p.len());
        let v: serde_json::Value = serde_json::from_str(&p).unwrap();
        assert!(v["aps"].get("alert").is_none() && v["aps"].get("mutable-content").is_none());
        assert_eq!(STANDARD.decode(v["c"].as_str().unwrap()).unwrap().len(), cbb_core::push::MAX_BODY);
    }

    #[test]
    fn apples_answers_mean_what_the_sender_does() {
        let a = |status, body: &str| Answer { status, body: body.as_bytes().to_vec() };
        assert_eq!(outcome(&a(Some(200), "")), Outcome::Sent);
        assert_eq!(outcome(&a(Some(410), r#"{"reason":"Unregistered"}"#)), Outcome::Gone);
        assert_eq!(outcome(&a(None, r#"{"reason":"BadDeviceToken"}"#)), Outcome::Gone);
        assert_eq!(outcome(&a(None, r#"{"reason":"TooManyRequests"}"#)), Outcome::Later(Duration::from_secs(60)));
        assert_eq!(outcome(&a(Some(500), "")), Outcome::Later(Duration::from_secs(30)));
    }

    fn apns(reach: Reach) -> Apns {
        let pool = Pool::new(reach, PRODUCTION, TIMEOUT);
        Apns { env: cbb_core::push::ENV_APNS, key: key(), token: Mutex::new(None), pool }
    }

    fn delivery<'a>(token: &'a [u8], body: Option<&'a [u8]>, challenge: Option<Challenge>) -> Delivery<'a> {
        Delivery {
            env: cbb_core::push::ENV_APNS,
            token,
            body,
            challenge,
            silent: false,
            expires_s: 1_790_000_000,
            tag: [0; 32],
        }
    }

    fn has(block: &[u8], s: &str) -> bool {
        block.windows(s.len()).any(|w| w == s.as_bytes())
    }

    /// An alert and a background push reach Apple with their headers and
    /// one provider token; a connection Apple closed after its answer is
    /// dialed again; a token Apple no longer knows is gone.
    #[test]
    fn a_send_reaches_apple_with_its_headers() {
        let (reach, taken) = crate::pushd::tests::platform(1, |block, _| {
            if has(block, "/3/device/dead") {
                (410, br#"{"reason":"Unregistered"}"#.to_vec())
            } else {
                (200, Vec::new())
            }
        });
        let a = apns(reach);
        let c = Challenge { value: [1; 16], key: [2; 8] };
        assert_eq!(a.send(&delivery(&[1, 2], Some(b"body"), None)), Outcome::Sent);
        assert_eq!(a.send(&delivery(&[1, 2], None, Some(c))), Outcome::Sent);
        assert_eq!(a.send(&delivery(&[0xde, 0xad], Some(b"body"), None)), Outcome::Gone);
        assert_eq!(a.send(&Delivery { silent: true, ..delivery(&[1, 2], Some(b"body"), None) }), Outcome::Sent);
        let t = taken.lock().unwrap();
        assert_eq!(t.len(), 4, "each request was posted once");
        let (block, body) = &t[0];
        for h in ["/3/device/0102", "alert", "tools.cbb", "1790000000", "apns-priority"] {
            assert!(has(block, h), "{h}");
        }
        let v: serde_json::Value = serde_json::from_slice(body).unwrap();
        assert_eq!(STANDARD.decode(v["c"].as_str().unwrap()).unwrap(), b"body");
        assert!(has(&t[1].0, "background"));
        assert!(serde_json::from_slice::<serde_json::Value>(&t[1].1).unwrap()["aps"]["content-available"] == 1);
        // A silent body goes as a background push, at priority 5, with its body.
        assert!(has(&t[3].0, "background") && !has(&t[3].0, "alert"));
        let v: serde_json::Value = serde_json::from_slice(&t[3].1).unwrap();
        assert_eq!(v["aps"]["content-available"], 1);
        assert_eq!(STANDARD.decode(v["c"].as_str().unwrap()).unwrap(), b"body");
        let tok = a.provider_token();
        assert!(t.iter().all(|(b, _)| has(b, &format!("bearer {tok}"))));
    }

    /// Two sends at once are with Apple at once, each on a connection of
    /// its own: neither waits for the other's answer.
    #[test]
    fn sends_at_once_never_wait_on_each_other() {
        use std::sync::{Arc, Condvar};
        let met = Arc::new((Mutex::new(0usize), Condvar::new()));
        let at = met.clone();
        let (reach, _) = crate::pushd::tests::platform(100, move |_, _| {
            let (n, cv) = &*at;
            let mut n = n.lock().unwrap();
            *n += 1;
            cv.notify_all();
            // Answered once both are here; a send that waited behind the
            // other never arrives, and the first is refused at the deadline.
            let (n, _) = cv.wait_timeout_while(n, TIMEOUT / 2, |n| *n < 2).unwrap();
            if *n >= 2 { (200, Vec::new()) } else { (500, Vec::new()) }
        });
        let a = apns(reach);
        let (x, y) = std::thread::scope(|sc| {
            let x = sc.spawn(|| a.send(&delivery(&[1], Some(b"one"), None)));
            let y = sc.spawn(|| a.send(&delivery(&[2], Some(b"two"), None)));
            (x.join().unwrap(), y.join().unwrap())
        });
        assert_eq!((x, y), (Outcome::Sent, Outcome::Sent));
        assert_eq!(a.pool.kept(), 2, "each kept its connection for the next send");
    }

    #[test]
    fn what_is_not_sent() {
        let a = apns(crate::pushd::tests::nowhere());
        let mut d = delivery(&[1], Some(b"x"), None);
        assert_eq!(a.send(&d), Outcome::Later(Duration::from_secs(30)));
        d.body = None;
        assert_eq!(a.send(&d), Outcome::NoPath);
        d.env = cbb_core::push::ENV_FCM;
        assert_eq!(a.send(&d), Outcome::NoPath);
        let roots = rustls::RootCertStore::empty;
        assert!(Apns::new(cbb_core::push::ENV_FCM, key(), roots()).is_err());
        let s = Apns::new(cbb_core::push::ENV_APNS_SANDBOX, key(), roots()).unwrap();
        assert_eq!(s.pool.host, SANDBOX);
        assert!(Key::from_p8("-----BEGIN-----\nAAAA\n-----END-----", "ABCDE12345", "KEY0000001").is_err());
        let pem = STANDARD.encode(cbb_core::identity::new_key().unwrap());
        assert!(Key::from_p8(&pem, "short", "KEY0000001").is_err());
    }
}
