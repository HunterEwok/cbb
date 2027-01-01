// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The user's own commands of the quick actions, which the agent runs as
//! the user (docs/design.md, "Quick actions").

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::stop::Stop;
use crate::error::{Context, Error, Result};
use crate::pastehelper::{Fail, refuse};

/// How long the agent waits for an action's program to end, inside the
/// service's wait for the result.
const COMMAND_WAIT: Duration = Duration::from_secs(15);

/// Lets the session run command for the action name only when its user set
/// that very command for it: the service names it, but must not choose what
/// the session runs.
pub fn allowed(name: &str, command: &[String]) -> Result<(), Fail> {
    match crate::actions::own_settings_dir() {
        Some(dir) => allowed_in(&dir, name, command),
        None => refuse("this session cannot find its user's settings"),
    }
}

/// As allowed, with the user's own commands in dir.
pub(crate) fn allowed_in(dir: &Path, name: &str, command: &[String]) -> Result<(), Fail> {
    match crate::actions::own_commands(dir) {
        Err(e) => refuse(format!("this session cannot read its user's own commands: {}", e.message())),
        Ok(all) if !command.is_empty() && all.get(name).is_some_and(|c| c == command) => Ok(()),
        Ok(_) => refuse(format!(
            "this session runs only the commands its user set as this user (cbb action add {name} -- ...)"
        )),
    }
}

/// Runs an action's program, without a shell, and waits for it up to
/// COMMAND_WAIT; only its exit status comes back.
pub fn run(command: &[String], stop: &Stop) -> Result<()> {
    let Some((program, args)) = command.split_first() else {
        return Err(Error::msg(cbb_core::en!("the action has no command")));
    };
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context(cbb_core::en!("cannot run {}", program))?;
    let until = Instant::now() + COMMAND_WAIT;
    loop {
        if let Some(status) = child.try_wait().context(cbb_core::en!("cannot wait for {}", program))? {
            return if status.success() { Ok(()) } else { Err(Error::msg(status.to_string())) };
        }
        if Instant::now() >= until || stop.wait(Duration::from_millis(20)) {
            break;
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    let name = Path::new(program).file_name().map(|n| n.to_string_lossy().into_owned());
    Err(Error::msg(cbb_core::en!(
        "{} ran longer than {} s; an action starts longer work in the background",
        name.unwrap_or_else(|| program.clone()),
        COMMAND_WAIT.as_secs()
    )))
}
