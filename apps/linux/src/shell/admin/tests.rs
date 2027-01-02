// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use super::*;

/// Programs that stand in for cbb and pkexec, in a folder that only the tests may change.
struct Programs(PathBuf);

impl Programs {
    fn new(name: &str) -> Programs {
        let folder =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("target/admin").join(format!("{name}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
        Programs(folder)
    }

    /// Another process writes it: one that this one holds open for a moment does not start.
    fn script(&self, name: &str, lines: &str) -> PathBuf {
        let (text, file) = (self.0.join(format!("{name}.txt")), self.0.join(name));
        fs::write(&text, format!("#!/bin/sh\n{lines}\n")).unwrap();
        let made = Command::new("install").args(["-m", "755"]).args([&text, &file]).status().unwrap();
        assert!(made.success());
        file
    }

    fn places(&self, cbb: &str) -> Places {
        // SAFETY: it only says who runs this.
        let owner = unsafe { libc::getuid() };
        let pkexec = self.script("pkexec", "echo \"$@\" >> \"$(dirname \"$0\")/asked\"\nexec \"$@\"");
        Places {
            cbb: vec![self.0.join("none"), self.script("cbb", cbb)],
            pkexec: vec![pkexec],
            owner,
            top: self.0.clone(),
        }
    }
}

impl Drop for Programs {
    fn drop(&mut self) {
        _ = fs::remove_dir_all(&self.0);
    }
}

fn said(places: &Places, details: bool) -> (String, String) {
    match update(places, details) {
        Err(Failure::Said(text, cause)) => (text, cause),
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_update_runs_as_the_administrator() {
    let programs = Programs::new("runs");
    let places = programs.places("test \"$1\" = update && test \"$CBB_LANG\" = en && test -z \"$CBB_DEBUG\"");
    update(&places, false).unwrap();
    let asked = fs::read_to_string(programs.0.join("asked")).unwrap();
    assert_eq!(asked, format!("/usr/bin/env CBB_LANG=en {} update\n", places.cbb[1].display()));
    update(&programs.places("test \"$CBB_DEBUG\" = 1"), true).unwrap();
}

#[test]
fn why_an_update_did_not_run() {
    let programs = Programs::new("fails");
    let not = "Not authorized to run cbb as the administrator.";
    for code in [75, 126] {
        assert!(matches!(update(&programs.places(&format!("exit {code}")), false), Err(Failure::Cancelled)), "{code}");
    }
    assert_eq!(said(&programs.places("exit 127"), false).0, not);
    let (text, cause) = said(&programs.places("echo 'cbb: no network'\necho '  timed out' >&2\nexit 1"), false);
    assert_eq!((&text[..], &cause[..]), ("no network", "cbb exited with 1\ncbb: no network\n  timed out"));
    assert_eq!(said(&programs.places("echo one; echo two; exit 127"), false).0, "two");
    let (text, cause) = said(&programs.places("kill -9 $$"), false);
    assert_eq!(text, "The service answered something unexpected.");
    assert!(cause.starts_with("cbb ended by signal 9"));
}

/// cbb says what is missing, and only then is the person asked for the administrator.
#[test]
fn what_the_system_has_to_allow() {
    let programs = Programs::new("allows");
    let asked = || fs::read_to_string(programs.0.join("asked")).unwrap_or_default();
    let nothing = programs.places("exit 0");
    assert!(!allow(&nothing, &Allow::Joined, false).unwrap());
    assert_eq!(asked(), "");
    let places = programs.places("test \"$1 $2\" != 'allow -ask' || echo \"$3 a.example\"");
    assert!(allow(&places, &Allow::Invitation("cbb://join#secret".into()), true).unwrap());
    let cbb = places.cbb[1].display();
    assert_eq!(asked(), format!("/usr/bin/env CBB_LANG=en CBB_DEBUG=1 {cbb} allow invitation a.example\n"));
    let closes = programs.places("test \"$2\" != -ask || { echo joined; exit 0; }; exit 126");
    assert!(matches!(allow(&closes, &Allow::Joined, false), Err(Refused::Closed)));
    let fails = programs.places("test \"$2\" != -ask || { echo joined; exit 0; }; echo 'cbb: no systemctl'; exit 1");
    assert!(
        matches!(allow(&fails, &Allow::Joined, false), Err(Refused::Failed(Failure::Said(t, _))) if t == "no systemctl")
    );
    // Nothing of an installer is here, or somebody else may change it.
    fs::set_permissions(&places.cbb[1], fs::Permissions::from_mode(0o775)).unwrap();
    assert!(matches!(allow(&places, &Allow::Joined, false), Err(Refused::Failed(_))));
    let none = Places { cbb: vec![programs.0.join("nothing")], ..places };
    assert!(!allow(&none, &Allow::Joined, false).unwrap());
}

#[test]
fn only_what_the_administrator_alone_may_change_runs() {
    let programs = Programs::new("safe");
    let places = programs.places("exit 0");
    fs::set_permissions(&places.cbb[1], fs::Permissions::from_mode(0o775)).unwrap();
    let (text, cause) = said(&places, false);
    assert!(text.contains("owned by root") && cause.contains("none of"));
    fs::set_permissions(&places.cbb[1], fs::Permissions::from_mode(0o755)).unwrap();
    fs::set_permissions(&programs.0, fs::Permissions::from_mode(0o777)).unwrap();
    assert!(said(&places, false).1.contains("none of"));
    fs::set_permissions(&programs.0, fs::Permissions::from_mode(0o755)).unwrap();
    // A folder above it that others may change, and one that is not above it at all.
    let inner = programs.0.join("inner");
    fs::create_dir(&inner).unwrap();
    let moved = inner.join("cbb");
    fs::rename(&places.cbb[1], &moved).unwrap();
    fs::set_permissions(&inner, fs::Permissions::from_mode(0o755)).unwrap();
    let mut places = Places { cbb: vec![moved], ..places };
    assert!(update(&places, false).is_ok());
    fs::set_permissions(&programs.0, fs::Permissions::from_mode(0o777)).unwrap();
    assert!(said(&places, false).1.contains("none of"));
    fs::set_permissions(&programs.0, fs::Permissions::from_mode(0o755)).unwrap();
    places.top = programs.0.join("elsewhere");
    assert!(said(&places, false).1.contains("none of"));
    places.top.clone_from(&programs.0);
    let none = Places { pkexec: vec![programs.0.join("nothing")], ..places };
    assert!(said(&none, false).0.contains("polkit"));
    let broken = programs.0.join("broken");
    fs::write(&broken, "no program").unwrap();
    assert_eq!(
        said(&Places { pkexec: vec![broken], ..none }, false).0,
        "Not authorized to run cbb as the administrator."
    );
    let system = Places::default();
    assert!(system.top == Path::new("/") && system.cbb.iter().all(|p| p.is_absolute()));
}
