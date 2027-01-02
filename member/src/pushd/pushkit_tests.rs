// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::LazyLock;

use rsa::pkcs8::EncodePrivateKey;
use rsa::signature::{Keypair, Verifier};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, UnixTime};
use rustls::{DigitallySignedStruct, ServerConfig, ServerConnection, SignatureScheme, SupportedProtocolVersion};

use super::*;

/// A service account with a made-up key, as the file that Huawei gives.
pub fn json() -> &'static str {
    static JSON: LazyLock<String> = LazyLock::new(|| {
        let key = rsa::PrivateKey::new(&mut rsa::rand_core::UnwrapErr(getrandom::SysRng), 2048).unwrap();
        let pem = key.to_pkcs8_pem(rsa::pkcs8::LineEnding::LF).unwrap();
        serde_json::json!({ "project_id": "736430079", "key_id": "made-up-key", "private_key": pem.as_str(), "sub_account": "104000001" }).to_string()
    });
    &JSON
}

fn account() -> Account {
    Account::from_json(json()).unwrap()
}

/// Takes the made-up certificate of the stand-in, and checks with this provider that its
/// server signed the handshake.
#[derive(Debug)]
struct MadeUp;

impl ServerCertVerifier for MadeUp {
    fn verify_server_cert(
        &self,
        _: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        name: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> std::result::Result<ServerCertVerified, rustls::Error> {
        assert_eq!(name, &ServerName::try_from(HOST).unwrap());
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        m: &[u8],
        c: &CertificateDer<'_>,
        d: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        let p = crate::pushd::tls12::provider();
        rustls::crypto::verify_tls12_signature(m, c, d, &p.signature_verification_algorithms)
    }

    fn verify_tls13_signature(
        &self,
        m: &[u8],
        c: &CertificateDer<'_>,
        d: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        let p = crate::pushd::tls12::provider();
        rustls::crypto::verify_tls13_signature(m, c, d, &p.signature_verification_algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        crate::pushd::tls12::provider().signature_verification_algorithms.supported_schemes()
    }
}

type Taken = Arc<Mutex<Vec<(String, serde_json::Value)>>>;

/// A stand-in for Huawei's server, which speaks this TLS alone and answers each request
/// with the next of `answers`; and the way to it. What it took: each head and body.
fn huawei(version: &'static SupportedProtocolVersion, answers: Vec<(u16, String)>) -> (PushKit, Taken) {
    let (cert, key) = crate::pushd::tests::made_up();
    let mut cfg = ServerConfig::builder_with_provider(Arc::new(crate::pushd::tls12::provider()))
        .with_protocol_versions(&[version])
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![CertificateDer::from(cert)], PrivateKeyDer::Pkcs8(key.into()))
        .unwrap();
    cfg.alpn_protocols = vec![b"http/1.1".to_vec()];
    let cfg = Arc::new(cfg);
    let on = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = on.local_addr().unwrap();
    let taken: Taken = Arc::default();
    let seen = taken.clone();
    std::thread::spawn(move || {
        for (status, body) in answers {
            let (tcp, _) = on.accept().unwrap();
            let mut s = StreamOwned::new(ServerConnection::new(cfg.clone()).unwrap(), tcp);
            let mut got = Vec::new();
            let (head, rest) = loop {
                let mut buf = [0; 1024];
                let n = s.read(&mut buf).unwrap();
                got.extend_from_slice(&buf[..n]);
                let text = String::from_utf8(got.clone()).unwrap_or_default();
                let Some((head, rest)) = text.split_once("\r\n\r\n") else { continue };
                let len = head.split("Content-Length: ").nth(1).unwrap().split("\r\n").next().unwrap();
                if rest.len() == len.parse::<usize>().unwrap() {
                    break (head.to_string(), serde_json::from_str(rest).unwrap());
                }
            };
            seen.lock().unwrap().push((head, rest));
            // Nothing at all, or an answer that keeps the connection: its length ends it.
            if status != 0 {
                write!(
                    s,
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: keep-alive\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
                s.flush().unwrap();
                let _ = s.read(&mut [0; 1]);
            }
        }
    });
    let mut kit = PushKit::new(account(), rustls::RootCertStore::empty()).unwrap();
    let mut tls = ClientConfig::clone(&kit.tls);
    tls.dangerous().set_certificate_verifier(Arc::new(MadeUp));
    (kit.tls, kit.at) = (Arc::new(tls), Some(at));
    (kit, taken)
}

fn push(token: &[u8], loud: bool) -> Push<'_> {
    Push { token, loud, expires_s: crate::pushd::now_s() + 300, source: [0; 32] }
}

const OK: &str = r#"{"code":"80000000","msg":"Success","requestId":"1"}"#;

#[test]
fn the_token_is_ps256_over_the_accounts_claims() {
    let a = account();
    let t = a.token(1_790_000_000).unwrap();
    let parts: Vec<&str> = t.split('.').collect();
    let json = |p: &str| -> serde_json::Value { serde_json::from_slice(&URL_SAFE_NO_PAD.decode(p).unwrap()).unwrap() };
    assert_eq!(json(parts[0]), serde_json::json!({ "kid": "made-up-key", "typ": "JWT", "alg": "PS256" }));
    let claims = serde_json::json!({ "aud": AUD, "iss": "104000001", "iat": 1_790_000_000, "exp": 1_790_003_600 });
    assert_eq!(json(parts[1]), claims);
    let sig = rsa::pss::Signature::try_from(URL_SAFE_NO_PAD.decode(parts[2]).unwrap().as_slice()).unwrap();
    a.key.verifying_key().verify(format!("{}.{}", parts[0], parts[1]).as_bytes(), &sig).unwrap();
    for (bad, why) in [
        ("{", "not JSON"),
        ("{}", "no project_id"),
        (r#"{"project_id":"1/2","key_id":"k","sub_account":"s","private_key":"no"}"#, "characters"),
        (r#"{"project_id":"1","key_id":"k","sub_account":"s","private_key":"no"}"#, "not an RSA key"),
    ] {
        let e = Account::from_json(bad).err().unwrap().for_log();
        assert!(e.contains(why), "{e}");
    }
}

/// What the person sees says nothing of the group, and is the phrase of the apps.
#[test]
fn a_message_is_the_one_phrase_in_the_phones_language() {
    let l10n = concat!(env!("CARGO_MANIFEST_DIR"), "/../apps/l10n/");
    let english = phrase("en");
    for language in crate::l10n::LANGS {
        let file = std::fs::read_to_string(format!("{l10n}{language}.json")).unwrap();
        let all: serde_json::Value = serde_json::from_str(&file).unwrap();
        assert_eq!(all[english], phrase(language), "{language}");
        assert!(phrase(language) != english, "{language}");
    }
    let all: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(format!("{l10n}en.json")).unwrap()).unwrap();
    assert!(all[english]["in"][0] == "android:push_new", "{}", all[english]);
    assert_eq!((phrase("zh-Hans-CN"), phrase("RU")), (phrase("zh"), phrase("ru")));
    assert_eq!((phrase("de"), phrase("")), (english, english));

    let text = message(&Huawei { token: "a-token", language: "ru" }, 300);
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["target"], serde_json::json!({ "token": ["a-token"] }));
    assert_eq!(v["pushOptions"]["ttl"], 300);
    // Push Kit keeps a push for a day at most, and refuses one without a time.
    for (ttl, sent) in [(0, 1), (86_400, 86_400), (u64::MAX, 86_400)] {
        let v: serde_json::Value =
            serde_json::from_str(&message(&Huawei { token: "a-token", language: "ru" }, ttl)).unwrap();
        assert_eq!(v["pushOptions"]["ttl"], sent, "{ttl}");
    }
    let n = &v["payload"]["notification"];
    assert_eq!((n["title"].as_str(), n["body"].as_str()), (Some("CBB"), Some(phrase("ru"))));
    assert!(n["clickAction"]["actionType"] == 0 && n["foregroundShow"] == false);
    assert!(text.len() < 1024, "Push Kit takes 4,096 bytes");
}

#[test]
fn push_kits_answers_mean_what_the_sender_does() {
    let of = |status: u16, body: &str| outcome(format!("HTTP/1.1 {status} X\r\n\r\n{body}").as_bytes());
    let all = |reason: &str| {
        let msg = serde_json::json!({ "failure": 1, "illegalTokens": { reason: ["the-token"] } }).to_string();
        serde_json::json!({ "code": "80300007", "msg": msg, "requestId": "1" }).to_string()
    };
    let later = |s| Outcome::Later(Duration::from_secs(s));
    assert_eq!(of(200, OK), Done::new(Outcome::Sent, ""));
    assert_eq!(of(200, &format!("33\r\n{OK}\r\n0\r\n\r\n")).outcome, Outcome::Sent, "in a chunk");
    for (reason, want) in [
        ("tokenFormatError", Outcome::Gone),
        ("tokenPlatformNotSupport", Outcome::Gone),
        // The service's own setting wrong: the token stays.
        ("noRight", later(600)),
        ("appinfoError", later(600)),
    ] {
        let d = of(200, &all(reason));
        assert_eq!(d.outcome, want, "{reason}");
        assert_eq!(d.why, format!("Push Kit answered 200 80300007 {reason}"), "never with the token");
    }
    let no = r#"{"code":"80300002","msg":"No permission to send message to these tmIDs","requestId":"1"}"#;
    assert_eq!(of(200, no).outcome, later(600));
    assert_eq!(of(404, "<html>").outcome, later(600));
    assert_eq!(of(503, "").outcome, later(60));
    assert_eq!(of(500, r#"{"code":"81000001","msg":"System inner error."}"#).outcome, later(30));
    assert_eq!(of(400, r#"{"code":"80100003","msg":"Illegal payload"}"#).outcome, later(30));
    // Nothing of an answer alone is a success.
    assert_eq!(outcome(OK.as_bytes()).outcome, later(30));
    assert_eq!(of(200, "").outcome, later(30));
}

/// Over the TLS that Huawei's server speaks, and over the next one.
#[test]
fn a_push_goes_with_the_accounts_token_and_with_a_new_one_once() {
    for version in [&rustls::version::TLS12, &rustls::version::TLS13] {
        let old = r#"{"code":"80200005","msg":"Jwt token expired.","requestId":"1"}"#;
        let (kit, taken) = huawei(
            version,
            vec![(200, OK.into()), (200, old.into()), (200, OK.into()), (401, old.into()), (401, old.into())],
        );
        let token = cbb_core::wake::huawei("a-token", "zh");
        assert_eq!(kit.send(&push(&token, true)), Done::new(Outcome::Sent, ""));
        assert_eq!(kit.send(&push(&token, true)), Done::new(Outcome::Sent, ""), "the second time with a new one");
        let done = kit.send(&push(&token, true));
        assert_eq!(
            (done.outcome, &*done.why),
            (Outcome::Later(Duration::from_secs(30)), "Push Kit answered 401 80200005")
        );
        let t = taken.lock().unwrap();
        assert_eq!(t.len(), 5);
        assert!(
            t[0].0.starts_with("POST /v3/736430079/messages:send HTTP/1.1\r\n")
                && t[0].0.contains("\r\npush-type: 0\r\n")
        );
        let auth = |at: usize| t[at].0.split("Authorization: Bearer ").nth(1).unwrap().split("\r\n").next().unwrap();
        assert!(auth(0) == auth(1) && auth(1) != auth(2) && auth(2) == auth(3) && auth(3) != auth(4));
        assert_eq!(t[0].1["payload"]["notification"]["body"], phrase("zh"));
    }
}

/// The gateway before Push Kit says it with the status alone.
#[test]
fn a_401_without_a_code_is_about_the_accounts_token() {
    let (kit, taken) = huawei(&rustls::version::TLS12, vec![(401, "<html>".into()), (200, OK.into())]);
    assert_eq!(kit.send(&push(&cbb_core::wake::huawei("a-token", "zh"), true)), Done::new(Outcome::Sent, ""));
    let t = taken.lock().unwrap();
    let auth = |at: usize| t[at].0.split("Authorization: Bearer ").nth(1).unwrap().split("\r\n").next().unwrap();
    assert!(t.len() == 2 && auth(0) != auth(1), "asked again, with a new one");
}

#[test]
fn what_is_not_sent() {
    let (kit, taken) = huawei(&rustls::version::TLS12, vec![(0, String::new())]);
    let token = cbb_core::wake::huawei("a-token", "zh");
    let silent = kit.send(&push(&token, false));
    assert!(silent.outcome == Outcome::NoPath && silent.why.contains("starts no closed app"), "{silent:?}");
    assert_eq!(kit.send(&push(b"a-token", true)).outcome, Outcome::Gone);
    assert!(taken.lock().unwrap().is_empty(), "nothing was asked");
    // It hangs up without an answer; then nobody is there.
    for _ in 0..2 {
        let d = kit.send(&push(&token, true));
        assert!(d.outcome == Outcome::Later(Duration::from_secs(30)) && !d.why.contains("a-token"), "{d:?}");
    }
    // The certificate of anybody does not do.
    let (mut kit, _) = huawei(&rustls::version::TLS12, vec![(200, OK.into())]);
    kit.tls = PushKit::new(account(), rustls::RootCertStore::empty()).unwrap().tls;
    let d = kit.send(&push(&token, true));
    assert!(d.outcome == Outcome::Later(Duration::from_secs(30)) && d.why.contains("ertificate"), "{d:?}");
}

/// Against Huawei's server, with the key of no project: it answers that there is no such
/// one, which shows the TLS, the request and the reading of an answer on the real
/// server. Run by hand, with CBB_PUSH_LIVE_AT where a tunnel to it listens, if one is
/// needed: `cargo test -p cbb-member pushkit::tests::live -- --ignored`.
#[test]
#[ignore = "reaches Huawei's server"]
fn live_push_kit_refuses_the_key_of_no_project() {
    use rustls::pki_types::pem::PemObject;
    let mut roots = rustls::RootCertStore::empty();
    let file = std::env::var("CBB_PUSH_LIVE_ROOTS").unwrap_or("/etc/ssl/certs/ca-certificates.crt".into());
    roots.add_parsable_certificates(CertificateDer::pem_file_iter(file).unwrap().filter_map(|c| c.ok()));
    let mut kit = PushKit::new(account(), roots).unwrap();
    kit.at = std::env::var("CBB_PUSH_LIVE_AT").ok().map(|at| at.parse().unwrap());
    let d = kit.send(&push(&cbb_core::wake::huawei("a-token", "en"), true));
    std::eprintln!("{d:?}");
    assert!(d.outcome != Outcome::Sent && d.why.contains("Push Kit answered"), "{d:?}");
}
