// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The way to Apple's push service (APNs) for the iPhone and the iPad:
//! HTTP/2 to `api.push.apple.com` (or the sandbox's for development builds)
//! with a token signed with the team's key (ES256, renewed every 40 minutes, as
//! Apple asks between 20 and 60). A loud push is an alert with a fixed
//! localization key, so the phone shows it in its own language, and wakes the app
//! too. A silent one is a background push, priority 5, which shows nothing and
//! which Apple delivers when it likes. Several alerts show as one
//! (`apns-collapse-id`): they all say the same.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use p256::ecdsa::{Signature, SigningKey, signature::Signer};

use super::h2::{Answer, Pool, Reach};
use super::{Done, Outcome, Platform, Push, Way};
use crate::error::{Error, Result};

/// Apple's hosts.
pub const PRODUCTION: &str = "api.push.apple.com";
pub const SANDBOX: &str = "api.sandbox.push.apple.com";
/// The app's bundle ID, the topic of its notifications.
pub const TOPIC: &str = "tools.cbb";
/// The text of a loud push: the key of the app's String Catalog
/// (apps/l10n, place `ios`) is the English text, so every language has it.
pub const LOC_KEY: &str = "New in your group. Open the app.";
/// How long a provider token is used.
const TOKEN_LIFE: Duration = Duration::from_secs(40 * 60);
/// How long a request may take.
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
        let key = cbb_core::certs::signing_key(&der).map_err(|_| Error::msg("the APNs key is not a P-256 key"))?;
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

/// What the request says.
pub fn payload(loud: bool) -> String {
    let alert = format!(r#""alert":{{"loc-key":"{LOC_KEY}"}},"sound":"default","#);
    format!(r#"{{"aps":{{{}"content-available":1}}}}"#, if loud { &alert } else { "" })
}

/// What an answer from Apple means.
pub fn outcome(a: &Answer) -> Done {
    let reason = serde_json::from_slice::<serde_json::Value>(&a.body)
        .ok()
        .and_then(|v| v.get("reason").and_then(|r| r.as_str()).map(String::from))
        .unwrap_or_default();
    let outcome = match (a.status, reason.as_str()) {
        (Some(200), _) => return Done::new(Outcome::Sent, ""),
        (_, "Unregistered" | "BadDeviceToken" | "DeviceTokenNotForTopic" | "ExpiredToken") | (Some(410), _) => {
            Outcome::Gone
        }
        (_, "TooManyRequests") | (Some(429), _) => Outcome::Later(Duration::from_secs(60)),
        (_, "ExpiredProviderToken" | "InvalidProviderToken") => Outcome::Later(Duration::from_secs(5)),
        _ => Outcome::Later(Duration::from_secs(30)),
    };
    Done::new(outcome, format!("Apple answered {} {reason}", a.status.unwrap_or(0)))
}

/// APNs in one environment, with that environment's key: the team's keys are made for one environment each.
pub struct Apns {
    key: Key,
    token: Mutex<Option<(String, Instant)>>,
    pool: Pool,
}

impl Apns {
    pub fn new(platform: Platform, key: Key, roots: rustls::RootCertStore) -> Result<Apns> {
        let host = match platform {
            Platform::Apple => PRODUCTION,
            Platform::AppleSandbox => SANDBOX,
            _ => return Err(Error::msg("APNs has two environments only")),
        };
        let reach = Reach::web(roots, "APNs")?;
        Ok(Apns { key, token: Mutex::new(None), pool: Pool::new(reach, host, TIMEOUT) })
    }

    fn provider_token(&self) -> String {
        let mut t = self.token.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((tok, at)) = t.as_ref()
            && at.elapsed() < TOKEN_LIFE
        {
            return tok.clone();
        }
        let iat = super::now_s();
        let tok = self.key.token(iat);
        *t = Some((tok.clone(), Instant::now()));
        tok
    }
}

impl Way for Apns {
    fn send(&self, p: &Push<'_>) -> Done {
        // A device token is hex in the path.
        let hex: String = p.token.iter().map(|b| format!("{b:02x}")).collect();
        let path = format!("/3/device/{hex}");
        let auth = format!("bearer {}", self.provider_token());
        let exp = p.expires_s.to_string();
        let (kind, priority) = if p.loud { ("alert", "10") } else { ("background", "5") };
        let mut headers = vec![
            ("authorization", auth.as_str()),
            ("apns-push-type", kind),
            ("apns-priority", priority),
            ("apns-topic", TOPIC),
            ("apns-expiration", exp.as_str()),
        ];
        if p.loud {
            headers.push(("apns-collapse-id", "cbb"));
        }
        match self.pool.post(&path, &headers, payload(p.loud).as_bytes()) {
            Ok(a) => outcome(&a),
            Err(e) => Done::later(30, e.for_log()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::{VerifyingKey, signature::Verifier};

    fn key() -> Key {
        let der = cbb_core::certs::new_key().unwrap();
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
    fn a_loud_push_shows_one_phrase_and_a_silent_one_nothing() {
        let v: serde_json::Value = serde_json::from_str(&payload(true)).unwrap();
        let aps = serde_json::json!({
            "alert": { "loc-key": LOC_KEY }, "sound": "default", "content-available": 1
        });
        assert_eq!(v, serde_json::json!({ "aps": aps }));
        let v: serde_json::Value = serde_json::from_str(&payload(false)).unwrap();
        assert_eq!(v, serde_json::json!({ "aps": { "content-available": 1 } }));
        // The phrase is in the app's catalog, in every language.
        for language in ["ar", "es", "he", "hi", "ru", "sw", "zh"] {
            let file = format!("{}/../apps/l10n/{language}.json", env!("CARGO_MANIFEST_DIR"));
            assert!(std::fs::read_to_string(&file).unwrap().contains(LOC_KEY), "{language}");
        }
    }

    #[test]
    fn apples_answers_mean_what_the_sender_does() {
        let a = |status, body: &str| Answer { status, body: body.as_bytes().to_vec() };
        let outcome = |a: &Answer| super::outcome(a).outcome;
        assert_eq!(outcome(&a(Some(200), "")), Outcome::Sent);
        assert_eq!(outcome(&a(Some(410), r#"{"reason":"Unregistered"}"#)), Outcome::Gone);
        assert_eq!(outcome(&a(None, r#"{"reason":"BadDeviceToken"}"#)), Outcome::Gone);
        assert_eq!(outcome(&a(None, r#"{"reason":"TooManyRequests"}"#)), Outcome::Later(Duration::from_secs(60)));
        assert_eq!(outcome(&a(Some(500), "")), Outcome::Later(Duration::from_secs(30)));
        let why = super::outcome(&a(Some(403), r#"{"reason":"InvalidProviderToken"}"#)).why;
        assert_eq!(why, "Apple answered 403 InvalidProviderToken");
    }

    fn apns(reach: Reach) -> Apns {
        let pool = Pool::new(reach, PRODUCTION, TIMEOUT);
        Apns { key: key(), token: Mutex::new(None), pool }
    }

    fn push(token: &[u8], loud: bool) -> Push<'_> {
        Push { token, loud, expires_s: 1_790_000_000, source: [0; 32] }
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
        assert_eq!(a.send(&push(&[1, 2], true)).outcome, Outcome::Sent);
        assert_eq!(a.send(&push(&[1, 2], false)).outcome, Outcome::Sent);
        assert_eq!(a.send(&push(&[0xde, 0xad], true)).outcome, Outcome::Gone);
        let t = taken.lock().unwrap();
        assert_eq!(t.len(), 3, "each request was posted once");
        let (block, body) = &t[0];
        for h in ["/3/device/0102", "alert", "tools.cbb", "1790000000", "apns-priority", "apns-collapse-id"] {
            assert!(has(block, h), "{h}");
        }
        assert_eq!(body, payload(true).as_bytes());
        assert!(has(&t[1].0, "background") && !has(&t[1].0, "alert") && !has(&t[1].0, "apns-collapse-id"));
        assert_eq!(t[1].1, payload(false).as_bytes());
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
            let x = sc.spawn(|| a.send(&push(&[1], true)).outcome);
            let y = sc.spawn(|| a.send(&push(&[2], true)).outcome);
            (x.join().unwrap(), y.join().unwrap())
        });
        assert_eq!((x, y), (Outcome::Sent, Outcome::Sent));
        assert_eq!(a.pool.kept(), 2, "each kept its connection for the next send");
    }

    #[test]
    fn what_is_not_sent() {
        let a = apns(crate::pushd::tests::nowhere());
        let done = a.send(&push(&[1], true));
        assert_eq!(done.outcome, Outcome::Later(Duration::from_secs(30)));
        assert!(done.why.contains("cannot reach api.push.apple.com"), "{}", done.why);
        let roots = rustls::RootCertStore::empty;
        assert!(Apns::new(Platform::Google, key(), roots()).is_err());
        let s = Apns::new(Platform::AppleSandbox, key(), roots()).unwrap();
        assert_eq!(s.pool.host, SANDBOX);
        assert!(Key::from_p8("-----BEGIN-----\nAAAA\n-----END-----", "ABCDE12345", "KEY0000001").is_err());
        let pem = STANDARD.encode(cbb_core::certs::new_key().unwrap());
        assert!(Key::from_p8(&pem, "short", "KEY0000001").is_err());
    }
}
