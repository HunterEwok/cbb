// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Runs of the installed cbb for what the service cannot do itself.

use std::io::Write;
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, ExitStatus, Stdio};

use crate::engine::Failure;
use crate::system::Allow;
use crate::t;

/// Exit codes of cbb (member/src/confirm.rs) and of pkexec.
const CANCELLED: i32 = 75;
const DISMISSED: i32 = 126;
const NOT_AUTHORIZED: i32 = 127;

/// Asks `cbb`, as the person, what the system does not allow yet: the arguments
/// that the administrator runs it with, none where nothing is missing.
pub fn misses(mut cbb: Command, what: &Allow) -> Result<Vec<String>, Failure> {
    let (word, text) = match what {
        Allow::Joined => ("joined", ""),
        Allow::Internet => ("internet", ""),
        Allow::Invitation(text) => ("invitation", text.as_str()),
        Allow::Server(link) => ("server", link.as_str()),
    };
    let broken = |e: std::io::Error| Failure::Said(unexpected(), format!("cbb allow -ask {word}: {e}"));
    cbb.args(["allow", "-ask", word]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cbb.spawn().map_err(broken)?;
    // The text is a secret: on standard input nobody else reads it. A cbb that
    // ended before it read says why itself.
    _ = child.stdin.take().map(|mut input| input.write_all(text.as_bytes()));
    let out = child.wait_with_output().map_err(broken)?;
    if !out.status.success() {
        ended(out.status, String::from_utf8_lossy(&out.stderr).trim())?;
    }
    let line = String::from_utf8_lossy(&out.stdout);
    let words: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
    Ok(if words.is_empty() { words } else { [vec!["allow".to_owned()], words].concat() })
}

fn unexpected() -> String {
    t!("The service answered something unexpected.")
}

/// What the exit code says; the person reads the last line that cbb printed, the log has all of them.
pub fn ended(status: ExitStatus, printed: &str) -> Result<(), Failure> {
    let cause = match status.signal() {
        Some(signal) => format!("cbb ended by signal {signal}\n{printed}"),
        None => format!("cbb exited with {}\n{printed}", status.code().unwrap_or(-1)),
    };
    match status.code() {
        Some(0) => return Ok(()),
        // The person closed the question.
        Some(CANCELLED | DISMISSED) => return Err(Failure::Cancelled),
        Some(NOT_AUTHORIZED) if printed.is_empty() => {
            return Err(Failure::Said(t!("Not authorized to run cbb as the administrator."), cause));
        }
        _ => {}
    }
    let lines = || printed.lines().map(str::trim).filter(|l| !l.is_empty()).rev();
    // With the details on they follow cbb's own line.
    let said = lines().find_map(|l| l.strip_prefix("cbb: ")).or_else(|| lines().next());
    Err(Failure::Said(said.map_or_else(unexpected, str::to_owned), cause))
}

#[cfg(test)]
mod tests;
