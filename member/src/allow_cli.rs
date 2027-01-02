// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb allow: what the system has to allow when this device comes into a group
//! or syncs over the internet, which its service cannot do itself. cbb pair and
//! cbb global do it on the way; a window runs this command instead. As the
//! person it asks what is missing (-ask), which changes nothing, and runs as the
//! administrator what the answer names, so that nobody is asked for nothing.

use std::io::Read;

use zeroize::Zeroizing;

use crate::awaynet::NEED_ROOT;
use crate::cli::usage;
use crate::control::Away;
use crate::error::{Error, Result};
use crate::group_cli::status;
use crate::pair_cli::{Allow, System};
use crate::{Global, flag};

pub(crate) const USAGE: &str =
    "cbb allow joined|internet | invitation|server HOST | -ask joined|internet|invitation|server";

/// The most that is read as an invitation or a link: more than any has.
const MOST: u64 = 4096;

/// What a window is about to do, or did.
#[derive(Clone, Copy, PartialEq)]
enum What {
    /// This device came into a group, where the service turned everything on.
    Joined,
    /// Sync over the internet is on, or the group has another server.
    Internet,
    /// This device joins by an invitation, over the server that it names.
    Invitation,
    /// The group goes to another server, which the service tries first.
    Server,
}

impl What {
    fn of(word: &str) -> Result<What> {
        let all = [What::Joined, What::Internet, What::Invitation, What::Server];
        all.into_iter().find(|w| w.word() == word).ok_or_else(|| usage(USAGE))
    }

    fn word(self) -> &'static str {
        match self {
            What::Joined => "joined",
            What::Internet => "internet",
            What::Invitation => "invitation",
            What::Server => "server",
        }
    }

    /// Nothing of it is there yet but the server's name.
    fn is_ahead(self) -> bool {
        matches!(self, What::Invitation | What::Server)
    }
}

pub(crate) fn allow(g: &Global, args: &[String]) -> Result<()> {
    let system = System::this();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        [ask, word] if flag(ask) == Some("ask") => {
            let what = What::of(word)?;
            let mut text = Zeroizing::default();
            if what.is_ahead() {
                let input = std::io::stdin().lock();
                input.take(MOST).read_to_string(&mut text).map_err(|e| Error::with(tr!("cannot read the link"), e))?;
            }
            if let Some(line) = asks(g, &system, what, text.trim())? {
                println!("{line}");
            }
            Ok(())
        }
        [word] if !What::of(word)?.is_ahead() => end(allow_on(g, &system, What::of(word)?, "")),
        [word, host] if What::of(word)?.is_ahead() => end(allow_on(g, &system, What::of(word)?, host)),
        _ => Err(usage(USAGE)),
    }
}

/// What did not work was said already.
fn end(all: Result<bool>) -> Result<()> {
    if !all? {
        std::process::exit(1);
    }
    Ok(())
}

/// What the administrator runs cbb allow with, in one line; None where nothing is
/// missing.
fn asks(g: &Global, system: &System, what: What, text: &str) -> Result<Option<String>> {
    let host = host_of(what, text)?;
    let word = what.word();
    Ok(misses(g, system, what, &host)?
        .then(|| if host.is_empty() { word.to_owned() } else { format!("{word} {host}") }))
}

/// The server in an invitation or in a link; "" for the one of the CBB project,
/// which a group goes back to.
fn host_of(what: What, text: &str) -> Result<String> {
    Ok(match what {
        What::Invitation => {
            let invite = cbb_engine::cpb::read_invite(text).map_err(crate::service::group::error)?;
            invite.server.host_name()
        }
        What::Server => crate::global_cli::named(text)?.host_name(),
        What::Joined | What::Internet => String::new(),
    })
}

/// How sync over the internet stands, with `host` beside the group's server.
fn with(g: &Global, host: &str) -> Result<Away> {
    let mut a = status(g)?.away.unwrap_or_default();
    a.on = true;
    a.servers.push(host.to_owned());
    Ok(a)
}

/// Whether the system does not allow all of it yet. What it allows beyond that
/// stays, as a server that the service does not go to any more: nobody is asked
/// for a password to forbid something.
fn misses(g: &Global, system: &System, what: What, host: &str) -> Result<bool> {
    let net = &system.net;
    // Only the installer's service has rights of the system and limits.
    if !net.confined() {
        return Ok(false);
    }
    if what == What::Joined && !(system.rights)(g) {
        return Ok(true);
    }
    let away = if what.is_ahead() { Some(with(g, host)?) } else { crate::pair_cli::server_heard(g)? };
    let want = net.grant_for(away.as_ref());
    Ok(want.on && !net.granted(&want).covers(&want))
}

/// Has the system allow it. False when a part of it did not work, which was said.
fn allow_on(g: &Global, system: &System, what: What, host: &str) -> Result<bool> {
    let net = &system.net;
    if !net.elevated {
        return if misses(g, system, what, host)? { Err(Error::msg(NEED_ROOT)) } else { Ok(true) };
    }
    Ok(match what {
        What::Joined => crate::pair_cli::came_in(g, system)?,
        What::Internet => {
            let all = (system.allows)(g, Allow::Rights);
            crate::pair_cli::follow_group(g, net)?;
            all
        }
        What::Invitation | What::Server => {
            let away = with(g, host)?;
            if net.confined() {
                crate::global_cli::follow(g, net, Some(&away))?;
            }
            // So that the joining asks the person once.
            what == What::Server || (system.allows)(g, Allow::Coming)
        }
    })
}

#[cfg(all(test, unix))]
mod tests;
