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
