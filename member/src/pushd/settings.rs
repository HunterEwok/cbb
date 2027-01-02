// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The settings file of cbb-wake: one setting in a line, its name and its value.
//! The example, `cbb-wake.conf` beside this file, names them all with their
//! defaults. A line that the service does not take ends its start: it never goes on
//! with another number.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

/// The example, with every setting and its default.
pub const EXAMPLE: &str = include_str!("cbb-wake.conf");

/// A key of Apple's push service and its ID.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApnsKey {
    pub file: PathBuf,
    pub id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub listen: SocketAddr,
    pub folder: Option<PathBuf>,
    pub connections: u32,
    pub loud_per_hour: u32,
    pub silent_per_hour: u32,
    pub requests_per_hour: u32,
    pub requests_per_hour_wide: u32,
    pub phones: u32,
    pub address_days: u32,
    pub keep_seconds: u32,
    pub log_minutes: u32,
    pub apns_team: Option<String>,
    pub apns: Option<ApnsKey>,
    pub apns_sandbox: Option<ApnsKey>,
    pub fcm_account: Option<PathBuf>,
    pub push_kit_account: Option<PathBuf>,
    /// The key and the contact.
    pub vapid: Option<(PathBuf, String)>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            listen: ([127, 0, 0, 1], 8768).into(),
            folder: None,
            connections: 64,
            loud_per_hour: 12,
            silent_per_hour: 12,
            requests_per_hour: 120,
            requests_per_hour_wide: 1200,
            phones: 100_000,
            address_days: 270,
            keep_seconds: 300,
            log_minutes: 10,
            apns_team: None,
            apns: None,
            apns_sandbox: None,
            fcm_account: None,
            push_kit_account: None,
            vapid: None,
        }
    }
}

/// The settings that are text, by their names.
const TEXTS: [&str; 10] = [
    "folder",
    "apns-team",
    "apns-key",
    "apns-key-id",
    "apns-sandbox-key",
    "apns-sandbox-key-id",
    "fcm-account",
    "push-kit-account",
    "vapid-key",
    "vapid-contact",
];

impl Settings {
    /// Reads the file; without one the defaults hold, unless `must` says that a
    /// person named the file.
    pub fn read(file: &Path, must: bool) -> Result<Settings> {
        let text = match std::fs::read_to_string(file) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && !must => return Ok(Settings::default()),
            r => r.map_err(|e| Error::with(format!("cannot read the settings {}", file.display()), e))?,
        };
        Settings::parse(&text).map_err(|why| Error::msg(format!("{}{why}", file.display())))
    }

    /// A number by its name, and the most it may be.
    fn number(&mut self, name: &str) -> Option<(&mut u32, u32)> {
        Some(match name {
            "connections" => (&mut self.connections, 10_000),
            "loud-per-hour" => (&mut self.loud_per_hour, 3600),
            "silent-per-hour" => (&mut self.silent_per_hour, 3600),
            "requests-per-hour" => (&mut self.requests_per_hour, 1_000_000),
            "requests-per-hour-wide" => (&mut self.requests_per_hour_wide, 1_000_000),
            "phones" => (&mut self.phones, 10_000_000),
            "address-days" => (&mut self.address_days, 3650),
            // APNs and FCM keep a push for four weeks at most.
            "keep-seconds" => (&mut self.keep_seconds, 28 * 86_400),
            "log-minutes" => (&mut self.log_minutes, 1440),
            _ => return None,
        })
    }

    /// What the text says, or what is wrong with it and in which line.
    fn parse(text: &str) -> std::result::Result<Settings, String> {
        let mut s = Settings::default();
        let mut seen: Vec<&str> = Vec::new();
        let mut texts: [Option<String>; TEXTS.len()] = Default::default();
        for (i, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let bad = |why: String| format!(", line {}: {why}", i + 1);
            let Some((name, value)) = line.split_once('=').map(|(n, v)| (n.trim(), v.trim())) else {
                return Err(bad(format!("{line} is no setting; one is NAME = VALUE")));
            };
            if seen.contains(&name) {
                return Err(bad(format!("{name} stands here a second time")));
            }
            seen.push(name);
            let wrong = || bad(format!("{name} does not take the value {value:?}"));
            if let Some((to, most)) = s.number(name) {
                let plain = value.bytes().all(|b| b.is_ascii_digit());
                *to = value.parse().ok().filter(|n| plain && (1..=most).contains(n)).ok_or_else(wrong)?;
            } else if name == "listen" {
                // Only nginx on this computer says where a request comes from.
                s.listen = value.parse().ok().filter(|a: &SocketAddr| a.ip().is_loopback()).ok_or_else(wrong)?;
            } else if let Some(to) = TEXTS.iter().position(|t| *t == name).and_then(|at| texts.get_mut(at)) {
                let id = name == "apns-team" || name.ends_with("-id");
                // Apple's IDs: they stand in a token and in no other form.
                let fits = !value.is_empty() && (!id || value.bytes().all(|b| b.is_ascii_alphanumeric()));
                *to = Some(fits.then(|| value.to_string()).ok_or_else(wrong)?);
            } else {
                return Err(bad(format!("there is no setting {name}")));
            }
        }
        let [folder, team, key, id, sandbox, sandbox_id, fcm, push_kit, vapid, contact] = texts;
        let apns = |key: Option<String>, id, names: &str| match (key, id) {
            (None, None) => Ok(None),
            (Some(file), Some(id)) if team.is_some() => Ok(Some(ApnsKey { file: file.into(), id })),
            _ => Err(format!(": apns-team, {names} go together")),
        };
        s.apns = apns(key, id, "apns-key and apns-key-id")?;
        s.apns_sandbox = apns(sandbox, sandbox_id, "apns-sandbox-key and apns-sandbox-key-id")?;
        s.vapid = match (vapid, contact) {
            (None, None) => None,
            (Some(key), Some(contact)) => Some((key.into(), contact)),
            _ => return Err(": vapid-key and vapid-contact go together".into()),
        };
        (s.folder, s.apns_team) = (folder.map(Into::into), team);
        (s.fcm_account, s.push_kit_account) = (fcm.map(Into::into), push_kit.map(Into::into));
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example says every number as the code has it, and leaves no setting out.
    #[test]
    fn the_example_is_the_defaults() {
        assert_eq!(Settings::parse(EXAMPLE), Ok(Settings::default()));
        let lines: Vec<&str> = EXAMPLE.lines().filter(|l| l.contains(" = ")).collect();
        for name in TEXTS {
            assert!(lines.iter().any(|l| l.starts_with(&format!("#{name} = "))), "{name}");
        }
        // Each number of it counts: another one is heard.
        let numbers: Vec<&&str> = lines.iter().filter(|l| !l.starts_with('#')).collect();
        assert_eq!(numbers.len(), 10);
        for l in numbers {
            let (name, _) = l.split_once(" = ").unwrap();
            let other = if name == "listen" { "127.0.0.1:1" } else { "7" };
            assert_ne!(Settings::parse(&format!("{name} = {other}")), Ok(Settings::default()), "{name}");
        }
        // All of it at once, each example taken.
        let all: String = EXAMPLE
            .lines()
            .filter(|l| l.contains(" = "))
            .map(|l| l.trim_start_matches('#').to_string() + "\n")
            .collect();
        let s = Settings::parse(&all).unwrap();
        assert!(s.apns.is_some() && s.apns_sandbox.is_some() && s.vapid.is_some());
        assert!(s.fcm_account == Some("fcm.json".into()) && s.push_kit_account == Some("push-kit.json".into()));
    }

    /// nginx passes the requests to the port of the defaults, whole.
    #[test]
    fn nginx_fits() {
        let conf = include_str!("../../../site/deploy/nginx.conf");
        assert!(conf.contains(&format!("upstream cbb_wake {{\n    server {};", Settings::default().listen)));
        let at = conf.split("location ^~ /cbb/wake/1/ {").nth(1).unwrap().split('}').next().unwrap();
        for line in ["proxy_pass http://cbb_wake;", "client_max_body_size 1k;", "access_log off;"] {
            assert!(at.contains(line), "{line}");
        }
        assert!(at.contains("proxy_set_header X-CBB-Source $remote_addr;"));
        assert_eq!(cbb_core::wake::MAX_REQUEST, 1024);
        assert!([cbb_core::wake::WAKE, cbb_core::wake::REGISTER].iter().all(|p| p.starts_with("/cbb/wake/1/")));
    }

    #[test]
    fn a_wrong_line_is_named() {
        for (text, why) in [
            ("\nlisten", ", line 2: listen is no setting; one is NAME = VALUE"),
            ("listen = 0.0.0.0:8768", ", line 1: listen does not take the value \"0.0.0.0:8768\""),
            ("phones = 0", ", line 1: phones does not take the value \"0\""),
            ("phones = +5", ", line 1: phones does not take the value \"+5\""),
            ("loud-per-hour = 3601", ", line 1: loud-per-hour does not take the value \"3601\""),
            ("folder =", ", line 1: folder does not take the value \"\""),
            ("apns-team = A\"B", ", line 1: apns-team does not take the value \"A\\\"B\""),
            ("louds = 1", ", line 1: there is no setting louds"),
            ("phones = 1\nphones = 2", ", line 2: phones stands here a second time"),
            ("apns-key = a\napns-key-id = B", ": apns-team, apns-key and apns-key-id go together"),
            (
                "apns-team = A\napns-sandbox-key = a",
                ": apns-team, apns-sandbox-key and apns-sandbox-key-id go together",
            ),
            ("vapid-key = a", ": vapid-key and vapid-contact go together"),
        ] {
            assert_eq!(Settings::parse(text), Err(why.to_string()), "{text}");
        }
    }

    #[test]
    fn a_file_that_a_person_names_is_there() {
        let dir = crate::pushd::tests::Folder::new();
        let file = dir.0.join("conf");
        assert_eq!(Settings::read(&file, false).unwrap(), Settings::default());
        assert!(Settings::read(&file, true).unwrap_err().for_log().contains("cannot read the settings"));
        std::fs::write(&file, "x = 1").unwrap();
        let e = Settings::read(&file, false).unwrap_err().for_log();
        assert_eq!(e, format!("{}, line 1: there is no setting x", file.display()));
    }
}
