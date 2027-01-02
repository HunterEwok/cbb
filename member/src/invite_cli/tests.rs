// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb invite and cbb pair -invite against a service that says one state after
//! another.

use std::collections::VecDeque;
use std::os::unix::fs::PermissionsExt as _;
use std::sync::{Arc, Mutex};

use super::*;
use crate::awaynet::{Grant, Limit, NEED_ROOT};
use crate::cli::is_usage;
use crate::control::{self, Process, Status};
use crate::pair_cli::pair;
use crate::tests::fake_service;

const PATH: &str = "0123456789abcdefghjkmnpqrs";

/// An invitation over a server of the person's own, good for years.
pub(crate) fn text() -> String {
    let link = format!("cbb://server?addr=203.0.113.7:443&path={PATH}");
    let bytes = [&[1][..], &[7; 32 * 5], &[64], &[0xff; 4], &[0; 4], link.as_bytes()].concat();
    let line = cbb_core::bytes::b64::encode(&bytes).replace('+', "-").replace('/', "_");
    format!("cbb://join#{}", line.trim_end_matches('='))
}

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(ToString::to_string).collect()
}

fn state(version: u64, state: &str) -> Process {
    Process { version, state: state.into(), ..Default::default() }
}

/// What the service got: the header, and what came with it.
type Asked = Arc<Mutex<Vec<(Header, String)>>>;

/// A service of a device in no group, or in `group`, that goes to the next one of
/// `says` at each request about its process, and refuses what comes after them.
fn service(name: &str, group: &'static str, says: Vec<Process>) -> (Global, Asked) {
    let asked = Asked::default();
    let (seen, says, now) = (asked.clone(), Mutex::new(VecDeque::from(says)), Mutex::new(None::<Process>));
    let g = fake_service(name, move |m| {
        if m.header.op == "status" {
            // The group comes with the end of the joining.
            let is_in = !group.is_empty() || now.lock().unwrap().as_ref().is_some_and(|p| p.state == "done");
            let away = Away { on: is_in, servers: vec!["203.0.113.7".into()], ..Default::default() };
            let group = if is_in { "home" } else { "" };
            let s = Status { group: group.into(), away: is_in.then_some(away), ..Default::default() };
            return vec![control::reply(Header { status: Some(s), ..Default::default() }, Vec::new())];
        }
        seen.lock().unwrap().push((m.header.clone(), String::from_utf8(m.payload.clone()).unwrap()));
        if m.header.name == "close" {
            return vec![control::reply(Header::default(), Vec::new())];
        }
        // A question stands until the person answers it.
        let mut now = now.lock().unwrap();
        if !matches!(m.header.name.as_str(), "next" | "watch") || now.as_ref().is_none_or(|p| p.state != "confirm") {
            *now = says.lock().unwrap().pop_front();
        }
        vec![now.clone().map_or_else(
            || control::failure(&Error::msg("it failed")),
            |p| control::reply(Header { code: "c0de".into(), ..Default::default() }, serde_json::to_vec(&p).unwrap()),
        )]
    });
    (g, asked)
}

fn take(asked: &Asked) -> Vec<(Header, String)> {
    std::mem::take(&mut *asked.lock().unwrap())
}

fn names(asked: &Asked) -> Vec<String> {
    take(asked).into_iter().map(|(h, _)| if h.name.is_empty() { h.op } else { h.name }).collect()
}

#[test]
fn a_wrong_use_asks_the_service_nothing() {
    let (g, asked) = service("invite-usage", "home", Vec::new());
    for bad in [
        &["-for", "25h"][..],
        &["-for", "0s"],
        &["-for", "1ms"],
        &["-for"],
        &["-app"],
        &["-o"],
        &["-app", "a", "-o", "b"],
        &["-answers", "a"],
        &["x"],
    ] {
        assert!(invite(&g, &args(bad)).is_err_and(|e| is_usage(&e)), "{bad:?}");
    }
    for bad in [&["-invite"][..], &["-app"], &["-yes"], &["-code", "-app", "x"], &["-code", "-invite", "-"], &["x"]] {
        assert!(pair(&g, &args(bad)).is_err_and(|e| is_usage(&e)), "{bad:?}");
    }
    let e = pair(&g, &args(&["-invite", "-"])).unwrap_err();
    assert!(e.message().contains("in a group already"), "{}", e.message());
    let there = g.state.join("there");
    std::fs::write(&there, "mine").unwrap();
    let e = invite(&g, &args(&["-o", there.to_str().unwrap()])).unwrap_err();
    assert!(e.message().contains("is there already"), "{}", e.message());
    assert_eq!(std::fs::read(&there).unwrap(), b"mine");
    assert!(take(&asked).is_empty());
    std::fs::remove_dir_all(&g.state).unwrap();
}

/// The person hears where the invitation is and what is in it, but not its text,
/// and compares the fingerprint before the yes.
#[test]
fn the_main_device_shows_the_fingerprint_and_asks() {
    let asks = Process {
        name: "Laptop".into(),
        fingerprint: "31415 92653 58979 32384 62643 38327".into(),
        kind: "computer".into(),
        store: "hardware".into(),
        ..state(2, "confirm")
    };
    let shows = Process { invite: text(), expires_ms: 1_700_000_000_000, ..state(1, "show") };
    let ends = |answer: &'static str, last: Vec<Process>| {
        let (g, asked) = service("invite-asks", "home", [vec![asks.clone()], last].concat());
        let (tx, rx) = std::sync::mpsc::channel();
        let (mut shown, out) = std::io::pipe().unwrap();
        let begun = ("c0de".to_owned(), shows.clone());
        let (ends, seen) = std::thread::scope(|s| {
            let g = &g;
            let by = By::Invitation { file: "for Anna".into() };
            let runs = s.spawn(move || Pairing::new(g, rx, out, by).goes_on(begun));
            let (mut seen, mut byte) = (Vec::new(), [0; 1]);
            while !seen.ends_with(b"[y/N] ") {
                shown.read_exact(&mut byte).unwrap();
                seen.push(byte[0]);
            }
            // Enter alone is no answer here: a no would use the invitation up.
            for line in ["", answer] {
                tx.send(Zeroizing::new(line.to_owned())).unwrap();
            }
            let ends = runs.join().unwrap();
            shown.read_to_end(&mut seen).unwrap();
            (ends, String::from_utf8(seen).unwrap())
        });
        std::fs::remove_dir_all(&g.state).unwrap();
        (ends, seen, names(&asked).into_iter().filter(|n| n != "next").collect::<Vec<_>>())
    };
    let (yes, seen, did) = ends("yes", vec![Process { name: "Laptop".into(), ..state(3, "done") }]);
    assert!(yes.unwrap());
    assert_eq!(did, ["yes", "close"]);
    for part in [
        "in the file for Anna, for one device, until 2023-11-1",
        "The secret path of your group's own server is in it too",
        "cbb pair -invite for Anna",
        "The device says: Computer · Keys in hardware",
        "    31415 92653 58979 32384 62643 38327\n",
        "Laptop is in the group.",
    ] {
        assert!(seen.contains(part), "{part:?} is not in {seen}");
    }
    assert!(!seen.contains("cbb://") && !seen.contains(PATH), "{seen}");
    // After a no the service says that the invitation is over.
    let (no, _, did) = ends("no", Vec::new());
    assert_eq!((no.unwrap_err().message(), did.last().unwrap().as_str()), ("it failed", "close"));
}

/// The file is its owner's alone, is never one that was there, and goes with the
/// invitation.
#[test]
fn the_file_of_an_invitation_is_a_secret() {
    let dir = std::env::temp_dir().join(format!("cbb-invite-file-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let at = dir.join("a.cbbinvite");
    let name = at.to_str().unwrap();
    let kept = write_new(name, "cbb://join#x").unwrap();
    assert_eq!(std::fs::read(&at).unwrap(), b"cbb://join#x\n");
    assert_eq!(std::fs::metadata(&at).unwrap().permissions().mode() & 0o777, 0o600);
    assert!(write_new(name, "another").is_err());
    assert_eq!(std::fs::read(&at).unwrap(), b"cbb://join#x\n");
    drop(kept);
    assert!(!at.exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The text comes from a file, also when a mail broke it into lines; in the
/// arguments it is refused, and not said again.
#[test]
fn an_invitation_is_no_argument() {
    let at = std::env::temp_dir().join(format!("cbb-invite-said-{}", std::process::id()));
    let whole = text();
    let (a, b) = whole.split_at(80);
    std::fs::write(&at, format!("\n {a}\r\n{b}\n")).unwrap();
    assert_eq!(*said(at.to_str().unwrap()).unwrap(), text());
    std::fs::remove_file(&at).unwrap();
    assert!(said(at.to_str().unwrap()).unwrap_err().message().contains("cannot open"));
    let e = said(&text()).unwrap_err();
    assert!(e.message().contains("standard input") && !e.for_log().contains("join#"), "{}", e.for_log());
}

pub(crate) struct Fake(pub Arc<Mutex<Vec<Grant>>>);

impl Limit for Fake {
    fn present(&self) -> bool {
        true
    }
    fn granted(&self) -> Grant {
        self.0.lock().unwrap().last().cloned().unwrap_or_default()
    }
    fn set(&self, g: &Grant) -> Result<()> {
        self.0.lock().unwrap().push(g.clone());
        Ok(())
    }
    fn restarts(&self) -> bool {
        false
    }
}

/// Where the system limits the service, the server of the invitation is let
/// through before the device joins, and no longer once nothing came of it.
#[test]
fn the_service_may_reach_the_server_of_the_invitation() {
    let grants = Arc::new(Mutex::new(Vec::new()));
    let allowed = Arc::new(Mutex::new(0));
    let system = |elevated| {
        let counts = allowed.clone();
        let net = Net {
            limit: Some(Box::new(Fake(grants.clone()))),
            elevated,
            resolve: Box::new(|h| Ok(vec![h.parse().unwrap()])),
        };
        System {
            net,
            allows: Box::new(move |_, what| {
                assert_eq!(what, Allow::Came);
                *counts.lock().unwrap() += 1;
                true
            }),
            rights: Box::new(|_| true),
        }
    };
    let reached = || {
        let all = std::mem::take(&mut *grants.lock().unwrap());
        all.iter().map(|g| g.addrs.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")).collect::<Vec<_>>()
    };
    let in_file = |g: &Global| {
        let at = g.state.join("invitation");
        std::fs::write(&at, text()).unwrap();
        at.to_str().unwrap().to_owned()
    };
    let shows = Process { fingerprint: "31415".into(), ..state(2, "fingerprint") };
    let (g, asked) =
        service("invite-join", "", vec![state(1, "connecting"), shows.clone(), Process { ..state(3, "done") }]);
    let from = in_file(&g);
    let joins = Joins { from: &from, yes: true, app: None };
    assert_eq!(join_over(&g, &system(false), &joins).unwrap_err().message(), NEED_ROOT);
    assert!(take(&asked).is_empty() && reached().is_empty());
    join_over(&g, &system(true), &joins).unwrap();
    let sent = take(&asked);
    let (h, typed) = &sent[0];
    assert_eq!((h.op.as_str(), h.kind.as_str(), h.consent, typed), ("join", "invite", true, &text()));
    let h = serde_json::to_string(h).unwrap();
    assert!(!h.contains("join#") && !h.contains(PATH), "the text is in no header, which a log may have: {h}");
    assert_eq!(reached(), ["203.0.113.7"]);
    assert_eq!(*allowed.lock().unwrap(), 1, "the user's session and the actions of root");
    std::fs::remove_dir_all(&g.state).unwrap();

    // It fails, and a window follows it: cbb waits for the end all the same.
    let (g, asked) = service("invite-fails", "", vec![state(1, "connecting"), shows, state(3, "closed")]);
    let (from, app) = (in_file(&g), g.state.join("window").to_str().unwrap().to_owned());
    std::fs::write(&app, "").unwrap();
    let joins = Joins { from: &from, yes: true, app: Some(&app) };
    join_over(&g, &system(true), &joins).unwrap();
    assert_eq!(std::fs::read(&app).unwrap(), b"c0de");
    assert_eq!(names(&asked), ["join", "watch", "watch"]);
    assert_eq!(reached(), ["203.0.113.7", ""]);
    assert_eq!(*allowed.lock().unwrap(), 1, "it did not join");
    std::fs::remove_dir_all(&g.state).unwrap();
}
