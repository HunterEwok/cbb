// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The way to Huawei's Push Kit for the HarmonyOS app: its REST API, version 3, at
//! `push-api.cloud.huawei.com`, with a token of the project's service account that the
//! service signs itself (PS256) and uses for most of an hour. The server speaks HTTP/1.1
//! over TLS 1.2 ([`super::tls12`]).
//!
//! Push Kit starts no closed app: only the person does, with a tap on a notification. So
//! a loud push is one that Huawei shows, with one phrase that is always the same, and a
//! silent push does not go at all. Huawei shows a text as it came, so the phone says in
//! its token in which language.

use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rsa::pkcs8::DecodePrivateKey;
use rsa::signature::{RandomizedSigner, SignatureEncoding};
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, StreamOwned};

use super::h1::{self, Timed, exchange};
use super::{Done, Huawei, Outcome, Push, Way};
use crate::error::{Context as _, Error, Result};

pub const HOST: &str = "push-api.cloud.huawei.com";
/// Whom the token of the account is for, as Huawei names it.
const AUD: &str = "https://oauth-login.cloud.huawei.com/oauth2/v3/token";
/// How long a token counts, and how long one is used.
const LIFE_S: u64 = 3600;
const USE: Duration = Duration::from_secs(55 * 60);
/// The whole send, the lookup included.
const DEADLINE: Duration = Duration::from_secs(10);

/// The number of the notification, above those that the app gives to its own
/// (`apps/harmony`, `model/Push.ets`).
const NOTIFICATION: u32 = 1_000_000;

/// The one phrase, `push_new` of `apps/l10n`, in a language such as `zh` or `zh-Hans-CN`,
/// else in English.
fn phrase(language: &str) -> &'static str {
    let english = cbb_core::en!("New in your group. Open the app.");
    let name = language.split('-').next().unwrap_or_default().to_ascii_lowercase();
    crate::l10n::lookup(&name, english).unwrap_or(english)
}

/// The project's service account, from the JSON file that Huawei gives.
pub struct Account {
    project: String,
    key_id: String,
    account: String,
    key: rsa::pss::SigningKey<sha2::Sha256>,
}

impl Account {
    /// Reads the account's JSON file (`project_id`, `key_id`, `sub_account`, and
    /// `private_key` in PKCS #8 PEM).
    pub fn from_json(json: &str) -> Result<Account> {
        let v: serde_json::Value =
            serde_json::from_str(json).map_err(|_| Error::msg("the Push Kit account is not JSON"))?;
        let field = |n: &str| {
            let text = v.get(n).and_then(|x| x.as_str()).filter(|t| !t.is_empty());
            text.map(str::to_string).ok_or_else(|| Error::msg(format!("the Push Kit account has no {n}")))
        };
        let (project, key_id, account) = (field("project_id")?, field("key_id")?, field("sub_account")?);
        if !project.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err(Error::msg("the Push Kit account's project has characters it may not"));
        }
        let key = rsa::PrivateKey::from_pkcs8_pem(&field("private_key")?)
            .map_err(|_| Error::msg("the Push Kit account's key is not an RSA key"))?;
        Ok(Account { project, key_id, account, key: rsa::pss::SigningKey::new(key) })
    }

    /// The token issued at `iat` (seconds).
    pub fn token(&self, iat: u64) -> Result<String> {
        let part = |v: serde_json::Value| URL_SAFE_NO_PAD.encode(v.to_string());
        let head = part(serde_json::json!({ "alg": "PS256", "kid": self.key_id, "typ": "JWT" }));
        let claims =
            part(serde_json::json!({ "aud": AUD, "iss": self.account, "iat": iat, "exp": iat.saturating_add(LIFE_S) }));
        let signing = format!("{head}.{claims}");
        let sig = self
            .key
            .try_sign_with_rng(&mut getrandom::SysRng, signing.as_bytes())
            .map_err(|e| Error::with("cannot sign for Push Kit", e))?;
        Ok(format!("{signing}.{}", URL_SAFE_NO_PAD.encode(sig.to_vec())))
    }
}

/// The request's JSON for a loud push.
pub fn message(to: &Huawei<'_>, ttl_s: u64) -> String {
    serde_json::json!({
        "payload": { "notification": {
            // Something at a device of the person's own needs them. Without the right to
            // this category, which Huawei gives on a request, it comes without a sound.
            "category": "DEVICE_REMINDER",
            "title": "CBB",
            "body": phrase(to.language),
            "clickAction": { "actionType": 0 },
            // The next one takes the place of this one.
            "notifyId": NOTIFICATION,
            // An app on the screen takes what waits by itself.
            "foregroundShow": false,
        } },
        "pushOptions": { "ttl": ttl_s.clamp(1, 86_400), "collapseKey": 1 },
        "target": { "token": [to.token] },
    })
    .to_string()
}

/// What an answer of Push Kit means. Only its word on the form of the token says that the
/// token is dead: a right that the project does not have, or another project, is the
/// service's own setting, and a wrong setting must not drop every phone's address.
pub fn outcome(answer: &[u8]) -> Done {
    let status = h1::status(answer);
    // The body is one JSON map, whatever frames it.
    let open = answer.iter().position(|b| *b == b'{').unwrap_or(0);
    let close = answer.iter().rposition(|b| *b == b'}').map_or(0, |at| at + 1);
    let body = answer.get(open..close).unwrap_or_default();
    let v = serde_json::from_slice::<serde_json::Value>(body).unwrap_or_default();
    let code = v["code"].as_str().unwrap_or_default();
    // Of why each token failed only the name of the reason: the token is no matter of the log.
    let says = serde_json::from_str::<serde_json::Value>(v["msg"].as_str().unwrap_or_default()).unwrap_or_default();
    let reasons: Vec<&str> =
        says["illegalTokens"].as_object().map(|m| m.keys().map(String::as_str).collect()).unwrap_or_default();
    let later = |s| Outcome::Later(Duration::from_secs(s));
    let outcome = match (status, code) {
        (Some(200), "80000000") => return Done::new(Outcome::Sent, ""),
        _ if reasons.iter().any(|r| matches!(*r, "tokenFormatError" | "tokenPlatformNotSupport")) => Outcome::Gone,
        // No right, another project, or no such app: a setting.
        (_, "80300002" | "80300007" | "80100000") | (Some(404), _) => later(600),
        // Too many at once, or in a day.
        (Some(503), _) => later(60),
        _ => later(30),
    };
    let why = format!("Push Kit answered {} {code} {}", status.unwrap_or(0), reasons.join(" "));
    Done::new(outcome, why.trim_end())
}

/// Whether the answer is about the token of the account: a new one may do.
fn is_of_the_account(answer: &[u8]) -> bool {
    let has = |code: &[u8]| answer.windows(code.len()).any(|w| w == code);
    h1::status(answer) == Some(401) || has(b"\"80200001\"") || has(b"\"80200005\"")
}

/// Push Kit for one project of AppGallery Connect.
pub struct PushKit {
    account: Account,
    tls: Arc<ClientConfig>,
    /// Where the server is instead: a test's.
    at: Option<SocketAddr>,
    token: Mutex<Option<(String, Instant)>>,
}

impl PushKit {
    pub fn new(account: Account, roots: rustls::RootCertStore) -> Result<PushKit> {
        let mut cfg = ClientConfig::builder_with_provider(Arc::new(super::tls12::provider()))
            .with_protocol_versions(&[&rustls::version::TLS13, &rustls::version::TLS12])
            .context("cannot set up the TLS toward Push Kit")?
            .with_root_certificates(roots)
            .with_no_client_auth();
        cfg.alpn_protocols = vec![b"http/1.1".to_vec()];
        cfg.resumption = rustls::client::Resumption::disabled();
        Ok(PushKit { account, tls: Arc::new(cfg), at: None, token: Mutex::new(None) })
    }

    /// The token of the account, made again before it runs out.
    fn token(&self, again: bool) -> Result<String> {
        let mut t = self.token.lock().unwrap_or_else(|e| e.into_inner());
        if !again
            && let Some((tok, made)) = t.as_ref()
            && made.elapsed() < USE
        {
            return Ok(tok.clone());
        }
        let tok = self.account.token(super::now_s())?;
        *t = Some((tok.clone(), Instant::now()));
        Ok(tok)
    }

    fn post(&self, body: &str, token: &str, until: Instant) -> Result<Vec<u8>> {
        let addr = match self.at {
            Some(at) => at,
            None => (HOST, 443)
                .to_socket_addrs()
                .context(format!("cannot look up {HOST}"))?
                .next()
                .ok_or_else(|| Error::msg(format!("{HOST} has no address")))?,
        };
        let left = until.saturating_duration_since(Instant::now()).max(Duration::from_millis(1));
        let tcp = TcpStream::connect_timeout(&addr, left).context(format!("cannot reach {HOST}"))?;
        let name = ServerName::try_from(HOST).map_err(|_| Error::msg("not a host name"))?;
        let conn = ClientConnection::new(self.tls.clone(), name).context(format!("cannot start TLS to {HOST}"))?;
        let s = StreamOwned::new(conn, tcp.try_clone().context("a connection")?);
        let head = format!(
            "POST /v3/{}/messages:send HTTP/1.1\r\nHost: {HOST}\r\nAuthorization: Bearer {token}\r\npush-type: 0\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            self.account.project,
            body.len()
        );
        exchange(Timed { s, tcp, until }, &head, body.as_bytes(), true).context(format!("no answer from {HOST}"))
    }
}

impl Way for PushKit {
    fn send(&self, p: &Push<'_>) -> Done {
        let Some(to) = Huawei::read(p.token) else {
            return Done::new(Outcome::Gone, "the token is none of Push Kit's");
        };
        if !p.loud {
            return Done::no_path("Push Kit starts no closed app, so a silent push does nothing");
        }
        let until = Instant::now() + DEADLINE;
        let body = message(&to, p.expires_s.saturating_sub(super::now_s()));
        let once = |again| self.post(&body, &self.token(again)?, until);
        // A token that Huawei no longer takes: a new one, once. It sent nothing for the old.
        let answer = once(false).and_then(|a| if is_of_the_account(&a) { once(true) } else { Ok(a) });
        match answer {
            Ok(a) => outcome(&a),
            Err(e) => Done::later(30, e.for_log()),
        }
    }
}

#[cfg(test)]
#[path = "pushkit_tests.rs"]
pub(super) mod tests;
