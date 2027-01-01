// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The way to Firebase Cloud Messaging (FCM) for the Android app's
//! full build: FCM's HTTP v1 API over HTTP/2 to `fcm.googleapis.com`, with
//! an OAuth access token the project's service account gets from Google
//! (an RS256 assertion signed with the account's key, renewed before its
//! hour is out). Each push is a data message, which the app's own code
//! opens (never a notification message, which Google would show): `loud` is `1`
//! when the app shows its notification, else `0`.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rsa::pkcs8::DecodePrivateKey;
use rsa::signature::{SignatureEncoding, Signer};

use super::h2::{Answer, Pool, Reach};
use super::{Done, Outcome, Push, Way};
use crate::error::{Error, Result};

/// Google's hosts.
pub const FCM_HOST: &str = "fcm.googleapis.com";
pub const TOKEN_HOST: &str = "oauth2.googleapis.com";
const TOKEN_AUD: &str = "https://oauth2.googleapis.com/token";
const SCOPE: &str = "https://www.googleapis.com/auth/firebase.messaging";
/// An access token is used until this long before it expires.
const MARGIN: Duration = Duration::from_secs(5 * 60);
/// How long a request may take.
const TIMEOUT: Duration = Duration::from_secs(10);

/// The project's service account, from the JSON file Google gives.
pub struct Account {
    pub project: String,
    pub email: String,
    key: rsa::pkcs1v15::SigningKey<sha2::Sha256>,
}

impl Account {
    /// Reads the service account's JSON file (`project_id`, `client_email`,
    /// `private_key` in PKCS #8 PEM).
    pub fn from_json(json: &str) -> Result<Account> {
        let v: serde_json::Value = serde_json::from_str(json).map_err(|_| Error::msg("the FCM account is not JSON"))?;
        let field = |n: &str| {
            v.get(n)
                .and_then(|x| x.as_str())
                .map(str::to_string)
                .ok_or_else(|| Error::msg(format!("the FCM account has no {n}")))
        };
        let project = field("project_id")?;
        let email = field("client_email")?;
        let pem = field("private_key")?;
        let ok = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.@".contains(&b));
        if !ok(&project) || !ok(&email) {
            return Err(Error::msg("the FCM account's project or email has characters it may not"));
        }
        let key =
            rsa::PrivateKey::from_pkcs8_pem(&pem).map_err(|_| Error::msg("the FCM account's key is not an RSA key"))?;
        Ok(Account { project, email, key: rsa::pkcs1v15::SigningKey::new(key) })
    }

    /// The OAuth assertion issued at `iat` (seconds), good for an hour.
    pub fn assertion(&self, iat: u64) -> String {
        let head = URL_SAFE_NO_PAD.encode(br#"{"alg":"RS256","typ":"JWT"}"#);
        let claims =
            serde_json::json!({ "iss": self.email, "scope": SCOPE, "aud": TOKEN_AUD, "iat": iat, "exp": iat + 3600 });
        let signing = format!("{head}.{}", URL_SAFE_NO_PAD.encode(claims.to_string()));
        let sig = self.key.sign(signing.as_bytes());
        format!("{signing}.{}", URL_SAFE_NO_PAD.encode(sig.to_vec()))
    }
}

/// The request's JSON for a push, or None when the token is not one FCM gives.
pub fn message(token: &[u8], loud: bool, ttl_s: u64) -> Option<String> {
    let token = std::str::from_utf8(token).ok()?;
    if token.is_empty() || !token.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_:".contains(&b)) {
        return None;
    }
    // Both wake the app at once: somebody waits for the phone.
    let m = serde_json::json!({ "message": {
        "token": token,
        "data": { "loud": if loud { "1" } else { "0" } },
        "android": { "priority": "HIGH", "ttl": format!("{}s", ttl_s.clamp(1, 2_419_200)) },
    }});
    Some(m.to_string())
}

/// What an answer from FCM means. Only FCM's own `UNREGISTERED` says the
/// token is gone; any other 404 (a project ID that is not the service's, a
/// path mistyped, an answer that is not FCM's) or a sender mismatch is the
/// service's own setting, and a wrong setting must not drop every Android
/// phone's address.
pub fn outcome(a: &Answer) -> Done {
    let v = serde_json::from_slice::<serde_json::Value>(&a.body).unwrap_or_default();
    let detail = v["error"]["details"].as_array().and_then(|d| d.iter().find_map(|x| x["errorCode"].as_str()));
    let code = detail.or_else(|| v["error"]["status"].as_str()).unwrap_or_default();
    let outcome = match (a.status, code) {
        (Some(200), _) => return Done::new(Outcome::Sent, ""),
        (_, "UNREGISTERED") => Outcome::Gone,
        (_, "QUOTA_EXCEEDED") | (Some(429), _) => Outcome::Later(Duration::from_secs(60)),
        (Some(401), _) => Outcome::Later(Duration::from_secs(5)),
        (Some(404), _) | (_, "SENDER_ID_MISMATCH") => Outcome::Later(Duration::from_secs(600)),
        _ => Outcome::Later(Duration::from_secs(30)),
    };
    Done::new(outcome, format!("FCM answered {} {code}", a.status.unwrap_or(0)))
}

/// FCM for one Firebase project.
pub struct Fcm {
    account: Account,
    reach: Reach,
    access: Mutex<Option<(String, Instant)>>,
    fcm: Pool,
}

impl Fcm {
    pub fn new(account: Account, roots: rustls::RootCertStore) -> Result<Fcm> {
        let reach = Reach::web(roots, "FCM")?;
        let fcm = Pool::new(reach.clone(), FCM_HOST, TIMEOUT);
        Ok(Fcm { account, reach, access: Mutex::new(None), fcm })
    }

    /// The access token, asked for again before it runs out.
    fn access(&self, again: bool) -> Result<String> {
        let mut a = self.access.lock().unwrap_or_else(|e| e.into_inner());
        if !again
            && let Some((tok, until)) = a.as_ref()
            && Instant::now() < *until
        {
            return Ok(tok.clone());
        }
        let iat = super::now_s();
        let form = format!(
            "grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Ajwt-bearer&assertion={}",
            self.account.assertion(iat)
        );
        let mut conn = self.reach.dial(TOKEN_HOST, TIMEOUT)?;
        let ans =
            conn.post(TOKEN_HOST, "/token", &[("content-type", "application/x-www-form-urlencoded")], form.as_bytes())?;
        let v: serde_json::Value = serde_json::from_slice(&ans.body).unwrap_or_default();
        let (Some(200), Some(tok)) = (ans.status, v["access_token"].as_str()) else {
            return Err(Error::msg(format!(
                "Google refused the FCM account's token ({}): {}",
                ans.status.unwrap_or(0),
                v["error"].as_str().unwrap_or("no reason given")
            )));
        };
        let life = Duration::from_secs(v["expires_in"].as_u64().unwrap_or(3600));
        *a = Some((tok.to_string(), Instant::now() + life.saturating_sub(MARGIN)));
        Ok(tok.to_string())
    }
}

impl Way for Fcm {
    fn send(&self, p: &Push<'_>) -> Done {
        let Some(body) = message(p.token, p.loud, p.expires_s.saturating_sub(super::now_s())) else {
            // A token that is not FCM's never will be.
            return Done::new(Outcome::Gone, "the token is none of FCM's");
        };
        let path = format!("/v1/projects/{}/messages:send", self.account.project);
        let mut again = false;
        loop {
            let tok = match self.access(again) {
                Ok(tok) => tok,
                Err(e) => return Done::later(30, e.for_log()),
            };
            let auth = format!("Bearer {tok}");
            let headers = [("authorization", auth.as_str()), ("content-type", "application/json")];
            match self.fcm.post(&path, &headers, body.as_bytes()) {
                // An access token Google no longer takes: a new one, once.
                Ok(a) if a.status == Some(401) && !again => again = true,
                Ok(a) => return outcome(&a),
                Err(e) => return Done::later(30, e.for_log()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rsa::pkcs8::EncodePrivateKey;
    use rsa::signature::{Keypair, Verifier};

    fn account() -> Account {
        let key = rsa::PrivateKey::new(&mut rand_like(), 2048).unwrap();
        let pem = key.to_pkcs8_pem(rsa::pkcs8::LineEnding::LF).unwrap();
        let json = serde_json::json!({ "type": "service_account", "project_id": "cbb-test", "client_email": "push@cbb-test.iam.gserviceaccount.com", "private_key": pem.as_str() });
        Account::from_json(&json.to_string()).unwrap()
    }

    fn rand_like() -> impl rsa::rand_core::CryptoRng {
        rsa::rand_core::UnwrapErr(getrandom::SysRng)
    }

    #[test]
    fn the_assertion_is_rs256_over_the_accounts_claims() {
        let a = account();
        let t = a.assertion(1_790_000_000);
        let parts: Vec<&str> = t.split('.').collect();
        assert_eq!(parts.len(), 3);
        assert_eq!(URL_SAFE_NO_PAD.decode(parts[0]).unwrap(), br#"{"alg":"RS256","typ":"JWT"}"#);
        let claims: serde_json::Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1]).unwrap()).unwrap();
        assert_eq!(claims["iss"], "push@cbb-test.iam.gserviceaccount.com");
        assert_eq!(claims["scope"], SCOPE);
        assert_eq!(claims["aud"], TOKEN_AUD);
        assert_eq!(claims["exp"].as_u64(), Some(1_790_003_600));
        let sig = rsa::pkcs1v15::Signature::try_from(URL_SAFE_NO_PAD.decode(parts[2]).unwrap().as_slice()).unwrap();
        let vk = a.key.verifying_key();
        vk.verify(format!("{}.{}", parts[0], parts[1]).as_bytes(), &sig).unwrap();
        assert!(Account::from_json("{}").is_err());
        assert!(Account::from_json(r#"{"project_id":"p","client_email":"e@x","private_key":"no"}"#).is_err());
    }

    #[test]
    fn a_message_is_data_only() {
        let token = b"dGVzdA:APA91b_token-of-the-phone";
        for (loud, says) in [(true, "1"), (false, "0")] {
            let v: serde_json::Value = serde_json::from_str(&message(token, loud, 3600).unwrap()).unwrap();
            assert_eq!(v["message"]["data"], serde_json::json!({ "loud": says }));
            assert!(v["message"].get("notification").is_none(), "never a notification Google shows");
            assert_eq!(v["message"]["android"], serde_json::json!({ "priority": "HIGH", "ttl": "3600s" }));
        }
        // A token FCM never gives.
        assert!(message(b"a\"b", true, 60).is_none());
        assert!(message(&[0xff, 0xfe], true, 60).is_none());
    }

    #[test]
    fn fcms_answers_mean_what_the_sender_does() {
        let a = |status, body: &str| Answer { status, body: body.as_bytes().to_vec() };
        let outcome = |a: &Answer| outcome(a).outcome;
        assert_eq!(outcome(&a(Some(200), r#"{"name":"projects/p/messages/1"}"#)), Outcome::Sent);
        let gone = r#"{"error":{"code":404,"status":"NOT_FOUND","details":[{"errorCode":"UNREGISTERED"}]}}"#;
        assert_eq!(outcome(&a(Some(404), gone)), Outcome::Gone);
        // The service's own setting wrong: the token stays.
        let other = r#"{"error":{"code":403,"details":[{"errorCode":"SENDER_ID_MISMATCH"}]}}"#;
        assert_eq!(outcome(&a(Some(403), other)), Outcome::Later(Duration::from_secs(600)));
        let path = r#"{"error":{"code":404,"message":"Requested entity was not found.","status":"NOT_FOUND"}}"#;
        assert_eq!(outcome(&a(Some(404), path)), Outcome::Later(Duration::from_secs(600)));
        assert_eq!(outcome(&a(Some(404), "<html>Not Found</html>")), Outcome::Later(Duration::from_secs(600)));
        let quota = r#"{"error":{"code":429,"details":[{"errorCode":"QUOTA_EXCEEDED"}]}}"#;
        assert_eq!(outcome(&a(Some(429), quota)), Outcome::Later(Duration::from_secs(60)));
        assert_eq!(outcome(&a(Some(503), "")), Outcome::Later(Duration::from_secs(30)));
        // A bad request of ours is not the phone's fault: its token stays.
        let bad = r#"{"error":{"code":400,"status":"INVALID_ARGUMENT"}}"#;
        assert_eq!(outcome(&a(Some(400), bad)), Outcome::Later(Duration::from_secs(30)));
    }

    fn fcm(reach: Reach) -> Fcm {
        let fcm = Pool::new(reach.clone(), FCM_HOST, TIMEOUT);
        Fcm { account: account(), reach, access: Mutex::new(None), fcm }
    }

    fn push(token: &[u8]) -> Push<'_> {
        Push { token, loud: true, expires_s: 0, source: [0; 32] }
    }

    fn has(block: &[u8], s: &str) -> bool {
        block.windows(s.len()).any(|w| w == s.as_bytes())
    }

    /// The access token is asked for once and again after Google refuses
    /// it, and the message goes with it.
    #[test]
    fn a_send_takes_an_access_token_and_a_new_one_once() {
        let sends = std::sync::atomic::AtomicUsize::new(0);
        let tokens = std::sync::atomic::AtomicUsize::new(0);
        let (reach, taken) = crate::pushd::tests::platform(100, move |block, _| {
            use std::sync::atomic::Ordering::SeqCst;
            if has(block, "/token") {
                let n = tokens.fetch_add(1, SeqCst);
                return (200, format!(r#"{{"access_token":"tok{n}","expires_in":3600}}"#).into_bytes());
            }
            if sends.fetch_add(1, SeqCst) == 0 { (401, Vec::new()) } else { (200, b"{}".to_vec()) }
        });
        let f = fcm(reach);
        assert_eq!(f.send(&push(b"phone-token")).outcome, Outcome::Sent);
        // The token is kept: the next send asks for none.
        assert_eq!(f.send(&push(b"phone-token")).outcome, Outcome::Sent);
        let t = taken.lock().unwrap();
        assert_eq!(t.len(), 5);
        assert!(has(&t[0].0, "/token") && has(&t[0].1, b"jwt-bearer".escape_ascii().to_string().as_str()));
        assert!(has(&t[1].0, "/v1/projects/cbb-test/messages:send") && has(&t[1].0, "Bearer tok0"));
        assert!(has(&t[3].0, "Bearer tok1") && has(&t[4].0, "Bearer tok1"));
        let v: serde_json::Value = serde_json::from_slice(&t[3].1).unwrap();
        assert_eq!(v["message"]["token"], "phone-token");
    }

    #[test]
    fn what_is_not_sent() {
        let (reach, _) = crate::pushd::tests::platform(100, |_, _| (400, br#"{"error":"invalid_grant"}"#.to_vec()));
        let f = fcm(reach);
        assert_eq!(f.send(&push(b"phone-token")).outcome, Outcome::Later(Duration::from_secs(30)));
        let e = f.access(false).err().unwrap().to_string();
        assert!(e.contains("400") && e.contains("invalid_grant"), "{e}");
        let f = fcm(crate::pushd::tests::nowhere());
        assert_eq!(f.send(&push(b"phone-token")).outcome, Outcome::Later(Duration::from_secs(30)));
        assert_eq!(f.send(&push(b"not a token")).outcome, Outcome::Gone);
        assert!(Fcm::new(account(), rustls::RootCertStore::empty()).is_ok());
    }
}
