// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The quick actions of a Mac, with its tools replaced: nothing here restarts
//! a computer.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::agent::Log;
use crate::agent::mac::presets::{Presets, run_tool};
use crate::error::Error;
use crate::fail::{Fail, refuse};

const LONG: Duration = Duration::from_secs(20);

/// The actions after delay, the tools that they ran, and the log.
fn presets(delay: Duration, fails: fn() -> Result<(), Fail>) -> (Presets, Receiver<String>, Log, Receiver<String>) {
    fn into(to: Sender<String>) -> impl Fn(String) + Send + Sync {
        let to = Mutex::new(to);
        move |line| to.lock().unwrap().send(line).unwrap()
    }
    let (ran, runs) = channel();
    let (said, says) = channel();
    let (ran, said) = (into(ran), into(said));
    let tool = Arc::new(move |name: &str, args: &[&str]| {
        ran([&[name], args].concat().join(" "));
        fails()
    });
    (Presets::new(delay, tool), runs, Arc::new(move |l: &str| said(l.to_string())), says)
}

#[track_caller]
fn refused(got: Result<(), Fail>, words: &str) {
    match got {
        Err(Fail::Refused { reason, .. }) => assert!(reason.contains(words), "{reason}"),
        other => panic!("{other:?}, not refused: {words}"),
    }
}

/// Lock puts the display to sleep and sleep the Mac, with pmset; a restart
/// and a shutdown send loginwindow Apple's own events (Technical Q&A QA1134).
#[test]
fn runs_the_macs_tools() {
    let (p, runs, log, _says) = presets(Duration::ZERO, || Ok(()));
    for (name, tool) in [("lock", "pmset displaysleepnow"), ("sleep", "pmset sleepnow")] {
        p.run(name, &log).unwrap();
        assert_eq!(runs.try_recv().unwrap(), tool, "{name}");
    }
    for (name, event) in [("reboot", "aevtrrst"), ("shutdown", "aevtrsdn")] {
        p.run(name, &log).unwrap();
        let script = format!("osascript -e tell application \"loginwindow\" to «event {event}»");
        assert_eq!(runs.recv_timeout(LONG).unwrap(), script, "{name}");
        // It gave its place up before it ran: the next one may come.
        refused(p.run("cancel-shutdown", &log), "no reboot or shutdown is pending");
    }
    refused(p.run("dance", &log), "no action \"dance\"");
    assert!(runs.try_recv().is_err());
}

#[test]
fn a_restart_can_be_cancelled() {
    let (p, runs, log, _says) = presets(Duration::from_millis(300), || Ok(()));
    refused(p.run("cancel-shutdown", &log), "no reboot or shutdown is pending");
    p.run("reboot", &log).unwrap();
    refused(p.run("shutdown", &log), "pending here already");
    p.run("cancel-shutdown", &log).unwrap();
    refused(p.run("cancel-shutdown", &log), "no reboot or shutdown is pending");
    assert!(runs.recv_timeout(Duration::from_millis(900)).is_err(), "a cancelled restart ran");
    p.run("shutdown", &log).unwrap();
    assert!(runs.recv_timeout(LONG).unwrap().contains("aevtrsdn"), "the next one runs");
    assert!(runs.recv_timeout(Duration::from_millis(900)).is_err(), "it ran twice");
}

/// What a restart failed by is known after its delay only, and goes to the
/// log.
#[test]
fn says_why_a_restart_did_not_happen() {
    for (fails, why) in [
        ((|| refuse("its user allows it in Automation")) as fn() -> Result<(), Fail>, "Automation"),
        (|| Err(Error::msg("osascript: broken").into()), "osascript: broken"),
    ] {
        let (p, _runs, log, says) = presets(Duration::ZERO, fails);
        p.run("reboot", &log).unwrap();
        let said = says.recv_timeout(LONG).unwrap();
        assert!(said.contains(why), "{said}");
        match p.run("lock", &log) {
            Err(Fail::Refused { reason: e, .. }) => assert!(e.contains(why), "{e}"),
            Err(Fail::Failed(e)) => assert!(e.for_log().contains(why), "{}", e.for_log()),
            Ok(()) => panic!("a tool that failed did its work"),
        }
    }
}

/// A tool that fails says how; that macOS does not let the agent send Apple
/// events (-1743) is the user's to change in System Settings.
#[cfg(unix)]
#[test]
fn says_how_a_tool_failed() {
    run_tool("true", &[]).unwrap();
    match run_tool("env", &["sh", "-c", "echo broken; echo worse >&2; exit 3"]) {
        Err(Fail::Failed(e)) => {
            let e = e.for_log();
            assert!(e.contains("env: ") && e.contains('3') && e.contains("broken") && e.contains("worse"), "{e}");
        }
        other => panic!("{other:?}"),
    }
    let denied = "echo 'execution error: Not authorized to send Apple events to loginwindow. (-1743)' >&2; exit 1";
    refused(run_tool("env", &["sh", "-c", denied]), "Automation");
}

#[test]
fn says_that_a_tool_is_missing() {
    match run_tool("no-such-tool", &[]) {
        Err(Fail::Failed(e)) => assert!(e.for_log().contains("no-such-tool"), "{}", e.for_log()),
        other => panic!("{other:?}"),
    }
}
