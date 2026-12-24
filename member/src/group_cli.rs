// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The command line's commands that join a group, add a device to it, or
//! leave it: cbb pair, cbb invite and cbb leave. Each sends the service one
//! request and says what it answered.

use std::io::{BufRead, Write};

use crate::cli::usage;
use crate::control::{Header, Message, Status};
use crate::error::{Context, Error, Result};
use crate::hubport::Mode;
use crate::{Global, flag, request};

/// How long an invitation is valid by default, and at most.
const INVITE_LIFETIME_MS: i64 = 3_600_000;
const INVITE_MAX_MS: i64 = 24 * 3_600_000;

pub(crate) fn header(op: &str) -> Header {
    Header { op: op.into(), ..Default::default() }
}

pub(crate) fn ask(g: &Global, h: Header) -> Result<Message> {
    request(g, &Message::new(h, Vec::new()))
}

/// This device's status.
pub(crate) fn status(g: &Global) -> Result<Status> {
    ask(g, header("status"))?.header.status.ok_or_else(|| Error::msg(tr!("the service sent no status")))
}

/// Prints the question and reads whether the answer is yes; `cbb` ends with
/// exit code 1 when it is not, having said so.
pub(crate) fn confirm(question: &str) -> Result<()> {
    print!("{question}");
    std::io::stdout().flush().ok();
    let mut line = String::new();
    if std::io::stdin().lock().read_line(&mut line).context(tr!("cannot read the answer"))? == 0 {
        return Err(Error::msg(tr!("no answer on standard input")));
    }
    if matches!(line.trim().to_lowercase().as_str(), "y" | "yes") {
        return Ok(());
    }
    println!("{}", tr!("Nothing changed."));
    std::process::exit(1)
}

/// What cbb pair takes.
fn pair_usage() -> &'static str {
    tr!("cbb pair [-app FILE]   in a group: add a device; in no group: show this device's code
       cbb pair -code [ADDRESS:PORT]   in no group: join by the digits a group device shows
       cbb pair -invite FILE|- [-app FILE]   in no group: join from afar with an invitation")
}

/// cbb pair: adds a device to the group this one is in, or joins a group.
pub(crate) fn pair(g: &Global, args: &[String]) -> Result<()> {
    let (mut by, mut app) = (None, false);
    let mut it = args.iter().peekable();
    while let Some(a) = it.next() {
        match flag(a) {
            Some("code") if by.is_none() => {
                it.next_if(|a| !a.starts_with('-'));
                by = Some("code");
            }
            Some("invite") if by.is_none() => {
                it.next().ok_or_else(|| usage(pair_usage()))?;
                by = Some("invite");
            }
            Some("app") => {
                it.next().ok_or_else(|| usage(pair_usage()))?;
                app = true;
            }
            _ => return Err(usage(pair_usage())),
        }
    }
    if by == Some("code") && app {
        return Err(usage(pair_usage()));
    }
    let in_group = !status(g)?.group.is_empty();
    if in_group && by.is_some() {
        return Err(Error::msg(tr!("this device is in a group already: leave it first (cbb leave)")));
    }
    ask(g, header(if in_group { "pair" } else { "join" }))?;
    Ok(())
}

/// cbb invite: an invitation for a device far from here.
pub(crate) fn invite(g: &Global, args: &[String]) -> Result<()> {
    fn use_text() -> &'static str {
        tr!("cbb invite [-for DURATION] [-o FILE | -app FILE -answers FILE] [-hub DEVICE]   (valid for up to 24h)")
    }
    let (mut valid, mut hub, mut app, mut answers) = (INVITE_LIFETIME_MS, String::new(), false, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = || it.next().ok_or_else(|| usage(use_text()));
        match flag(a) {
            Some("for") => valid = crate::go_duration_ms(value()?).ok_or_else(|| usage(use_text()))?,
            Some("o") => drop(value()?),
            Some("hub") => hub = value()?.clone(),
            Some("app") => app = value().map(|_| true)?,
            Some("answers") => answers = value().map(|_| true)?,
            _ => return Err(usage(use_text())),
        }
    }
    if !(1..=INVITE_MAX_MS).contains(&valid) || app != answers {
        return Err(usage(use_text()));
    }
    ask(g, Header { expires: valid / 1000, device: hub, ..header("invite") })?;
    Ok(())
}

/// cbb leave: this device leaves its group; with -close the main device
/// closes the group for every device and stays in it, so that those that
/// were off learn it.
pub(crate) fn leave(g: &Global, args: &[String]) -> Result<()> {
    let (mut yes, mut close) = (false, false);
    for a in args {
        match flag(a) {
            Some("yes") => yes = true,
            Some("close") => close = true,
            _ => return Err(usage("cbb leave [-close] [-yes]")),
        }
    }
    let st = status(g)?;
    if st.group.is_empty() {
        return Err(Error::msg(tr!("this device is in no group, so there is nothing to leave; cbb pair joins one")));
    }
    let closed = st.why.first().is_some_and(|r| r.code == "group_closed");
    if !yes && closed {
        confirm(tr!("The group is closed. Devices that were off learn it only from this device: once it leaves, they
do not. Its keys and the group's files here are deleted, remote paste and the quick actions are
turned off, and the rest of the settings stay.
Leave the group? [y/N] "))?;
    } else if !yes {
        let (me, others): (Vec<_>, Vec<_>) =
            ask(g, header("devices"))?.header.devices.into_iter().partition(|d| d.this);
        let main = me.iter().any(|d| d.root);
        if main && !others.is_empty() {
            let names: Vec<_> = others.into_iter().map(|d| d.name).collect();
            confirm(&tr!(
                "This is the group's main device, so the group ends for every device: {}.
Devices that are on erase it now, those that are off when they next reach this device. This
cannot be undone. This device stays in the closed group until you leave it.
Close the group? [y/N] ",
                names.join(", ")
            ))?;
            close = true;
        } else if main || !close {
            confirm(tr!("This device leaves its group: its keys and the group's files here are deleted, remote paste
and the quick actions are turned off, and the rest of the settings stay. It can then join this
group again or another one (cbb pair).
Leave the group? [y/N] "))?;
        }
    }
    if ask(g, Header { close: close && !closed, ..header("leave") })?.header.close {
        println!(
            "{}",
            tr!("The group is closed. Keep this device on until the others have all been on, then leave (cbb leave).")
        );
        return Ok(());
    }
    println!("{}", tr!("Left the group: cbb pair joins one."));
    crate::global_cli::follow(g, &crate::awaynet::Net::system(), None, Mode::No)
}

#[cfg(all(test, unix))]
pub(crate) mod tests {
    use super::*;
    use crate::cli::is_usage;
    use crate::control;
    use crate::tests::fake_service;
    use std::sync::{Arc, Mutex};

    pub(crate) type Asked = Arc<Mutex<Vec<Header>>>;

    /// A service of a device in the group `group`, or in none, and the
    /// requests it got but those for its status.
    pub(crate) fn service(name: &str, group: &'static str) -> (Global, Asked) {
        let asked = Asked::default();
        let seen = asked.clone();
        let g = fake_service(name, move |m| {
            if m.header.op == "status" {
                let s = Status { group: group.into(), ..Default::default() };
                return vec![control::reply(Header { status: Some(s), ..Default::default() }, Vec::new())];
            }
            seen.lock().unwrap().push(m.header.clone());
            let s = Status { hub_allow: m.header.name == "on", ..Default::default() };
            vec![control::reply(Header { status: Some(s), ..Default::default() }, Vec::new())]
        });
        (g, asked)
    }

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(ToString::to_string).collect()
    }

    pub(crate) fn take(asked: &Asked) -> Vec<Header> {
        std::mem::take(&mut *asked.lock().unwrap())
    }

    /// cbb pair adds a device where this one is in a group, and joins one
    /// where it is not, each way its usage names; cbb invite asks for the
    /// invitation with its time and hub.
    #[test]
    fn pair_and_invite_ask_the_service_what_their_usage_says() {
        let (g, asked) = service("group-cli-in", "home");
        for ok in [&[][..], &["-app", "window.json"]] {
            pair(&g, &args(ok)).unwrap();
            assert_eq!(take(&asked).pop().unwrap().op, "pair", "{ok:?}");
        }
        let e = pair(&g, &args(&["-code"])).unwrap_err();
        assert!(e.message().contains("in a group"), "{}", e.message());
        invite(&g, &args(&["-for", "2h", "-hub", "nas"])).unwrap();
        invite(&g, &args(&["-app", "a.json", "-answers", "b.json"])).unwrap();
        let sent: Vec<_> = take(&asked).into_iter().map(|h| (h.op, h.expires, h.device)).collect();
        assert_eq!(sent, [("invite".into(), 7200, "nas".into()), ("invite".into(), 3600, String::new())]);
        for bad in [&["-for", "25h"][..], &["-for", "0s"], &["-for"], &["-app", "a"], &["-answers", "a"], &["x"]] {
            assert!(invite(&g, &args(bad)).is_err_and(|e| is_usage(&e)), "{bad:?}");
        }
        std::fs::remove_dir_all(&g.state).unwrap();

        let (g, asked) = service("group-cli-out", "");
        for ok in [
            &[][..],
            &["-app", "code.json"],
            &["-code"],
            &["-code", "192.168.0.5:8764"],
            &["-invite", "-"],
            &["-invite", "cbb.cbbinvite", "-app", "join.json"],
        ] {
            pair(&g, &args(ok)).unwrap();
            assert_eq!(take(&asked).pop().unwrap().op, "join", "{ok:?}");
        }
        for bad in [&["-invite"][..], &["-app"], &["-code", "-app", "x"], &["-code", "-invite", "-"], &["x"]] {
            assert!(pair(&g, &args(bad)).is_err_and(|e| is_usage(&e)), "{bad:?}");
        }
        assert!(take(&asked).is_empty(), "a wrong use asks the service nothing");
        std::fs::remove_dir_all(&g.state).unwrap();
    }

    /// cbb leave asks the service to leave, with -close for the main
    /// device; in no group there is nothing to leave.
    #[test]
    fn leave_goes_through_the_service() {
        let (g, asked) = service("group-cli-leave", "home");
        leave(&g, &args(&["-yes"])).unwrap();
        leave(&g, &args(&["-close", "-yes"])).unwrap();
        let sent: Vec<_> = take(&asked).into_iter().map(|h| (h.op, h.close)).collect();
        assert_eq!(sent, [("leave".to_string(), false), ("leave".into(), true)]);
        assert!(leave(&g, &args(&["-no"])).is_err_and(|e| is_usage(&e)));
        std::fs::remove_dir_all(&g.state).unwrap();

        let (g, asked) = service("group-cli-nothing", "");
        let e = leave(&g, &args(&["-yes"])).unwrap_err();
        assert!(e.message().contains("nothing to leave"), "{}", e.message());
        assert!(take(&asked).is_empty());
        std::fs::remove_dir_all(&g.state).unwrap();
    }
}
