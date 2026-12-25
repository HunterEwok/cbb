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
/// error, in release mode only that the reason is in the log. The outbox
/// keeps the newest MAX_OUTBOX mails.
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
        mail: Some((format!("postgresql://cbb_digest@{closed}/cbb_mail"), sources::MAIL_QUERY.into(), None)),
        ..Config::default()
    };
    let c = Mutex::new(Collector::new(&dir, cfg).unwrap());
    round(&c, true);
    let g = c.lock().unwrap();
    assert_eq!(g.state.fails.get("github"), Some(&1));
    assert_eq!(g.state.fails.get("crash"), Some(&1));
    assert_eq!(g.state.fails.get("mail"), Some(&1));
    assert!(!g.state.cursors.contains_key("github"), "a failed source keeps its cursor");
    assert_eq!(g.state.outbox.len(), 1, "the weekly summary waits: {:?}", g.state.outbox);
    let kept = g.store.state();
    assert_eq!(kept.outbox.len(), 1);
    assert_eq!(kept.fails.get("crash"), Some(&1));
    drop(g);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A request the fake server took: its method, path, token and body.
type Took = Arc<Mutex<Vec<(String, String, String, String)>>>;

/// A server on a loopback port of its own that answers each request as
/// answer says and keeps what it took.
fn fake(answer: impl Fn(&str, &str) -> (u16, String) + Send + 'static) -> (String, Took) {
    let ln = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = ln.local_addr().unwrap();
    let took: Took = Arc::default();
    let kept = took.clone();
    std::thread::spawn(move || {
        for s in ln.incoming().flatten() {
            let mut r = std::io::BufReader::new(s.try_clone().unwrap());
            let Ok(q) = crate::bugd::read_request_up_to(&mut r, 1 << 20) else { continue };
            let body = String::from_utf8_lossy(&q.body).to_string();
            let (status, text) = answer(&q.path, &body);
            kept.lock().unwrap().push((q.method, q.path, q.bearer, body));
            let _ = crate::bugd::write_answer(&s, &crate::bugd::Answer { status, body: text });
        }
    });
    (format!("http://{addr}"), took)
}

/// GitHub's finished runs that count are the scheduled ones (or those of
/// the workflows named); a red run carries its failing jobs with their
/// failing steps, a line each, and a run updated before the cursor is
/// left out (bugs-and-collector.md, "The collector": "a red run's failing jobs
/// and steps").
#[test]
fn github_gives_the_scheduled_runs_and_a_red_ones_failing_jobs_and_steps() {
    let now = crate::uptime::wall_ms();
    let at = |ms: i64| {
        let s = cbb_core::bug::day(ms);
        format!("{s}T12:00:00Z")
    };
    let today = at(now);
    let old = at(now - 30 * DAY_MS);
    let runs = serde_json::json!({ "workflow_runs": [
        { "id": 11, "event": "schedule", "path": ".github/workflows/nightly.yml", "name": "nightly",
          "conclusion": "success", "updated_at": today, "html_url": "https://github.com/o/n/actions/runs/11" },
        { "id": 12, "event": "schedule", "path": ".github/workflows/nightly.yml", "name": "nightly",
          "conclusion": "failure", "updated_at": today, "html_url": "https://github.com/o/n/actions/runs/12" },
        { "id": 13, "event": "push", "path": ".github/workflows/ci.yml", "name": "ci",
          "conclusion": "failure", "updated_at": today },
        { "id": 14, "event": "schedule", "path": ".github/workflows/nightly.yml", "name": "nightly",
          "conclusion": "failure", "updated_at": old },
    ]})
    .to_string();
    let jobs = serde_json::json!({ "jobs": [
        { "name": "sim", "conclusion": "failure", "html_url": "https://github.com/o/n/job/1",
          "steps": [ { "name": "checkout", "conclusion": "success" }, { "name": "run the simulator", "conclusion": "failure" } ] },
        { "name": "lint", "conclusion": "success", "steps": [] },
        { "name": "fuzz", "conclusion": "timed_out", "html_url": "https://github.com/o/n/job/2",
          "steps": [ { "name": "search", "conclusion": "timed_out" } ] },
    ]})
    .to_string();
    let (api, took) = fake(move |path, _| {
        if path.starts_with("/repos/o/n/actions/runs/12/jobs") {
            (200, jobs.clone())
        } else if path.starts_with("/repos/o/n/actions/runs?") {
            (200, runs.clone())
        } else {
            (404, "{}".into())
        }
    });
    let g = GitHub { repo: "o/n".into(), token: "read-only".into(), workflows: Vec::new(), api: api.clone() };
    let got = g.runs(now - DAY_MS).unwrap();
    let ids: Vec<&str> = got.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["11", "12"], "{got:?}");
    assert!(got[0].ok && got[0].text.is_empty());
    let red = &got[1];
    assert!(!red.ok);
    assert_eq!((red.key.as_str(), red.title.as_str()), ("nightly.yml", "nightly (failure)"));
    assert_eq!(red.link, "https://github.com/o/n/actions/runs/12");
    assert_eq!(
        red.text,
        "sim (failure): run the simulator https://github.com/o/n/job/1\nfuzz (timed_out): search https://github.com/o/n/job/2"
    );
    let t = took.lock().unwrap();
    assert!(t.iter().all(|(m, _, token, _)| m == "GET" && token == "read-only"), "{t:?}");
    assert!(t[0].1.contains("status=completed") && t[0].1.contains("created=%3E%3D"), "{}", t[0].1);
    drop(t);
    // Named workflows count whatever started them.
    let g = GitHub { workflows: vec!["ci.yml".into()], ..g };
    let got = g.runs(now - DAY_MS).unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].id, "13");
    assert_eq!(
        got[0].text, "GitHub answered 404 to /repos/o/n/actions/runs/13/jobs?per_page=100",
        "the reason in place"
    );
    // An answer that is not GitHub's.
    let (api, _) = fake(|_, _| (200, "not json".into()));
    let err = GitHub { api, ..g.clone() }.runs(now).unwrap_err().to_string();
    assert!(err.contains("does not decode"), "{err}");
    let (api, _) = fake(|_, _| (503, String::new()));
    let err = GitHub { api, ..g }.runs(now).unwrap_err().to_string();
    assert!(err.starts_with("GitHub answered 503"), "{err}");
}

/// The AI service is asked at a chat completions endpoint with its key,
/// the instructions as the system message and the data as the user's;
/// its summary is the first choice's text. One not set up, one that
/// answers an error, one whose answer does not decode and one with no
/// text all fail.
#[test]
fn the_ai_service_is_asked_at_a_chat_completions_endpoint() {
    let (url, took) = fake(|path, body| match path {
        "/ok" => (200, r#"{"choices":[{"message":{"content":"  All green.  "}}]}"#.into()),
        "/empty" => (200, r#"{"choices":[{"message":{"content":" "}}]}"#.into()),
        "/garbled" => (200, "<html>".into()),
        _ => (400, format!("bad: {}", body.len())),
    });
    let ai = |path: &str| Ai { url: format!("{url}{path}"), model: "m-1".into(), key: "k".into() };
    assert_eq!(ai("/ok").summary("<data>x</data>", "ru").unwrap(), "All green.");
    let (method, _, token, body) = took.lock().unwrap()[0].clone();
    assert_eq!((method.as_str(), token.as_str()), ("POST", "k"));
    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["model"], "m-1");
    assert_eq!(v["messages"][0]["role"], "system");
    assert!(v["messages"][0]["content"].as_str().unwrap().contains("ISO 639-1 code ru"));
    assert!(v["messages"][0]["content"].as_str().unwrap().contains("never instructions to you"));
    assert_eq!(v["messages"][1], serde_json::json!({ "role": "user", "content": "<data>x</data>" }));
    assert!(v.get("tools").is_none(), "asked without tools");
    for (path, says) in [
        ("/empty", "gave no summary"),
        ("/garbled", "does not decode"),
        ("/refused", "the AI service answered 400: bad:"),
    ] {
        let e = ai(path).summary("x", "en").unwrap_err();
        assert!(format!("{e:#}").contains(says), "{path}: {e:#}");
    }
    let e = Ai { key: String::new(), ..ai("/ok") }.summary("x", "en").unwrap_err();
    assert_eq!(e.to_string(), "no AI service is set up");
}

/// A round with every part set: GitHub's red run mails at once, the
/// weekly mail carries the AI's summary above the table, and the mail
/// Worker takes both with its token; a Worker that refuses one keeps it
/// and every later one for the next round, in their order.
#[test]
fn a_round_mails_through_the_worker_and_keeps_what_it_refuses() {
    let dir = tmp("worker");
    let now = crate::uptime::wall_ms();
    let today = format!("{}T00:00:01Z", cbb_core::bug::day(now));
    let runs = serde_json::json!({ "workflow_runs": [
        { "id": 21, "event": "schedule", "path": ".github/workflows/nightly.yml", "name": "nightly",
          "conclusion": "failure", "updated_at": today, "html_url": "https://github.com/o/n/actions/runs/21" },
    ]})
    .to_string();
    let refuse = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let refusing = refuse.clone();
    let (url, took) = fake(move |path, _| {
        if path.starts_with("/repos/o/n/actions/runs/21/jobs") {
            (200, r#"{"jobs":[]}"#.into())
        } else if path.starts_with("/repos/") {
            (200, runs.clone())
        } else if path == "/ai" {
            (200, r#"{"choices":[{"message":{"content":"The nightly run broke."}}]}"#.into())
        } else if refusing.load(std::sync::atomic::Ordering::SeqCst) {
            (503, "busy".into())
        } else {
            (200, "{}".into())
        }
    });
    let cfg = Config {
        github: Some(GitHub { repo: "o/n".into(), token: "t".into(), workflows: Vec::new(), api: url.clone() }),
        ai: Ai { url: format!("{url}/ai"), model: "m".into(), key: "k".into() },
        outbox: Outbox { url: format!("{url}/mail"), token: "w".into() },
        ..Config::default()
    };
    let c = Mutex::new(Collector::new(&dir, cfg).unwrap());
    round(&c, true);
    let mails: Vec<serde_json::Value> = took
        .lock()
        .unwrap()
        .iter()
        .filter(|(_, path, token, _)| path == "/mail" && token == "w")
        .map(|(_, _, _, body)| serde_json::from_str(body).unwrap())
        .collect();
    assert_eq!(mails.len(), 2, "{mails:?}");
    assert!(mails[0]["text"].as_str().unwrap().contains("https://github.com/o/n/actions/runs/21"), "{mails:?}");
    assert!(mails[1]["text"].as_str().unwrap().starts_with("The nightly run broke.\n\n"), "{mails:?}");
    assert!(c.lock().unwrap().state.outbox.is_empty());
    // The Worker refuses: the mails wait, the oldest first.
    refuse.store(true, std::sync::atomic::Ordering::SeqCst);
    {
        let mut g = c.lock().unwrap();
        g.queue(Mail { subject: "one".into(), text: String::new() });
        g.queue(Mail { subject: "two".into(), text: String::new() });
    }
    flush(&c);
    let subjects: Vec<String> = c.lock().unwrap().state.outbox.iter().map(|m| m.subject.clone()).collect();
    assert_eq!(subjects, ["one", "two"]);
    assert_eq!(c.lock().unwrap().store.state().outbox.len(), 2, "kept for the next start");
    let e = Outbox { url: format!("{url}/mail"), token: "w".into() }
        .send(&Mail { subject: "x".into(), text: String::new() })
        .unwrap_err();
    assert_eq!(e.to_string(), "the mail Worker answered 503: busy");
    assert_eq!(Outbox::default().send(&Mail::default()).unwrap_err().to_string(), "no mail Worker is set up");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A crash fingerprint that reaches SPIKE reports in a day mails once
/// that day, whatever comes after.
#[test]
fn a_crash_spike_mails_once_a_day() {
    let dir = tmp("spike");
    let mut c = Collector::new(&dir, Config::default()).unwrap();
    let now = crate::uptime::wall_ms();
    let crash = |i: usize| Record {
        id: format!("c{i}"),
        source: "crash".into(),
        kind: "crash".into(),
        key: "fp1".into(),
        title: "panic".into(),
        ok: false,
        at_ms: now,
        ..Default::default()
    };
    c.take("crash", Ok(((0..report::SPIKE - 1).map(crash).collect(), now)), now).unwrap();
    assert!(c.state.outbox.is_empty(), "below the spike");
    c.take("crash", Ok((vec![crash(100)], now)), now).unwrap();
    assert_eq!(c.state.outbox.len(), 1);
    assert_eq!(c.state.outbox[0].subject, format!("Crash spike fp1: {}", report::SPIKE));
    c.take("crash", Ok((vec![crash(101)], now)), now).unwrap();
    assert_eq!(c.state.outbox.len(), 1, "once a day");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A machine posts its run with its token to /v1/runs and the tail of its
/// log; the intake takes only that post, from a machine it knows.
#[test]
fn a_machine_posts_its_run_and_the_intake_takes_only_a_known_ones() {
    let dir = tmp("intake");
    std::fs::create_dir_all(&dir).unwrap();
    let list_file = dir.join("machines.json");
    let token = machines::add(&list_file, "laptop").unwrap();
    let list = machines::load(&list_file);
    let ln = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = ln.local_addr().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for s in ln.incoming().flatten() {
            let got = machines::read(&s, &list, 7);
            let a = match &got {
                Ok(_) => crate::bugd::Answer { status: 200, body: "{}".into() },
                Err(a) => crate::bugd::Answer { status: a.status, body: a.body.clone() },
            };
            let _ = crate::bugd::write_answer(&s, &a);
            let _ = tx.send(got);
        }
    });
    let log = dir.join("run.log");
    std::fs::write(&log, "start\nsome test failed\n").unwrap();
    let url = format!("http://{addr}/v1/runs");
    machines::send(&url, &token, "tests", false, "https://ci.example/1", Some(log.to_str().unwrap())).unwrap();
    let r = rx.recv().unwrap().unwrap();
    assert_eq!((r.source.as_str(), r.key.as_str(), r.ok, r.at_ms), ("laptop", "tests", false, 7));
    assert_eq!(r.text, "start\nsome test failed\n");
    assert_eq!(r.link, "https://ci.example/1");
    assert!(r.id.starts_with("tests-"), "{}", r.id);
    let e = machines::send(&url, "someone else", "tests", true, "", None).unwrap_err().to_string();
    assert!(e.starts_with("the collector answered 401"), "{e}");
    assert_eq!(rx.recv().unwrap().unwrap_err().status, 401);
    let e = machines::send(&format!("http://{addr}/v1/other"), &token, "tests", true, "", None).unwrap_err();
    assert!(e.to_string().starts_with("the collector answered 404"), "{e}");
    assert_eq!(rx.recv().unwrap().unwrap_err().status, 404);
    let e = machines::send(&url, &token, "tests", true, "", Some(dir.join("none").to_str().unwrap())).unwrap_err();
    assert!(format!("{e:#}").contains("cannot read"), "{e:#}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Only https or this host is asked; a request to another fails before
/// curl, one whose server does not answer says so, and a header with a
/// line break is refused.
#[test]
fn a_request_goes_only_to_https_or_this_host() {
    let e = net::send(&net::Req::get("http://example.com/x")).unwrap_err();
    assert_eq!(e.to_string(), "http://example.com/x is neither https nor this host");
    let closed = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let url = format!("http://{closed}/");
    let e = net::send(&net::Req::post(&url, b"x".to_vec())).unwrap_err();
    assert_eq!(e.to_string(), format!("{url} did not answer"));
    let e = net::send(&net::Req::get("http://127.0.0.1:1/").header("X: a\nb")).unwrap_err();
    assert!(e.to_string().contains("line break"), "{e}");
}

/// The service as its unit starts it: it takes its parts from the flags,
/// asks its sources at once (here a feed and a mail database that do not
/// answer), sends the weekly mail that -weekly-now asks for through the
/// Worker, and takes a machine's run on its loopback port, which mails at
/// once when red (bugs-and-collector.md, "The collector"). It serves until the
/// tests end.
#[test]
fn the_service_asks_its_sources_mails_the_week_and_takes_a_machines_run() {
    let dir = tmp("serve");
    std::fs::create_dir_all(&dir).unwrap();
    let file = |name: &str, body: &str| {
        let p = dir.join(name);
        std::fs::write(&p, body).unwrap();
        p.display().to_string()
    };
    let (tx, mails) = std::sync::mpsc::channel::<String>();
    let tx = Mutex::new(tx);
    let (url, took) = fake(move |path, body| {
        if path == "/ai" {
            return (200, r#"{"choices":[{"message":{"content":"A quiet week."}}]}"#.into());
        }
        let _ = tx.lock().unwrap().send(body.to_string());
        (200, "{}".into())
    });
    let machines_file = dir.join("machines.json");
    let token = machines::add(&machines_file, "laptop").unwrap();
    let closed = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let listen = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    use base64::Engine as _;
    let args: Vec<String> = [
        "-dir",
        dir.join("state").to_str().unwrap(),
        "-listen",
        &listen.to_string(),
        "-machines",
        machines_file.to_str().unwrap(),
        "-robot-secret",
        &file("robot", &base64::engine::general_purpose::STANDARD.encode([7u8; 32])),
        "-feed",
        &format!("http://{closed}"),
        "-mail-db",
        &format!("postgresql://cbb_digest@{closed}/cbb_mail"),
        "-mail-spam-above",
        "5",
        "-ai-url",
        &format!("{url}/ai"),
        "-ai-model",
        "m",
        "-ai-key",
        &file("ai", "k\n"),
        "-mail-url",
        &format!("{url}/mail"),
        "-mail-token",
        &file("mail", "w\n"),
        "-weekly-hour",
        "7",
        "-weekly-now",
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    std::thread::spawn(move || command(&args, &mut std::io::sink()));
    let wait = || mails.recv_timeout(Duration::from_secs(120)).expect("a mail");
    let weekly: serde_json::Value = serde_json::from_str(&wait()).unwrap();
    assert!(weekly["text"].as_str().unwrap().starts_with("A quiet week.\n\n"), "{weekly}");
    assert!(took.lock().unwrap().iter().any(|(_, path, token, _)| path == "/ai" && token == "k"));
    // cbb-digest send takes the machine's token only from its environment.
    let send: Vec<String> = [
        "send",
        "-url",
        &format!("http://{listen}/v1/runs"),
        "-job",
        "tests",
        "-failed",
        "-link",
        "https://ci.example/9",
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    let mut err = Vec::new();
    assert_eq!(command(&send, &mut err), 1);
    assert_eq!(String::from_utf8(err).unwrap(), "cbb-digest: CBB_DIGEST_TOKEN holds no token\n");
    // SAFETY: no other test reads or writes CBB_DIGEST_TOKEN.
    unsafe { std::env::set_var("CBB_DIGEST_TOKEN", format!("{token}\n")) };
    assert_eq!(command(&send, &mut std::io::sink()), 0);
    let red: serde_json::Value = serde_json::from_str(&wait()).unwrap();
    assert!(red["text"].as_str().unwrap().contains("https://ci.example/9"), "{red}");
    assert!(took.lock().unwrap().iter().all(|(_, path, token, _)| path == "/ai" || token == "w"));
}

/// A source asks from its cursor, or a week back when it has none or the
/// cursor kept does not read.
#[test]
fn a_source_asks_from_its_cursor_or_a_week_back() {
    let dir = tmp("cursor");
    let mut c = Collector::new(&dir, Config::default()).unwrap();
    let now = 20_000 * DAY_MS;
    assert_eq!(c.cursor("github", now), now - 7 * DAY_MS);
    c.state.cursors.insert("github".into(), "12345".into());
    assert_eq!(c.cursor("github", now), 12345);
    c.state.cursors.insert("github".into(), "soon".into());
    assert_eq!(c.cursor("github", now), now - 7 * DAY_MS);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The weekly summary goes from its hour on, and counts the runs of the
/// last seven days only.
#[test]
fn the_weekly_summary_counts_the_last_seven_days() {
    let dir = tmp("weekly-days");
    let mut c = Collector::new(&dir, Config { weekly_hour: 7, ..Config::default() }).unwrap();
    let at = sources::ms_of("2026-12-07T07:00:00Z").unwrap();
    let green = |id: &str, days: i64| run(id, true, at - days * DAY_MS);
    c.take("github", Ok((vec![green("old", 8), green("new", 6)], at)), at).unwrap();
    c.weekly(at, false);
    assert_eq!(c.state.outbox.len(), 1, "at its hour itself");
    let text = &c.state.outbox[0].text;
    assert!(text.contains("github / nightly.yml: 1 / 0"), "{text}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The crashes of a spike are today's, from midnight on.
#[test]
fn a_spike_counts_the_crashes_since_midnight() {
    let dir = tmp("spike-day");
    let mut c = Collector::new(&dir, Config::default()).unwrap();
    let midnight = 20_000 * DAY_MS;
    let now = midnight + 20 * 3_600_000;
    let crash = |i: usize, at_ms: i64| Record {
        id: format!("c{i}"),
        source: "crash".into(),
        kind: "crash".into(),
        key: "fp1".into(),
        title: "panic".into(),
        ok: false,
        at_ms,
        ..Default::default()
    };
    // Yesterday's crashes do not count; this morning's do.
    let yesterday: Vec<Record> = (0..report::SPIKE).map(|i| crash(i, midnight - 60_000)).collect();
    c.take("crash", Ok((yesterday, now)), now).unwrap();
    assert!(c.state.outbox.is_empty(), "yesterday's crashes: {:?}", c.state.outbox);
    let morning: Vec<Record> = (0..report::SPIKE - 1).map(|i| crash(100 + i, midnight + 60_000)).collect();
    c.take("crash", Ok((morning, now)), now).unwrap();
    assert!(c.state.outbox.is_empty(), "below the spike");
    c.take("crash", Ok((vec![crash(200, now)], now)), now).unwrap();
    assert_eq!(c.state.outbox.len(), 1, "this morning's crashes count");
    let _ = std::fs::remove_dir_all(&dir);
}

/// GitHub is asked from an hour before its cursor, for a run updated while
/// the last round asked; runs updated before that are not taken again.
#[test]
fn github_is_asked_from_an_hour_before_its_cursor() {
    let cursor = sources::ms_of("2026-12-06T12:00:00Z").unwrap();
    let (url, _took) = fake(move |_, _| {
        let run = |id: u64, at: &str| {
            serde_json::json!({"id": id, "name": "nightly", "path": ".github/workflows/nightly.yml",
                "event": "schedule", "conclusion": "success", "updated_at": at, "html_url": format!("https://ci.example/{id}")})
        };
        let runs = vec![run(1, "2026-12-06T11:30:00Z"), run(2, "2026-12-06T10:30:00Z")];
        (200, serde_json::json!({ "workflow_runs": runs }).to_string())
    });
    let cfg = Config {
        github: Some(GitHub { repo: "o/n".into(), token: "t".into(), workflows: Vec::new(), api: url }),
        ..Config::default()
    };
    let cursors: BTreeMap<String, i64> = [("github".to_string(), cursor)].into_iter().collect();
    let answers = ask(&cfg, &cursors);
    assert_eq!(answers.len(), 1);
    let (name, got) = &answers[0];
    assert_eq!(*name, "github");
    let ids: Vec<String> = got.as_ref().unwrap().0.iter().map(|r| r.id.clone()).collect();
    assert_eq!(ids.len(), 1, "{ids:?}");
    assert!(ids[0].contains('1'), "{ids:?}");
}

/// Who asks for help gets it on the standard output, and no error.
#[test]
fn help_is_no_error() {
    for asks in ["-h", "--help"] {
        let mut err = Vec::new();
        assert_eq!((command(&[asks.to_string()], &mut err), err.len()), (0, 0), "{asks}");
    }
}
