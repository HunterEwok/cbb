// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The collector's records: one line of JSON each in a file of its day
//! (`records/YYYY-MM-DD.jsonl`), every source in one shape, kept KEEP_DAYS;
//! and its own state (`state.json`): where each source stopped and what
//! it has mailed.

use std::collections::{BTreeMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Context, Result};

/// The days records and summaries are kept.
pub const KEEP_DAYS: i64 = 90;
/// The bytes of a record's text kept.
pub const MAX_TEXT: usize = 8 * 1024;

/// What one source said once: a run (red or green), a crash report or a
/// mail.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Record {
    /// Unique within its source: a run's number, a report's file, a mail's id.
    pub id: String,
    /// Where it came from: `github`, a machine's name, `crash`, `mail`.
    pub source: String,
    /// `run`, `crash`, `mail` or `spam`.
    pub kind: String,
    pub at_ms: i64,
    /// A run passed, a mail needs no answer; always true for crashes.
    pub ok: bool,
    /// What groups records: a run's workflow or job, a crash's fingerprint,
    /// a mail's recipient.
    pub key: String,
    /// One line: a run's name, a crash's kind and place, a mail's subject.
    pub title: String,
    pub link: String,
    /// A red run's failing steps or log tail, a crash's report, a mail's
    /// sender domain and body: at most MAX_TEXT bytes.
    pub text: String,
}

/// The collector's state between its rounds.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// Where each source stopped: a time in ms or a source's own cursor.
    pub cursors: BTreeMap<String, String>,
    /// The ids of records already kept, by source, for the last days.
    pub seen: BTreeMap<String, Vec<String>>,
    /// The rounds each failing source has failed in a row.
    pub fails: BTreeMap<String, u32>,
    /// The day of the last spike mail of each crash fingerprint.
    pub spikes: BTreeMap<String, String>,
    /// The week of the last weekly summary, `YYYY-MM-DD` of its Monday.
    pub weekly: String,
    /// Mails that did not go yet, oldest first.
    pub outbox: Vec<Mail>,
}

/// A mail to the maintainer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Mail {
    pub subject: String,
    pub text: String,
}

/// The first max bytes of s, cut at a character's boundary.
pub fn cut(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut end = max;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_string()
}

/// The folder of the collector's files.
pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: &Path) -> Result<Store> {
        for sub in ["records", "summaries"] {
            std::fs::create_dir_all(dir.join(sub)).context(format!("cannot make {}", dir.join(sub).display()))?;
        }
        Ok(Store { dir: dir.to_path_buf() })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn state(&self) -> State {
        std::fs::read(self.dir.join("state.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, st: &State) -> Result<()> {
        let body = serde_json::to_vec_pretty(st).context("cannot encode the state")?;
        crate::files::write_atomic(&self.dir.join("state.json"), &body, 0o600)
    }

    /// Keeps the records st has not seen, each in its day's file, and
    /// gives those it kept.
    pub fn add(&self, st: &mut State, records: Vec<Record>) -> Result<Vec<Record>> {
        let mut kept = Vec::new();
        for mut r in records {
            let seen = st.seen.entry(r.source.clone()).or_default();
            if r.id.is_empty() || seen.contains(&r.id) {
                continue;
            }
            r.text = cut(&r.text, MAX_TEXT);
            let path = self.dir.join("records").join(format!("{}.jsonl", cbb_core::bug::day(r.at_ms.max(1))));
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .context(format!("cannot open {}", path.display()))?;
            let mut line = serde_json::to_string(&r).context("cannot encode a record")?;
            line.push('\n');
            f.write_all(line.as_bytes()).context(format!("cannot write {}", path.display()))?;
            seen.push(r.id.clone());
            kept.push(r);
        }
        // The ids of a source's last records are enough to tell new ones.
        for ids in st.seen.values_mut() {
            let over = ids.len().saturating_sub(20_000);
            ids.drain(..over);
        }
        Ok(kept)
    }

    /// The records at or after since_ms, oldest first.
    pub fn since(&self, since_ms: i64) -> Vec<Record> {
        let first = cbb_core::bug::day(since_ms.max(1));
        let mut days: Vec<PathBuf> = std::fs::read_dir(self.dir.join("records"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.file_stem().is_some_and(|s| s.to_string_lossy().as_ref() >= first.as_str()))
            .collect();
        days.sort();
        let mut out: Vec<Record> = days
            .iter()
            .filter_map(|p| std::fs::read_to_string(p).ok())
            .flat_map(|t| t.lines().filter_map(|l| serde_json::from_str::<Record>(l).ok()).collect::<Vec<_>>())
            .filter(|r| r.at_ms >= since_ms)
            .collect();
        out.sort_by_key(|r| r.at_ms);
        out
    }

    /// Keeps a weekly summary in `summaries/DAY.txt`.
    pub fn keep_summary(&self, day: &str, text: &str) -> Result<()> {
        crate::files::write_atomic(&self.dir.join("summaries").join(format!("{day}.txt")), text.as_bytes(), 0o600)
    }

    /// Removes the records and summaries older than KEEP_DAYS.
    pub fn prune(&self, now_ms: i64) {
        let oldest = cbb_core::bug::day(now_ms.saturating_sub(KEEP_DAYS * 86_400_000).max(1));
        for sub in ["records", "summaries"] {
            for e in std::fs::read_dir(self.dir.join(sub)).into_iter().flatten().flatten() {
                let stem = e.path().file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                if stem.len() == 10 && stem < oldest {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
    }
}

/// The ids of records, for tests and counts.
pub fn ids(records: &[Record]) -> HashSet<&str> {
    records.iter().map(|r| r.id.as_str()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("cbb-digest-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    fn run(id: &str, at_ms: i64, ok: bool) -> Record {
        Record { id: id.into(), source: "github".into(), kind: "run".into(), at_ms, ok, ..Default::default() }
    }

    #[test]
    fn a_record_is_kept_once_and_read_back_by_its_day() {
        let dir = tmp("store");
        let s = Store::new(&dir).unwrap();
        let mut st = State::default();
        let day = 86_400_000;
        let kept = s.add(&mut st, vec![run("1", 20_000 * day, true), run("2", 20_001 * day, false)]).unwrap();
        assert_eq!(kept.len(), 2);
        // Seen ones are not kept again.
        assert!(s.add(&mut st, vec![run("1", 20_000 * day, true)]).unwrap().is_empty());
        let back = s.since(20_000 * day + 1);
        assert_eq!(ids(&back), HashSet::from(["2"]));
        s.save(&st).unwrap();
        assert_eq!(s.state().seen["github"], vec!["1", "2"]);
        // Past KEEP_DAYS the first day goes.
        s.prune(20_000 * day + (KEEP_DAYS + 1) * day);
        assert_eq!(ids(&s.since(0)), HashSet::from(["2"]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_long_text_is_cut_at_a_character() {
        assert_eq!(cut("aé", 2), "a");
        assert_eq!(cut("abc", 5), "abc");
    }
}
