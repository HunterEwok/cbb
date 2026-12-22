// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb-push's command line. Its systemd unit runs it on cbb.tools under a
//! user of its own, with the platforms' keys in its state directory
//! (packaging/linux/cbb-push.service).

use std::collections::HashMap;
use std::io::Write;
use std::net::{Ipv6Addr, SocketAddr, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use super::apns::{Apns, Key};
use super::keys::Keys;
use super::{Budgets, Config, Platform, Service};
use crate::error::{Error, Result};

const USAGE: &str = "usage: cbb-push [-listen ADDRESS] [-key FILE] [-state FILE] [-new-state] -apns-team ID [-apns-key FILE -apns-key-id ID] [-apns-sandbox-key FILE -apns-sandbox-key-id ID] [-fcm-account FILE] [-vapid-key FILE [-vapid-contact URL]] [-roots FILE] [-show-key]
  -listen ADDRESS            the address to listen on, TCP (default :8767)
  -key FILE                  the service's TLS key, which members pin, made on the first run
  -state FILE                where the tokens' bindings to their send keys are kept across restarts (and FILE.log)
  -new-state                 the very first start: make the state file; without it a missing one stops the start
  -apns-team ID              the Apple team ID of the APNs keys
  -apns-key FILE             the team's APNs key for production (.p8): the iPhone and iPad apps of the stores and TestFlight
  -apns-key-id ID            its ID
  -apns-sandbox-key FILE     the team's APNs key for the sandbox (.p8): development builds
  -apns-sandbox-key-id ID    its ID
  -fcm-account FILE          the Firebase project's service account (its JSON file): the Android app's full build
  -vapid-key FILE            the P-256 key (PKCS #8, PEM) that signs the posts to UnifiedPush distributors (RFC 8292): the F-Droid build
  -vapid-contact URL         how a distributor reaches the operator, https: or mailto: (default https://cbb.tools)
  -roots FILE       the CA certificates the platforms' servers are checked with (default the system's)
  -show-key         print the pin of the service's key and stop";

struct Flags {
    listen: String,
    key: PathBuf,
    state: PathBuf,
    new_state: bool,
    apns_team: String,
    apns: [(Option<PathBuf>, String); 2],
    fcm: Option<PathBuf>,
    vapid: Option<PathBuf>,
    vapid_contact: String,
    roots: PathBuf,
    show_key: bool,
}

/// The address to listen on: ":port" for every address.
fn listen_addr(s: &str) -> Result<SocketAddr> {
    if let Some(port) = s.strip_prefix(':') {
        let port = port.parse::<u16>().map_err(|_| Error::msg(format!("{s:?} is not an address to listen on")))?;
        return Ok(SocketAddr::from((Ipv6Addr::UNSPECIFIED, port)));
    }
    s.to_socket_addrs()
        .ok()
        .and_then(|mut a| a.next())
        .ok_or_else(|| Error::msg(format!("{s:?} is not an address to listen on")))
}

fn state_dir() -> PathBuf {
    std::env::var_os("STATE_DIRECTORY").map_or_else(|| PathBuf::from("/var/lib/cbb-push"), PathBuf::from)
}

fn parse(args: &[String]) -> std::result::Result<Flags, String> {
    let mut f = Flags {
        listen: ":8767".into(),
        key: state_dir().join("push.pem"),
        state: state_dir().join("push.state"),
        new_state: false,
        apns_team: String::new(),
        apns: [(None, String::new()), (None, String::new())],
        fcm: None,
        vapid: None,
        vapid_contact: "https://cbb.tools".into(),
        roots: PathBuf::from("/etc/ssl/certs/ca-certificates.crt"),
        show_key: false,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let Some(name) = a.strip_prefix("--").or_else(|| a.strip_prefix('-')).filter(|n| !n.is_empty()) else {
            return Err(format!("cbb-push takes only flags\n{USAGE}"));
        };
        let (name, inline) = match name.split_once('=') {
            Some((n, v)) => (n, Some(v.to_string())),
            None => (name, None),
        };
        let mut value =
            || inline.clone().or_else(|| it.next().cloned()).ok_or(format!("flag needs an argument: -{name}"));
        match name {
            "listen" => f.listen = value()?,
            "key" => f.key = PathBuf::from(value()?),
            "state" => f.state = PathBuf::from(value()?),
            "new-state" => f.new_state = inline.as_deref().is_none_or(|v| v == "true" || v == "1"),
            "apns-team" => f.apns_team = value()?,
            "apns-key" => f.apns[0].0 = Some(PathBuf::from(value()?)),
            "apns-key-id" => f.apns[0].1 = value()?,
            "apns-sandbox-key" => f.apns[1].0 = Some(PathBuf::from(value()?)),
            "apns-sandbox-key-id" => f.apns[1].1 = value()?,
            "fcm-account" => f.fcm = Some(PathBuf::from(value()?)),
            "vapid-key" => f.vapid = Some(PathBuf::from(value()?)),
            "vapid-contact" => f.vapid_contact = value()?,
            "roots" => f.roots = PathBuf::from(value()?),
            "show-key" => f.show_key = inline.as_deref().is_none_or(|v| v == "true" || v == "1"),
            "h" | "help" => return Err(USAGE.into()),
            _ => return Err(format!("flag provided but not defined: -{name}\n{USAGE}")),
        }
    }
    Ok(f)
}

fn roots(path: &std::path::Path) -> Result<rustls::RootCertStore> {
    use rustls::pki_types::CertificateDer;
    use rustls::pki_types::pem::PemObject;
    let certs = CertificateDer::pem_file_iter(path)
        .map_err(|e| Error::msg(format!("cannot read {}: {e}", path.display())))?
        .filter_map(|c| c.ok());
    let mut store = rustls::RootCertStore::empty();
    store.add_parsable_certificates(certs);
    if store.is_empty() {
        return Err(Error::msg(format!("{} has no CA certificates", path.display())));
    }
    Ok(store)
}

fn platforms(f: &Flags) -> Result<HashMap<u64, Arc<dyn Platform>>> {
    let mut out: HashMap<u64, Arc<dyn Platform>> = HashMap::new();
    for (env, (path, id)) in [cbb_core::push::ENV_APNS, cbb_core::push::ENV_APNS_SANDBOX].into_iter().zip(&f.apns) {
        let Some(p) = path else { continue };
        let pem = std::fs::read_to_string(p).map_err(|e| Error::with(format!("cannot read {}", p.display()), e))?;
        let key = Key::from_p8(&pem, &f.apns_team, id)?;
        out.insert(env, Arc::new(Apns::new(env, key, roots(&f.roots)?)?));
    }
    if let Some(p) = &f.fcm {
        let json = std::fs::read_to_string(p).map_err(|e| Error::with(format!("cannot read {}", p.display()), e))?;
        let account = super::fcm::Account::from_json(&json)?;
        out.insert(cbb_core::push::ENV_FCM, Arc::new(super::fcm::Fcm::new(account, roots(&f.roots)?)?));
    }
    // UnifiedPush posts to the phone's endpoint, signed with the VAPID key
    // when there is one.
    if !out.is_empty() {
        let vapid = match &f.vapid {
            Some(p) => {
                let pem =
                    std::fs::read_to_string(p).map_err(|e| Error::with(format!("cannot read {}", p.display()), e))?;
                Some(super::unifiedpush::Vapid::from_pem(&pem, &f.vapid_contact)?)
            }
            None => None,
        };
        out.insert(
            cbb_core::push::ENV_UNIFIEDPUSH,
            Arc::new(super::unifiedpush::UnifiedPush::new(roots(&f.roots)?, vapid)?),
        );
    }
    Ok(out)
}

/// Set by SIGTERM or SIGINT: the service writes its bindings and stops.
static STOP: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
extern "C" fn on_signal(_: libc::c_int) {
    STOP.store(true, Ordering::SeqCst);
}

/// Runs the service until it is stopped, and returns the exit code.
pub fn command(args: &[String], stdout: &mut dyn Write, stderr: &mut dyn Write) -> i32 {
    let f = match parse(args) {
        Ok(f) => f,
        Err(msg) => {
            let _ = writeln!(stderr, "{msg}");
            return 2;
        }
    };
    let fail = |stderr: &mut dyn Write, e: Error| {
        let _ = writeln!(stderr, "cbb-push: {e}");
        1
    };
    let keys = match Keys::load(&f.key) {
        Ok(k) => k,
        Err(e) => return fail(stderr, e),
    };
    let pin = match keys.pin() {
        Ok(p) => p,
        Err(e) => return fail(stderr, e),
    };
    if f.show_key {
        let _ = writeln!(stdout, "{pin}");
        return 0;
    }
    let listen = match listen_addr(&f.listen) {
        Ok(a) => a,
        Err(e) => return fail(stderr, e),
    };
    let platforms = match platforms(&f) {
        Ok(p) => p,
        Err(e) => return fail(stderr, e),
    };
    if platforms.is_empty() {
        return fail(
            stderr,
            Error::msg(
                "no platform: give -apns-team with -apns-key and -apns-key-id (or the sandbox's), or -fcm-account",
            ),
        );
    }
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|line: &str| eprintln!("{line}"));
    let service = match Service::start(Config {
        listen,
        cert: keys.cert.clone(),
        key: keys.key.clone(),
        platforms,
        budgets: Budgets::default(),
        state: Some(f.state.clone()),
        new_state: f.new_state,
        log: log.clone(),
    }) {
        Ok(s) => s,
        Err(e) => return fail(stderr, e),
    };
    // SAFETY: the handler only stores to an atomic.
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGTERM, on_signal as *const () as libc::sighandler_t);
        libc::signal(libc::SIGINT, on_signal as *const () as libc::sighandler_t);
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
    }
    log(&cbb_core::said!("cbb-push: listening on TCP port {}; its key's pin: {pin}", service.addr().port()));
    let debug = std::env::var("CBB_DEBUG").is_ok_and(|v| v == "1");
    let mut counted = Instant::now();
    while !STOP.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(200));
        if debug && counted.elapsed() >= Duration::from_secs(60) {
            counted = Instant::now();
            // Counts only: nothing about a group, a token or an address.
            let (tags, tokens, sent) = service.stats();
            log(&cbb_core::said!("cbb-push: {tags} groups, {tokens} tokens, {sent} sent"));
        }
    }
    service.stop();
    log(&cbb_core::said!("cbb-push: stopped; the bindings are written"));
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> (i32, String, String) {
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = command(&args, &mut out, &mut err);
        (code, String::from_utf8_lossy(&out).into(), String::from_utf8_lossy(&err).into())
    }

    #[test]
    fn addresses_to_listen_on() {
        assert_eq!(listen_addr(":8764").unwrap(), "[::]:8764".parse().unwrap());
        assert_eq!(listen_addr("127.0.0.1:0").unwrap(), "127.0.0.1:0".parse().unwrap());
        assert!(listen_addr("nowhere").is_err());
    }

    /// cbb-push makes its key on the first run and prints its pin; it does
    /// not start without a platform, nor with a key that is not Apple's.
    #[test]
    fn keys_and_platforms() {
        let dir = std::env::temp_dir().join(format!("cbb-push-cmd-{}", cbb_core::certs::random_id()));
        let key = dir.join("push.pem");
        let key = key.to_str().unwrap();
        let (code, pin, err) = run(&["-key", key, "-show-key"]);
        assert_eq!(code, 0, "{err}");
        assert_eq!(run(&["-key", key, "-show-key"]).1, pin);
        let (code, _, err) = run(&["-key", key, "-listen", "127.0.0.1:0"]);
        assert_eq!(code, 1);
        assert!(err.contains("no platform"), "{err}");
        let p8 = dir.join("bad.p8");
        std::fs::write(&p8, "not a key").unwrap();
        let (code, _, err) = run(&[
            "-key",
            key,
            "-apns-team",
            "ABCDE12345",
            "-apns-key",
            p8.to_str().unwrap(),
            "-apns-key-id",
            "KEY0000001",
        ]);
        assert_eq!(code, 1);
        assert!(err.contains("APNs key"), "{err}");
        let account = dir.join("fcm.json");
        std::fs::write(&account, r#"{"project_id":"p","client_email":"e@x","private_key":"no"}"#).unwrap();
        let (code, _, err) = run(&["-key", key, "-fcm-account", account.to_str().unwrap()]);
        assert_eq!(code, 1);
        assert!(err.contains("FCM account"), "{err}");
        assert_eq!(run(&["stray"]).0, 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A PEM block of der.
    fn pem(t: &str, der: &[u8]) -> String {
        use base64::Engine as _;
        format!("-----BEGIN {t}-----\n{}\n-----END {t}-----\n", base64::engine::general_purpose::STANDARD.encode(der))
    }

    /// The platforms' files are read before the service starts: the CA
    /// roots its TLS to Apple, Google and the push servers trusts, which
    /// must hold a certificate, and a VAPID key with a contact of https or
    /// mailto (the usage). With them all it serves until it is stopped,
    /// and then exits 0.
    #[test]
    fn the_platforms_files_are_read_before_it_starts() {
        let dir = std::env::temp_dir().join(format!("cbb-push-files-{}", cbb_core::certs::random_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = |n: &str| dir.join(n).to_string_lossy().into_owned();
        let k = Keys::new().unwrap();
        std::fs::write(dir.join("apns.p8"), pem("PRIVATE KEY", &k.key)).unwrap();
        std::fs::write(dir.join("vapid.pem"), pem("PRIVATE KEY", &k.key)).unwrap();
        std::fs::write(dir.join("roots.pem"), pem("CERTIFICATE", &k.cert)).unwrap();
        std::fs::write(dir.join("empty.pem"), "").unwrap();
        std::fs::write(dir.join("bad.pem"), "not a key").unwrap();
        let (key, apns, vapid, roots) = (p("push.pem"), p("apns.p8"), p("vapid.pem"), p("roots.pem"));
        let base = ["-key", &key, "-apns-team", "ABCDE12345", "-apns-key", &apns, "-apns-key-id", "KEY0000001"];
        let with = |more: &[&str]| -> (i32, String) {
            let mut args = base.to_vec();
            args.extend_from_slice(more);
            let (code, _, err) = run(&args);
            (code, err)
        };

        let (code, err) = with(&["-roots", &p("none.pem")]);
        assert!(code == 1 && err.contains("cannot read"), "{code} {err}");
        let (code, err) = with(&["-roots", &p("empty.pem")]);
        assert!(code == 1 && err.contains("has no CA certificates"), "{code} {err}");
        let (code, err) = with(&["-roots", &roots, "-vapid-key", &p("bad.pem")]);
        assert!(code == 1 && err.contains("VAPID"), "{code} {err}");
        let (code, err) = with(&["-roots", &roots, "-vapid-key", &vapid, "-vapid-contact", "http://x.example"]);
        assert_eq!(code, 1, "{err}");
        let (code, err) = with(&["-roots", &roots, "-vapid-key", &p("none.pem")]);
        assert!(code == 1 && err.contains("cannot read"), "{code} {err}");
        let (code, err) = with(&["-roots", &roots, "-fcm-account", &p("none.json")]);
        assert!(code == 1 && err.contains("cannot read"), "{code} {err}");
        let (code, err) = with(&["-roots", &roots, "-listen", "nowhere"]);
        assert_eq!(code, 1, "{err}");
        let (code, err) =
            with(&["-roots", &roots, "-apns-sandbox-key", &p("none.p8"), "-apns-sandbox-key-id", "KEY0000002"]);
        assert!(code == 1 && err.contains("cannot read"), "{code} {err}");

        // Stopped as it starts: it writes its bindings and exits 0.
        STOP.store(true, Ordering::SeqCst);
        let state = p("push.state");
        let (code, err) = with(&[
            "-roots",
            &roots,
            "-vapid-key",
            &vapid,
            "-vapid-contact",
            "mailto:ops@example.org",
            "-listen",
            "127.0.0.1:0",
            "-state",
            &state,
            "-new-state",
        ]);
        STOP.store(false, Ordering::SeqCst);
        assert_eq!(code, 0, "{err}");
        assert!(std::path::Path::new(&state).exists(), "the bindings are written");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
