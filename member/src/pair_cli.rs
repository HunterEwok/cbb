// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb pair: adds a device to the group on its main device, and joins a group
//! on a device in none. The service does both (service/pairing.rs); this
//! shows how far it is, and hands on what the person types.

use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::mpsc::{Receiver, TryRecvError};

use zeroize::Zeroizing;

use crate::cli::{hand_over, open_app_file, usage};
use crate::control::{Header, Message, Process, op};
use crate::error::{Error, Result};
use crate::group_cli::{header, status};
use crate::{Global, flag, request};

/// What cbb pair takes.
fn pair_usage() -> &'static str {
    tr!("cbb pair [-code] [-app FILE]   on the main device or an admin: add a device; in no group: join one
       -code   type the code of the other device, and show none here
       cbb pair -invite FILE|- [-app FILE]   in no group: join from afar with an invitation")
}

pub(crate) fn pair(g: &Global, args: &[String]) -> Result<()> {
    let (mut by_code, mut invite, mut app) = (false, false, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match flag(a) {
            Some("code") => by_code = true,
            Some("invite") => invite = it.next().map(|_| true).ok_or_else(|| usage(pair_usage()))?,
            Some("app") => app = Some(it.next().ok_or_else(|| usage(pair_usage()))?),
            _ => return Err(usage(pair_usage())),
        }
    }
    if by_code && (invite || app.is_some()) {
        return Err(usage(pair_usage()));
    }
    let status = status(g)?;
    let in_group = !status.group.is_empty();
    if in_group && invite {
        return Err(Error::msg(tr!("this device is in a group already: leave it first (cbb leave)")));
    }
    if invite {
        return request(g, &Message::new(Header { kind: "invite".into(), ..header("join") }, Vec::new())).map(drop);
    }
    // A device that waits here for an answer goes before the next one. The apps
    // have no screen that says which admin forwarded it, so they do not get it.
    let request = if by_code || app.is_some() { "" } else { request_of(&status.notices) };
    if let Some(app) = app {
        // A window that cannot get the code needs no process.
        let file = open_app_file(Path::new(app))?;
        let code = begin(g, in_group, "", request)?.0;
        return hand_over(app, file, &code).inspect_err(|_| close(g, &code));
    }
    let typed = lines();
    let mut out = std::io::stdout();
    let first = if by_code {
        let _ = write!(out, "{}", asks_code(in_group)).and_then(|()| out.flush());
        typed.recv().map_err(|_| Error::msg(tr!("no code on standard input")))?
    } else {
        Zeroizing::default()
    };
    let joined = Pairing { g, typed, out, in_group, shown: String::new() }.run(&first, request)?;
    if !joined {
        println!("{}", tr!("Nothing changed."));
        std::process::exit(1);
    }
    Ok(())
}

/// The request of a device whose code an admin brought to this main device.
fn request_of(notices: &[serde_json::Value]) -> &str {
    let asks = notices.iter().find(|n| n["kind"] == "asks_to_join");
    asks.and_then(|n| n["args"]["request"].as_str()).unwrap_or_default()
}

fn asks_code(in_group: bool) -> &'static str {
    if in_group {
        tr!("Type the digits that the new device shows, or its code, then press Enter: ")
    } else {
        tr!("Type the code that the group's main device shows (cbb://…), then press Enter: ")
    }
}

/// What the new device says about itself: its own word, which nothing checks.
fn says(p: &Process) -> String {
    let kind = match p.kind.as_str() {
        "computer" => tr!("Computer"),
        "phone" => tr!("Phone"),
        "watch" => tr!("Watch"),
        "board" => tr!("Board"),
        _ => tr!("Kind unknown"),
    };
    let keys = match p.store.as_str() {
        "file" => tr!("Keys in a file"),
        "hardware" => tr!("Keys in hardware"),
        _ => tr!("Key location unknown"),
    };
    tr!("The device says: {} · {}", kind, keys)
}

/// The lines that come on standard input, until its end.
fn lines() -> Receiver<Zeroizing<String>> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line.map(Zeroizing::new) else { return };
            if tx.send(line).is_err() {
                return;
            }
        }
    });
    rx
}

/// Begins to add the device whose digits or code were `typed`, or to join by
/// that code; with none, this device shows its own, or answers `asks`, the
/// request of a new device.
fn begin(g: &Global, in_group: bool, typed: &str, asks: &str) -> Result<(String, Process)> {
    let h = Header { code: asks.into(), ..header(if in_group { "pair" } else { "join" }) };
    stands(request(g, &Message::new(h, typed.into()))?)
}

fn stands(m: Message) -> Result<(String, Process)> {
    let p = serde_json::from_slice(&m.payload);
    Ok((m.header.code, p.map_err(|e| Error::with(tr!("the service sent no state"), e))?))
}

/// Lets go of the process; one that ended or is gone needs it no more.
fn close(g: &Global, code: &str) {
    let h = Header { code: code.into(), name: "close".into(), ..header(op::PROCESS) };
    let _ = request(g, &Message::new(h, Vec::new()));
}

/// A device that joins, as the person at this one follows it.
struct Pairing<'a, W: Write> {
    g: &'a Global,
    typed: Receiver<Zeroizing<String>>,
    out: W,
    in_group: bool,
    /// The code on the screen.
    shown: String,
}

impl<W: Write> Pairing<'_, W> {
    /// Whether the device joined; the person may have said no.
    fn run(&mut self, first: &str, asks: &str) -> Result<bool> {
        let (mut code, mut p) = begin(self.g, self.in_group, first, asks)?;
        let ends = self.follow(&mut code, &mut p);
        close(self.g, &code);
        ends
    }

    fn follow(&mut self, code: &mut String, p: &mut Process) -> Result<bool> {
        loop {
            match p.state.as_str() {
                "show" => self.show(p),
                "connecting" if p.name.is_empty() => self.say(tr!("Looking for the other device…")),
                "connecting" => self.say(&tr!("Adding {}…", p.name)),
                "code" => self.ask(asks_code(true)),
                "waits" => self.say(&tr!("Open CBB on {}.", p.main)),
                "looks" => self.say(&tr!("{} is looking for the new device…", p.main)),
                "asks" => self.say(&tr!("Confirm {} on {}.", p.name, p.main)),
                "asked" => self.say(tr!("The main device found this one. Confirm it there.")),
                "failed" => {
                    let why = crate::l10n::translate(&p.error);
                    self.say(&why);
                    self.ask(asks_code(self.in_group));
                }
                "confirm" => {
                    // What was typed before the question is no answer to it.
                    while self.typed.try_recv().is_ok() {}
                    if !p.by.is_empty() {
                        self.say(&tr!("Forwarded by {}", p.by));
                    }
                    if p.then_alone {
                        self.say(&tr!(
                            "After your yes, the devices that {} adds next come in without a question here (cbb admin).",
                            p.by
                        ));
                    }
                    self.say(&says(p));
                    self.ask(&tr!("Add {} to the group? [y/N] ", p.name));
                }
                "done" if self.in_group => {
                    self.say(&tr!("{} is in the group.", p.name));
                    return Ok(true);
                }
                "done" => {
                    self.say(tr!("This device is in the group now (cbb status)."));
                    return Ok(true);
                }
                "closed" => return Err(Error::msg(tr!("another program began to add a device, or to join a group"))),
                s => return Err(Error::msg(tr!("the service sent a state this cbb does not know: {}", s))),
            }
            let (seen, of) = (p.version, code.clone());
            while p.version == seen && *code == of {
                match self.typed.try_recv() {
                    Ok(line) if p.state == "confirm" => match line.trim().to_lowercase().as_str() {
                        "y" | "yes" => *p = self.process(code, "yes", seen)?,
                        "" | "n" | "no" => return self.process(code, "no", seen).map(|_| false),
                        _ => self.ask(&tr!("Add {} to the group? [y/N] ", p.name)),
                    },
                    Ok(line) => self.typed(&line, code, p)?,
                    Err(TryRecvError::Disconnected) if p.state == "confirm" => {
                        return Err(Error::msg(tr!("no answer on standard input")));
                    }
                    // It asks also while the person thinks: a process that
                    // nobody asks about ends.
                    Err(_) => *p = self.process(code, "next", seen)?,
                }
            }
        }
    }

    /// What the person typed while the process goes on: the code of the other
    /// device, or the wish for other digits.
    fn typed(&mut self, line: &str, code: &mut String, p: &mut Process) -> Result<()> {
        let line = line.trim();
        if !self.in_group && !line.contains("://") {
            if p.state == "show" {
                *p = self.process(code, "digits", p.version)?;
            }
            return Ok(());
        }
        // The main device has the code already.
        let carried = matches!(p.state.as_str(), "waits" | "looks");
        if line.is_empty() || !p.name.is_empty() || carried {
            return Ok(());
        }
        let h = Header { code: code.clone(), name: "typed".into(), ..header(op::PROCESS) };
        // Another process takes the place of this one.
        (*code, *p) = stands(request(self.g, &Message::new(h, line.into()))?)?;
        Ok(())
    }

    fn process(&self, code: &str, name: &str, seq: u64) -> Result<Process> {
        let h = Header { code: code.into(), name: name.into(), seq, ..header(op::PROCESS) };
        Ok(stands(request(self.g, &Message::new(h, Vec::new()))?)?.1)
    }

    fn show(&mut self, p: &Process) {
        // Other digits come with the same code.
        if self.shown != p.qr {
            let _ = write!(self.out, "\n{}", crate::qr(&p.qr));
            self.say(&p.qr);
            if !p.strange.is_empty() {
                self.say(&tr!(
                    "This computer is on a network that is none of the group's ({}). New devices there cannot find it.",
                    p.strange.join(", ")
                ));
                self.say(tr!("If you trust this network, run sudo cbb network, then cbb pair again."));
            }
            p.qr.clone_into(&mut self.shown);
        }
        if self.in_group {
            self.say(tr!("Scan this code with the new device."));
            self.ask(tr!("If the new device shows digits, type them here and press Enter: "));
            return;
        }
        if p.error.is_empty() {
            let (a, b) = p.digits.split_at_checked(4).unwrap_or((&p.digits, ""));
            self.say(tr!("On the group's main device, add a device: scan this code there, or type these digits:"));
            self.say(&format!("\n    {a} {b}\n"));
        } else {
            let why = crate::l10n::translate(&p.error);
            self.say(&why);
        }
        self.say(tr!("Press Enter for new digits."));
    }

    fn say(&mut self, line: &str) {
        let _ = writeln!(self.out, "{line}");
    }

    /// Prints the question; the answer goes on its line.
    fn ask(&mut self, question: &str) {
        let _ = write!(self.out, "{question}").and_then(|()| self.out.flush());
    }
}

#[cfg(all(test, unix))]
mod tests;
