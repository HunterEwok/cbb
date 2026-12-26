// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What `cbb COMMAND -h` and `cbb help COMMAND` say of one command: its
//! entries in `cbb help all`, or how a command is called that systems and
//! installers start.

use crate::global_cli;
#[cfg(not(windows))]
use crate::hub;

/// Whether an argument asks for help, which no device's name or ID can be
/// taken for.
pub(crate) fn is_flag(a: &str) -> bool {
    matches!(a, "-h" | "-help" | "--help")
}

/// Whether the arguments of a command ask for its help: right after the
/// command, or after a verb of it as in `cbb global hub -h`. What follows is
/// a value, or the arguments of a command of the user's own.
pub(crate) fn asked(args: &[String]) -> bool {
    args.iter().take(2).take_while(|a| *a != "--").any(|a| is_flag(a))
}

/// What `cbb cmd -h` prints: cbb global's own list of its verbs, which is
/// longer than its entries, else what cbb help says of the command.
pub(crate) fn after(cmd: &str) -> Option<String> {
    if cmd == "global" { Some(line(global_cli::global_usage())) } else { of(cmd) }
}

/// The help of the command `cmd`; None when cbb has no such command.
pub(crate) fn of(cmd: &str) -> Option<String> {
    let own = entries(&crate::help_all(), cmd);
    if !own.is_empty() {
        return Some(own);
    }
    let called = started_by_system(cmd)?;
    let who = tr!("Systems and installers start it. The command reference describes it: https://cbb.tools/docs/");
    Some(format!("{}{who}\n", line(called)))
}

fn line(called: &str) -> String {
    format!("{}\n", tr!("usage: {}", called.strip_prefix("usage: ").unwrap_or(called)))
}

/// How a command is called that a person rarely types.
fn started_by_system(cmd: &str) -> Option<&'static str> {
    Some(match cmd {
        "service" => {
            "cbb service [-name NAME] [-state DIR] [-socket PATH] [-user USER] [-port PORT] [-no-listen] [-no-mdns] [-peer HOST:PORT]... [-hub-socket PATH]"
        }
        "agent" => "cbb agent",
        #[cfg(not(windows))]
        hub::COMMAND => "cbb hub-server [-for USER -dir DIR [-socket PATH]] [-log FILE]",
        "next" => crate::next::USAGE,
        #[cfg(unix)]
        "paste-helper" => "cbb paste-helper tmux|console|uinput",
        "confirm-key" => "cbb confirm-key SID KEY | -remove SID",
        "confirm-setup" => "cbb confirm-setup [USER]",
        "own-command" => "cbb own-command NAME -- [COMMAND...]",
        "own-paste-consent" => "cbb own-paste-consent [enter] [no-lock-check]",
        _ => return None,
    })
}

/// The entries of cbb help all whose command is cmd: an entry starts two
/// spaces in, and its further lines further in.
fn entries(all: &str, cmd: &str) -> String {
    let mut out = String::new();
    let mut take = false;
    for line in all.lines() {
        let entry = line.starts_with("  ") && !line.starts_with("   ");
        if entry {
            take = line.split_whitespace().next() == Some(cmd);
        } else if !line.starts_with("   ") {
            take = false;
        }
        if take {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_is_asked_right_after_a_command_or_its_verb() {
        let args = |s: &str| s.split_whitespace().map(String::from).collect::<Vec<_>>();
        for yes in ["-h", "-help", "--help", "hub -h", "-h hub"] {
            assert!(asked(&args(yes)), "{yes}");
        }
        for no in ["", "hub", "NAME -- -h", "-- -h", "enable NAME -h", "-hub"] {
            assert!(!asked(&args(no)), "{no}");
        }
    }
}
