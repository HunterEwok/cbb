// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The group on a thread of its own. The bus belongs to one thread at a
//! time, so that thread alone holds the device ([`Member`]); the others hand
//! it what to do and wait for the answer. Between two askings it sleeps
//! until the device is due or its transport wakes it.

use std::net::SocketAddr;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use cbb_api::v1 as api;
use cbb_core::bus::clip::Times;
use cbb_core::bus::group::Meet;
use cbb_core::bus::local::Time;
use cbb_core::bus::mail::NoMail;
use cbb_core::bus::mark::{DeviceKind, KeyPlace, Says};
use cbb_core::bus::member::{About, Event, Member};
use cbb_core::bus::memory::Room;
use cbb_core::bus::node::joining::Shown;
use cbb_core::bus::node::{DeviceKey, Diagnostics, Parts};
use cbb_core::bus::records::{RecordName, Records};
use cbb_core::bus::transport::Transport;
use zeroize::Zeroizing;

use super::content::Shelf;
use super::disk::Disk;
use super::lan::{Gate, Lan};
use super::owner::Safe;
use super::show::time_of_day;
use super::{bus_error, lock};
use crate::{Log, error};

/// The milliseconds of a monotonic clock that counts a sleep of the machine.
pub type Clock = Arc<dyn Fn() -> u64 + Send + Sync>;

/// Tells the group's thread that something came for it.
pub type Waker = Arc<dyn Fn() + Send + Sync>;

type Job = Box<dyn FnOnce(&mut Member<'_>, u64) + Send>;

/// Gets each thing that happened, on the group's thread.
pub type Told = Box<dyn Fn(&Member<'_>, u64, Event) + Send>;

/// Looks at the device after each thing it did, on its thread, and gives when it
/// wants to look again at the latest.
pub type Looks = Box<dyn Fn(&Member<'_>, u64) -> Option<u64> + Send>;

/// Gets the error the group stopped by, on its thread.
pub type Broke = Box<dyn Fn(&api::Error) + Send>;

enum Ask {
    Do(Job),
    Look,
    Stop,
}

/// The way to a group's thread, made before the group so that its transport
/// can have the [`Waker`].
pub struct Door {
    ask: Sender<Ask>,
    asked: Receiver<Ask>,
}

impl Default for Door {
    fn default() -> Door {
        let (ask, asked) = channel();
        Door { ask, asked }
    }
}

impl Door {
    /// What the transport calls when a message or a path came or went.
    pub fn waker(&self) -> Waker {
        let ask = self.ask.clone();
        // A group that stopped has nothing to look at.
        Arc::new(move || drop(ask.send(Ask::Look)))
    }
}

/// What a group starts with.
pub struct Start {
    pub parts: Parts,
    pub room: Room,
    pub times: Times,
    pub clock: Clock,
    pub door: Door,
    /// The way over the local network, when `parts` has it as its transport.
    pub lan: Option<Lan>,
    /// A folder for the images and files of copies, sealed. What is in it
    /// after the end is of no use to anybody.
    pub content: PathBuf,
    /// On the host, the keys of the group owner.
    pub owner: Option<Safe>,
    /// Where the key of this device is, which it tells the others.
    pub key: KeyPlace,
}

/// Where the key of the device with the records on `disk` is.
fn key_place(disk: &Disk) -> KeyPlace {
    if disk.kept_by().is_some() { KeyPlace::Hardware } else { KeyPlace::File }
}

/// What this device, which calls itself `form`, says of itself with its records
/// on `disk`.
pub(super) fn says(disk: &Disk, form: &str) -> Says {
    Says { key: key_place(disk), kind: DeviceKind::of(form) }
}

/// How much the core of a device says in the log.
pub(super) fn diagnostics() -> Diagnostics {
    match crate::error_mode(api::ErrorMode::Unspecified) {
        api::ErrorMode::Debug => Diagnostics::Debug,
        _ => Diagnostics::Release,
    }
}

/// What the core of a device has around it. Its key is among its records.
pub(super) fn parts(records: Box<dyn Records>, transport: Box<dyn Transport>, log: Log) -> Parts {
    let log = Box::new(move |l: &str| log(l));
    Parts { records, transport, mail: Box::new(NoMail), key: DeviceKey::InRecords, log, diagnostics: diagnostics() }
}

impl Start {
    /// The start of the group on `disk`, over the local network as far as
    /// `gate` lets it; `log` gets the lines of the bus.
    pub fn of(disk: Disk, gate: Box<dyn Gate>, clock: Clock, log: Log) -> Result<Start, api::Error> {
        let door = Door::default();
        let lan = Lan::new(clock.clone(), door.waker(), gate, log.clone());
        let lan = lan.map_err(|e| error::bug("engine/thread", e.to_string()))?;
        let (room, content) = (disk.room(), disk.folder().to_owned());
        let owner = disk.read(RecordName::Owner).map(Safe::read).transpose()?;
        let key = key_place(&disk);
        let parts = parts(Box::new(disk), lan.transport(), log);
        Ok(Start { parts, room, times: Times::default(), clock, door, lan: Some(lan), content, owner, key })
    }
}

/// How a device that is in no group comes into one ([`Member::join`]).
pub(super) struct Joins {
    /// What it calls itself.
    pub name: String,
    /// The line of the code it scanned; without one it shows a code of its own.
    pub link: Option<Zeroizing<String>>,
    /// Where it listens, for its own code.
    pub addrs: Vec<SocketAddr>,
}

/// A group that runs.
pub struct Running {
    ask: Sender<Ask>,
    /// The error it stopped by.
    broken: Arc<Mutex<Option<api::Error>>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

fn panicked(panic: &Box<dyn std::any::Any + Send>) -> api::Error {
    error::bug("engine/panic", error::panic_text(panic))
}

impl Running {
    /// Starts the device from its records, on a thread of its own.
    pub fn start(
        start: Start,
        about: About,
        shelf: Shelf,
        looks: Looks,
        told: Told,
        broke: Broke,
    ) -> Result<Running, api::Error> {
        Running::begin(start, None, about, shelf, looks, told, broke).map(|(running, _)| running)
    }

    /// The same for a device that joins a group: with it comes what it shows.
    pub(super) fn begin(
        start: Start,
        joins: Option<Joins>,
        about: About,
        shelf: Shelf,
        looks: Looks,
        told: Told,
        broke: Broke,
    ) -> Result<(Running, Option<Shown>), api::Error> {
        let ask = start.door.ask.clone();
        let broken: Arc<Mutex<Option<api::Error>>> = Arc::default();
        let (ready, started) = channel();
        let end = broken.clone();
        let run = move || {
            let ran = catch_unwind(AssertUnwindSafe(|| run(start, joins, about, &shelf, (&looks, &told), &ready)));
            let e = match ran {
                Ok(Ok(())) => return,
                Ok(Err(e)) => bus_error(&e),
                Err(panic) => panicked(&panic),
            };
            *lock(&end) = Some(e.clone());
            // Before it began, the one who starts it gets the error.
            if ready.send(Err(e.clone())).is_err() {
                broke(&e);
            }
        };
        let thread = std::thread::Builder::new().name("cbb-group".into()).spawn(run);
        let thread = thread.map_err(|e| error::bug("engine/thread", e.to_string()))?;
        let shown = started.recv();
        let shown = shown.unwrap_or_else(|_| Err(error::bug("engine/thread", "the group's thread said nothing")))?;
        Ok((Running { ask, broken, thread: Mutex::new(Some(thread)) }, shown))
    }

    /// A group that did not start, by the error `e`: it answers with it.
    pub fn failed(e: api::Error) -> Running {
        let (ask, _) = channel();
        Running { ask, broken: Arc::new(Mutex::new(Some(e))), thread: Mutex::default() }
    }

    /// The error the group stopped by, if it did.
    pub fn broken(&self) -> Option<api::Error> {
        lock(&self.broken).clone()
    }

    /// Does `f` on the group's thread. It must not be called there.
    pub fn ask<T: Send + 'static>(
        &self,
        f: impl FnOnce(&mut Member<'_>, u64) -> T + Send + 'static,
    ) -> Result<T, api::Error> {
        let (answer, answered) = channel();
        // One who no longer waits needs no answer.
        let job: Job = Box::new(move |m, now| drop(answer.send(f(m, now))));
        self.ask.send(Ask::Do(job)).map_err(|_| self.ended())?;
        answered.recv().map_err(|_| self.ended())
    }

    /// Does `f` on the group's thread, and does not wait for it. A group that ends does it
    /// no more.
    pub fn does(&self, f: impl FnOnce(&mut Member<'_>, u64) + Send + 'static) {
        drop(self.ask.send(Ask::Do(Box::new(f))));
    }

    /// Why the thread takes nothing more, once it is gone.
    fn ended(&self) -> api::Error {
        let mut thread = lock(&self.thread);
        let here = std::thread::current().id();
        if let Some(t) = thread.take().filter(|t| t.thread().id() != here) {
            // What it stopped by is in `broken`.
            drop(t.join());
        }
        self.broken().unwrap_or_else(error::closed)
    }

    /// Lets the thread look what is due.
    pub fn wake(&self) {
        drop(self.ask.send(Ask::Look));
    }

    /// Stops the group and waits for its thread, unless it is
    /// called there.
    pub fn stop(&self) {
        drop(self.ask.send(Ask::Stop));
        self.ended();
    }
}

type Ready = Sender<Result<Option<Shown>, api::Error>>;

fn run(
    start: Start,
    joins: Option<Joins>,
    about: About,
    shelf: &Shelf,
    (looks, told): (&Looks, &Told),
    ready: &Ready,
) -> Result<(), cbb_core::bus::error::Error> {
    let Start { parts, room, times, clock, door, key, .. } = start;
    let about = About { key, ..about };
    let mut memory = parts.memory(room)?;
    let time = Time { now: clock(), wall: time_of_day() };
    let (mut m, shown) = match &joins {
        None => (Member::start(time, &mut memory, parts, about, times)?, None),
        Some(j) => {
            let meet = j.link.as_ref().map_or_else(|| Meet::Show(j.addrs.clone()), |line| Meet::Link(line));
            let (m, shown) = Member::join(time, &mut memory, parts, about, times, &j.name, meet)?;
            (m, Some(shown))
        }
    };
    drop(joins);
    m.gives(Box::new(shelf.clone()));
    drop(ready.send(Ok(shown)));
    loop {
        let now = clock();
        if let Some(wall) = time_of_day() {
            m.time_of_day(now, wall);
        }
        let due = m.drive(now)?;
        while let Some(e) = m.event() {
            told(&m, now, e);
        }
        let due = [due, looks(&m, now)].into_iter().flatten().min();
        let due = due.map(|at| Duration::from_millis(at.saturating_sub(clock())));
        let asked = match [due, shelf.tidy(m.current())].into_iter().flatten().min() {
            Some(wait) => door.asked.recv_timeout(wait),
            None => door.asked.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match asked {
            Ok(Ask::Do(job)) => job(&mut m, clock()),
            Ok(Ask::Look) | Err(RecvTimeoutError::Timeout) => {}
            Ok(Ask::Stop) | Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}
