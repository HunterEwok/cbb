// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The program cbb-wake: its few words and its start. What it may do is in its
//! settings file ([`super::settings`]).

use std::io::Write;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::serve::{Service, Ways};
use super::settings::{ApnsKey, EXAMPLE, Settings};
use super::{Platform, apns, fcm, pushkit, unifiedpush};
use crate::error::{Context as _, Result};

/// Where the settings are unless the command line says it.
const SETTINGS: &str = "/etc/cbb-wake.conf";
/// Where the folder is unless the settings or systemd say it.
const FOLDER: &str = "/var/lib/cbb-wake";

const USAGE: &str = "\
cbb-wake wakes the closed phones of cbb's groups through the push services of
Apple, Google, Huawei and UnifiedPush.

  cbb-wake [-settings FILE]    serve
  cbb-wake example             print a settings file with every setting, its
                               default and what it does
  cbb-wake version

The settings are in /etc/cbb-wake.conf unless -settings names another file;
without that file the defaults hold, which know no key of Apple, Google or
Huawei. The service reads them when it starts, and does not start with a line
that it does not take.
CBB_DEBUG=1 puts the cause of an error into the answer too; 0 does not. The log
always has it.
";

/// What systemd and the shell tell the program.
struct Env {
    /// The folder of the service.
    state: Option<PathBuf>,
    /// Where the credentials are, which a setting names without a folder.
    credentials: Option<PathBuf>,
    debug: bool,
}

/// Whether the details show: as the variable CBB_DEBUG says, else as the build.
fn debug(var: Option<&str>) -> bool {
    match var {
        Some("1") => true,
        Some("0") => false,
        _ => cfg!(debug_assertions),
    }
}

/// Runs the program and returns its exit status.
pub fn command(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let dir = |name: &str| std::env::var_os(name).filter(|d| !d.is_empty()).map(PathBuf::from);
    let env = Env {
        state: dir("STATE_DIRECTORY"),
        credentials: dir("CREDENTIALS_DIRECTORY"),
        debug: debug(std::env::var("CBB_DEBUG").ok().as_deref()),
    };
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let file = match words.as_slice() {
        ["version" | "-version" | "--version"] => {
            let _ = writeln!(out, "cbb-wake {}", option_env!("CBB_VERSION").unwrap_or("dev"));
            return 0;
        }
        ["-h" | "-help" | "--help" | "help"] => {
            let _ = write!(out, "{USAGE}");
            return 0;
        }
        ["example"] => {
            let _ = write!(out, "{EXAMPLE}");
            return 0;
        }
        [] => None,
        ["-settings", file] => Some(*file),
        _ => {
            let _ = write!(err, "{USAGE}");
            return 2;
        }
    };
    let started = Settings::read(Path::new(file.unwrap_or(SETTINGS)), file.is_some()).and_then(|s| start(s, &env));
    match started {
        Ok((service, on)) => {
            service.serve(&on);
            0
        }
        // The standard error is this program's log, so the cause is there in a
        // release too: whoever reads it runs the service.
        Err(e) => {
            let _ = writeln!(err, "cbb-wake: {}", e.for_log());
            1
        }
    }
}

fn start(s: Settings, env: &Env) -> Result<(Arc<Service>, TcpListener)> {
    let folder = s.folder.clone().or_else(|| env.state.clone()).unwrap_or_else(|| FOLDER.into());
    let ways = ways(&s, env.credentials.as_deref())?;
    let has: Vec<String> = ways.iter().map(|(p, _)| format!("{p:?}")).collect();
    let on = TcpListener::bind(s.listen).context(format!("cannot listen on {}", s.listen))?;
    eprintln!("cbb-wake: listening on {}, with the ways to {}", s.listen, has.join(", "));
    Ok((Arc::new(Service::new(s, &folder, ways, env.debug, |line| eprintln!("{line}"))?), on))
}

/// A file that the settings name: one without a folder is a credential, where
/// systemd gives them.
fn text(file: &Path, credentials: Option<&Path>) -> Result<String> {
    let bare = file.components().count() == 1;
    let at = credentials.filter(|_| bare).map_or_else(|| file.to_path_buf(), |c| c.join(file));
    std::fs::read_to_string(&at).context(format!("cannot read {}", at.display()))
}

#[cfg(not(any(target_vendor = "apple", windows)))]
fn roots() -> Result<rustls::RootCertStore> {
    cbb_engine::mailbox::trust::roots()
}

/// The service runs where the CA certificates are files.
#[cfg(any(target_vendor = "apple", windows))]
fn roots() -> Result<rustls::RootCertStore> {
    Err(crate::error::Error::msg("cbb-wake runs on Linux and FreeBSD"))
}

fn ways(s: &Settings, credentials: Option<&Path>) -> Result<Ways> {
    let roots = roots()?;
    let mut ways: Ways = Vec::new();
    let keys = [(Platform::Apple, &s.apns), (Platform::AppleSandbox, &s.apns_sandbox)];
    for (platform, key) in keys {
        let (Some(ApnsKey { file, id }), Some(team)) = (key, &s.apns_team) else { continue };
        let key = apns::Key::from_p8(&text(file, credentials)?, team, id)
            .map_err(|e| e.context(format!("the key {}", file.display())))?;
        ways.push((platform, Box::new(apns::Apns::new(platform, key, roots.clone())?)));
    }
    if let Some(file) = &s.fcm_account {
        let account = fcm::Account::from_json(&text(file, credentials)?)
            .map_err(|e| e.context(format!("the account {}", file.display())))?;
        ways.push((Platform::Google, Box::new(fcm::Fcm::new(account, roots.clone())?)));
    }
    if let Some(file) = &s.push_kit_account {
        let account = pushkit::Account::from_json(&text(file, credentials)?)
            .map_err(|e| e.context(format!("the account {}", file.display())))?;
        ways.push((Platform::Huawei, Box::new(pushkit::PushKit::new(account, roots.clone())?)));
    }
    let vapid = match &s.vapid {
        Some((file, contact)) => Some(
            unifiedpush::Vapid::from_pem(&text(file, credentials)?, contact)
                .map_err(|e| e.context(format!("the key {}", file.display())))?,
        ),
        None => None,
    };
    ways.push((Platform::UnifiedPush, Box::new(unifiedpush::UnifiedPush::new(roots, vapid)?)));
    Ok(ways)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> (i32, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let args: Vec<String> = args.iter().map(ToString::to_string).collect();
        let code = command(&args, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    #[test]
    fn its_words() {
        assert_eq!(run(&["version"]).0, 0);
        assert_eq!(run(&["help"]), (0, USAGE.into(), String::new()));
        assert_eq!(run(&["example"]).1, EXAMPLE);
        for wrong in [&["-settings"][..], &["-listen", "x"], &["example", "x"]] {
            assert_eq!(run(wrong), (2, String::new(), USAGE.into()));
        }
        // Without its settings it does not start, and the cause is said.
        let (code, _, err) = run(&["-settings", "/none/cbb-wake.conf"]);
        assert!(code == 1 && err.contains("cannot read the settings") && err.contains("os error"), "{err}");
        assert!(debug(Some("1")) && !debug(Some("0")) && debug(None) == cfg!(debug_assertions));
    }

    /// The ways are those that the settings have keys for, and a key that is none
    /// ends the start.
    #[cfg(not(any(target_vendor = "apple", windows)))]
    #[test]
    fn the_ways_are_those_of_the_settings() {
        use base64::Engine as _;
        let dir = crate::pushd::tests::Folder::new();
        let of = |s: &Settings| ways(s, Some(&dir.0)).map(|w| w.iter().map(|(p, _)| *p).collect::<Vec<_>>());
        let s = Settings { listen: ([127, 0, 0, 1], 0).into(), ..Settings::default() };
        assert_eq!(of(&s).unwrap(), [Platform::UnifiedPush]);
        let der = base64::engine::general_purpose::STANDARD.encode(cbb_core::certs::new_key().unwrap());
        let pem = format!("-----BEGIN PRIVATE KEY-----\n{der}\n-----END PRIVATE KEY-----\n");
        std::fs::write(dir.0.join("apns.p8"), pem).unwrap();
        std::fs::write(dir.0.join("bad"), "no key").unwrap();
        let key = |file: &str| Some(ApnsKey { file: file.into(), id: "KEY4567890".into() });
        let s = Settings { apns_team: Some("TEAM567890".into()), apns_sandbox: key("apns.p8"), ..s };
        assert_eq!(of(&s).unwrap(), [Platform::AppleSandbox, Platform::UnifiedPush], "a credential by its name");
        let e = of(&Settings { apns: key("bad"), ..s.clone() }).unwrap_err().for_log();
        assert!(e.contains("the key bad"), "{e}");
        let e = of(&Settings { fcm_account: Some("/none/fcm.json".into()), ..s.clone() }).unwrap_err().for_log();
        assert!(e.contains("cannot read /none/fcm.json") && e.contains("os error"), "{e}");
        std::fs::write(dir.0.join("push-kit.json"), pushkit::tests::json()).unwrap();
        let s = Settings { push_kit_account: Some("push-kit.json".into()), ..s };
        assert_eq!(of(&s).unwrap(), [Platform::AppleSandbox, Platform::Huawei, Platform::UnifiedPush]);
        let e = of(&Settings { push_kit_account: Some("bad".into()), ..s.clone() }).unwrap_err().for_log();
        assert!(e.contains("the account bad") && e.contains("not JSON"), "{e}");
        // It starts with them, in the folder that systemd gives.
        let env = Env { state: Some(dir.0.join("state")), credentials: Some(dir.0.clone()), debug: false };
        let (_, on) = start(s, &env).unwrap();
        assert!(on.local_addr().unwrap().ip().is_loopback() && dir.0.join("state/key").exists());
    }
}
