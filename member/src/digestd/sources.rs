// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The sources the collector asks itself: GitHub's runs, cbb-bug's sealed
//! reports, which it opens with the robot's secret, and the mails to
//! cbb.tools from their database. The machines that send their runs come
//! in through src/digestd/machines.rs.

use serde_json::Value;

use super::net::{self, Req};
use super::store::Record;
use crate::error::{Context, Error, Result};

/// The milliseconds of an RFC 3339 time in UTC, `YYYY-MM-DDTHH:MM:SSZ`
/// (a fraction or an offset after the seconds is taken as UTC).
pub fn ms_of(t: &str) -> Option<i64> {
    let b = t.as_bytes();
    if b.len() < 19 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let n = |r: std::ops::Range<usize>| t.get(r)?.parse::<i64>().ok();
    let (y, m, d) = (n(0..4)?, n(5..7)?, n(8..10)?);
    let (h, mi, s) = (n(11..13)?, n(14..16)?, n(17..19)?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || h > 23 || mi > 59 || s > 60 {
        return None;
    }
    // Days from civil (Howard Hinnant's algorithm), as cbb_core::bug::day back.
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(((days * 24 + h) * 60 + mi) * 60_000 + s * 1000)
}

/// What the collector asks GitHub.
#[derive(Debug, Clone, Default)]
pub struct GitHub {
    /// `owner/name`.
    pub repo: String,
    /// A read-only token.
    pub token: String,
    /// The workflow files whose runs count (`nightly.yml`); none means
    /// every scheduled run.
    pub workflows: Vec<String>,
    /// GitHub's API, another in tests.
    pub api: String,
}

impl GitHub {
    fn ask(&self, path: &str) -> Result<Value> {
        let q = Req::get(&format!("{}{path}", self.api))
            .header("Accept: application/vnd.github+json")
            .header("X-GitHub-Api-Version: 2022-11-28")
            .header(&format!("Authorization: Bearer {}", self.token));
        let a = net::send(&q)?;
        if !a.ok() {
            return Err(Error::msg(format!("GitHub answered {} to {path}", a.status)));
        }
        serde_json::from_slice(&a.body).context("GitHub's answer does not decode")
    }

    /// Whether a run counts.
    fn counts(&self, run: &Value) -> bool {
        let file = run["path"].as_str().unwrap_or_default().rsplit('/').next().unwrap_or_default();
        if self.workflows.is_empty() { run["event"] == "schedule" } else { self.workflows.iter().any(|w| w == file) }
    }

    /// The finished runs that count, updated at or after since_ms; a red
    /// one with its failing jobs and steps.
    pub fn runs(&self, since_ms: i64) -> Result<Vec<Record>> {
        let day = cbb_core::bug::day(since_ms.max(1));
        let mut out = Vec::new();
        for page in 1..=10 {
            let v = self.ask(&format!(
                "/repos/{}/actions/runs?status=completed&per_page=100&page={page}&created=%3E%3D{day}",
                self.repo
            ))?;
            let runs = v["workflow_runs"].as_array().cloned().unwrap_or_default();
            for run in runs.iter().filter(|r| self.counts(r)) {
                let at = run["updated_at"].as_str().and_then(ms_of).unwrap_or(0);
                if at < since_ms {
                    continue;
                }
                let conclusion = run["conclusion"].as_str().unwrap_or_default();
                let ok = matches!(conclusion, "success" | "skipped" | "neutral");
                let id = run["id"].as_u64().unwrap_or(0);
                let text = if ok { String::new() } else { self.failures(id).unwrap_or_else(|e| format!("{e}")) };
                out.push(Record {
                    id: id.to_string(),
                    source: "github".into(),
                    kind: "run".into(),
                    at_ms: at,
                    ok,
                    key: run["path"].as_str().unwrap_or_default().rsplit('/').next().unwrap_or_default().into(),
                    title: format!("{} ({conclusion})", run["name"].as_str().unwrap_or_default()),
                    link: run["html_url"].as_str().unwrap_or_default().into(),
                    text,
                });
            }
            if runs.len() < 100 {
                break;
            }
        }
        Ok(out)
    }

    /// A red run's failing jobs and their failing steps, a line each.
    fn failures(&self, run: u64) -> Result<String> {
        let v = self.ask(&format!("/repos/{}/actions/runs/{run}/jobs?per_page=100", self.repo))?;
        let mut lines = Vec::new();
        for job in v["jobs"].as_array().into_iter().flatten() {
            if !matches!(job["conclusion"].as_str(), Some("failure" | "timed_out" | "cancelled")) {
                continue;
            }
            let steps: Vec<&str> = job["steps"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|s| matches!(s["conclusion"].as_str(), Some("failure" | "timed_out")))
                .filter_map(|s| s["name"].as_str())
                .collect();
            lines.push(format!(
                "{} ({}): {} {}",
                job["name"].as_str().unwrap_or_default(),
                job["conclusion"].as_str().unwrap_or_default(),
                steps.join(", "),
                job["html_url"].as_str().unwrap_or_default()
            ));
        }
        Ok(lines.join("\n"))
    }
}

/// cbb-bug's reports at or after since_ms from its feed, opened with
/// secret; a report that does not open counts as one with its id only.
pub fn crashes(feed: &str, secret: &[u8], since_ms: i64) -> Result<Vec<Record>> {
    let mut out = Vec::new();
    let mut since = since_ms;
    for _ in 0..100 {
        let a = net::send(&Req::get(&format!("{feed}/reports?since={since}")))?;
        if !a.ok() {
            return Err(Error::msg(format!("cbb-bug's feed answered {}", a.status)));
        }
        let v: Value = serde_json::from_slice(&a.body).context("cbb-bug's feed does not decode")?;
        for r in v["reports"].as_array().into_iter().flatten() {
            let at = r["at_ms"].as_i64().unwrap_or(0);
            since = since.max(at);
            out.push(crash(r["id"].as_str().unwrap_or_default(), at, r["post"].as_str().unwrap_or_default(), secret));
        }
        if v["more"] != true {
            break;
        }
    }
    Ok(out)
}

/// A report as a record.
fn crash(id: &str, at_ms: i64, post: &str, secret: &[u8]) -> Record {
    let base =
        Record { id: id.into(), source: "crash".into(), kind: "crash".into(), at_ms, ok: true, ..Default::default() };
    match cbb_core::bug::open(secret, post.as_bytes()) {
        Ok((p, r)) => Record {
            key: p.fingerprint,
            title: format!("{} {} at {} ({} {}, {} {})", r.kind, r.name, r.at, r.app, r.version, r.os, r.os_version),
            text: serde_json::to_string_pretty(&r).unwrap_or_default(),
            ..base
        },
        Err(e) => Record { key: "unopened".into(), title: format!("a report that does not open: {e}"), ..base },
    }
}

/// The default query of the mails after `{since}` (ms): the columns it
/// must give are id, at (ms), sender, recipient, subject and body, and may
/// give spam (a score) and action (it needs an answer). Another database
/// names its own in the file of `-mail-query`.
pub const MAIL_QUERY: &str = "SELECT coalesce(json_agg(t ORDER BY t.at), '[]') FROM (\
SELECT id::text AS id, (extract(epoch FROM received_at) * 1000)::bigint AS at, \
sender_email AS sender, recipient_email AS recipient, subject, left(coalesce(body_text, ''), 4000) AS body, \
spam_score::float8 AS spam, ai_action_needed AS action \
FROM incoming_emails WHERE received_at >= to_timestamp({since} / 1000.0)) t";

/// The domain of a mail's sender, never its whole address.
pub fn domain(sender: &str) -> String {
    let after = sender.rsplit_once('@').map_or("", |(_, d)| d);
    after.trim_end_matches(['>', ' ', '"']).to_ascii_lowercase()
}

/// The mails at or after since_ms, as psql gives them for query with the
/// database connection db (`postgresql://cbb_digest@127.0.0.1/cbb_mail`, a role that may only
/// read).
pub fn mails(db: &str, query: &str, spam_above: Option<f64>, since_ms: i64) -> Result<Vec<Record>> {
    let sql = query.replace("{since}", &since_ms.to_string());
    let out = std::process::Command::new("psql")
        .args(["-X", "-q", "-A", "-t", "-v", "ON_ERROR_STOP=1", "-d", db, "-c", &sql])
        .output()
        .context("the mails need psql")?;
    if !out.status.success() {
        return Err(Error::msg(format!("psql: {}", String::from_utf8_lossy(&out.stderr).trim())));
    }
    parse_mails(&out.stdout, spam_above)
}

/// The mails of psql's JSON as records: a sender only by its domain; one
/// whose spam score is above spam_above is kind `spam`, which the summary
/// only counts, and one that needs an answer is not ok.
pub fn parse_mails(json: &[u8], spam_above: Option<f64>) -> Result<Vec<Record>> {
    let v: Value = serde_json::from_slice(json).context("the mails do not decode")?;
    let s = |m: &Value, k: &str| m[k].as_str().unwrap_or_default().to_string();
    Ok(v.as_array()
        .into_iter()
        .flatten()
        .map(|m| Record {
            id: s(m, "id"),
            source: "mail".into(),
            kind: if spam_above.zip(m["spam"].as_f64()).is_some_and(|(max, score)| score > max) {
                "spam"
            } else {
                "mail"
            }
            .into(),
            at_ms: m["at"].as_i64().unwrap_or(0),
            ok: m["action"] != true,
            key: s(m, "recipient"),
            title: s(m, "subject"),
            link: String::new(),
            text: format!("From: someone at {}\n\n{}", domain(&s(m, "sender")), s(m, "body")),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_reads_as_its_milliseconds() {
        assert_eq!(ms_of("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(ms_of("2026-12-06T03:04:05Z"), Some(1_796_526_245_000));
        assert_eq!(cbb_core::bug::day(ms_of("2024-02-29T12:00:00Z").unwrap()), "2024-02-29");
        assert_eq!(ms_of("2026-13-01T00:00:00Z"), None);
        assert_eq!(ms_of("yesterday"), None);
    }

    #[test]
    fn a_run_counts_by_its_workflow_or_its_schedule() {
        let g = GitHub::default();
        let run = |path: &str, event: &str| serde_json::json!({ "path": path, "event": event });
        assert!(g.counts(&run(".github/workflows/nightly.yml", "schedule")));
        assert!(!g.counts(&run(".github/workflows/ci.yml", "push")));
        let g = GitHub { workflows: vec!["ci.yml".into()], ..GitHub::default() };
        assert!(g.counts(&run(".github/workflows/ci.yml", "push")));
        assert!(!g.counts(&run(".github/workflows/nightly.yml", "schedule")));
    }

    #[test]
    fn a_mail_gives_its_senders_domain_only() {
        let json = br#"[{"id":"7","at":5,"sender":"Ann Lee <ann@Example.org>","recipient":"hello@cbb.tools","subject":"Hi","body":"text"}]"#;
        let m = parse_mails(json, None).unwrap();
        assert_eq!(m[0].text, "From: someone at example.org\n\ntext");
        assert!(!m[0].text.contains("ann"));
        assert_eq!((m[0].key.as_str(), m[0].title.as_str(), m[0].at_ms), ("hello@cbb.tools", "Hi", 5));
        assert!(parse_mails(b"[]", None).unwrap().is_empty());
        let json = br#"[{"id":"1","spam":9.5,"action":false},{"id":"2","spam":1.0,"action":true},{"id":"3"}]"#;
        let m = parse_mails(json, Some(5.0)).unwrap();
        let kinds: Vec<(&str, bool)> = m.iter().map(|r| (r.kind.as_str(), r.ok)).collect();
        assert_eq!(kinds, [("spam", true), ("mail", false), ("mail", true)]);
        // Without a threshold no mail is spam.
        assert!(parse_mails(json, None).unwrap().iter().all(|r| r.kind == "mail"));
    }

    #[test]
    fn a_report_opens_with_the_robots_secret() {
        let secret = cbb_core::seal::generate_secret().unwrap();
        let public = cbb_core::seal::public_key(&secret).unwrap();
        let input = serde_json::json!({
            "kind": "panic", "code": 5, "name": "panic", "message": "m", "details": "panic: <...> at a.rs:1:2",
            "app": "cbb", "version": "0.7.0", "os": "linux", "arch": "x86_64", "now_ms": 1_796_526_245_000i64,
        });
        let input: cbb_core::bug::Input = serde_json::from_value(input).unwrap();
        let built = cbb_core::bug::build_for(&input, &public).unwrap();
        let r = crash("d/f/00-1.json", 1, &built.post, &secret);
        assert_eq!(r.key, built.fingerprint);
        assert!(r.title.starts_with("panic panic at "), "{}", r.title);
        let wrong = cbb_core::seal::generate_secret().unwrap();
        assert_eq!(crash("x", 1, &built.post, &wrong).key, "unopened");
    }
}
