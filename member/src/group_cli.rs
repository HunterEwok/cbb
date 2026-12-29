// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb leave, and what the commands about the group share.

use std::io::{BufRead, Write};

use crate::cli::usage;
use crate::control::{Header, Message, Status};
use crate::error::{Context, Error, Result};
use crate::{Global, flag, request};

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

/// cbb leave: this device leaves its group; with -close the main device
/// closes the group for every device and stays in it, so that those that
/// were off learn it. A main device that cannot close the group any more,
/// since the keys for it are gone, leaves it to the others, with
/// -without-closing.
pub(crate) fn leave(g: &Global, args: &[String]) -> Result<()> {
    let (mut yes, mut close, mut behind) = (false, false, false);
    for a in args {
        match flag(a) {
            Some("yes") => yes = true,
            Some("close") => close = true,
            Some("without-closing") => behind = true,
            _ => return Err(usage(LEAVE_USE)),
        }
    }
    if close && behind {
        return Err(usage(LEAVE_USE));
    }
    let st = status(g)?;
    if st.group.is_empty() {
        return Err(Error::msg(tr!("this device is in no group, so there is nothing to leave; cbb pair joins one")));
    }
    let closed = st.why.first().is_some_and(|r| r.code == "group_closed");
    if behind {
        if !yes {
            leave_behind(g, &st)?;
        }
    } else if !yes && closed {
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
    let sent = ask(g, Header { close: close && !closed, without_closing: behind, ..header("leave") });
    let left = match sent {
        Err(e) if close && e.details().starts_with(cbb_engine::cpb::disk::KEY_LOST) => {
            if yes {
                return Err(e.context(KEYS_GONE));
            }
            println!("{}\n", tr!("The key that closes the group is gone from this device for good."));
            leave_behind(g, &st)?;
            ask(g, Header { without_closing: true, ..header("leave") })?
        }
        sent => sent?,
    };
    if left.header.close {
        println!(
            "{}",
            tr!("The group is closed. Keep this device on until the others have all been on, then leave (cbb leave).")
        );
        return Ok(());
    }
    println!("{}", tr!("Left the group: cbb pair joins one."));
    crate::global_cli::follow(g, &crate::awaynet::Net::system(), None)
}

const LEAVE_USE: &str = "cbb leave [-close | -without-closing] [-yes]";

/// The main device cannot close its group any more: the window asks the
/// person whether to leave it to the others ([`crate::confirm::exit_code`]).
pub(crate) const KEYS_GONE: &str = cbb_core::en!(
    "the key that closes the group is gone from this device for good; cbb leave -without-closing leaves the group to the other devices, which do not hear of it"
);

/// Asks whether this device, the group's main one, leaves the group to the
/// others. With the recovery key the group can still go on, so that comes
/// first, unless the group says that nobody kept one.
fn leave_behind(g: &Global, st: &Status) -> Result<()> {
    if !st.notices.iter().any(|n| n["kind"] == "recovery_not_saved") {
        println!(
            "{}\n",
            tr!(
                "If you have the group's recovery key, use it first: with it, another device of the group becomes the main
one (cbb recovery), and the group goes on."
            )
        );
    }
    let others = ask(g, header("devices"))?.header.devices.into_iter().filter(|d| !d.this);
    confirm(&tr!(
        "If this device leaves now, the others do not hear of it. They keep the group, without a main device,
until you leave it on each of them: {}.
Leave the group without closing it? [y/N] ",
        others.map(|d| d.name).collect::<Vec<_>>().join(", ")
    ))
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
            vec![control::reply(Header { status: Some(Status::default()), ..Default::default() }, Vec::new())]
        });
        (g, asked)
    }

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(ToString::to_string).collect()
    }

    pub(crate) fn take(asked: &Asked) -> Vec<Header> {
        std::mem::take(&mut *asked.lock().unwrap())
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
