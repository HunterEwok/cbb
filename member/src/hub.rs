// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! This computer as a hub of its group (docs/bus-group.md, "The hub"): the
//! person's setting, the address at which the others reach it, and the server
//! with the mailboxes, which runs apart from the service, as another user
//! where the installer made one and else as a second process of the same
//! `cbb` (docs/mailbox-hub.md).

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use cbb_api::v1 as api;
use cbb_core::cbor::{Value, decode};
use cbb_core::mailbox::address::{Address, Host};
use cbb_core::mailbox::frames::of;
use cbb_engine::error::{self, Details};
use cbb_mailbox::frames;
use serde::{Deserialize, Serialize};

use crate::error::{Context, Result};
use crate::files;

/// The command of `cbb` that is the server; only the service runs it.
pub const COMMAND: &str = "hub-server";
/// The port of a hub that has no other one.
pub const PORT: u16 = cbb_mailbox::settings::PORT;

/// The setting and the folder of the server, in the state folder.
const FILE: &str = "hub.json";
const FOLDER: &str = "hub";

/// The wait before the server starts again, at first and at most: each is
/// twice the one before it, until one ran for `HELD`.
const FIRST: Duration = Duration::from_secs(1);
const LONGEST: Duration = Duration::from_secs(300);
const HELD: Duration = Duration::from_secs(60);
/// How long a server may take to end once its input did.
const FAREWELL: Duration = Duration::from_secs(10);
/// The largest frame of the server.
const MOST: usize = 64 << 10;

/// What a second process gets of the service's environment: whether it says
/// the details of its errors.
const DEBUG: &str = "CBB_DEBUG";

/// The person's setting.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
struct Settings {
    /// On from the join: this computer is a hub while the way over the
    /// internet is on here.
    on: bool,
    /// Where the others reach it, `host:port`; empty for this computer's own
    /// public address.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    address: String,
    /// The port at its own public address; 0 for [`PORT`].
    #[serde(default, skip_serializing_if = "crate::control::is_default")]
    port: u16,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { on: true, address: String::new(), port: 0 }
    }
}

/// What the server is to do.
#[derive(Clone, Debug, PartialEq)]
struct Want {
    /// Where the others reach it, without its key.
    at: Address,
    entry: [u8; 32],
}

/// A running server: its input, its output, its log, and what ends it.
pub struct Process {
    pub input: Box<dyn Write + Send>,
    pub output: Box<dyn Read + Send>,
    pub log: Option<Box<dyn Read + Send>>,
    /// Waits until it ended, for as long at most, ends it if it did not, and
    /// says how it ended.
    pub end: Box<dyn FnOnce(Duration) -> String + Send>,
}

/// Starts a server, or connects to it.
pub type Run = Box<dyn Fn() -> std::io::Result<Process> + Send + Sync>;

/// How this computer runs the server.
pub struct Runs {
    pub run: Run,
    /// Has a server with a folder of its own empty it. None for one that
    /// runs as the service's user, in the folder of the service.
    pub erase: Option<Box<dyn Fn() -> std::io::Result<()> + Send + Sync>>,
}

/// What the hub tells the service, on the hub's thread.
pub enum News {
    /// The others reach the server at the first address, this computer at
    /// the second, and it takes the entry with this hash.
    Serving(Address, Box<Address>, [u8; 32]),
    /// [`Hub::error`] says something else.
    Error,
}

type Log = Arc<dyn Fn(&str) + Send + Sync>;
type Tell = Box<dyn Fn(News) + Send + Sync>;

#[derive(Default)]
struct State {
    settings: Settings,
    /// Why the setting could not be read, which leaves the hub off.
    broken: Option<api::Error>,
    /// The public address of this computer's own, at the last look.
    own: Option<Ipv4Addr>,
    entry: Option<[u8; 32]>,
    /// The server that runs says that the files of others are out of its
    /// reach.
    closed: bool,
    error: Option<api::Error>,
    /// Counts the threads with a server: an older one is to end.
    turn: u64,
    /// The thread with the server, and what tells it that something changed.
    runs: Option<(Sender<Event>, JoinHandle<()>)>,
    /// The one before it, while it ends.
    ends: Option<JoinHandle<()>>,
}

impl State {
    /// Where the others reach this computer.
    fn at(&self) -> Option<Address> {
        if !self.settings.address.is_empty() {
            return Address::typed(&self.settings.address).ok();
        }
        let port = if self.settings.port == 0 { PORT } else { self.settings.port };
        Some(Address { host: Host::Ip(self.own?.into()), port, path: None, key: None })
    }

    fn want(&self) -> Option<Want> {
        Some(Want { at: self.at()?, entry: self.entry? })
    }

    /// Has the thread look what changed.
    fn ring(&self) {
        if let Some((tell, _)) = &self.runs {
            // One that ended by a panic was reported there.
            let _ = tell.send(Event::Changed);
        }
    }

    fn serves(&self) -> bool {
        self.broken.is_none() && self.settings.on && self.at().is_some()
    }
}

struct Shared {
    dir: PathBuf,
    state: Mutex<State>,
    runs: Runs,
    log: Log,
    tell: Tell,
}

/// The hub on this computer.
pub struct Hub(Arc<Shared>);

impl Drop for Hub {
    fn drop(&mut self) {
        self.entry(None);
    }
}

fn no_address() -> api::Error {
    error::refused("hub/no_address", "This computer has no public address of its own: name the one that leads to it.")
}

impl Hub {
    /// Whether this system runs a hub's server.
    pub const RUNS: bool = true;

    pub fn new(state_dir: &Path, runs: Runs, log: Log, tell: Tell) -> Hub {
        let (settings, broken) = match load(state_dir) {
            Ok(s) => (s, None),
            Err(e) => {
                log(&cbb_core::said!("cbb: this computer is no hub: {}", e.for_log()));
                let said = error::failed("hub/settings", "The hub setting of this computer cannot be read.");
                (Settings::default(), Some(said.details(e.for_log())))
            }
        };
        let state = Mutex::new(State { settings, broken, ..State::default() });
        Hub(Arc::new(Shared { dir: state_dir.to_owned(), state, runs, log, tell }))
    }

    /// The person's setting.
    pub fn allowed(&self) -> bool {
        self.0.state().settings.on
    }

    /// Whether the server runs as a user of its own, who reads nothing of the
    /// service's.
    pub fn apart(&self) -> bool {
        self.0.runs.erase.is_some()
    }

    /// Whether the system keeps a server that is not apart from the files of
    /// the service.
    pub fn closed(&self) -> bool {
        self.0.state().closed
    }

    /// Whether this computer can serve its group, as the person set it.
    pub fn serves(&self) -> bool {
        self.0.state().serves()
    }

    /// The port on which it serves, or would once it is wanted.
    pub fn port(&self) -> Option<u16> {
        let s = self.0.state();
        s.at().filter(|_| s.serves()).map(|a| a.port)
    }

    /// Why it does not serve although it should.
    pub fn error(&self) -> Option<api::Error> {
        let s = self.0.state();
        s.broken.clone().or_else(|| s.error.clone())
    }

    /// Turns the setting on or off.
    pub fn allow(&self, on: bool) -> Result<()> {
        self.0.save(|s| s.on = on)
    }

    /// The person makes this computer a hub at an address of theirs or at its
    /// own, or ends that.
    pub fn serve(&self, a: &api::AwayServe) -> Result<(), api::Error> {
        let args = |why: &str| error::refused("api/args", why);
        let port = u16::try_from(a.port).map_err(|_| args("No such port."))?;
        let address = match a.addrs.as_slice() {
            [] => String::new(),
            [one] => match Address::typed(one) {
                Ok(at) if port == 0 || port == at.port => at.to_string(),
                Ok(_) => return Err(args("The port stands in the address already.")),
                Err(e) => return Err(args("The address of a hub is NAME:PORT or IP:PORT.").details(e.to_string())),
            },
            _ => return Err(args("A hub has one address.")),
        };
        let named = !address.is_empty() || port != 0;
        let next = {
            let s = self.0.state();
            let now = s.settings.clone();
            if !named || !a.on { Settings { on: a.on, ..now } } else { Settings { on: true, address, port } }
        };
        if a.on && next.address.is_empty() && self.0.state().own.is_none() {
            return Err(no_address());
        }
        self.0
            .save(|s| *s = next)
            .map_err(|e| files::not_kept("computer/save", "This computer could not keep the setting.", &e))
    }

    /// The public address of this computer's own is this one now. True when
    /// that changes where the others reach it.
    pub fn look(&self, own: Option<Ipv4Addr>) -> bool {
        let mut s = self.0.state();
        let before = s.at();
        s.own = own;
        let changed = s.at() != before;
        if changed {
            s.ring();
        }
        changed
    }

    /// The server has to take the entry with this hash; None ends it. It
    /// waits for nothing.
    pub fn entry(&self, entry: Option<[u8; 32]>) {
        let mut s = self.0.state();
        if s.entry == entry {
            return;
        }
        s.entry = entry;
        if entry.is_none() {
            // It ends by itself.
            s.ring();
            s.ends = s.runs.take().map(|(_, thread)| thread).or(s.ends.take());
            s.error = None;
            return;
        }
        if s.runs.is_some() {
            return s.ring();
        }
        s.turn = s.turn.wrapping_add(1);
        let (tell, events) = channel();
        let (me, own, turn, before) = (self.0.clone(), tell.clone(), s.turn, s.ends.take());
        let keep = move || {
            // It has the port until it is gone.
            before.map(JoinHandle::join);
            me.keep(turn, &own, &events);
        };
        match std::thread::Builder::new().name("cbb-hub".into()).spawn(keep) {
            Ok(thread) => s.runs = Some((tell, thread)),
            Err(e) => {
                s.error = Some(error::bug("hub/thread", e.to_string()));
                (self.0.log)(&cbb_core::said!("cbb: the hub's server did not start: {}", e));
            }
        }
    }

    /// Ends the server and erases what it kept for the group that is left.
    pub fn erase(&self) -> std::io::Result<()> {
        self.entry(None);
        let ends = self.0.state().ends.take();
        // A panic there was reported where it happened.
        ends.map(JoinHandle::join);
        if let Some(erase) = &self.0.runs.erase {
            erase()?;
        }
        let folder = self.0.dir.join(FOLDER);
        match cbb_mailbox::beside::empty(&folder) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        // It stays when the person's settings of the server are in it.
        let _ = std::fs::remove_dir(&folder);
        Ok(())
    }
}

fn load(dir: &Path) -> Result<Settings> {
    match std::fs::read(dir.join(FILE)) {
        Ok(b) => serde_json::from_slice(&b).context(FILE),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
        Err(e) => Err(e).context(cbb_core::en!("cannot read {}", dir.join(FILE).display())),
    }
}

/// What the thread with the server waits for. A server is known by its
/// number: news of one that ended say nothing.
enum Event {
    /// The entry or the address is another one now.
    Changed,
    Frame(u64, Vec<u8>),
    End(u64, Option<std::io::Error>),
}

/// How a server's run ended.
enum Ended {
    /// Nobody wants it any more.
    Over,
    /// It has to listen on another port.
    Moved,
    Broke(api::Error),
}

/// The frames of the page.
const START: u64 = 1;
const ENTRY: u64 = 2;
const READY: u64 = 3;
const TAKEN: u64 = 4;
const FAILED: u64 = 6;

/// The error in a frame of the server.
fn failed(v: &Value<'_>) -> api::Error {
    let of = |k| v.get(1).and_then(|e| e.get(k)).and_then(Value::as_text).unwrap_or_default();
    let what = error::failed("hub/server", "The server of this hub cannot run.");
    what.details([of(0), of(2), of(3)].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(": "))
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps the setting, and takes it over once it is kept.
    fn save(&self, change: impl FnOnce(&mut Settings)) -> Result<()> {
        let mut s = self.state();
        let mut next = s.settings.clone();
        change(&mut next);
        let mut b = serde_json::to_vec(&next).context(FILE)?;
        b.push(b'\n');
        files::write_atomic(&self.dir.join(FILE), &b, 0o600)?;
        s.settings = next;
        s.broken = None;
        s.ring();
        Ok(())
    }

    /// What the thread `turn` is to do; Err once it is over.
    fn want(&self, turn: u64) -> Result<Option<Want>, ()> {
        let s = self.state();
        if s.turn == turn && s.entry.is_some() { Ok(s.want()) } else { Err(()) }
    }

    /// Runs the server, and again after an error, until nobody wants it.
    fn keep(&self, turn: u64, own: &Sender<Event>, events: &Receiver<Event>) {
        let mut wait = FIRST;
        let mut number = 0;
        while let Ok(want) = self.want(turn) {
            let Some(want) = want else {
                // Without an address the group ends it soon.
                if events.recv().is_err() {
                    return;
                }
                continue;
            };
            let (since, at) = (Instant::now(), want.at.clone());
            number += 1;
            match self.once(turn, number, want, own, events) {
                Ended::Over => return,
                Ended::Moved => {
                    wait = FIRST;
                    continue;
                }
                Ended::Broke(e) => self.say(turn, Some(e)),
            }
            if since.elapsed() >= HELD {
                wait = FIRST;
            }
            let until = Instant::now() + wait;
            wait = wait.saturating_mul(2).min(LONGEST);
            // Another address may be the way out.
            while self.want(turn).is_ok_and(|w| w.is_some_and(|w| w.at == at)) {
                match events.recv_timeout(until.saturating_duration_since(Instant::now())) {
                    Err(RecvTimeoutError::Timeout) => break,
                    Err(RecvTimeoutError::Disconnected) => return,
                    Ok(_) => {}
                }
            }
        }
    }

    /// The error of the server is this one now.
    fn say(&self, turn: u64, e: Option<api::Error>) {
        {
            let mut s = self.state();
            if s.turn != turn || s.entry.is_none() || s.error == e {
                return;
            }
            s.error.clone_from(&e);
        }
        if let Some(e) = e {
            (self.log)(&cbb_core::said!("cbb: the hub: {}: {} ({})", e.code, e.message, e.details));
        }
        (self.tell)(News::Error);
    }

    /// One run of the server.
    fn once(&self, turn: u64, number: u64, want: Want, own: &Sender<Event>, events: &Receiver<Event>) -> Ended {
        let start = |e: std::io::Error| {
            Ended::Broke(error::failed("hub/server", "The server of this hub did not start.").details(e.to_string()))
        };
        let Process { mut input, output, log, end } = match (self.runs.run)() {
            Ok(p) => p,
            Err(e) => return start(e),
        };
        let ended = match self.listens(number, output, log, own) {
            Ok(()) => self.speak(turn, number, want, &mut input, events),
            Err(e) => start(e),
        };
        // It ends when its input does.
        drop(input);
        let how = end(FAREWELL);
        match ended {
            Ended::Broke(mut e) if e.details.is_empty() => {
                e.details = how;
                Ended::Broke(e)
            }
            e => e,
        }
    }

    /// The threads that hear the server, which end with its output.
    fn listens(
        &self,
        number: u64,
        mut output: Box<dyn Read + Send>,
        lines: Option<Box<dyn Read + Send>>,
        own: &Sender<Event>,
    ) -> std::io::Result<()> {
        if let Some(lines) = lines {
            let log = self.log.clone();
            let forward = move || {
                for line in BufReader::new(lines).lines().map_while(std::io::Result::ok) {
                    log(&cbb_core::said!("cbb: the hub: {}", line));
                }
            };
            std::thread::Builder::new().name("cbb-hub-log".into()).spawn(forward)?;
        }
        let tell = own.clone();
        let hear = move || {
            loop {
                let e = match frames::read(&mut output, MOST) {
                    Ok(Some(b)) => Event::Frame(number, b),
                    Ok(None) => Event::End(number, None),
                    Err(e) => Event::End(number, Some(e)),
                };
                let last = matches!(e, Event::End(..));
                if tell.send(e).is_err() || last {
                    return;
                }
            }
        };
        std::thread::Builder::new().name("cbb-hub-hears".into()).spawn(hear).map(drop)
    }

    /// Speaks with the server until one of the two ends it.
    fn speak(&self, turn: u64, number: u64, mut want: Want, input: &mut dyn Write, events: &Receiver<Event>) -> Ended {
        let stopped = || error::failed("hub/server", "The server of this hub stopped.");
        let folder = self.dir.join(FOLDER);
        let Some(folder) = folder.to_str() else {
            return Ended::Broke(stopped().details("the name of the state folder is no Unicode"));
        };
        let port = want.at.port;
        let listen = SocketAddr::from((std::net::Ipv6Addr::UNSPECIFIED, port)).to_string();
        let debug = u64::from(crate::error::show_details());
        let start = of(START, 4, |e| {
            e.uint(1).text(&listen).uint(2).text(folder).uint(4).bytes(&want.entry).uint(5).uint(debug)
        });
        // One that is gone already has its end come below, with the reason.
        let mut say = |b: Vec<u8>| drop(input.write_all(&b).and_then(|()| input.flush()));
        say(start);
        // The entries on their way to the server, the one that it holds, and
        // its key.
        let mut sent = VecDeque::from([want.entry]);
        let (mut holds, mut key) = (None, None);
        let mut broke: Option<api::Error> = None;
        loop {
            let Ok(event) = events.recv() else { return Ended::Over };
            let before = holds.zip(key).map(|_: ([u8; 32], [u8; 32])| want.at.clone());
            match event {
                Event::Changed => {
                    let next = match self.want(turn) {
                        Err(()) => return Ended::Over,
                        Ok(None) => continue,
                        Ok(Some(next)) => next,
                    };
                    if next.at.port != port {
                        return Ended::Moved;
                    }
                    if next.entry != want.entry {
                        say(of(ENTRY, 1, |e| e.uint(1).bytes(&next.entry)));
                        sent.push_back(next.entry);
                    }
                    want = next;
                    if before.as_ref() == Some(&want.at) {
                        continue;
                    }
                }
                Event::Frame(n, b) if n == number => {
                    let Ok(v) = decode(&b) else { continue };
                    match v.get(0).and_then(Value::as_uint) {
                        Some(READY) => {
                            key = v.get(2).and_then(Value::as_bytes).and_then(|k| k.try_into().ok());
                            holds = sent.pop_front();
                            self.state().closed = v.get(3).and_then(Value::as_uint) == Some(1);
                            self.say(turn, None);
                        }
                        Some(TAKEN) => holds = sent.pop_front().or(holds),
                        Some(FAILED) => {
                            broke = Some(failed(&v));
                            continue;
                        }
                        // How many mailboxes there are, once a minute.
                        _ => continue,
                    }
                }
                Event::End(n, why) if n == number => {
                    let why = why.map(|e| e.to_string()).unwrap_or_default();
                    return Ended::Broke(broke.unwrap_or_else(|| stopped().details(why)));
                }
                Event::Frame(..) | Event::End(..) => continue,
            }
            if let (Some(entry), Some(key)) = (holds, key) {
                let there = Address { key: Some(key), ..want.at.clone() };
                let here = Address { host: Host::Ip(IpAddr::V4(Ipv4Addr::LOCALHOST)), ..there.clone() };
                (self.tell)(News::Serving(there, here.into(), entry));
            }
        }
    }
}

/// How the service runs its server: the one that waits at `socket`, or
/// without one a second process.
#[cfg(not(test))]
pub fn server(socket: Option<PathBuf>) -> Runs {
    match socket {
        Some(at) => apart(at),
        None => Runs { run: beside(), erase: None },
    }
}

/// In the tests of the service this program is no `cbb`.
#[cfg(test)]
pub fn server(socket: Option<PathBuf>) -> Runs {
    socket.map_or_else(|| Runs { run: tests::inside(), erase: None }, apart)
}

/// The server of a user of its own, which waits at `socket`.
pub fn apart(socket: PathBuf) -> Runs {
    let at = socket.clone();
    Runs {
        run: Box::new(move || crate::hubserver::connect(&socket)),
        erase: Some(Box::new(move || crate::hubserver::erase(&at))),
    }
}

/// The server as a second process of this program.
#[cfg_attr(test, allow(dead_code, reason = "the tests of the program start it"))]
fn beside() -> Run {
    Box::new(|| {
        let mut c = Command::new(std::env::current_exe()?);
        c.arg(COMMAND).env_clear().stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        c.envs(std::env::var_os(DEBUG).map(|v| (DEBUG, v)));
        let mut child = c.spawn()?;
        let gone = || std::io::Error::other("the server has no pipes");
        let input = Box::new(child.stdin.take().ok_or_else(gone)?);
        let output = Box::new(child.stdout.take().ok_or_else(gone)?);
        let log = child.stderr.take().map(|e| Box::new(e) as Box<dyn Read + Send>);
        Ok(Process { input, output, log, end: Box::new(move |wait| end(child, wait)) })
    })
}

fn end(mut child: Child, wait: Duration) -> String {
    let until = Instant::now() + wait;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.to_string(),
            Ok(None) if Instant::now() < until => std::thread::sleep(Duration::from_millis(20)),
            Ok(None) => {
                let killed = child.kill().and_then(|()| child.wait());
                return killed.map_or_else(|e| e.to_string(), |_| "it did not end by itself".into());
            }
            Err(e) => return e.to_string(),
        }
    }
}

/// The first public IPv4 address of this computer's own network cards, a
/// router's to the internet among them. One behind a router has none, and an
/// IPv6 address says nothing of whether the router lets anybody in.
pub fn own_address() -> Option<Ipv4Addr> {
    let cards = if_addrs::get_if_addrs().unwrap_or_default().into_iter();
    cards.filter_map(|i| if let IpAddr::V4(a) = i.ip() { Some(a) } else { None }).filter(|a| is_public(*a)).min()
}

/// Whether the internet knows the way to `a` (the IANA registry of special
/// addresses).
fn is_public(a: Ipv4Addr) -> bool {
    let special = |net: [u8; 4], bits: u8| crate::networks::within(a.into(), Ipv4Addr::from(net).into(), bits);
    !(special([0, 0, 0, 0], 8)
        || special([10, 0, 0, 0], 8)
        || special([100, 64, 0, 0], 10)
        || special([127, 0, 0, 0], 8)
        || special([169, 254, 0, 0], 16)
        || special([172, 16, 0, 0], 12)
        || special([192, 0, 0, 0], 24)
        || special([192, 0, 2, 0], 24)
        || special([192, 88, 99, 0], 24)
        || special([192, 168, 0, 0], 16)
        || special([198, 18, 0, 0], 15)
        || special([198, 51, 100, 0], 24)
        || special([203, 0, 113, 0], 24)
        || special([224, 0, 0, 0], 3))
}

#[cfg(test)]
#[path = "hub/nowhere.rs"]
mod nowhere;
#[cfg(test)]
mod tests;
