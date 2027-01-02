// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb pair: adds a device to the group on its main device, and joins a group
//! on a device in none. The service does both (service/pairing.rs); this
//! shows how far it is, and hands on what the person types.

use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

use zeroize::Zeroizing;

use crate::awaynet::Net;
use crate::cli::{hand_over, open_app_file, usage};
use crate::control::{Away, Header, Message, Process, op};
use crate::error::{Error, Result};
use crate::group_cli::{header, status};
use crate::invite_cli::{Joins, stop_on_interrupt, stopped};
use crate::{Global, flag, request};

/// What cbb pair takes.
fn pair_usage() -> &'static str {
    tr!("cbb pair [-code] [-app FILE]   on the main device or an admin: add a device; in no group: join one
       -code   type the code of the other device, and show none here
       cbb pair -invite FILE|- [-yes] [-app FILE]   in no group: join from another network with an invitation
       -yes    agree to reach the group over the internet, and ask nothing")
}

/// What of this system a device that joins changes outside its service.
pub(crate) struct System {
    /// What the service may reach.
    pub net: Net,
    /// [`crate::allows_here`].
    pub allows: Box<Allows>,
    /// [`crate::rights_stand`].
    pub rights: Box<dyn Fn(&Global) -> bool>,
}

/// Has the system allow it, and says whether all of it worked.
type Allows = dyn Fn(&Global, Allow) -> bool;

/// What the system allows beside what the service may reach.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Allow {
    /// Enter in the session, and the rights of every action: this device comes
    /// into a group, where the service turns them all on.
    Coming,
    /// The same with the rights of the actions that are on: it is in the group.
    Came,
    /// The rights of the actions that are on, alone.
    Rights,
}

impl System {
    pub fn this() -> System {
        System { net: Net::system(), allows: Box::new(crate::allows_here), rights: Box::new(crate::rights_stand) }
    }
}

pub(crate) fn pair(g: &Global, args: &[String]) -> Result<()> {
    pair_on(g, &System::this(), args)
}

fn pair_on(g: &Global, system: &System, args: &[String]) -> Result<()> {
    let (mut by_code, mut invite, mut yes, mut app) = (false, None, false, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match flag(a) {
            Some("code") => by_code = true,
            Some("invite") => invite = Some(it.next().ok_or_else(|| usage(pair_usage()))?),
            Some("yes") => yes = true,
            Some("app") => app = Some(it.next().ok_or_else(|| usage(pair_usage()))?),
            _ => return Err(usage(pair_usage())),
        }
    }
    if by_code && (invite.is_some() || app.is_some()) || yes && invite.is_none() {
        return Err(usage(pair_usage()));
    }
    let status = status(g)?;
    let in_group = !status.group.is_empty();
    if let Some(from) = invite {
        if in_group {
            return Err(Error::msg(tr!("this device is in a group already: leave it first (cbb leave)")));
        }
        return crate::invite_cli::join(g, &Joins { from, yes, app });
    }
    // A device that waits here for an answer goes before the next one. The apps
    // have no screen that says which admin forwarded it, so they do not get it.
    let request = if by_code || app.is_some() { "" } else { request_of(&status.notices) };
    if let Some(app) = app {
        // A window that cannot get the code needs no process.
        let file = open_app_file(Path::new(app))?;
        let begun = begin(g, in_group, "", request)?;
        hand_over(app, file, &begun.0).inspect_err(|_| close(g, &begun.0))?;
        // What a device that joins needs of the system takes the rights of this one.
        if !in_group && Pairing::new(g, lines_of_nobody(), std::io::stdout(), By::OwnCode).watches(begun) {
            return came_in(g, system).map(|_| ());
        }
        return Ok(());
    }
    if !in_group {
        println!("{}", all_on());
    }
    let typed = lines();
    let mut out = std::io::stdout();
    let first = if by_code {
        let _ = write!(out, "{}", asks_code(in_group)).and_then(|()| out.flush());
        typed.recv().map_err(|_| Error::msg(tr!("no code on standard input")))?
    } else {
        Zeroizing::default()
    };
    let by = if in_group { By::Code } else { By::OwnCode };
    // Or the main device would look for a device by the digits, and the new one wait
    // for it, until the service saw that nobody asks any more.
    stop_on_interrupt();
    let joined = Pairing::new(g, typed, out, by).run(&first, request)?;
    if stopped() {
        std::process::exit(130);
    }
    if !joined {
        println!("{}", tr!("Nothing changed."));
        std::process::exit(1);
    }
    if in_group { Ok(()) } else { came_in(g, system).map(|_| ()) }
}

/// What a person at a terminal reads before this device joins, as the apps show it.
pub(crate) fn all_on() -> &'static str {
    tr!("All devices in your group are yours, so this one allows everything from the start: your other devices can paste here and press Enter, and run quick actions such as restart and shut down. Sync over the internet is on too.
Turn off what you do not want: cbb paste-receive off, cbb action off, cbb global off.")
}

/// This device was in no group and is in one now, where the service turned everything
/// on. The session of the user who ran this presses Enter from now on too, and the
/// system lets the service reach the group's server. False when the first part did
/// not work, which was said.
pub(crate) fn came_in(g: &Global, system: &System) -> Result<bool> {
    let all = (system.allows)(g, Allow::Came);
    follow_group(g, &system.net)?;
    Ok(all)
}

/// The system lets the service reach the server of the group that it is in.
pub(crate) fn follow_group(g: &Global, net: &Net) -> Result<()> {
    if !net.confined() {
        return Ok(());
    }
    crate::global_cli::follow(g, net, server_heard(g)?.as_ref())
}

/// How sync over the internet stands. The group tells a new device where its
/// server is in the first moment.
pub(crate) fn server_heard(g: &Global) -> Result<Option<Away>> {
    let until = Instant::now() + SERVER_HEARD;
    loop {
        let away = status(g)?.away;
        if away.as_ref().is_none_or(|a| !a.on || !a.address.is_empty()) || Instant::now() > until {
            return Ok(away);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

const SERVER_HEARD: Duration = Duration::from_secs(10);

/// Nobody types anything while a window goes on with the joining.
pub(crate) fn lines_of_nobody() -> Receiver<Zeroizing<String>> {
    std::sync::mpsc::channel().1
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
pub(crate) fn lines() -> Receiver<Zeroizing<String>> {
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

pub(crate) fn stands(m: Message) -> Result<(String, Process)> {
    let p = serde_json::from_slice(&m.payload);
    Ok((m.header.code, p.map_err(|e| Error::with(tr!("the service sent no state"), e))?))
}

/// Lets go of the process; one that ended or is gone needs it no more.
fn close(g: &Global, code: &str) {
    let h = Header { code: code.into(), name: "close".into(), ..header(op::PROCESS) };
    let _ = request(g, &Message::new(h, Vec::new()));
}

/// How the new device comes.
#[derive(PartialEq, Eq)]
pub(crate) enum By {
    /// This device adds one that is near.
    Code,
    /// This device joins one that is near.
    OwnCode,
    /// This device invites one, whose invitation lies in this file.
    Invitation { file: String },
    /// This device has an invitation.
    Invited,
}

/// A device that joins, as the person at this one follows it.
pub(crate) struct Pairing<'a, W: Write> {
    g: &'a Global,
    typed: Receiver<Zeroizing<String>>,
    out: W,
    by: By,
    in_group: bool,
    /// The code on the screen.
    shown: String,
}

impl<'a, W: Write> Pairing<'a, W> {
    pub fn new(g: &'a Global, typed: Receiver<Zeroizing<String>>, out: W, by: By) -> Pairing<'a, W> {
        let in_group = matches!(by, By::Code | By::Invitation { .. });
        Pairing { g, typed, out, by, in_group, shown: String::new() }
    }

    /// Whether the device joined; the person may have said no.
    fn run(&mut self, first: &str, asks: &str) -> Result<bool> {
        let begun = begin(self.g, self.in_group, first, asks)?;
        self.goes_on(begun)
    }

    /// The same for a process that has begun.
    pub fn goes_on(&mut self, (mut code, mut p): (String, Process)) -> Result<bool> {
        let ends = self.follow(&mut code, &mut p);
        close(self.g, &code);
        ends
    }

    /// Waits until a joining that a window goes on with is over, and shows nothing.
    /// Whether this device is in a group then: the window lets go of the joining as soon
    /// as it sees the end, so this one may not see it.
    pub fn watches(&self, (code, mut p): (String, Process)) -> bool {
        while !matches!(p.state.as_str(), "done" | "closed") {
            // One that failed, or that the window left, is gone.
            let Ok(next) = self.process(&code, "watch", p.version) else { break };
            p = next;
        }
        p.state == "done" || status(self.g).is_ok_and(|s| !s.group.is_empty())
    }

    fn follow(&mut self, code: &mut String, p: &mut Process) -> Result<bool> {
        loop {
            match p.state.as_str() {
                "show" if matches!(self.by, By::Invitation { .. }) => self.sends(p),
                "show" => self.show(p),
                "connecting" if self.by == By::Invited => self.say(tr!("Reaching the group over the internet…")),
                "fingerprint" => {
                    self.say(tr!("The person who invited you is asked about this device now. Its fingerprint:"));
                    self.say(&format!("\n    {}\n", p.fingerprint));
                    self.say(tr!(
                        "Read it to them, for example over the telephone: they see the same one. Keep this running."
                    ));
                }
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
                    if !p.fingerprint.is_empty() {
                        self.say(tr!("Its fingerprint:"));
                        self.say(&format!("\n    {}\n", p.fingerprint));
                        self.say(tr!("The new device shows it too. If it shows another one, or none, somebody else has the invitation: answer no."));
                    }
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
                if stopped() {
                    return Ok(false);
                }
                match self.typed.try_recv() {
                    Ok(line) if p.state == "confirm" => match line.trim().to_lowercase().as_str() {
                        "y" | "yes" => *p = self.process(code, "yes", seen)?,
                        // A no uses up an invitation, so it has to be said.
                        "" if self.by != By::Code => {}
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
        if matches!(self.by, By::Invitation { .. } | By::Invited) {
            return Ok(());
        }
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

    /// What the person does with the invitation.
    fn sends(&mut self, p: &Process) {
        let By::Invitation { file } = &self.by else { return };
        let file = file.clone();
        let until = crate::cli::local_minute(i64::try_from(p.expires_ms).unwrap_or(i64::MAX));
        self.say(&tr!("The invitation is in the file {}, for one device, until {}.", file, until));
        self.say(tr!(
            "Send the file, or the text in it, only over a channel you trust: whoever has it can ask to join."
        ));
        if cbb_engine::cpb::read_invite(&p.invite).is_ok_and(|i| i.server.path.is_some()) {
            self.say(tr!(
                "The secret path of your group's own server is in it too: whoever has it can use that server."
            ));
        }
        self.say(&tr!("On the new device open Join with an invitation in the app, or run cbb pair -invite {}.", file));
        self.say(tr!("Keep this running: it asks you about the device. Ctrl+C cancels the invitation; its file is deleted when it ends."));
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
