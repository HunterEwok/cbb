// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What a device allows the moment it joins a group (D-152): everything,
//! since every device of a group is its owner's, a device whose own keys
//! are in a file too. Remote paste with Enter and the text consoles,
//! every quick action, being made a hub, and sync over
//! the internet are on; the device's user turns each off in its Settings,
//! and an admin turns them off from afar. A device that leaves turns
//! remote paste and the quick actions off again (D-83), and an update
//! changes nothing on a device already in a group: only a join writes
//! these files.

use std::path::Path;

use crate::error::Result;
use crate::{actions, files, huballow, remotepaste};

/// The file whose presence turns sync over the internet on when the
/// member starts the tunnel's state for the first time
/// (`Away::prepare`), which it then removes.
pub const AWAY_ON: &str = "away-on-start";

/// Turns everything on in dir, the state folder of a computer or small
/// device that has just joined; the user's own quick actions keep their
/// commands and are turned on as well.
pub fn allow_all(dir: &Path) -> Result<()> {
    remotepaste::save(
        dir,
        remotepaste::Settings { on: true, enter: true, console: !crate::rootless::is(), no_lock_check: false },
    )?;
    huballow::save(dir, huballow::Settings { on: true })?;
    let mut set = actions::load(dir).unwrap_or_default();
    for p in actions::PRESETS {
        let mut a = set.get(p);
        a.on = true;
        a.by.clear();
        set.set(a);
    }
    for mut a in set.own() {
        a.on = true;
        set.set(a);
    }
    actions::save(dir, &set)?;
    away_on_start(dir)
}

/// Marks dir, the folder of a device's tunnel state, so that sync over
/// the internet starts on there: the phones' apps call it once they
/// joined, and allow_all does on the computers.
pub fn away_on_start(dir: &Path) -> Result<()> {
    files::write_atomic(&dir.join(AWAY_ON), b"", 0o600)
}

/// Whether dir is marked to start sync over the internet on, taking the
/// mark away; a mark that cannot be removed counts as none, so that a
/// device never turns on again what its user turned off.
pub fn take_away_on(dir: &Path) -> bool {
    std::fs::remove_file(dir.join(AWAY_ON)).is_ok()
}

/// allow_all's failure, named for the log of a join that went through.
pub fn allow_all_logged(dir: &Path, log: &dyn Fn(&str)) {
    if let Err(e) = allow_all(dir) {
        log(&cbb_core::said!("cbb: turning everything on after joining: {}", e.for_log()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("cbb-joined-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// D-152: a device that joins allows everything: remote paste with
    /// Enter and consoles, being made a hub, every preset for every admin
    /// (whose keys are in hardware, D-151), its user's own actions, and
    /// sync over the internet once, at the first start.
    #[test]
    fn a_device_that_joins_allows_everything() {
        let dir = temp("all");
        let mut own = actions::Settings::default();
        own.set(actions::Action {
            name: "backup".into(),
            command: vec!["/usr/local/bin/backup".into()],
            by: vec!["root".into()],
            ..Default::default()
        });
        actions::save(&dir, &own).unwrap();
        allow_all(&dir).unwrap();
        let p = remotepaste::load(&dir).unwrap();
        assert!(p.on && p.enter && p.console && !p.no_lock_check, "{p:?}");
        assert!(huballow::on(&dir));
        let set = actions::load(&dir).unwrap();
        for name in actions::PRESETS {
            let a = set.get(name);
            assert!(a.on && a.by.is_empty(), "{a:?}");
            let admin = actions::Signer { role: "phone".into(), store: "hardware".into(), ..Default::default() };
            assert_eq!(actions::check(&a, &admin), None, "{name} for an admin phone");
        }
        let backup = set.get("backup");
        assert!(backup.on, "{backup:?}");
        assert_eq!(backup.by, vec!["root".to_string()], "who may run it stays as its user set it");
        assert!(take_away_on(&dir), "sync over the internet starts on");
        assert!(!take_away_on(&dir), "once");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A folder that is not there fails, and nothing is half turned on
    /// in silence: the join's log names it.
    #[test]
    fn a_failure_is_logged() {
        let dir = temp("fail").join("missing").join("deeper");
        std::fs::write(dir.parent().unwrap().parent().unwrap().join("missing"), b"a file").unwrap();
        let said = std::sync::Mutex::new(String::new());
        allow_all_logged(&dir, &|s| *said.lock().unwrap() = s.to_string());
        assert!(said.lock().unwrap().contains("turning everything on after joining"), "{}", said.lock().unwrap());
        let _ = std::fs::remove_dir_all(dir.parent().unwrap().parent().unwrap());
    }
}
