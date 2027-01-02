// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What takes the administrator: installing an update, and what the system has
//! to allow beside the service. polkit asks the person, and cbb does the work
//! (packaging/update.sh, member/src/allow_cli.rs).

use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use cbb_desk::engine::Failure;
use cbb_desk::system::{Allow, Refused};
use cbb_desk::{cbb, t, words};

/// Where the installer puts cbb, and where polkit's question is.
pub struct Places {
    pub cbb: Vec<PathBuf>,
    pub pkexec: Vec<PathBuf>,
    /// Who owns what only the administrator may change; the tests are somebody else.
    pub owner: u32,
    /// The folder up to which that is looked at: the whole way, but for the tests, whose folder lies anywhere.
    pub top: PathBuf,
}

impl Default for Places {
    fn default() -> Places {
        let all = |places: [&str; 2]| places.map(PathBuf::from).to_vec();
        Places {
            cbb: all(["/usr/local/bin/cbb", "/opt/cbb/bin/cbb"]),
            pkexec: all(["/usr/bin/pkexec", "/bin/pkexec"]),
            owner: 0,
            top: PathBuf::from("/"),
        }
    }
}

/// Installs the newest release that the group passed around.
pub fn update(places: &Places, details: bool) -> Result<(), Failure> {
    run(places, &["update".to_owned()], details)
}

/// Asks cbb what the system does not allow yet, and has the administrator allow
/// it: whether that was needed. A rootless install has no cbb there, and no limit.
pub fn allow(places: &Places, what: &Allow, details: bool) -> Result<bool, Refused> {
    if !places.cbb.iter().any(|p| p.exists()) {
        return Ok(false);
    }
    let run = || {
        let mut ask = Command::new(places.cbb()?);
        ask.env("CBB_LANG", words::language());
        if details {
            ask.env("CBB_DEBUG", "1");
        }
        let args = cbb::misses(ask, what)?;
        if !args.is_empty() {
            run(places, &args, details)?;
        }
        Ok(!args.is_empty())
    };
    run().map_err(|e| match e {
        Failure::Cancelled => Refused::Closed,
        e => Refused::Failed(e),
    })
}

/// Runs the installed cbb as the administrator and waits for its end.
fn run(places: &Places, args: &[String], details: bool) -> Result<(), Failure> {
    let failed = |text: String, cause: String| Err(Failure::Said(text, cause));
    let cbb = places.cbb()?;
    let by_hand = args.join(" ");
    let Some(pkexec) = places.pkexec.iter().find(|p| p.is_file()) else {
        let text = t!("This computer cannot ask you to confirm it. Install polkit, then try again.");
        return failed(text, format!("pkexec is not installed; by hand: sudo cbb {by_hand}"));
    };
    let mut command = Command::new(pkexec);
    // pkexec clears the environment; env puts back what cbb reads.
    command.arg("/usr/bin/env").arg(format!("CBB_LANG={}", words::language()));
    if details {
        command.arg("CBB_DEBUG=1");
    }
    match command.arg(cbb).args(args).output() {
        Ok(out) => {
            let said = [out.stdout, out.stderr].concat();
            cbb::ended(out.status, String::from_utf8_lossy(&said).trim())
        }
        Err(e) => failed(t!("Not authorized to run cbb as the administrator."), format!("{}: {e}", pkexec.display())),
    }
}

impl Places {
    /// The installed cbb, where nobody but the administrator may change it.
    fn cbb(&self) -> Result<&PathBuf, Failure> {
        self.cbb.iter().find(|p| self.safe(p)).ok_or_else(|| {
            let all: Vec<String> = self.cbb.iter().map(|p| p.display().to_string()).collect();
            let cause = format!("none of {} is a program that only the administrator may change", all.join(", "));
            let text = t!("cbb is not installed where the installer puts it, owned by root: install it again.");
            Failure::Said(text, cause)
        })
    }

    /// Only the owner may change the file and every folder above it.
    fn safe(&self, file: &Path) -> bool {
        let safe = |path: &Path| -> io::Result<bool> {
            let meta = fs::metadata(path)?;
            Ok((meta.uid() == self.owner || meta.uid() == 0) && meta.mode() & 0o022 == 0)
        };
        file.is_file()
            && file.starts_with(&self.top)
            && file.ancestors().take_while(|p| p.starts_with(&self.top)).all(|path| safe(path).unwrap_or(false))
    }
}

#[cfg(test)]
mod tests;
