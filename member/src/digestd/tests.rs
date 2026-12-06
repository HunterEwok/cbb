// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::*;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cbb-digest-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn run(id: &str, ok: bool, at_ms: i64) -> Record {
    Record {
        id: id.into(),
        source: "github".into(),
        kind: "run".into(),
        key: "nightly.yml".into(),
        ok,
        at_ms,
        ..Default::default()
    }
}

#[test]
fn the_week_starts_on_monday() {
    // 2026-12-06 is a Sunday, 2026-12-07 a Monday.
    let sunday = sources::ms_of("2026-12-06T12:00:00Z").unwrap();
    let monday = sources::ms_of("2026-12-07T00:00:00Z").unwrap();
    assert_eq!(week_of(sunday, 7).0, "2026-11-30");
    assert_eq!(week_of(monday, 7), ("2026-12-07".to_string(), monday + 7 * 3_600_000));
}

#[test]
fn a_red_run_mails_at_once_and_a_green_one_does_not() {
    let dir = tmp("react");
    let mut c = Collector::new(&dir, Config::default()).unwrap();
    let now = 20_000 * DAY_MS;
    c.take("github", Ok((vec![run("1", true, now)], now)), now).unwrap();
    assert!(c.state.outbox.is_empty());
    c.take("github", Ok((vec![run("2", false, now), run("1", false, now)], now)), now).unwrap();
    // Only the new red run, once.
    assert_eq!(c.state.outbox.len(), 1);
    assert_eq!(c.state.cursors["github"], now.to_string());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_failing_source_mails_once_after_its_rounds() {
    let dir = tmp("fails");
    let mut c = Collector::new(&dir, Config::default()).unwrap();
    for _ in 0..FAILS * 2 {
        c.take("mail", Err(Error::msg("psql: no such role")), 1).unwrap();
    }
    assert_eq!(c.state.outbox.len(), 1);
    assert_eq!(c.state.outbox[0].subject, "A source fails: mail");
    c.take("mail", Ok((Vec::new(), 1)), 1).unwrap();
    assert!(!c.state.fails.contains_key("mail"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_weekly_summary_goes_once_a_week_after_its_hour() {
    let dir = tmp("weekly");
    let mut c = Collector::new(&dir, Config { weekly_hour: 7, ..Config::default() }).unwrap();
    let monday = sources::ms_of("2026-12-07T06:00:00Z").unwrap();
    c.weekly(monday, false);
    assert!(c.state.outbox.is_empty(), "not before its hour");
    c.weekly(monday + 2 * 3_600_000, false);
    assert_eq!(c.state.outbox.len(), 1);
    assert!(c.state.outbox[0].subject.ends_with("2026-12-07"));
    c.weekly(monday + 30 * 3_600_000, false);
    assert_eq!(c.state.outbox.len(), 1, "once a week");
    c.weekly(monday + 30 * 3_600_000, true);
    assert_eq!(c.state.outbox.len(), 2, "unless forced");
    assert!(std::fs::read_dir(dir.join("summaries")).unwrap().count() >= 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_sealed_report_comes_from_cbb_bugs_feed_and_opens() {
    let dir = tmp("feed");
    let rx = Arc::new(crate::bugd::Receiver::new(&dir.join("bug")).unwrap());
    let secret = cbb_core::seal::generate_secret().unwrap();
    let public = cbb_core::seal::public_key(&secret).unwrap();
    let input: cbb_core::bug::Input = serde_json::from_value(serde_json::json!({
        "kind": "panic", "code": 5, "name": "panic", "details": "panic: <...> at a.rs:1:2",
        "app": "cbb", "version": "0.7.0", "os": "linux", "now_ms": crate::uptime::wall_ms(),
    }))
    .unwrap();
    let built = cbb_core::bug::build_for(&input, &public).unwrap();
    let now = crate::uptime::wall_ms();
    assert_eq!(rx.take(built.post.as_bytes(), now).status, 200);
    // The feed on a loopback port of its own.
    let ln = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = ln.local_addr().unwrap();
    let rx2 = rx.clone();
    std::thread::spawn(move || {
        for s in ln.incoming().flatten() {
            let mut r = std::io::BufReader::new(s.try_clone().unwrap());
            let q = crate::bugd::read_request_up_to(&mut r, 0).unwrap();
            let since = q.path.strip_prefix("/reports?since=").unwrap().parse().unwrap();
            let _ = crate::bugd::write_answer(&s, &rx2.feed(since));
        }
    });
    let got = sources::crashes(&format!("http://{addr}"), &secret, now - 1000).unwrap();
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].key, built.fingerprint);
    assert!(got[0].text.contains("\"version\": \"0.7.0\""), "{}", got[0].text);
    assert!(sources::crashes(&format!("http://{addr}"), &secret, now + 1000).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

/// cbb-digest's command line as its usage says: a flag without its value,
/// a word that is no flag, a weekly hour or spam score that is no number,
/// and send without exactly one of -ok and -failed are usage (2); a
/// secret's file that cannot be read, a robot secret that is no base64,
/// a mail query that cannot be read and a listen address that is not
/// loopback are errors (1). machine NAME prints the machine's token.
#[test]
fn the_command_line_refuses_what_its_usage_does_not_say() {
    let dir = tmp("cmd");
    std::fs::create_dir_all(&dir).unwrap();
    let file = |name: &str, body: &str| {
        let p = dir.join(name);
        std::fs::write(&p, body).unwrap();
        p.display().to_string()
    };
    let robot = file("robot", "!!! not base64");
    let empty = file("empty", "");
    let missing = dir.join("missing").display().to_string();
    let code = |args: &[&str]| {
        let mut err = Vec::new();
        let args: Vec<String> = args.iter().map(ToString::to_string).collect();
        let c = command(&args, &mut err);
        (c, String::from_utf8(err).unwrap())
    };
    for args in [
        &["-dir"][..],
        &["loose"],
        &["-weekly-hour", "seven"],
        &["-mail-db", "db", "-mail-spam-above", "high"],
        &["machine"],
        &["send", "-url", "https://digest.example/v1/runs", "-job", "tests"],
        &["send", "-url", "https://digest.example/v1/runs", "-job", "tests", "-ok", "-failed"],
        &["send", "-job", "tests", "-ok"],
    ] {
        let (c, err) = code(args);
        assert_eq!(c, 2, "{args:?}: {err}");
        assert!(err.starts_with("usage: cbb-digest"), "{args:?}: {err}");
    }
    for (args, says) in [
        (vec!["-github-token", missing.as_str()], "cannot read"),
        (vec!["-robot-secret", robot.as_str()], "does not decode"),
        (vec!["-mail-db", "db", "-mail-query", missing.as_str()], "cannot read"),
        // The empty secrets leave their parts off; the address stops it.
        (
            vec![
                "-ai-key",
                empty.as_str(),
                "-mail-token",
                empty.as_str(),
                "-weekly-hour",
                "99",
                "-listen",
                "0.0.0.0:8793",
            ],
            "is not a loopback address",
        ),
        (vec!["-listen", "not an address"], "usage"),
        (vec!["machine", "not a name!", "-machines", missing.as_str()], "is not a machine's name"),
    ] {
        let (c, err) = code(&args);
        assert!(c == 1 || (says == "usage" && c == 2), "{args:?}: {c} {err}");
        assert!(err.contains(says), "{args:?}: {err}");
    }
    let machines = dir.join("machines.json");
    let (c, err) = code(&["machine", "desk", "-machines", machines.to_str().unwrap()]);
    assert_eq!(c, 0, "{err}");
    assert!(machines::load(&machines).contains_key("desk"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A failing source mails once after FAILS rounds: in debug mode with its
/// error, in release mode only that the reason is in the log
/// (docs/maintainers/maintaining.md, "The collector"). The outbox keeps
/// the newest MAX_OUTBOX mails.
#[test]
fn a_source_failure_says_its_reason_as_the_mode_lets_and_the_outbox_is_bounded() {
    let dir = tmp("why");
    let mut c = Collector::new(&dir, Config::default()).unwrap();
    for _ in 0..FAILS {
        c.take("crash", Err(Error::msg("the feed answered 502")), 1).unwrap();
    }
    let text = &c.state.outbox[0].text;
    if crate::error::show_details() {
        assert!(text.contains("the feed answered 502"), "{text}");
    } else {
        assert!(!text.contains("502"), "{text}");
    }
    for i in 0..MAX_OUTBOX + 5 {
        c.queue(Mail { subject: format!("m{i}"), text: String::new() });
    }
    assert_eq!(c.state.outbox.len(), MAX_OUTBOX);
    assert_eq!(c.state.outbox.last().unwrap().subject, format!("m{}", MAX_OUTBOX + 4));
    assert_eq!(c.state.outbox[0].subject, "m5", "the oldest go first");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A round asks every source it has from its cursor: one that does not
/// answer counts a failure and keeps its cursor; the weekly summary forced
/// waits in the outbox while no mail Worker takes it, and the state is
/// kept for the next start.
#[test]
fn a_round_counts_the_sources_that_do_not_answer_and_keeps_what_did_not_go() {
    let dir = tmp("round");
    // A port nothing listens on.
    let closed = {
        let ln = TcpListener::bind("127.0.0.1:0").unwrap();
        ln.local_addr().unwrap()
    };
    let cfg = Config {
        github: Some(GitHub {
            repo: "o/n".into(),
            token: "t".into(),
            workflows: Vec::new(),
            api: format!("http://{closed}"),
        }),
        feed: Some((format!("http://{closed}"), vec![1; 32])),
        ..Config::default()
    };
    let c = Mutex::new(Collector::new(&dir, cfg).unwrap());
    round(&c, true);
    let g = c.lock().unwrap();
    assert_eq!(g.state.fails.get("github"), Some(&1));
    assert_eq!(g.state.fails.get("crash"), Some(&1));
    assert!(!g.state.cursors.contains_key("github"), "a failed source keeps its cursor");
    assert_eq!(g.state.outbox.len(), 1, "the weekly summary waits: {:?}", g.state.outbox);
    let kept = g.store.state();
    assert_eq!(kept.outbox.len(), 1);
    assert_eq!(kept.fails.get("crash"), Some(&1));
    drop(g);
    let _ = std::fs::remove_dir_all(&dir);
}
