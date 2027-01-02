// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb invite and cbb pair -invite: a device on another network joins over the
//! server of the group (docs/bus-joining.md, "From another network"). The text of
//! an invitation is a secret: it goes through a file that its owner alone reads, or
//! standard input, never through the arguments, which other users of a computer and
//! the shell's history see.

use std::io::{IsTerminal, Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use zeroize::Zeroizing;

use crate::awaynet::Net;
use crate::cli::{hand_over, open_app_file, usage};
use crate::control::{Away, Header, Message, op};
use crate::error::{Context, Error, Result};
use crate::group_cli::{confirm, header, status};
use crate::pair_cli::{Allow, By, Pairing, System, lines, lines_of_nobody, stands};
use crate::{Global, flag, request};

/// How long an invitation is valid by default, and at most.
const LIFETIME_MS: i64 = 3_600_000;
const MAX_MS: i64 = 24 * 3_600_000;

/// Where cbb invite writes the invitation when -o names no file.
const FILE: &str = "cbb.cbbinvite";

/// The most that is read as an invitation: more than any has.
const MAX_TEXT: u64 = 4096;

fn invite_usage() -> &'static str {
    tr!("cbb invite [-for DURATION] [-o FILE]   (valid for up to 24h)")
}

/// cbb invite: an invitation for one device on another network.
pub(crate) fn invite(g: &Global, args: &[String]) -> Result<()> {
    let (mut valid, mut out, mut app) = (LIFETIME_MS, None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = || it.next().ok_or_else(|| usage(invite_usage()));
        match flag(a) {
            Some("for") => valid = crate::go_duration_ms(value()?).ok_or_else(|| usage(invite_usage()))?,
            Some("o") => out = Some(value()?),
            Some("app") => app = Some(value()?),
            _ => return Err(usage(invite_usage())),
        }
    }
    if !(1000..=MAX_MS).contains(&valid) || (app.is_some() && out.is_some()) {
        return Err(usage(invite_usage()));
    }
    let asks = Header { expires: valid / 1000, ..header("invite") };
    if let Some(app) = app {
        // A window that cannot get the code needs no invitation.
        let file = open_app_file(Path::new(app))?;
        let code = stands(request(g, &Message::new(asks, Vec::new()))?)?.0;
        return hand_over(app, file, &code).inspect_err(|_| close(g, &code));
    }
    let out = out.map_or(FILE, String::as_str);
    if Path::new(out).exists() {
        return Err(Error::msg(tr!("{} is there already: give another file with -o", out)));
    }
    let begun = stands(request(g, &Message::new(asks, Vec::new()))?)?;
    let kept =
        write_new(out, &begun.1.invite).context(tr!("cannot write {}", out)).inspect_err(|_| close(g, &begun.0))?;
    stop_on_interrupt();
    let mut p = Pairing::new(g, lines(), std::io::stdout(), By::Invitation { file: out.to_owned() });
    let joined = p.goes_on(begun);
    drop(kept);
    if stopped() {
        println!("{}", tr!("\nThe invitation is cancelled, and its file is deleted."));
        std::process::exit(130);
    }
    joined.map(drop)
}

/// Lets go of the process; one that ended or is gone needs it no more.
fn close(g: &Global, code: &str) {
    let h = Header { code: code.into(), name: "close".into(), ..header(op::PROCESS) };
    let _ = request(g, &Message::new(h, Vec::new()));
}

/// The file of an invitation, which goes with it.
struct Kept<'a>(&'a str);

impl Drop for Kept<'_> {
    fn drop(&mut self) {
        // Whoever took the file away left nothing to delete.
        let _ = std::fs::remove_file(self.0);
    }
}

/// Writes a new file that its owner alone reads: the user who ran cbb with sudo,
/// if one did. One that is there already stays as it is.
fn write_new<'a>(path: &'a str, text: &str) -> std::io::Result<Kept<'a>> {
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut f = o.open(path)?;
    let kept = Kept(path);
    // Before the invitation is in it. On Windows a file has the access list of its
    // folder.
    #[cfg(windows)]
    crate::sys::owner_only(Path::new(path)).map_err(|e| std::io::Error::other(e.for_log()))?;
    #[cfg(unix)]
    if let Some((uid, gid, _)) = crate::actions::sudo_user() {
        std::os::unix::fs::fchown(&f, Some(uid), Some(gid))?;
    }
    f.write_all(text.as_bytes())?;
    f.write_all(b"\n")?;
    f.sync_all()?;
    Ok(kept)
}

/// The person ended the command: the invitation, or the door that cbb pair opened,
/// closes with it.
static STOPPED: AtomicBool = AtomicBool::new(false);

pub(crate) fn stopped() -> bool {
    STOPPED.load(Ordering::SeqCst)
}

/// Has Ctrl+C, and a stop of the program, close it first.
pub(crate) fn stop_on_interrupt() {
    #[cfg(unix)]
    {
        extern "C" fn stop(_: libc::c_int) {
            STOPPED.store(true, Ordering::SeqCst);
        }
        let stop = stop as *const () as libc::sighandler_t;
        for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
            // SAFETY: the handler only stores into an atomic.
            unsafe { libc::signal(signal, stop) };
        }
    }
    #[cfg(windows)]
    {
        unsafe extern "system" fn stop(_: u32) -> windows_sys::core::BOOL {
            STOPPED.store(true, Ordering::SeqCst);
            1
        }
        // SAFETY: the handler only stores into an atomic.
        unsafe { windows_sys::Win32::System::Console::SetConsoleCtrlHandler(Some(stop), 1) };
    }
}

/// What cbb pair -invite takes besides the invitation.
pub(crate) struct Joins<'a> {
    /// Its file, or - for standard input.
    pub from: &'a str,
    /// The person agreed already.
    pub yes: bool,
    /// The file of a window, which goes on with it.
    pub app: Option<&'a String>,
}

/// cbb pair -invite: this device joins by an invitation.
pub(crate) fn join(g: &Global, joins: &Joins<'_>) -> Result<()> {
    join_over(g, &System::this(), joins)
}

fn join_over(g: &Global, system: &System, joins: &Joins<'_>) -> Result<()> {
    let net = &system.net;
    let text = said(joins.from)?;
    let invite = cbb_engine::cpb::read_invite(&text).map_err(crate::service::group::error)?;
    // Who may not change what the system lets the service reach hears that before
    // the invitation is used.
    net.check()?;
    if !joins.yes {
        confirm(&tr!(
            "To join, this device turns sync over the internet on, with the clipboard encrypted end to end.
It reaches the group at {}. Join? [y/N] ",
            invite.server
        ))?;
    }
    if joins.app.is_none() {
        println!("{}", crate::pair_cli::all_on());
    }
    let file = joins.app.map(|a| open_app_file(Path::new(a)).map(|f| (a, f))).transpose()?;
    let before = status(g)?.away;
    reach(g, net, before.clone(), &invite.server.host_name())?;
    let ends = joined(g, &text, file);
    // The service reaches what its group needs now; without one, what it did before.
    let now = if matches!(ends, Ok(true)) {
        (system.allows)(g, Allow::Came);
        status(g)?.away
    } else {
        before
    };
    let limit = if net.confined() { crate::global_cli::follow(g, net, now.as_ref()) } else { Ok(()) };
    ends?;
    limit
}

/// The system lets the service reach `server` beside what it does.
fn reach(g: &Global, net: &Net, before: Option<Away>, server: &str) -> Result<()> {
    if !net.confined() {
        return Ok(());
    }
    let mut a = before.unwrap_or_default();
    a.on = true;
    a.servers.push(server.to_owned());
    crate::global_cli::follow(g, net, Some(&a))
}

/// Whether the device came in.
fn joined(g: &Global, text: &str, app: Option<(&String, std::fs::File)>) -> Result<bool> {
    let h = Header { kind: "invite".into(), consent: true, ..header("join") };
    let begun = stands(request(g, &Message::new(h, text.into()))?)?;
    let mut p = Pairing::new(g, lines_of_nobody(), std::io::stdout(), By::Invited);
    if let Some((app, file)) = app {
        hand_over(app, file, &begun.0).inspect_err(|_| close(g, &begun.0))?;
        return Ok(p.watches(begun));
    }
    p.goes_on(begun)
}

/// The invitation in the file `from`, or on standard input.
fn said(from: &str) -> Result<Zeroizing<String>> {
    if from.trim_start().starts_with("cbb://") {
        return Err(Error::msg(tr!(
            "give the invitation as a file, or with - on standard input: other users of this computer can read the arguments of a command"
        )));
    }
    let mut text = Zeroizing::new(String::with_capacity(MAX_TEXT as usize));
    if from == "-" {
        if std::io::stdin().is_terminal() {
            print!("{}", tr!("The invitation (cbb://join#…): "));
            let _ = std::io::stdout().flush();
        }
        // One line: the next may be the answer to the question.
        let mut input = std::io::stdin().lock().take(MAX_TEXT);
        std::io::BufRead::read_line(&mut input, &mut text).context(tr!("cannot read standard input"))?;
    } else {
        let f = std::fs::File::open(from).context(tr!("cannot open {}", from))?;
        f.take(MAX_TEXT).read_to_string(&mut text).context(tr!("cannot read {}", from))?;
    }
    // A mail program may break it into lines.
    text.retain(|c| !c.is_whitespace());
    Ok(text)
}

#[cfg(all(test, unix))]
pub(crate) mod tests;
