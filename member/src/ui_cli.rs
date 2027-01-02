// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! `cbb ui`: the app in a terminal (console/), over the service on this computer.

use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use cbb_console::{End, Start};

use crate::error::{Context, Error, Result};
use crate::{Global, actions, cli, control, error, l10n, rootless, sys, update_os};

pub(crate) const USAGE: &str = "cbb ui";

pub(crate) fn ui(g: &Global, args: &[String]) -> Result<()> {
    if !args.is_empty() {
        return Err(cli::usage(USAGE));
    }
    if !cbb_console::is_there() {
        return Err(Error::msg(tr!("cbb ui needs a terminal; cbb help lists the commands for scripts")));
    }
    // Why the service is not there, or is not for this user, is said before the
    // screen is taken.
    drop(crate::connect(g)?);
    let start = start(g);
    loop {
        match cbb_console::run(&start).context(tr!("cannot use this terminal"))? {
            End::Left => return Ok(()),
            End::Updates => update()?,
        }
    }
}

/// What the app begins with for the user who runs cbb. Under sudo it keeps its
/// own files in root's home, so that the person's home has none of root's, and
/// `~` is the home of the person.
fn start(g: &Global) -> Start {
    let admin = control::admin_socket(&g.socket);
    // Whoever reaches the administrator's socket is not asked who they are.
    let socket = if UnixStream::connect(&admin).is_ok() { admin } else { g.socket.clone() };
    let person = actions::sudo_user();
    let own = person.as_ref().and_then(|_| actions::home_of(0));
    let (settings, log) = match &own {
        Some(home) => (home.join(".config/cbb"), home.join(".local/state/cbb")),
        None => (rootless::config_dir(), rootless::state_dir()),
    };
    let home = person.as_ref().map(|(_, _, home)| home.clone()).or_else(home);
    Start {
        socket,
        language: l10n::language(),
        settings: settings.join("ui.json"),
        log: log.join("ui.log"),
        home: home.unwrap_or_else(|| PathBuf::from("/")),
        details: error::show_details(),
        owner: person.map(|(user, group, _)| (user, group)),
        allows,
        cbb: vec![
            std::env::current_exe().unwrap_or_else(|_| "cbb".into()).into(),
            "-socket".into(),
            g.socket.clone().into(),
        ],
        root: sys::is_root(),
    }
}

fn allows(consent: cbb_console::PasteConsent) -> std::result::Result<(), String> {
    let consent = actions::PasteConsent { enter: consent.enter, no_lock_check: consent.no_lock_check };
    crate::own_paste_consent(consent).map_err(|e| e.for_log())
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from)
}

/// Updates cbb in this terminal, as `cbb update` does, and begins the new
/// program in the place of this one. What went wrong stays on the screen until
/// the person has read it; the app that is here goes on then.
fn update() -> Result<()> {
    let program = update_os::installed_program()?;
    if updates(&program, sys::is_root() || rootless::is()) {
        let failed = Command::new(&program).args(std::env::args_os().skip(1)).exec();
        return Err(failed).context(program.display().to_string());
    }
    println!("\n{}", tr!("Press Enter to go back to the app."));
    _ = std::io::stdin().read_line(&mut String::new());
    Ok(())
}

/// Runs `cbb update`; sudo asks for the password where it is needed.
fn updates(program: &Path, as_it_is: bool) -> bool {
    let mut update = if as_it_is {
        Command::new(program)
    } else {
        let mut sudo = Command::new("sudo");
        sudo.arg(program);
        sudo
    };
    match update.arg("update").status() {
        Ok(status) => status.success(),
        Err(e) => {
            let what = match as_it_is {
                true => program.display().to_string(),
                false => tr!("cannot run sudo; as root, run cbb update").to_owned(),
            };
            let failed = Err::<(), _>(e).context(what);
            _ = failed.inspect_err(|e| eprintln!("cbb: {}", l10n::error_text(e)));
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_comes_back_as_the_new_one_only_after_an_update() {
        let dir = std::env::temp_dir().join(format!("cbb-ui-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let script = |name: &str, does: &str| {
            let path = dir.join(name);
            std::fs::write(&path, format!("#!/bin/sh\n{does}\n")).unwrap();
            std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
            path
        };
        assert!(updates(&script("good", "[ \"$*\" = update ]"), true));
        assert!(!updates(&script("bad", "exit 3"), true));
        assert!(!updates(&dir.join("missing"), true));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
