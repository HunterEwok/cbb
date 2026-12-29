// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb-digest, the collector on cbb.tools: every ROUND it asks its sources
//! what is new (GitHub's runs, cbb-bug's sealed reports, which it opens
//! with the robot's secret, and the mails to cbb.tools), takes the runs
//! the machines send it, keeps all of them as records of one shape for
//! KEEP_DAYS, mails the maintainer a red run or a spike of one crash at
//! once, and once a week a summary.
//!
//! Its mails are in the language of CBB_LANG or the locale, as cbb's
//! texts (src/l10n.rs). Debug mode (`-debug`, `CBB_DEBUG=1`, a debug build) puts the real error
//! of a failing source or AI service in the mail; release mode only says
//! that it failed. The log has it in both.

pub mod machines;
pub mod net;
pub mod report;
pub mod sources;
pub mod store;

use std::collections::BTreeMap;
use std::io::Write;
use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use report::{Ai, Outbox};
use sources::GitHub;
use store::{Mail, Record, State, Store};

use crate::error::{Context, Error, Result};

/// How often the collector asks its sources.
pub const ROUND: Duration = Duration::from_secs(600);
/// Rounds a source may fail in a row before the maintainer hears of it.
pub const FAILS: u32 = 6;
/// The mails kept while the Worker does not take them.
const MAX_OUTBOX: usize = 100;
const DAY_MS: i64 = 86_400_000;

/// What the collector asks and where it sends.
#[derive(Default)]
pub struct Config {
    pub github: Option<GitHub>,
    /// cbb-bug's feed, `http://127.0.0.1:8792`, with the robot's secret.
    pub feed: Option<(String, Vec<u8>)>,
    /// The mails' database connection, query and spam threshold.
    pub mail: Option<(String, String, Option<f64>)>,
    pub ai: Ai,
    pub outbox: Outbox,
    /// The hour (UTC) on Monday of the weekly summary.
    pub weekly_hour: i64,
}

/// The collector: its files, its state and what it asks.
pub struct Collector {
    pub store: Store,
    pub state: State,
    pub cfg: Config,
}

/// The day, `YYYY-MM-DD`, of the Monday of ms's week, and the weekly
/// summary's time in it.
pub fn week_of(ms: i64, hour: i64) -> (String, i64) {
    let days = ms.div_euclid(DAY_MS);
    // 1970-01-01 was a Thursday: Monday is 0.
    let monday = days - (days + 3).rem_euclid(7);
    (cbb_core::bug::day((monday * DAY_MS).max(1)), monday * DAY_MS + hour * 3_600_000)
}

impl Collector {
    pub fn new(dir: &Path, cfg: Config) -> Result<Collector> {
        let store = Store::new(dir)?;
        let state = store.state();
        Ok(Collector { store, state, cfg })
    }

    fn cursor(&self, source: &str, now_ms: i64) -> i64 {
        self.state.cursors.get(source).and_then(|c| c.parse().ok()).unwrap_or(now_ms - 7 * DAY_MS)
    }

    /// Takes a source's answer of a round: its records and its new cursor,
    /// or its error, which mails after FAILS rounds in a row.
    pub fn take(&mut self, source: &str, got: Got, now_ms: i64) -> Result<Vec<Record>> {
        match got {
            Ok((records, cursor)) => {
                self.state.fails.remove(source);
                self.state.cursors.insert(source.to_string(), cursor.to_string());
                let kept = self.store.add(&mut self.state, records)?;
                self.react(&kept, now_ms);
                Ok(kept)
            }
            Err(e) => {
                eprintln!("cbb-digest: {source}: {e:#}");
                let n = self.state.fails.entry(source.to_string()).or_insert(0);
                *n += 1;
                if *n == FAILS {
                    let why = if crate::error::show_details() {
                        format!("{e:#}")
                    } else {
                        tr!("The reason is in the service's log.").to_string()
                    };
                    self.queue(Mail { subject: tr!("A source fails: {}", source), text: why });
                }
                Ok(Vec::new())
            }
        }
    }

    /// The mails of records just kept: red runs, and crash spikes of today.
    pub fn react(&mut self, kept: &[Record], now_ms: i64) {
        if let Some(m) = report::reds(kept) {
            self.queue(m);
        }
        if kept.iter().any(|r| r.kind == "crash") {
            let day = cbb_core::bug::day(now_ms);
            let today = self.store.since(now_ms - now_ms.rem_euclid(DAY_MS));
            for m in report::spikes(&today, &day, &mut self.state.spikes) {
                self.queue(m);
            }
        }
    }

    pub fn queue(&mut self, m: Mail) {
        self.state.outbox.push(m);
        let over = self.state.outbox.len().saturating_sub(MAX_OUTBOX);
        self.state.outbox.drain(..over);
    }

    /// The weekly summary when its time has come this week and it did not
    /// go yet; force sends it now.
    pub fn weekly(&mut self, now_ms: i64, force: bool) {
        let (monday, at) = week_of(now_ms, self.cfg.weekly_hour);
        if !force && (now_ms < at || self.state.weekly == monday) {
            return;
        }
        let week = self.store.since(now_ms - 7 * DAY_MS);
        let m = report::weekly(&week, &self.cfg.ai, crate::l10n::language(), crate::error::show_details(), &monday);
        if let Err(e) = self.store.keep_summary(&cbb_core::bug::day(now_ms), &format!("{}\n\n{}", m.subject, m.text)) {
            eprintln!("cbb-digest: cannot keep the summary: {e:#}");
        }
        self.queue(m);
        self.state.weekly = monday;
    }

    pub fn save(&self) {
        if let Err(e) = self.store.save(&self.state) {
            eprintln!("cbb-digest: cannot keep the state: {e:#}");
        }
    }
}

/// A source's answer: its records and its new cursor.
type Got = Result<(Vec<Record>, i64)>;

/// Asks the sources the collector has, outside its lock, from their
/// cursors: what each answered.
fn ask(cfg: &Config, cursors: &BTreeMap<String, i64>) -> Vec<(&'static str, Got)> {
    let now = crate::uptime::wall_ms();
    let mut out = Vec::new();
    if let Some(g) = &cfg.github {
        // An hour back: a run updated while the last round asked.
        let since = cursors["github"] - 3_600_000;
        out.push(("github", g.runs(since).map(|r| (r, now))));
    }
    if let Some((feed, secret)) = &cfg.feed {
        let since = cursors["crash"];
        out.push((
            "crash",
            sources::crashes(feed, secret, since).map(|r| {
                let last = r.iter().map(|x| x.at_ms).max().unwrap_or(since);
                (r, last)
            }),
        ));
    }
    if let Some((db, query, spam_above)) = &cfg.mail {
        let since = cursors["mail"];
        out.push((
            "mail",
            sources::mails(db, query, *spam_above, since).map(|r| {
                let last = r.iter().map(|x| x.at_ms).max().unwrap_or(since);
                (r, last)
            }),
        ));
    }
    out
}

/// Sends the mails that wait, outside the lock; those that do not go wait
/// for the next round.
fn flush(c: &Mutex<Collector>) {
    let (outbox, mails) = {
        let mut g = c.lock().unwrap();
        (g.cfg.outbox.clone(), std::mem::take(&mut g.state.outbox))
    };
    let mut left = Vec::new();
    for m in mails {
        if !left.is_empty() {
            left.push(m);
            continue;
        }
        if let Err(e) = outbox.send(&m) {
            eprintln!("cbb-digest: a mail did not go: {e:#}");
            left.push(m);
        }
    }
    let mut g = c.lock().unwrap();
    left.append(&mut g.state.outbox);
    g.state.outbox = left;
    g.save();
}

/// One round: asks the sources, keeps and mails what is new, sends the
/// weekly summary when its time has come.
pub fn round(c: &Mutex<Collector>, force_weekly: bool) {
    let now = crate::uptime::wall_ms();
    // The sources are asked outside the lock, with a copy of their
    // settings, so that a machine's run is taken meanwhile.
    let (cursors, cfg) = {
        let g = c.lock().unwrap();
        let cursors =
            ["github", "crash", "mail"].iter().map(|s| (s.to_string(), g.cursor(s, now))).collect::<BTreeMap<_, _>>();
        let cfg = Config {
            github: g.cfg.github.clone(),
            feed: g.cfg.feed.clone(),
            mail: g.cfg.mail.clone(),
            ..Config::default()
        };
        (cursors, cfg)
    };
    let answers = ask(&cfg, &cursors);
    {
        let mut g = c.lock().unwrap();
        for (source, got) in answers {
            if let Err(e) = g.take(source, got, now) {
                eprintln!("cbb-digest: cannot keep {source}'s records: {e:#}");
            }
        }
        g.weekly(now, force_weekly);
        g.store.prune(now);
        g.save();
    }
    flush(c);
}

/// Serves: the machines' runs on listen, and a round every ROUND.
pub fn serve(c: Collector, listen: SocketAddr, machines: PathBuf, weekly_now: bool) -> Result<()> {
    let c = Arc::new(Mutex::new(c));
    let ln = TcpListener::bind(listen).context(format!("cannot listen on {listen}"))?;
    eprintln!("cbb-digest: taking the machines' runs on {listen}");
    let intake = c.clone();
    std::thread::spawn(move || {
        for s in ln.incoming().flatten() {
            let list = machines::load(&machines);
            let answer = match machines::read(&s, &list, crate::uptime::wall_ms()) {
                Ok(r) => {
                    let mut g = intake.lock().unwrap();
                    let kept = {
                        let Collector { store, state, .. } = &mut *g;
                        store.add(state, vec![r])
                    };
                    match kept {
                        Ok(kept) => {
                            g.react(&kept, crate::uptime::wall_ms());
                            g.save();
                            drop(g);
                            crate::bugd::Answer { status: 200, body: "{\"kept\":true}".into() }
                        }
                        Err(e) => {
                            eprintln!("cbb-digest: cannot keep a machine's run: {e:#}");
                            crate::bugd::Answer {
                                status: 503,
                                body: "{\"error\":\"the run cannot be kept now\"}".into(),
                            }
                        }
                    }
                }
                Err(a) => a,
            };
            let _ = crate::bugd::write_answer(&s, &answer);
            if answer.status == 200 {
                flush(&intake);
            }
        }
    });
    let mut force = weekly_now;
    loop {
        round(&c, force);
        force = false;
        std::thread::sleep(ROUND);
    }
}

fn secret_file(path: &str) -> Result<String> {
    let t = std::fs::read_to_string(path).context(format!("cannot read {path}"))?;
    Ok(t.trim().to_string())
}

const USAGE: &str = "usage: cbb-digest [-dir FOLDER] [-listen 127.0.0.1:8793] [-machines FILE]
    [-github-repo OWNER/NAME -github-token FILE [-github-workflows A.yml,B.yml]]
    [-feed http://127.0.0.1:8792 -robot-secret FILE] [-mail-db CONNINFO [-mail-query FILE] [-mail-spam-above SCORE]]
    [-ai-url URL -ai-model MODEL -ai-key FILE] [-mail-url URL -mail-token FILE]
    [-weekly-hour 7] [-debug|-release] [-weekly-now]
  cbb-digest machine NAME [-machines FILE]
  cbb-digest send -url URL -job JOB (-ok|-failed) [-link URL] [-log FILE|-]   (token in CBB_DIGEST_TOKEN)";

/// cbb-digest's command line.
pub fn command(args: &[String], err: &mut impl Write) -> i32 {
    crate::error::from_env();
    if args.first().is_some_and(|a| crate::help::is_flag(a)) {
        println!("{USAGE}");
        return 0;
    }
    match run(args) {
        Ok(()) => 0,
        Err(e) if e.to_string().starts_with("usage") => {
            let _ = writeln!(err, "{e}");
            2
        }
        Err(e) => {
            let _ = writeln!(err, "cbb-digest: {e:#}");
            1
        }
    }
}

/// The flags: `-name value` pairs and the lone switches.
fn flags(args: &[String], switches: &[&str]) -> Result<(BTreeMap<String, String>, Vec<String>)> {
    let (mut values, mut on) = (BTreeMap::new(), Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let Some(name) = a.strip_prefix('-').map(|n| n.trim_start_matches('-')) else {
            return Err(Error::msg(USAGE));
        };
        if switches.contains(&name) {
            on.push(name.to_string());
        } else {
            let v = it.next().ok_or_else(|| Error::msg(USAGE))?;
            values.insert(name.to_string(), v.clone());
        }
    }
    Ok((values, on))
}

fn run(args: &[String]) -> Result<()> {
    match args.first().map(String::as_str) {
        Some("machine") => {
            let name = args.get(1).ok_or_else(|| Error::msg(USAGE))?;
            let (v, _) = flags(&args[2..], &[])?;
            let path = v.get("machines").cloned().unwrap_or_else(|| "/etc/cbb/digest/machines.json".into());
            println!("{}", machines::add(Path::new(&path), name)?);
            return Ok(());
        }
        Some("send") => {
            let (v, on) = flags(&args[1..], &["ok", "failed"])?;
            let (Some(url), Some(job)) = (v.get("url"), v.get("job")) else { return Err(Error::msg(USAGE)) };
            if on.len() != 1 {
                return Err(Error::msg(USAGE));
            }
            let token = std::env::var("CBB_DIGEST_TOKEN").map_err(|_| Error::msg("CBB_DIGEST_TOKEN holds no token"))?;
            let link = v.get("link").cloned().unwrap_or_default();
            return machines::send(url, token.trim(), job, on[0] == "ok", &link, v.get("log").map(String::as_str));
        }
        _ => {}
    }
    let (v, on) = flags(args, &["debug", "release", "weekly-now"])?;
    if on.iter().any(|s| s == "debug") {
        crate::error::set_show_details(true);
    }
    if on.iter().any(|s| s == "release") {
        crate::error::set_show_details(false);
    }
    let get = |k: &str| v.get(k).cloned();
    let mut cfg = Config {
        weekly_hour: get("weekly-hour")
            .map_or(Ok(7), |h| h.parse::<i64>().map_err(|_| Error::msg(USAGE)))?
            .clamp(0, 23),
        ..Config::default()
    };
    // An empty secret's file leaves its part off.
    let secret = |k: &str| -> Result<Option<String>> {
        match get(k) {
            Some(f) => Ok(Some(secret_file(&f)?).filter(|s| !s.is_empty())),
            None => Ok(None),
        }
    };
    if let Some(token) = secret("github-token")? {
        cfg.github = Some(GitHub {
            repo: get("github-repo").unwrap_or_else(|| "HunterEwok/cbb".into()),
            token,
            workflows: get("github-workflows")
                .map(|w| w.split(',').map(str::to_string).filter(|w| !w.is_empty()).collect())
                .unwrap_or_default(),
            api: "https://api.github.com".into(),
        });
    }
    if let Some(robot) = secret("robot-secret")? {
        use base64::Engine as _;
        let s = base64::engine::general_purpose::STANDARD
            .decode(robot)
            .map_err(|_| Error::msg("the robot's secret does not decode"))?;
        cfg.feed = Some((get("feed").unwrap_or_else(|| "http://127.0.0.1:8792".into()), s));
    }
    if let Some(db) = get("mail-db") {
        let query = match get("mail-query") {
            Some(f) => std::fs::read_to_string(&f).context(format!("cannot read {f}"))?,
            None => sources::MAIL_QUERY.into(),
        };
        let spam = get("mail-spam-above").map(|v| v.parse::<f64>().map_err(|_| Error::msg(USAGE))).transpose()?;
        cfg.mail = Some((db, query, spam));
    }
    if let Some(key) = secret("ai-key")? {
        cfg.ai = Ai { url: get("ai-url").unwrap_or_default(), model: get("ai-model").unwrap_or_default(), key };
    }
    if let Some(token) = secret("mail-token")? {
        cfg.outbox = Outbox { url: get("mail-url").unwrap_or_default(), token };
    }
    let listen: SocketAddr =
        get("listen").unwrap_or_else(|| "127.0.0.1:8793".into()).parse().map_err(|_| Error::msg(USAGE))?;
    if !listen.ip().is_loopback() {
        return Err(Error::msg(format!(
            "{listen} is not a loopback address: the machines' runs come through nginx on this host"
        )));
    }
    let dir = PathBuf::from(get("dir").unwrap_or_else(|| "/var/lib/cbb-digest".into()));
    let machines = PathBuf::from(get("machines").unwrap_or_else(|| "/etc/cbb/digest/machines.json".into()));
    let c = Collector::new(&dir, cfg)?;
    serve(c, listen, machines, on.iter().any(|s| s == "weekly-now"))
}

#[cfg(test)]
mod tests;
