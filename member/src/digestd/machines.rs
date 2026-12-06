// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The machines that send their runs: each has a token of its own, of
//! which the collector keeps only the SHA-256 (`machines.json`, a name to
//! its hash in hex); `cbb-digest machine NAME` makes one. A machine posts
//! a run with `cbb-digest send`, which the collector takes on a loopback
//! port behind nginx and keeps under the machine's name.

use std::collections::BTreeMap;
use std::io::{BufReader, Read};
use std::net::TcpStream;
use std::path::Path;
use std::time::Duration;

use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::store::{MAX_TEXT, Record};
use crate::bugd::{self, Answer};
use crate::error::{Context, Error, Result};

/// The largest run a machine posts.
pub const MAX_RUN: usize = 64 * 1024;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// The machines' token hashes, by name.
pub fn load(path: &Path) -> BTreeMap<String, String> {
    std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Whether name may name a machine: letters, digits and dashes.
fn name_ok(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        && !matches!(name, "github" | "crash" | "mail")
}

/// Makes name's token, keeps its hash in path (in place of an earlier
/// one) and gives the token, which shows only now.
pub fn add(path: &Path, name: &str) -> Result<String> {
    if !name_ok(name) {
        return Err(Error::msg(format!(
            "{name} is not a machine's name: letters, digits and dashes, not github, crash or mail"
        )));
    }
    let mut raw = [0u8; 32];
    getrandom::fill(&mut raw).map_err(|_| Error::msg("no randomness for the token"))?;
    let token = hex(&raw);
    let mut all = load(path);
    all.insert(name.to_string(), hex(&Sha256::digest(token.as_bytes())));
    let body = serde_json::to_vec_pretty(&all).context("cannot encode the machines")?;
    crate::files::write_atomic(path, &body, 0o644)?;
    Ok(token)
}

/// The machine whose token this is, if any: every hash is compared whole.
pub fn who(machines: &BTreeMap<String, String>, token: &str) -> Option<String> {
    if token.is_empty() {
        return None;
    }
    let h = hex(&Sha256::digest(token.as_bytes()));
    let mut found = None;
    for (name, want) in machines {
        let same = want.len() == h.len() && want.bytes().zip(h.bytes()).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0;
        if same {
            found = Some(name.clone());
        }
    }
    found
}

/// A run as a machine posts it.
#[derive(Debug, Deserialize)]
pub struct Run {
    pub id: String,
    pub job: String,
    pub ok: bool,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub text: String,
}

/// A posted run of machine as a record at now_ms.
pub fn record(machine: &str, body: &[u8], now_ms: i64) -> Result<Record> {
    let r: Run = serde_json::from_slice(body).map_err(|_| Error::msg("this is not a run"))?;
    if r.id.is_empty() || r.id.len() > 128 || r.job.is_empty() || r.job.len() > 128 {
        return Err(Error::msg("a run needs an id and a job of at most 128 bytes"));
    }
    Ok(Record {
        id: r.id,
        source: machine.to_string(),
        kind: "run".into(),
        at_ms: now_ms,
        ok: r.ok,
        title: if r.title.is_empty() { r.job.clone() } else { super::store::cut(&r.title, 200) },
        key: r.job,
        link: super::store::cut(&r.link, 400),
        text: super::store::cut(&r.text, MAX_TEXT),
    })
}

/// Reads one request of a connection to the intake: a run with its token,
/// or the reason it is refused.
pub fn read(
    stream: &TcpStream,
    machines: &BTreeMap<String, String>,
    now_ms: i64,
) -> std::result::Result<Record, Answer> {
    let bad = |status: u16, why: &str| Answer { status, body: serde_json::json!({ "error": why }).to_string() };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(20)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(20)));
    let Ok(clone) = stream.try_clone() else { return Err(bad(400, "the request does not read")) };
    let mut r = BufReader::new(clone);
    let q = match bugd::read_request_up_to(&mut r, MAX_RUN) {
        Ok(q) => q,
        Err(e) => {
            return Err(bad(if e.to_string().contains("too large") { 413 } else { 400 }, "the request does not read"));
        }
    };
    if q.method != "POST" || q.path != "/v1/runs" {
        return Err(bad(404, "post a run to /v1/runs"));
    }
    let Some(machine) = who(machines, &q.bearer) else { return Err(bad(401, "this token names no machine")) };
    record(&machine, &q.body, now_ms).map_err(|e| bad(400, &e.to_string()))
}

/// The last lines of a log, at most MAX_TEXT bytes of them.
pub fn tail(log: &str) -> String {
    let lines: Vec<&str> = log.lines().collect();
    let mut out = String::new();
    for l in lines.iter().rev() {
        if out.len() + l.len() + 1 > MAX_TEXT {
            break;
        }
        out.insert_str(0, &format!("{l}\n"));
    }
    out
}

/// `cbb-digest send`: posts a run of this machine to url with the token in
/// token_file (or CBB_DIGEST_TOKEN), and the tail of log ("-": input).
pub fn send(url: &str, token: &str, job: &str, ok: bool, link: &str, log: Option<&str>) -> Result<()> {
    let text = match log {
        Some("-") => {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s).context("cannot read the log on input")?;
            tail(&s)
        }
        Some(p) => tail(&String::from_utf8_lossy(&std::fs::read(p).context(format!("cannot read {p}"))?)),
        None => String::new(),
    };
    let id = format!("{job}-{}", crate::uptime::wall_ms());
    let body = serde_json::json!({ "id": id, "job": job, "ok": ok, "link": link, "text": text }).to_string();
    let q = super::net::Req::post(url, body.into_bytes())
        .header("Content-Type: application/json")
        .header(&format!("Authorization: Bearer {token}"));
    let a = super::net::send(&q)?;
    if !a.ok() {
        return Err(Error::msg(format!("the collector answered {}: {}", a.status, String::from_utf8_lossy(&a.body))));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_names_its_machine_and_only_its_hash_is_kept() {
        let path = std::env::temp_dir().join(format!("cbb-digest-machines-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let a = add(&path, "builder-1").unwrap();
        let b = add(&path, "laptop").unwrap();
        let m = load(&path);
        assert_eq!(who(&m, &a).as_deref(), Some("builder-1"));
        assert_eq!(who(&m, &b).as_deref(), Some("laptop"));
        assert_eq!(who(&m, "nope"), None);
        assert_eq!(who(&m, ""), None);
        assert!(!std::fs::read_to_string(&path).unwrap().contains(&a));
        // A new token replaces the machine's old one.
        let a2 = add(&path, "builder-1").unwrap();
        assert_eq!(who(&load(&path), &a), None);
        assert_eq!(who(&load(&path), &a2).as_deref(), Some("builder-1"));
        assert!(add(&path, "github").is_err() && add(&path, "a b").is_err());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_run_becomes_a_record_of_its_machine() {
        let r = record("laptop", br#"{"id":"t-1","job":"tests","ok":false,"text":"boom"}"#, 9).unwrap();
        assert_eq!(
            (r.source.as_str(), r.key.as_str(), r.title.as_str(), r.ok, r.at_ms),
            ("laptop", "tests", "tests", false, 9)
        );
        assert!(record("laptop", br#"{"id":"","job":"x","ok":true}"#, 9).is_err());
        assert!(record("laptop", b"nope", 9).is_err());
    }

    #[test]
    fn nginx_takes_the_largest_run() {
        let conf = include_str!("../../../packaging/linux/nginx-digest.conf");
        let size = conf
            .lines()
            .find_map(|l| l.trim().strip_prefix("client_max_body_size "))
            .and_then(|v| v.trim_end_matches(';').parse::<usize>().ok())
            .expect("client_max_body_size in nginx-digest.conf");
        assert_eq!(size, MAX_RUN, "set client_max_body_size {MAX_RUN}; in packaging/linux/nginx-digest.conf");
        assert!(conf.contains("proxy_pass http://127.0.0.1:8793;"));
    }

    #[test]
    fn a_tail_keeps_the_last_lines() {
        let log: String = (0..5000).map(|i| format!("line {i}\n")).collect();
        let t = tail(&log);
        assert!(t.len() <= MAX_TEXT && t.ends_with("line 4999\n") && !t.contains("line 0\n"));
    }
}
