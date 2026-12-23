// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The command line's commands that join a group, add a device to it, leave
//! it, or set its way over the internet: cbb pair, cbb invite, cbb leave and
//! cbb global. Each sends the service one request and says what it answered.

use std::io::{BufRead, Write};

use crate::cli::usage;
use crate::control::{Header, Message, Status};
use crate::error::{Context, Error, Result};
use crate::{Global, flag, request};

/// How long an invitation is valid by default, and at most.
const INVITE_LIFETIME_MS: i64 = 3_600_000;
const INVITE_MAX_MS: i64 = 24 * 3_600_000;

fn header(op: &str) -> Header {
    Header { op: op.into(), ..Default::default() }
}

fn ask(g: &Global, h: Header) -> Result<Message> {
    request(g, &Message::new(h, Vec::new()))
}

/// This device's status.
fn status(g: &Global) -> Result<Status> {
    ask(g, header("status"))?.header.status.ok_or_else(|| Error::msg(tr!("the service sent no status")))
}

/// Prints the question and reads whether the answer is yes; `cbb` ends with
/// exit code 1 when it is not, having said so.
fn confirm(question: &str) -> Result<()> {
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

/// cbb leave: this device leaves its group; with -force the group's root
/// removes every other device first.
pub(crate) fn leave(g: &Global, args: &[String]) -> Result<()> {
    let (mut yes, mut force) = (false, false);
    for a in args {
        match flag(a) {
            Some("yes") => yes = true,
            Some("force") => force = true,
            _ => return Err(usage("cbb leave [-force] [-yes]")),
        }
    }
    if status(g)?.group.is_empty() {
        return Err(Error::msg(tr!("this device is in no group, so there is nothing to leave; cbb pair joins one")));
    }
    if !yes {
        confirm(tr!("This device leaves its group: its keys and the group's files here are deleted, remote paste
and the quick actions are turned off, and the rest of the settings stay. It can then join this
group again or another one (cbb pair).
Leave the group? [y/N] "))?;
    }
    ask(g, Header { force, ..header("leave") })?;
    println!("{}", tr!("Left the group: cbb pair joins one."));
    Ok(())
}

/// What cbb global takes.
fn global_usage() -> &'static str {
    tr!("cbb global                     show sync over the internet
       cbb global on [-yes]           turn it on here
       cbb global off [-on DEVICE]    turn it off here, or on another device
       cbb global hub [-on DEVICE [-forward-only]] [ADDRESS:PORT...]
                                      make this computer, or DEVICE, a hub of the group;
                                      -forward-only: it passes the copies on and reads none
       cbb global hub off [-on DEVICE] [-yes]
                                      stop being a hub, or make DEVICE stop
       cbb global hub allow [on|off]  show or set whether this computer may be a hub
       cbb global hubs DEVICE...      the group's main hubs, in the order they serve
       cbb global move DEVICE         make DEVICE the hub in this one's place
       cbb global relay ADDRESS:PORT|off
                                      meet the group's other devices at a relay, or at none")
}

/// What follows a verb of cbb global: the device of -on, the flags given,
/// and the other arguments.
struct Rest<'a> {
    device: String,
    flags: Vec<&'a str>,
    names: Vec<String>,
}

impl<'a> Rest<'a> {
    /// Reads args, whose flags without a value are among `flags`; -on takes
    /// one only where `on` says so.
    fn parse(args: &'a [String], on: bool, flags: &[&str]) -> Result<Rest<'a>> {
        let mut r = Rest { device: String::new(), flags: Vec::new(), names: Vec::new() };
        let mut it = args.iter();
        while let Some(a) = it.next() {
            match flag(a) {
                Some("on") if on => r.device = it.next().cloned().ok_or_else(|| usage(global_usage()))?,
                Some(f) if flags.contains(&f) => r.flags.push(f),
                Some(_) => return Err(usage(global_usage())),
                None => r.names.push(a.clone()),
            }
        }
        Ok(r)
    }

    fn has(&self, f: &str) -> bool {
        self.flags.contains(&f)
    }

    /// The usage unless as many other arguments follow as `n` says.
    fn exactly(self, n: usize) -> Result<Rest<'a>> {
        if self.names.len() == n { Ok(self) } else { Err(usage(global_usage())) }
    }
}

/// cbb global: sync over the internet.
pub(crate) fn global(g: &Global, args: &[String]) -> Result<()> {
    let Some((verb, rest)) = args.split_first() else {
        if status(g)?.group.is_empty() {
            return Err(Error::msg(tr!("this device is in no group")));
        }
        print!("{}", crate::status_text::away_line());
        return Ok(());
    };
    let away = |name: &str| Header { name: name.into(), ..header("away") };
    let h = match (verb.as_str(), rest.first().map(String::as_str)) {
        ("on", _) => {
            let r = Rest::parse(rest, false, &["yes"])?.exactly(0)?;
            if !r.has("yes") {
                confirm(tr!("Sync over the internet lets this device reach the group from the internet, with the
clipboard encrypted end to end. Turn it on? [y/N] "))?;
            }
            Header { consent: true, ..away("on") }
        }
        ("off", _) => Header { device: Rest::parse(rest, true, &[])?.exactly(0)?.device, ..away("off") },
        ("hub", Some("allow")) => return hub_allow(g, &rest[1..]),
        ("hub", Some("off")) => {
            let r = Rest::parse(&rest[1..], true, &["yes"])?.exactly(0)?;
            Header { force: r.has("yes"), device: r.device, ..away("hub-off") }
        }
        ("hub", _) => {
            let r = Rest::parse(rest, true, &["forward-only"])?;
            if r.has("forward-only") && r.device.is_empty() {
                return Err(usage(tr!(
                    "-forward-only goes with -on DEVICE: an admin makes another computer such a hub"
                )));
            }
            Header { forward_only: r.has("forward-only"), device: r.device, addrs: r.names, ..away("hub") }
        }
        ("move", _) => {
            let mut r = Rest::parse(rest, false, &[])?.exactly(1)?;
            Header { device: r.names.remove(0), ..away("move") }
        }
        ("relay", Some("off")) if rest.len() == 1 => away("relay"),
        ("relay", _) => Header { relays: Rest::parse(rest, false, &[])?.exactly(1)?.names, ..away("relay") },
        ("hubs", _) => return crate::cli::hubs(g, rest),
        _ => return Err(usage(global_usage())),
    };
    ask(g, h).map(|_| ())
}

/// cbb global hub allow: whether this computer may be one of the group's
/// hubs.
fn hub_allow(g: &Global, args: &[String]) -> Result<()> {
    let name = match args {
        [] => "",
        [v] if v == "on" || v == "off" => v,
        _ => return Err(usage(global_usage())),
    };
    let on = ask(g, Header { name: name.into(), ..header("hub_allow") })?.header.status.is_some_and(|s| s.hub_allow);
    println!(
        "{}",
        if on {
            tr!(
                "The Hub setting is on: this computer is one of the group's hubs while sync over the internet is on here."
            )
        } else {
            tr!("The Hub setting is off: this computer is no hub of the group.")
        }
    );
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::cli::is_usage;
    use crate::control;
    use crate::tests::fake_service;
    use std::sync::{Arc, Mutex};

    type Asked = Arc<Mutex<Vec<Header>>>;

    /// A service of a device in the group `group`, or in none, and the
    /// requests it got but those for its status.
    fn service(name: &str, group: &'static str) -> (Global, Asked) {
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

    fn take(asked: &Asked) -> Vec<Header> {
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

    /// cbb leave asks the service to leave, with -force for the group's
    /// root; in no group there is nothing to leave.
    #[test]
    fn leave_goes_through_the_service() {
        let (g, asked) = service("group-cli-leave", "home");
        leave(&g, &args(&["-yes"])).unwrap();
        leave(&g, &args(&["-force", "-yes"])).unwrap();
        let sent: Vec<_> = take(&asked).into_iter().map(|h| (h.op, h.force)).collect();
        assert_eq!(sent, [("leave".to_string(), false), ("leave".into(), true)]);
        assert!(leave(&g, &args(&["-no"])).is_err_and(|e| is_usage(&e)));
        std::fs::remove_dir_all(&g.state).unwrap();

        let (g, asked) = service("group-cli-nothing", "");
        let e = leave(&g, &args(&["-yes"])).unwrap_err();
        assert!(e.message().contains("nothing to leave"), "{}", e.message());
        assert!(take(&asked).is_empty());
        std::fs::remove_dir_all(&g.state).unwrap();
    }

    /// Each form of cbb global sends the one request that it names.
    #[test]
    fn global_asks_the_service_what_its_usage_says() {
        let (g, asked) = service("group-cli-global", "home");
        global(&g, &[]).unwrap();
        assert!(take(&asked).is_empty());
        for (line, want) in [
            ("on -yes", Header { name: "on".into(), consent: true, ..header("away") }),
            ("off", Header { name: "off".into(), ..header("away") }),
            ("off -on pi", Header { name: "off".into(), device: "pi".into(), ..header("away") }),
            ("hub", Header { name: "hub".into(), ..header("away") }),
            (
                "hub 203.0.113.9:8764",
                Header { name: "hub".into(), addrs: vec!["203.0.113.9:8764".into()], ..header("away") },
            ),
            (
                "hub -on nas -forward-only",
                Header { name: "hub".into(), device: "nas".into(), forward_only: true, ..header("away") },
            ),
            (
                "hub off -on nas -yes",
                Header { name: "hub-off".into(), device: "nas".into(), force: true, ..header("away") },
            ),
            ("hub allow", header("hub_allow")),
            ("hub allow on", Header { name: "on".into(), ..header("hub_allow") }),
            ("hubs nas pi", Header { hubs: vec!["nas".into(), "pi".into()], ..header("hubs") }),
            ("move nas", Header { name: "move".into(), device: "nas".into(), ..header("away") }),
            ("relay off", Header { name: "relay".into(), ..header("away") }),
            (
                "relay 203.0.113.9:8765",
                Header { name: "relay".into(), relays: vec!["203.0.113.9:8765".into()], ..header("away") },
            ),
        ] {
            let words: Vec<String> = line.split(' ').map(str::to_string).collect();
            global(&g, &words).unwrap();
            let sent = take(&asked);
            assert_eq!(sent.len(), 1, "{line}");
            assert_eq!(serde_json::to_value(&sent[0]).unwrap(), serde_json::to_value(&want).unwrap(), "{line}");
        }
        for bad in [
            "sideways",
            "on now",
            "off -yes",
            "hub -forward-only",
            "hub -on",
            "hub allow maybe",
            "hub off x",
            "move",
            "move a b",
            "relay",
            "relay a b",
            "hubs",
        ] {
            let words: Vec<String> = bad.split(' ').map(str::to_string).collect();
            assert!(global(&g, &words).is_err_and(|e| is_usage(&e)), "{bad}");
        }
        assert!(take(&asked).is_empty(), "a wrong use asks the service nothing");
        std::fs::remove_dir_all(&g.state).unwrap();
        let (g, _) = service("group-cli-global-none", "");
        assert!(global(&g, &[]).unwrap_err().message().contains("in no group"));
        std::fs::remove_dir_all(&g.state).unwrap();
    }
}
