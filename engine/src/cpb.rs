// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The engine on the Ciphered Private Bus (docs/api.md, "The engine on the
//! bus"; docs/bus.md): it answers the app API for one device through the
//! core's second level, `cbb_core::bus`, the same way in an app and in the
//! service. What belongs to neither the group nor the clipboard, such as
//! bug reports, releases and a YubiKey, the program around it answers as
//! its [`Place`].
//!
//! Three kinds of answers say that something is missing, and each has one
//! source: `bus/not_built` comes from `cbb_core::bus::group`, for making and
//! changing the group; `engine/not_written` from
//! [`error::not_written`], for the rest that CBB has to write; `engine/unavailable`
//! for what this device never does.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

pub use cbb_api::v1::command_send::Command;
use cbb_api::v1::{self as api, engine_hello_result::Role, event::Event as E, request::Op, response::Result as R};
use cbb_core::bus::DeviceId;
use cbb_core::bus::clip::{Content, Held};
use cbb_core::bus::error::{Error as BusError, Kind};
use cbb_core::bus::group::{Missing, Recovery};
use cbb_core::bus::group_copy::{Beside, NAME, Opens};
use cbb_core::bus::link::Way;
use cbb_core::bus::member::{About, Event, Member, Waiting};
use cbb_core::bus::message::{Carries, Id, Release};
use cbb_core::bus::moving::Key;
use cbb_core::bus::node::{Role as BusRole, Signer, StopReason};
use cbb_core::bus::switch::Off;
use cbb_core::mailbox::address::Address;
use cbb_core::sheet::yubikey::{self, Which};
use zeroize::Zeroizing;

use crate::error::{self, Details, not_written};
use crate::state::Poke;
use crate::{Answer, Engine, Events, Log};

mod away;
mod button;
mod carried;
pub mod chip;
pub mod content;
pub mod disk;
mod files;
mod joining;
pub mod lan;
mod locks;
pub mod moving;
mod orders;
pub mod owner;
mod posts;
mod process;
mod progress;
mod reach;
mod received;
mod releases;
mod requests;
mod running;
mod show;
mod tiles;
mod wakes;

use away::{Mail, Want};
use chip::OwnerChip;
use content::{Fetched, Outgoing, Shelf};
use disk::{Disk, Over, Vault};
pub use joining::read_invite;
use lan::Lan;
use lan::copies::Gives;
use lan::wire::Says;
use moving::{Copies, Own};
use owner::Safe;
use running::Running;
pub use running::{Clock, Door, Start, Waker};

/// How long a device that leaves its group waits until the others know it.
const FAREWELL: Duration = Duration::from_secs(3);

/// Where a device that comes into a group keeps it.
pub struct Home {
    /// The folder of the app or the service.
    pub dir: PathBuf,
    /// What keeps the key of its records, which opens without the person.
    pub vault: Box<dyn Vault>,
}

/// What the program around the engine does for it: the app's `ffi`, or the
/// service.
pub trait Place: Send + Sync {
    /// Answers an operation that is about neither the group nor the
    /// clipboard. `names` gives the names of the group's devices, which a
    /// bug report replaces.
    fn call(&self, op: Op, names: &dyn Fn() -> Vec<String>) -> Answer;

    /// What `engine.hello` lists.
    fn capabilities(&self) -> Vec<String>;

    /// The interfaces on networks where this device opens no port, while it is
    /// on none of its group's.
    fn quiet_on(&self) -> Vec<String> {
        Vec::new()
    }

    /// The interfaces on networks that are none of the group's, whatever others
    /// this device is on: a new device there does not reach it.
    fn strange(&self) -> Vec<String> {
        Vec::new()
    }

    /// The app came on the screen or left it; the answer is whether the
    /// connections of the group go on.
    fn on_screen(&self, on: bool) -> bool {
        on
    }

    /// The exchange of this device is on, or off. The engine says it at its
    /// start and at each change. The answer is whether the connections of the
    /// group go on; None leaves them as they are.
    fn exchanges(&self, _on: bool) -> Option<bool> {
        None
    }

    /// Where the service is that wakes closed phones (docs/wake.md): only the developer
    /// of the phones' apps can run it, so it is the project's whatever server the group has.
    fn push_service(&self) -> Address {
        Address::project()
    }

    /// The system said that this device is on another network, or that it slept:
    /// whoever looks where it is does so at once.
    fn moved(&self) {}

    /// Whether the app sends the requests to the servers (docs/mailbox-client.md, "Over
    /// the app"), since this device has no sockets.
    fn sends_requests(&self) -> bool {
        false
    }

    /// Whether a bug report waits for the person.
    fn bug_waits(&self) -> bool;

    /// The arrangement of the tiles as it was kept, if any.
    fn arrangement(&self) -> Option<Vec<u8>>;

    /// Keeps the arrangement of the tiles.
    fn keep_arrangement(&self, bytes: &[u8]) -> Result<(), api::Error>;

    /// The rows of the QR code of `text`, a '1' for a dark module and a '0'
    /// for a light one, where the app cannot draw one itself.
    fn qr_rows(&self, _text: &str) -> Vec<String> {
        Vec::new()
    }

    /// Where a group goes that this device comes into.
    fn home(&self) -> Result<Home, api::Error> {
        Err(error::unavailable("a new group"))
    }

    /// What keeps the keys of the group owner, or why this device may not have
    /// them. On a phone it asks the person each time it opens them.
    fn owner(&self) -> Result<Box<dyn Vault>, api::Error> {
        Err(error::unavailable("a new group"))
    }

    /// The security chip that makes owner keys here, or why there is none, for the
    /// log.
    fn chip(&self) -> Result<Arc<dyn OwnerChip>, String> {
        Err("this device has none that makes such keys".into())
    }

    /// Whether the person allowed the keys of a group in a file on this device
    /// before anything asked them, as the owner of a container does.
    fn keys_in_file(&self) -> bool {
        false
    }

    /// What the group on `disk` starts with.
    fn start(&self, _disk: Disk) -> Result<Start, api::Error> {
        Err(error::unavailable("a new group"))
    }

    /// A group runs that did not run before, or runs again after a move: the
    /// device is on the local network for it. `new`: this device came into it
    /// just now, or joins it.
    fn runs(&self, _new: bool) {}

    /// This device was in no group and comes into one: it joins, or takes one over
    /// with the recovery key. What others may do here is on from now on, until the
    /// person turns it off. [`Place::forget_group`] takes it back, also when the
    /// joining fails after this. Nothing else calls it: not a start, nor an update.
    fn joined(&self) {}

    /// Where a device that is in no group yet reaches this one on the local
    /// network, the best address first; it opens the port of `lan` for that.
    /// Empty when there is no such network.
    fn reached(&self, _lan: &Lan) -> Vec<SocketAddr> {
        Vec::new()
    }

    /// Keeps the recovery key on a YubiKey, which asks for a touch. The answer
    /// is where.
    fn seal(&self, _: &api::process_answer::Card, _: &Recovery) -> Result<yubikey::Place, api::Error> {
        Err(error::unavailable("a YubiKey"))
    }

    /// Opens the recovery key on a YubiKey that `which` means, by its
    /// [`Recovery::tag`]. The YubiKey asks for a touch.
    fn unseal(&self, _: &api::process_answer::Card, _which: Which<'_>) -> Result<Key, api::Error> {
        Err(error::unavailable("a YubiKey"))
    }

    /// Erases the recovery key at `place`, if the YubiKey opens it, after a
    /// touch, to the one that `is` knows. Everything else there stays.
    fn erase(
        &self,
        _: &api::process_answer::Card,
        _place: &yubikey::Place,
        _is: &dyn Fn(&[u8; 32]) -> bool,
    ) -> Result<(), api::Error> {
        Err(error::unavailable("a YubiKey"))
    }

    /// Where the copies of the group are that this device can take over with
    /// the recovery key: at least the one it keeps itself.
    fn copies(&self) -> Box<dyn Copies> {
        Box::new(Own)
    }

    /// This device left its group, or the group is over for it as `over`
    /// says: what is kept for the group goes, its records first
    /// ([`disk::Disk::erase`]). The group no longer runs.
    fn forget_group(&self, over: Option<Over>) -> Result<(), api::Error>;

    /// Why the last group was over for this device ([`disk::Disk::over`]).
    fn over(&self) -> Option<Over>;

    /// Its own notices for the person, beside those of the group. After a
    /// change it calls [`Cpb::notices_changed`].
    fn notices(&self) -> Vec<api::Notice> {
        Vec::new()
    }

    /// The person closed the notice with this ID; false when it is none of
    /// its own.
    fn dismiss(&self, _id: &str) -> bool {
        false
    }

    /// What this device carries out for the others now. After a change it
    /// calls [`Cpb::carries_changed`].
    fn carries(&self) -> Carries {
        Carries::default()
    }

    /// The folder where files wait that other devices send, until the person has
    /// them ([`Cpb::files`]); None for a device that saves none.
    fn received(&self) -> Option<PathBuf> {
        None
    }

    /// The most bytes of images or files that this device takes at once: over a
    /// straight way, and over a server. After a change of this or of
    /// [`Place::received`] it calls [`Cpb::carries_changed`].
    fn most(&self) -> (u64, u64) {
        (content::MAX_COPY, content::MAX_COPY)
    }

    /// The signed release that this device has for the others; None for none. It runs
    /// on the group's thread; after a change the place calls [`Cpb::release_changed`].
    fn release(&self) -> Option<Release> {
        None
    }

    /// The file with this SHA-256 of that release: its signed files together, or
    /// an archive. It runs on the group's thread.
    fn release_file(&self, _: &[u8; 32]) -> Option<PathBuf> {
        None
    }

    /// Whether this device would take the release `r` that another one says it has.
    fn wants_release(&self, _r: &Release) -> bool {
        false
    }

    /// Keeps the signed files of a release that another device gave, once they
    /// check out; false when they are no newer than those here. The error says for
    /// the log why they do not hold.
    fn takes_release(&self, _files: &[u8]) -> Result<bool, String> {
        Ok(false)
    }

    /// Carries out what another device of the group tells this one to do, on
    /// a thread of its own. An error `command/<word>` is a refusal with that
    /// word of `cbb_core::refusal`.
    fn command(&self, _from: &Commander, _command: Command) -> Result<(), api::Error> {
        Err(error::unavailable("commands: this device carries out none"))
    }
}

/// The device that sent a command, as the group knows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Commander {
    pub device: api::DeviceRef,
    /// It is the bus's host.
    pub host: bool,
    /// It is reached over its server alone now.
    pub relay: bool,
}

/// What the engine is told of the device it runs on.
pub struct Setup {
    /// "inapp" or "service".
    pub place: &'static str,
    /// The name this device calls itself.
    pub name: String,
    /// The version of CBB, what the device is and its system, as `Device` of
    /// the app API names them.
    pub about: About,
    pub events: Events,
    pub log: Log,
}

/// An error of the second level as the API's.
pub fn bus_error(e: &BusError) -> api::Error {
    use api::error::Kind as K;
    let kind = match e.kind() {
        Kind::Refused => K::Refused,
        Kind::Failed => K::Failed,
        Kind::Bug => K::Bug,
    };
    api::Error { code: e.code(), kind: kind as i32, message: e.message(), details: e.details() }
}

/// Why the host takes in nothing of an admin without its person.
fn asks_each_time() -> api::Error {
    let m = "The owner key is in the security chip of this device, so you confirm each device yourself.";
    error::refused("admins/chip_key", m)
}

fn device_id(bytes: &[u8]) -> Result<DeviceId, api::Error> {
    DeviceId::from_reference(bytes).ok_or_else(|| args("This is no ID of a device."))
}

pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Inner {
    setup: Setup,
    place: Box<dyn Place>,
    group: Mutex<Option<Arc<Running>>>,
    /// The way over the local network, once the group runs.
    lan: Mutex<Option<Lan>>,
    /// The images and files of the copies, once the group runs.
    shelf: Mutex<Option<Shelf>>,
    /// On the host, the keys of the group owner.
    owner: Mutex<Option<Arc<Safe>>>,
    chip_keys: Mutex<chip::Needed>,
    /// The group moved here with the permission of its admins to add devices
    /// alone, which ended with that: the process that did it, until the person
    /// closes the notice.
    asks_each_time: Mutex<Option<String>>,
    offers: files::Offers,
    progress: progress::Progress,
    releases: releases::Releases,
    processes: process::Processes,
    /// On the host, the new device that came by the code of an admin.
    request: Mutex<Option<carried::Request>>,
    /// The mailbox of this device.
    mail: Mail,
    wakes: wakes::Wakes,
    reach: reach::Reach,
    /// Held from a question to the place whether the connections go on until
    /// it is done, so that a later answer is never undone by an earlier one.
    linking: Mutex<()>,
    /// Held while the device leaves its group.
    leaving: Mutex<()>,
    /// Held while it erases the group, which the end of the engine waits for.
    erasing: Mutex<()>,
    own: button::Own,
    tiles: Mutex<()>,
    /// The devices the app reaches now over a link of its own (host.near).
    near: Mutex<Vec<Vec<u8>>>,
    /// Under it lie the files that others sent, until the person has them.
    received_key: received::Key,
    /// The IDs of the group's notices that the person closed.
    closed_notices: Mutex<Vec<String>>,
    poke: Mutex<Option<Poke>>,
    /// Counts what happened in the group, for those who wait for it.
    happened: Mutex<u64>,
    news: Condvar,
    closed: AtomicBool,
}

/// The engine of one device.
pub struct Cpb {
    inner: Arc<Inner>,
}

fn done() -> Answer {
    Ok(R::Done(api::Done {}))
}

fn no_notice() -> api::Error {
    error::refused("notice/unknown", "There is no such notice.")
}

fn args(message: &str) -> api::Error {
    error::refused("api/args", message)
}

fn route(what: &str) -> api::Error {
    error::bug("engine/route", format!("not an operation of {what}"))
}

/// A copy that was made here. It is made whoever has it: it goes out once, and
/// nobody waits to hear what became of it.
#[must_use]
pub struct Copied {
    /// The copy of this device now.
    pub copy: Option<api::Copy>,
    /// It is longer than the only way to the others takes, and went nowhere.
    pub over_limit: Option<api::Error>,
}

impl Copied {
    /// The copy, or the error that says why it did not go.
    fn went(self) -> Result<Option<api::Copy>, api::Error> {
        self.over_limit.map_or(Ok(self.copy), Err)
    }
}

impl Cpb {
    /// The engine of the device `setup`, in the group `start` gives it, or
    /// in none. A group that does not start is a group still: the engine
    /// answers every question about it with the error, and the app or the
    /// service goes on.
    pub fn open(setup: Setup, place: Box<dyn Place>, start: Option<Result<Start, api::Error>>) -> Cpb {
        let inner = Arc::new_cyclic(|engine: &Weak<Inner>| Inner {
            mail: Mail::new(
                Box::new(changed(engine.clone())),
                setup.log.clone(),
                place.sends_requests().then(|| requests::out(engine.clone())),
            ),
            setup,
            place,
            group: Mutex::default(),
            lan: Mutex::default(),
            shelf: Mutex::default(),
            owner: Mutex::default(),
            chip_keys: Mutex::default(),
            asks_each_time: Mutex::default(),
            offers: files::Offers::default(),
            progress: progress::Progress::default(),
            releases: releases::Releases::default(),
            processes: process::Processes::default(),
            request: Mutex::default(),
            linking: Mutex::default(),
            leaving: Mutex::default(),
            erasing: Mutex::default(),
            wakes: wakes::Wakes::default(),
            reach: reach::Reach::default(),
            own: button::Own::default(),
            tiles: Mutex::default(),
            near: Mutex::default(),
            received_key: received::Key::default(),
            closed_notices: Mutex::default(),
            poke: Mutex::default(),
            happened: Mutex::default(),
            news: Condvar::new(),
            closed: AtomicBool::new(false),
        });
        inner.received().iter().for_each(received::Received::clean);
        // A group that is over from its start is erased once it is here.
        let leaving = lock(&inner.leaving);
        match start {
            Some(start) => inner.run(start),
            None => inner.keeps_key(Some(None)),
        }
        drop(leaving);
        Cpb { inner }
    }
}

/// The mailbox has something new to show.
fn changed(engine: Weak<Inner>) -> impl Fn() + Send + Sync {
    move || {
        if let Some(inner) = engine.upgrade() {
            inner.no_server();
            inner.poke();
        }
    }
}

impl Inner {
    /// Runs the group of `start` on its thread. One that does not start is
    /// there still, and answers with the error.
    fn run(self: &Arc<Self>, start: Result<Start, api::Error>) {
        let engine = Arc::downgrade(self);
        let told = move |m: &Member<'_>, now: u64, e: Event| {
            if let Some(inner) = engine.upgrade() {
                inner.told(m, now, e);
            }
        };
        let engine = Arc::downgrade(self);
        let broke = move |e: &api::Error| {
            if let Some(inner) = engine.upgrade() {
                inner.broke(e);
            }
        };
        let about = self.setup.about.clone();
        self.keeps_key(start.as_ref().ok().map(|s| {
            let named = s.owner.as_ref().and_then(Safe::chip_key);
            named.map(|(reference, _)| reference.to_vec())
        }));
        let running = start.and_then(|mut s| {
            let shelf = Shelf::new(s.content.clone());
            *lock(&self.lan) = s.lan.clone();
            *lock(&self.shelf) = Some(shelf.clone());
            *lock(&self.owner) = s.owner.take().map(Arc::new);
            s.parts.mail = self.mail.carrier(s.door.waker());
            Running::start(s, about, shelf, self.looks(), Box::new(told), Box::new(broke))
        });
        let running = running.unwrap_or_else(|e| {
            let line = cbb_core::said!("the group did not start: {}: {} ({})", e.code, e.message, e.details);
            (self.setup.log)(&line);
            self.way(Lan::close);
            Running::failed(e)
        });
        *lock(&self.group) = Some(Arc::new(running));
        self.greet();
    }

    /// What the group's thread does between two things that happen.
    fn looks(self: &Arc<Self>) -> running::Looks {
        let engine = Arc::downgrade(self);
        Box::new(move |m, now| {
            let inner = engine.upgrade()?;
            let again = [inner.tells_progress(m, now), inner.looks_reached(m, now)];
            again.into_iter().flatten().min()
        })
    }

    /// What a group that runs from now on is told and asked first.
    fn greet(self: &Arc<Self>) {
        // One that did not start says why by itself.
        if let Ok(off) = self.ask(|m, _, _| m.off()) {
            self.exchanges(off.is_none());
        }
        self.carries();
        self.has_release();
        // Err: as above.
        let me = self.clone();
        let _ = self.ask(move |m, _, _| {
            me.gives(m);
            me.away_came(m);
        });
    }

    /// Stops the group, if one runs.
    fn stop(&self) {
        let _erasing = lock(&self.erasing);
        let group = lock(&self.group).take();
        if let Some(g) = group {
            // The port is free before the records are, which the next service
            // waits for.
            self.way(Lan::close);
            self.no_away();
            g.stop();
            self.no_progress();
            self.reach.ends();
            self.count();
        }
    }

    /// Does `f` with the way over the local network, where there is one.
    fn way(&self, f: impl Fn(&Lan)) {
        let lan = lock(&self.lan).clone();
        lan.iter().for_each(f);
    }

    fn emit(&self, e: E) {
        if !self.closed.load(Ordering::Relaxed) {
            (self.setup.events)(api::Event { event: Some(e) });
        }
    }

    /// Err once the engine is closed.
    fn open(&self) -> Result<(), api::Error> {
        if self.closed.load(Ordering::Relaxed) {
            return Err(error::closed());
        }
        Ok(())
    }

    fn poke(&self) {
        let poke = lock(&self.poke).clone();
        if let Some(p) = poke {
            p();
        }
    }

    /// Something happened in the group. It runs on the group's thread, so it
    /// asks the group nothing.
    fn told(self: &Arc<Self>, m: &Member<'_>, now: u64, e: Event) {
        match e {
            Event::Sent { id, reached } => {
                if !reached && !m.devices().is_empty() {
                    (self.setup.log)(&cbb_core::said!(
                        "no other device said in time that it has copy {id}, and no mailbox has it"
                    ));
                }
            }
            Event::Arrived(id) => {
                if let Some(h) = m.current().filter(|h| h.id == id) {
                    self.emit(E::ClipArrived(show::copy(m, h, now, &self.names(m))));
                }
            }
            Event::Standing | Event::Devices | Event::Settings => {
                self.rights(m);
                self.gives(m);
                self.emit(E::GroupChanged(self.snapshot(m)));
            }
            Event::Ended(_) => {}
            Event::HandedOver => {
                *lock(&self.owner) = None;
                *lock(&self.asks_each_time) = None;
                self.keeps_key(Some(None));
            }
            Event::Switch => {
                self.exchanges(m.off().is_none());
                self.emit(E::ClipStanding(show::standing(m, &self.names(m))));
            }
            Event::Release => self.look_for_release(),
            Event::Away => self.away_came(m),
            Event::Over(_) => self.over(),
            Event::Joining(step) => self.lets_in(m, step),
            Event::Carried(c) => self.carried(m, c),
            Event::Order { from, request, order } => self.asked(m, from, request, order),
            Event::Offer { from, id, purpose, media } => self.offered(m, from, id, purpose, media),
            Event::Wake { device, push } => self.wakes(m, device, push),
            Event::Problem(e) => {
                let e = bus_error(&e);
                (self.setup.log)(&cbb_core::said!("the group: {}: {} ({})", e.code, e.message, e.details));
                self.emit(E::EngineBug(e));
            }
        }
        self.poke();
        self.count();
    }

    /// The person copied `c` here. One that is longer than the only way to the
    /// others takes is the copy of this device all the same.
    fn copies(m: &mut Member<'_>, now: u64, c: Content) -> Result<Option<api::Error>, BusError> {
        match m.copy(now, c) {
            Ok(_) => Ok(None),
            Err(e @ BusError::OverLimit { .. }) => Ok(Some(bus_error(&e))),
            Err(e) => Err(e),
        }
    }

    /// The group is over for this device: it erases it, on a thread of its
    /// own, since the group's thread ends with it.
    fn over(self: &Arc<Self>) {
        let me = self.clone();
        let erase = std::thread::Builder::new().name("cbb-over".into());
        let begun = erase.spawn(move || {
            let _held = lock(&me.leaving);
            let over = me.ask(|m, _, _| match m.waiting() {
                Some(Waiting::Stopped(StopReason::Removed)) => Some(Over::Removed),
                Some(Waiting::Stopped(StopReason::GroupClosed)) => Some(Over::Closed),
                _ => None,
            });
            // Err: the person left it meanwhile, or the engine is closed: the
            // next start says it again. An error of the erasing is told.
            if let Ok(over @ Some(_)) = over {
                let _ = me.forget(over);
            }
        });
        if let Err(e) = begun {
            (self.setup.log)(&cbb_core::said!(
                "the group is over, and stays on this device until its next start: {}",
                e
            ));
        }
    }

    /// Stops the group and erases what this device keeps of it. Whoever calls
    /// holds `leaving`.
    fn forget(&self, over: Option<Over>) -> Result<(), api::Error> {
        let erasing = lock(&self.erasing);
        let group = lock(&self.group).take().ok_or_else(error::no_group)?;
        self.way(Lan::close);
        self.offers.close();
        group.stop();
        self.no_progress();
        self.reach.ends();
        drop(group);
        self.mail.over();
        let gone = self.place.forget_group(over);
        drop(erasing);
        if let Err(e) = gone {
            // It is in the group still, and may leave again.
            *lock(&self.group) = Some(Arc::new(Running::failed(e.clone())));
            self.broke(&e);
            return Err(e);
        }
        (self.setup.log)(match over {
            None => "this device left its group",
            Some(Over::Removed) => "this device was removed from its group, and erased it",
            Some(Over::Closed) => "the group was closed, and this device erased it",
        });
        *lock(&self.lan) = None;
        *lock(&self.shelf) = None;
        *lock(&self.owner) = None;
        *lock(&self.asks_each_time) = None;
        self.keeps_key(Some(None));
        lock(&self.near).clear();
        self.lets_nobody_in(&error::no_group());
        self.exchanges(false);
        self.emit(E::GroupChanged(api::GroupSnapshotResult::default()));
        self.poke();
        self.count();
        Ok(())
    }

    /// Tells the devices this one reaches that it leaves, and waits a moment
    /// until they know.
    fn farewell(self: &Arc<Self>) -> Result<(), api::Error> {
        let (tell, told) = channel();
        let said = self.ask(move |m, now, _| {
            m.leave(now, |_| {
                let tell = tell.clone();
                Box::new(move |o| drop(tell.send(o)))
            })
        })?;
        if let Err(e) = said {
            // The person leaves all the same.
            (self.setup.log)(&cbb_core::said!("the others may not hear that this device leaves: {}", e));
        }
        let until = Instant::now() + FAREWELL;
        // It ends once every one of them answered.
        while told.recv_timeout(until.saturating_duration_since(Instant::now())).is_ok() {}
        Ok(())
    }

    /// Tells the group what this device carries out for the others.
    fn carries(self: &Arc<Self>) {
        let me = self.clone();
        // Asked there, so that the last answer is the one that stays. Err: it
        // is in no group, or its group stopped and says why.
        let _ = self.ask(move |m, now, _| {
            m.carries_out(now, me.place.carries());
            me.takes(m, now);
        });
    }

    /// The group has news of the way over the internet.
    fn away_came(&self, m: &Member<'_>) {
        self.mail.want(Want::of(m.away()));
    }

    fn exchanges(&self, on: bool) {
        self.link(|place| place.exchanges(on));
    }

    /// Has the way over the local network give the copy of the group to whoever
    /// has the recovery key. A group that is closed has none.
    fn gives(&self, m: &Member<'_>) {
        let s = m.standing();
        let copy = m.group_copy().filter(|_| s.role != BusRole::HostAfterClosure).cloned();
        let (name, settings) = (self.names(m).me().name, m.settings().clone());
        let beside = Beside { name, state: s.group, settings, local: m.present_secret() };
        let gives = copy.map(|copy| Gives { copy, beside });
        self.way(|lan| lan.gives(gives.clone()));
    }

    /// Has the connections go on, or closes them, as the place says.
    fn link(&self, asks: impl FnOnce(&dyn Place) -> Option<bool>) {
        let _held = lock(&self.linking);
        if let Some(on) = asks(&*self.place) {
            self.way(if on { Lan::resume } else { Lan::pause });
            self.mail.quiet(!on);
        }
    }

    /// This device is on another network, or it slept: whatever is connected shows
    /// that it lives, and what is not tries at once.
    fn moved(&self) {
        self.place.moved();
        self.mail.moved();
        self.way(Lan::moved);
        self.reach.moved();
        if let Ok(group) = self.group() {
            group.wake();
        }
    }

    /// Wakes those who wait for something in the group.
    fn count(&self) {
        let mut happened = lock(&self.happened);
        *happened = happened.wrapping_add(1);
        self.news.notify_all();
    }

    /// Whether a device of the group is connected, waited for until `wait`
    /// is over.
    fn connected(self: &Arc<Self>, wait: Duration) -> Result<bool, api::Error> {
        let until = Instant::now() + wait;
        loop {
            // Counted before the look: what comes after it ends the sleep.
            let before = *lock(&self.happened);
            let near = self.ask(|m, _, _| m.devices().iter().any(|d| d.near));
            // One that closed meanwhile has no group to ask.
            self.open()?;
            if near? {
                return Ok(true);
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(false);
            }
            let waits = |now: &mut u64| *now == before && self.open().is_ok();
            drop(self.news.wait_timeout_while(lock(&self.happened), left, waits));
        }
    }

    /// The group stopped by an error: every later answer about it is this
    /// error, and `devices.why` says so.
    fn broke(&self, e: &api::Error) {
        (self.setup.log)(&cbb_core::said!("the group stopped: {}: {} ({})", e.code, e.message, e.details));
        self.way(Lan::close);
        self.no_away();
        self.no_progress();
        self.reach.ends();
        self.lets_nobody_in(e);
        self.emit(E::EngineBug(e.clone()));
        self.poke();
        self.count();
    }

    /// The group does not run any more.
    fn no_away(&self) {
        self.mail.close();
        self.offers.close();
    }

    fn names(&self, m: &Member<'_>) -> show::Names {
        show::Names::of(m, &self.setup.name)
    }

    fn group(&self) -> Result<Arc<Running>, api::Error> {
        let group = lock(&self.group).clone();
        // An engine that closes lets go of the group, which is there all the same.
        group.ok_or_else(|| self.open().err().unwrap_or_else(error::no_group))
    }

    /// The thread of the group, or of the device that joins one.
    fn thread(&self) -> Result<Arc<Running>, api::Error> {
        self.group().or_else(|e| self.processes.joins().ok_or(e))
    }

    /// The way over the local network, or why there is none.
    fn lan(&self) -> Result<Lan, api::Error> {
        let runs = self.thread();
        if let Ok(Some(e)) = runs.as_ref().map(|r| r.broken()) {
            return Err(e);
        }
        // While a joining ends, neither it nor the group has the thread for a moment,
        // and the connections go on.
        lock(&self.lan).clone().ok_or_else(|| match runs {
            Err(e) => e,
            Ok(_) => error::bug("engine/lan", "the group has no way over the local network"),
        })
    }

    /// The images and files of the copies, or why there are none.
    fn shelf(&self) -> Result<Shelf, api::Error> {
        if let Some(e) = self.group()?.broken() {
            return Err(e);
        }
        lock(&self.shelf).clone().ok_or_else(|| error::bug("engine/content", "the group has no folder for content"))
    }

    fn in_group(&self) -> bool {
        lock(&self.group).is_some()
    }

    /// Asks the group's thread, which gives `f` the device, the time and the
    /// names.
    fn ask<T: Send + 'static>(
        self: &Arc<Self>,
        f: impl FnOnce(&mut Member<'_>, u64, &show::Names) -> T + Send + 'static,
    ) -> Result<T, api::Error> {
        let me = self.clone();
        let answer = self.group()?.ask(move |m, now| {
            let names = me.names(m);
            f(m, now, &names)
        });
        // A group that ended while the engine goes on was over.
        answer.map_err(|e| match self.open() {
            Ok(()) if e.code == error::CLOSED => error::no_group(),
            _ => e,
        })
    }

    /// The message that ends the group. The person may take a while to confirm
    /// it, and the app asks for other things meanwhile.
    fn closure(&self) -> Result<Zeroizing<Vec<u8>>, api::Error> {
        let vault = self.place.owner()?;
        self.safe()?.closure(&*vault)
    }

    /// What an app shows of the group.
    fn snapshot(&self, m: &Member<'_>) -> api::GroupSnapshotResult {
        let mut shown = show::snapshot(m, &self.names(m));
        if m.standing().role == BusRole::Host {
            shown.owner_key = lock(&self.owner).as_ref().map(|s| s.place().to_owned()).unwrap_or_default();
        }
        shown
    }

    /// What the group tells the person, but what they closed.
    fn notices(self: &Arc<Self>) -> Result<Vec<api::Notice>, api::Error> {
        let unkept = lock(&self.owner).as_ref().is_some_and(|s| s.unkept());
        let mut notices = self.ask(move |m, _, _| {
            let mut notices = show::notices(m);
            // A group that is closed has nothing to recover.
            let kept = !unkept || m.standing().role != BusRole::Host;
            notices.extend((!kept).then(|| show::recovery_not_saved(m)));
            notices
        })?;
        notices.extend(lock(&self.asks_each_time).as_ref().map(|p| show::asks_each_time(p)));
        let closed = lock(&self.closed_notices);
        notices.retain(|n| !closed.contains(&n.id));
        drop(closed);
        notices.extend(lock(&self.request).as_ref().map(carried::Request::notice));
        Ok(notices)
    }

    /// The recovery key that moved the group here goes from its YubiKey.
    fn erase_key(self: &Arc<Self>, e: &api::RecoveryErase) -> Result<(), api::Error> {
        let card = e.card.as_ref().ok_or_else(|| args("Give the YubiKey's PIN."))?;
        let there = self.notices()?.iter().any(|n| n.id == e.id);
        let name = show::former_key(&e.id).filter(|_| there).ok_or_else(no_notice)?;
        let place = self.ask(move |m, _, _| {
            let copy = m.group_copy()?;
            copy.recoveries.former().iter().find(|f| f.name == name)?.place
        })?;
        let place = place.ok_or_else(|| {
            error::refused("recovery/no_yubikey", "CBB put this recovery key on no YubiKey: destroy its sheet.")
        })?;
        self.place.erase(card, &place, &|seed| Opens::of(seed).name() == name)?;
        (self.setup.log)(&cbb_core::said!("the former recovery key is gone from the YubiKey {}", place.serial));
        self.recovery_key_gone(name)
    }

    /// The person is rid of this recovery key, which moved the group here.
    fn recovery_key_gone(self: &Arc<Self>, name: [u8; NAME]) -> Result<(), api::Error> {
        self.ask(move |m, _, _| m.recovery_key_gone(&name))?.map(drop).map_err(|e| bus_error(&e))?;
        self.poke();
        Ok(())
    }

    fn device_names(self: &Arc<Self>) -> Vec<String> {
        self.ask(|_, _, names| names.all()).unwrap_or_default()
    }

    fn devices(self: &Arc<Self>) -> Result<Vec<api::Device>, api::Error> {
        let near = lock(&self.near).clone();
        let me = self.clone();
        self.ask(move |m, now, names| show::devices(m, now, names, &me.setup, &near))
    }

    fn why(self: &Arc<Self>) -> Result<Vec<api::Why>, api::Error> {
        let group = match self.group() {
            Ok(g) => g,
            Err(_) => return Ok(self.place.over().map(show::over).into_iter().collect()),
        };
        if let Some(e) = group.broken() {
            return Ok(vec![show::broken(&e)]);
        }
        let mut net = show::Network { quiet: self.place.quiet_on(), ..Default::default() };
        if let Ok(lan) = self.lan() {
            (net.clock_off, net.unproven) = (lan.clock_off(), lan.unproven());
        }
        let why = self.ask(move |m, now, names| show::why(m, now, names, &net))?;
        if let Some(w) = why.iter().find(|w| w.code == "not_met")
            && let Ok(lan) = self.lan()
        {
            lan.log_once(&cbb_core::said!(
                "this device has not met the host of its group for {} days: {}",
                w.value,
                w.detail
            ));
        }
        Ok(why)
    }
}

impl Engine for Cpb {
    fn hello(&self, _: &api::EngineHello) -> api::EngineHelloResult {
        let s = &self.inner;
        let role = s.ask(|m, _, _| show::role(m)).unwrap_or_default();
        api::EngineHelloResult {
            core: "cpb".into(),
            place: s.setup.place.into(),
            version: s.setup.about.version.clone(),
            core_version: cbb_core::api::VERSION.into(),
            capabilities: s.place.capabilities(),
            in_group: s.in_group(),
            role: role as i32,
            ..Default::default()
        }
    }

    fn call(&self, op: Op) -> Answer {
        let s = &self.inner;
        s.open()?;
        // What waits here is this device's, in a group or not.
        if let Op::ClipMedia(m) = &op
            && let Some(saved) = self.save_waiting(m)
        {
            return saved;
        }
        if wakes::is_of_a_person(&op) {
            s.person(None);
        }
        match op {
            Op::EngineStatus(_) => self.status(),
            Op::EventsSubscribe(_) => done(),
            op @ (Op::ClipSend(_)
            | Op::ClipSendMedia(_)
            | Op::ClipCurrent(_)
            | Op::ClipMedia(_)
            | Op::ClipButton(_)
            | Op::ClipOpened(_)
            | Op::ClipTook(_)
            | Op::ClipSync(_)
            | Op::ClipStanding(_)) => {
                s.group()?;
                self.clip(op)
            }
            Op::ClipFiles(_) => Ok(R::ClipFiles(api::ClipFilesResult { files: self.files(), moving: self.moving() })),
            Op::ClipFilesTook(f) => {
                self.files_took(&f.id)?;
                done()
            }
            op @ (Op::DevicesList(_)
            | Op::DevicesView(_)
            | Op::DevicesArrange(_)
            | Op::DevicesDisplayName(_)
            | Op::DevicesWhy(_)) => self.devices(op),
            op @ (Op::GroupSnapshot(_)
            | Op::GroupNotices(_)
            | Op::GroupDismiss(_)
            | Op::GroupRootChangeSeen(_)
            | Op::GroupLeave(_)
            | Op::GroupLifetimes(_)
            | Op::GroupKeyLevel(_)
            | Op::MembersRemove(_)
            | Op::AdminsMake(_)
            | Op::MembersKeepCopy(_)
            | Op::RecoveryErase(_)
            | Op::AdminsAlone(_)
            | Op::AdminsAskAgain(_)
            | Op::AdminsTake(_)) => self.group(op),
            Op::CommandSend(c) => self.command(c),
            Op::AwayStatus(_) => self.away(),
            Op::AwaySet(a) => self.internet(&a),
            Op::AwayServer(a) => self.server(&a),
            Op::ProcessOpen(o) => self.process(o),
            Op::ProcessReadInvite(r) => self.read_invite(r.invite),
            Op::ProcessAnswer(a) => self.answer(a),
            Op::ProcessNext(n) => self.next(&n),
            Op::ProcessClose(c) => self.end(&c.process),
            Op::HostNear(n) => {
                let changed = {
                    let mut near = lock(&s.near);
                    let changed = *near != n.devices;
                    *near = n.devices;
                    changed
                };
                // The screens read the list again, as when a device comes
                // or goes.
                let me = s.clone();
                if changed && let Ok(g) = s.ask(move |m, _, _| me.snapshot(m)) {
                    s.emit(E::GroupChanged(g));
                    s.poke();
                }
                done()
            }
            // The app sleeps or wakes: the group's thread looks what is due.
            op @ (Op::HostPause(_) | Op::HostResume(_)) => {
                let group = s.thread()?;
                let on = matches!(op, Op::HostResume(_));
                s.link(|place| Some(place.on_screen(on)));
                s.person(Some(on));
                group.wake();
                done()
            }
            // In no group nothing is open, so nothing is done.
            Op::HostNetwork(_) => {
                s.moved();
                done()
            }
            Op::HostFound(f) => {
                let addrs: Vec<SocketAddr> = f.addrs.iter().filter_map(|a| a.parse().ok()).collect();
                s.lan()?.found(&f.key, &addrs);
                done()
            }
            Op::HostLost(l) => {
                s.lan()?.lost(&l.key);
                done()
            }
            Op::HostListen(l) => {
                let port = u16::try_from(l.port).map_err(|_| error::refused("api/args", "No such port."))?;
                let port = s.lan()?.listen(port).map_err(|e| {
                    error::failed("host/port", "The port for the local network cannot be opened.")
                        .details(e.to_string())
                })?;
                Ok(R::HostListen(api::HostListenResult { port: port.into() }))
            }
            op @ (Op::HostWireOpen(_) | Op::HostWireCame(_) | Op::HostWireTook(_) | Op::HostWireClose(_)) => {
                self.wire(op)
            }
            Op::HostWait(w) => {
                let wait = Duration::from_millis(w.timeout_ms.into());
                Ok(R::HostWait(api::HostWaitResult { connected: s.connected(wait)? }))
            }
            Op::HostRequestServer(_) | Op::HostRequestAnswer(_) => s.requested(op),
            Op::HostPush(p) => {
                s.reached_by(p)?;
                done()
            }
            Op::HostAttestEvidence(_) | Op::HostAttestStatus(_) | Op::HostAttestVerify(_) => {
                s.group()?;
                Err(not_written("the proof that a device's key is in its hardware"))
            }
            op => {
                let limits = matches!(op, Op::SettingsSet(_));
                let answer = s.place.call(op, &|| s.device_names());
                if limits {
                    s.carries();
                }
                answer
            }
        }
    }

    fn watch(&self, poke: Poke) {
        *lock(&self.inner.poke) = Some(poke);
    }

    fn close(&self) {
        if self.inner.closed.swap(true, Ordering::SeqCst) {
            return;
        }
        // Whoever waits for the person goes on.
        self.inner.unasks();
        // A group that was only begun goes, and a joining ends.
        self.inner.end_process();
        self.inner.stop();
    }
}

impl Cpb {
    /// A group that ends or begins between its questions has them asked anew.
    fn status(&self) -> Answer {
        loop {
            let inside = self.inner.in_group();
            let status = self.status_once(inside);
            if self.inner.in_group() == inside {
                return status;
            }
        }
    }

    fn status_once(&self, inside: bool) -> Answer {
        let s = &self.inner;
        let bug = s.place.bug_waits();
        if !inside {
            // Why it is over is there once it is erased.
            drop(lock(&s.erasing));
        }
        let why = s.why()?;
        let known = s.ask(|m, _, names| (names.me(), show::role(m), show::group(m, names), show::standing(m, names)));
        let me = || api::DeviceRef { id: Vec::new(), name: s.setup.name.clone() };
        // A group that stopped by an error is a group still.
        let left = || if inside { "…".to_owned() } else { String::new() };
        let unknown = |_| (me(), Default::default(), left(), Default::default());
        let (device, role, group, standing) = known.unwrap_or_else(unknown);
        Ok(R::EngineStatus(api::EngineStatusResult {
            device: Some(device),
            role: role as i32,
            group,
            standing: inside.then_some(standing),
            why,
            bug,
            away_on: inside && s.ask(|m, _, _| m.away().on()).unwrap_or_default(),
            ..Default::default()
        }))
    }

    /// The notices of the program around ([`Place::notices`]) are others now.
    pub fn notices_changed(&self) {
        self.inner.poke();
    }

    /// What this device carries out ([`Place::carries`]) is other now.
    pub fn carries_changed(&self) {
        self.inner.carries();
    }

    /// The hosts of the servers that this device reaches while the way over the
    /// internet is on: that of the group, and after a change of it the one before
    /// for as long as a device of the group is only there. None while the way is
    /// off.
    pub fn server_hosts(&self) -> Result<Vec<String>, api::Error> {
        self.inner.ask(|m, _, _| {
            let servers = if m.away().on() { m.servers() } else { Vec::new() };
            let mut hosts: Vec<String> = Vec::new();
            for host in servers.iter().map(Address::host_name) {
                if !hosts.contains(&host) {
                    hosts.push(host);
                }
            }
            hosts
        })
    }

    fn current(&self) -> Result<Option<button::Current>, api::Error> {
        self.inner.ask(|m, now, names| {
            m.shown(now).map(|h| button::Current { copy: show::copy(m, h, now, names), key: button::key(h) })
        })
    }

    /// Images or files the person copies on this device, at most `max` bytes
    /// of them: [`Cpb::copy_media`] sends them once they are whole.
    pub fn outgoing(&self, max: u64) -> Result<Outgoing, api::Error> {
        self.inner.shelf()?.outgoing(max)
    }

    /// The person copied images or files here, with `text` for programs that take
    /// no images: they stay on this device until they are sent to another one. A
    /// text with its formatting goes to the group. What the current copy has
    /// already is copied only with `again`.
    pub fn copy_media(&self, text: String, media: Outgoing, again: bool) -> Result<Copied, api::Error> {
        let s = &self.inner;
        let shelf = s.shelf()?;
        let media = shelf.put(media)?;
        let text = Zeroizing::new(text);
        let html = shelf.html(&media).filter(|_| !text.is_empty());
        let media = html.is_none().then_some(media);
        let (copy, key, over_limit) = s
            .ask(move |m, now, names| {
                let same = |h: &&Held| match &media {
                    Some(media) => h.media.as_ref().is_some_and(|m| m.key() == media.key()),
                    None => (h.text.as_ref(), h.html.as_ref()) == (Some(&text), html.as_ref()),
                };
                let over = if again || m.shown(now).filter(same).is_none() {
                    Inner::copies(m, now, Content { text, html, hidden: false, media })?
                } else {
                    None
                };
                let (copy, key) = m.current().map(|h| (show::copy(m, h, now, names), button::key(h))).unzip();
                Ok((copy, key, over))
            })?
            .map_err(|e: BusError| bus_error(&e))?;
        s.own.sent_media(key.flatten());
        Ok(Copied { copy, over_limit })
    }

    /// The person copied `text` here: it is on this device at once, as the copy
    /// this gives, and goes to the group.
    pub fn copy_text(&self, text: String, hidden: bool) -> Result<Copied, api::Error> {
        let (s, text) = (&self.inner, Zeroizing::new(text));
        s.own.sent(Some(text.to_string()));
        s.ask(move |m, now, names| {
            let over_limit = Inner::copies(m, now, Content { text, html: None, hidden, media: None })?;
            Ok(Copied { copy: m.current().map(|h| show::copy(m, h, now, names)), over_limit })
        })?
        .map_err(|e: BusError| bus_error(&e))
    }

    /// The images or files of the current copy with the ID `copy`, or the
    /// formatting of its text, or what another device sent with this ID, at most
    /// `max` bytes. It waits for what is still on its way here.
    pub fn fetch(&self, copy: &[u8], max: u64) -> Result<Fetched, api::Error> {
        let s = &self.inner;
        let id = copy.try_into().map(Id).ok();
        let held = s.ask(move |m, now, _| m.shown(now).filter(|h| Some(h.id) == id).cloned())?;
        let Some(held) = held else {
            let gone = || error::refused("clip/gone", "This copy is no longer the group's current copy.");
            let came = id.and_then(|id| self.came(id)).ok_or_else(gone)??;
            content::fits(&came.manifest, max)?;
            return Ok(came);
        };
        let text = held.text.unwrap_or_default();
        if let Some(html) = held.html {
            return Ok(Fetched::formatted(text, &html));
        }
        let Some(manifest) = held.media else {
            return Err(error::refused("clip/no_media", "This copy holds no images or files."));
        };
        // They were copied here, so nobody else has them.
        let blob = s.shelf()?.fetch(&manifest, max, |_, _| Err(bus_error(&BusError::Away)))?;
        let mut fetched = Fetched::sealed(manifest, blob);
        fetched.text = text;
        Ok(fetched)
    }

    fn send_media(&self, m: api::ClipSendMedia) -> Result<Option<api::Copy>, api::Error> {
        if m.parts.is_empty() {
            return Err(error::refused("api/args", "Give the images or files to send."));
        }
        let mut media = self.outgoing(u64::MAX)?;
        for p in &m.parts {
            if p.dir {
                media.folder(&p.path)?;
                continue;
            }
            media.part(&p.r#type, &p.path)?;
            if p.file.is_empty() { media.write(&p.data)? } else { media.file(p.file.as_ref())? }
        }
        if !m.device.is_empty() {
            return self.send_files(&m.device, media, |_| ()).map(|()| None);
        }
        self.copy_media(m.text, media, true)?.went()
    }

    fn clip(&self, op: Op) -> Answer {
        let s = &self.inner;
        Ok(match op {
            Op::ClipSend(c) => {
                let copy = self.copy_text(c.text, c.secret)?.went()?;
                R::ClipSend(api::ClipSendResult { copy })
            }
            Op::ClipSendMedia(m) => R::ClipSendMedia(api::ClipSendMediaResult { copy: self.send_media(m)? }),
            Op::ClipMedia(m) => {
                let max = if m.max == 0 { s.place.most().0 } else { m.max };
                let parts = self.fetch(&m.copy, max)?.save(m.into.as_ref())?;
                R::ClipMedia(api::ClipMediaResult { parts })
            }
            Op::ClipCurrent(_) => R::ClipCurrent(api::ClipCurrentResult { copy: self.current()?.map(|c| c.copy) }),
            Op::ClipButton(b) => R::ClipButton(button::swap(&b.board, self.current()?, &s.own)),
            Op::ClipOpened(o) => R::ClipButton(button::opened(&o.board, o.changed, self.current()?, &s.own)),
            Op::ClipTook(t) => {
                // Files are saved, which leaves the clipboard as it was.
                let files = api::CopyKind::Files as i32;
                if let Some(c) = self.current()?.filter(|c| c.copy.id == t.copy && c.copy.kind != files) {
                    s.own.sent(c.key);
                }
                R::Done(api::Done {})
            }
            Op::ClipSync(c) => {
                let off = if c.on { None } else { Some(orders::time(c.for_ms)?) };
                let turned = s.ask(move |m, now, names| {
                    let end = |ms| Off {
                        until: Some(now.saturating_add(ms)),
                        wall: show::wall_ms().saturating_add(ms),
                        by: None,
                    };
                    let off = off.map(|ms| if ms == 0 { Off::default() } else { end(ms) });
                    m.turn(now, off).map(|()| show::standing(m, names))
                })?;
                R::Standing(turned.map_err(|e| bus_error(&e))?)
            }
            Op::ClipStanding(_) => R::Standing(s.ask(|m, _, names| show::standing(m, names))?),
            _ => return Err(route("the clipboard")),
        })
    }

    fn devices(&self, op: Op) -> Answer {
        let s = &self.inner;
        Ok(match op {
            Op::DevicesList(l) => {
                let devices = s.devices()?.into_iter().filter(|d| l.offline || d.online || d.self_);
                R::DevicesList(api::DevicesListResult { devices: devices.collect() })
            }
            Op::DevicesView(_) => R::DevicesView(self.view(None)?),
            Op::DevicesArrange(a) => R::DevicesView(self.view(Some(tiles::change(a)?))?),
            Op::DevicesWhy(_) => {
                s.group()?;
                R::DevicesWhy(api::DevicesWhyResult { why: s.why()? })
            }
            Op::DevicesDisplayName(_) => {
                self.host()?;
                return Err(bus_error(&Missing::Rename.error()));
            }
            _ => return Err(route("the devices")),
        })
    }

    /// A connection that the app carries.
    fn wire(&self, op: Op) -> Answer {
        use api::host_wire_open::Dials;
        let none = |message: &str| error::refused("host/wire", message);
        let s = &self.inner;
        let lan = s.lan()?;
        let of = |name: &str| lan.carried(name).ok_or_else(|| none("This connection is over."));
        match op {
            Op::HostWireOpen(o) => {
                let dials = match Dials::try_from(o.dials) {
                    Ok(Dials::No) => None,
                    Ok(Dials::Group) => Some(Way::Group),
                    Ok(Dials::New) => Some(Way::Door),
                    Err(_) => return Err(route("the connections of the app")),
                };
                let (me, wire) = (Arc::downgrade(s), o.wire.clone());
                let out = move |says| {
                    let says = match says {
                        Says::Bytes(b) => api::host_wire::Says::Bytes(b),
                        Says::Over => api::host_wire::Says::Over(true),
                    };
                    if let Some(me) = me.upgrade() {
                        me.emit(E::HostWire(api::HostWire { wire: wire.clone(), says: Some(says) }));
                    }
                };
                let opens = lan.carry(&o.wire, dials, Box::new(out)).map_err(|e| {
                    error::failed("host/wire", "The connection with the other device does not begin.")
                        .details(e.for_log())
                })?;
                if !opens {
                    return Err(none("This device takes no such connection now."));
                }
            }
            Op::HostWireCame(c) => {
                if !of(&c.wire)?.came(&c.bytes) {
                    return Err(none("This connection is over."));
                }
            }
            Op::HostWireTook(t) => of(&t.wire)?.took(),
            // One that is over already is closed.
            Op::HostWireClose(c) => lan.carried(&c.wire).iter().for_each(|w| w.ended()),
            _ => return Err(route("the connections of the app")),
        }
        done()
    }

    fn view(&self, change: Option<cbb_core::arrange::Op>) -> Result<api::DevicesViewResult, api::Error> {
        let s = &self.inner;
        let devices = s.devices()?;
        let _held = lock(&s.tiles);
        let mut view = tiles::view(&*s.place, &devices, change)?;
        view.warnings = s.why()?;
        Ok(view)
    }

    /// Only the host changes the group, by the group owner's hand.
    fn host(&self) -> Result<(), api::Error> {
        match self.inner.ask(|m, _, _| m.standing().role)? {
            BusRole::Host => Ok(()),
            BusRole::HostAfterClosure => Err(error::group_closed()),
            _ => Err(error::not_root()),
        }
    }

    /// Changes the group on this device, which is its host.
    fn set<T: Send + 'static>(
        &self,
        f: impl FnOnce(&mut Member<'_>, u64, &show::Names) -> Result<T, BusError> + Send + 'static,
    ) -> Result<T, api::Error> {
        self.inner.ask(f)?.map_err(|e| bus_error(&e))
    }

    /// Has the group owner sign what `begins` changes in the group on its host,
    /// and gives what `ends` says of it then. The person confirmed it to the program
    /// around the engine, so a sealed key opens; a chip asks them itself.
    fn sign<T: Send + 'static>(
        &self,
        begins: impl FnOnce(&mut Member<'_>, u64, Box<dyn Signer>) -> Result<(), BusError> + Send + 'static,
        ends: impl FnOnce(&Member<'_>, &show::Names) -> T + Send + 'static,
    ) -> Result<T, api::Error> {
        self.host()?;
        self.inner.signed(self.inner.hand()?, begins, move |m, names, done| done.map(|()| ends(m, names)))
    }

    /// Makes a device an admin, or takes that back.
    fn admin(&self, device: &[u8], on: bool) -> Result<api::DeviceRef, api::Error> {
        self.host()?;
        let id = device_id(device)?;
        self.sign(move |m, now, key| m.set_admin(now, key, id, on), move |_, names| names.device(id))
    }

    /// Removes devices from the group, in one change.
    fn remove(&self, r: &api::MembersRemove) -> Result<api::MembersRemoveResult, api::Error> {
        self.host()?;
        let ids = [&r.device].into_iter().chain(&r.others).map(|d| device_id(d)).collect::<Result<Vec<_>, _>>()?;
        // Their names go with them.
        let of = ids.clone();
        let mut removed = self.inner.ask(move |_, _, names| of.iter().map(|d| names.device(*d)).collect::<Vec<_>>())?;
        self.sign(move |m, now, key| m.remove(now, key, &ids), |_, _| ())?;
        let others = removed.split_off(removed.len().min(1));
        Ok(api::MembersRemoveResult { device: removed.pop(), others })
    }

    /// This device leaves its group: it tells the devices it reaches, stops,
    /// and erases its keys and records. A group that does not run is erased
    /// without a word.
    ///
    /// The host of a group with other devices only closes it, when the person
    /// says so with `close`: it stays to tell the others, and the answer is
    /// true. It leaves the closed group when it is asked again.
    ///
    /// A host whose system lost the keys of the group owner for good can never
    /// close the group. It leaves without that, when the person says so with
    /// `without_closing`, and the others keep the group.
    fn leave(&self, api::GroupLeave { close, without_closing }: api::GroupLeave) -> Result<bool, api::Error> {
        if close && without_closing {
            return Err(args("Close the group or leave it without that, not both."));
        }
        let s = &self.inner;
        let _held = lock(&s.leaving);
        let group = s.group()?;
        if let Some(e) = group.broken() {
            // It cannot say to the others that the group is closed.
            if close {
                return Err(e);
            }
        } else {
            let (role, others) = s.ask(|m, _, names| {
                let others = m.devices().iter().map(|d| names.device(d.peer.id).name).collect::<Vec<_>>();
                (m.standing().role, others)
            })?;
            match role {
                BusRole::HostAfterClosure if close => return Ok(true),
                BusRole::HostAfterClosure => {}
                BusRole::Host if others.is_empty() => {}
                BusRole::Host if close => {
                    let closure = s.closure()?;
                    self.set(move |m, now, _| m.close(now, &closure))?;
                    s.lets_nobody_in(&error::group_closed());
                    (s.setup.log)("the group is closed; this device stays in it to tell the others");
                    return Ok(true);
                }
                BusRole::Host if without_closing => match s.closure() {
                    Err(e) if e.code == disk::KEY_LOST => {
                        (s.setup.log)("the keys of the group owner are gone; the group goes on without this device")
                    }
                    Err(e) => return Err(e),
                    Ok(_) => return Err(error::root_leaves(&others)),
                },
                BusRole::Host => return Err(error::root_leaves(&others)),
                _ if close => return Err(error::not_root()),
                _ => s.farewell()?,
            }
        }
        s.forget(None)?;
        Ok(false)
    }

    fn group(&self, op: Op) -> Answer {
        let s = &self.inner;
        Ok(match op {
            Op::GroupSnapshot(_) if !s.in_group() => R::GroupSnapshot(api::GroupSnapshotResult::default()),
            Op::GroupSnapshot(_) => {
                let me = s.clone();
                R::GroupSnapshot(s.ask(move |m, _, _| me.snapshot(m))?)
            }
            Op::GroupNotices(_) => {
                let mut notices = s.notices()?;
                notices.extend(s.place.notices());
                R::GroupNotices(api::GroupNoticesResult { notices })
            }
            Op::GroupDismiss(d) => {
                if !s.place.dismiss(&d.id) {
                    if !s.notices()?.iter().any(|n| n.id == d.id) {
                        return Err(no_notice());
                    }
                    if let Some(name) = show::former_key(&d.id) {
                        s.recovery_key_gone(name)?;
                    }
                    lock(&s.closed_notices).push(d.id);
                }
                s.poke();
                R::Done(api::Done {})
            }
            Op::RecoveryErase(e) => {
                s.erase_key(&e)?;
                R::RecoveryErase(api::RecoveryEraseResult {})
            }
            Op::GroupRootChangeSeen(_) => {
                s.group()?;
                R::Done(api::Done {})
            }
            Op::GroupLeave(l) => R::GroupLeave(api::GroupLeaveResult { closed: self.leave(l)? }),
            Op::GroupLifetimes(l) => R::GroupLifetimes(self.sign(
                move |m, now, key| m.set_lifetimes(now, key, l.copy_ms, l.secret_ms),
                |m, _| api::GroupLifetimesResult { copy_ms: m.settings().copy_ms, secret_ms: m.settings().hidden_ms },
            )?),
            Op::GroupKeyLevel(_) => {
                self.host()?;
                return Err(not_written("the proof that a device's key is in its hardware"));
            }
            Op::MembersRemove(r) => R::MembersRemove(self.remove(&r)?),
            Op::MembersKeepCopy(k) => {
                self.host()?;
                let id = device_id(&k.device)?;
                let device =
                    self.sign(move |m, now, key| m.set_copy(now, key, id, k.on), move |_, names| names.device(id))?;
                R::MembersKeepCopy(api::MembersKeepCopyResult { device: Some(device) })
            }
            Op::AdminsMake(a) => R::AdminsMake(api::AdminsMakeResult { device: Some(self.admin(&a.device, true)?) }),
            Op::AdminsTake(a) => R::AdminsTake(api::AdminsTakeResult { device: Some(self.admin(&a.device, false)?) }),
            Op::AdminsAlone(a) => {
                self.host()?;
                if a.on && !s.safe()?.opens_for_admins() {
                    return Err(asks_each_time());
                }
                self.sign(move |m, now, key| m.set_alone(now, key, a.on), |_, _| ())?;
                R::AdminsAlone(api::AdminsAloneResult { on: a.on })
            }
            Op::AdminsAskAgain(a) => {
                let id = device_id(&a.device)?;
                let device =
                    self.set(move |m, _, names| m.erase_lock(id).map(|there| there.then(|| names.device(id))))?;
                let device = device.ok_or_else(|| {
                    error::refused("rights/asks", "This device asks you about each device it brings already.")
                })?;
                R::AdminsAskAgain(api::AdminsAskAgainResult { device: Some(device) })
            }
            _ => return Err(route("the group")),
        })
    }

    /// Every process of the API makes or changes the group, or lets a device
    /// into it.
    fn process(&self, o: api::ProcessOpen) -> Answer {
        let kind = o.kind.ok_or_else(|| error::refused("api/args", "Say what to begin."))?;
        let again = if o.replaces.is_empty() { None } else { Some(self.again(&o.replaces, &kind)?) };
        let begun = self.begin(kind);
        match (begun, again) {
            // The person goes on: the reason is a state of the new process.
            (Err(e), Some(doing)) if e.code.starts_with("join/") => self.not_begun(e, doing),
            (begun, _) => begun,
        }
    }

    fn begin(&self, kind: api::process_open::Kind) -> Answer {
        use api::process_open::Kind as K;
        match kind {
            K::CreateGroup(_) | K::Join(_) if self.inner.in_group() => {
                Err(error::refused("group/already", "This device is already in a group."))
            }
            K::CreateGroup(c) => self.create(c),
            K::Join(j) => self.join(j),
            K::AddDevice(a) => match self.inner.ask(|m, _, _| show::role(m))? {
                Role::Admin => self.carry(a),
                Role::Member => Err(error::not_admin()),
                _ => {
                    self.host()?;
                    self.add_device(a)
                }
            },
            // The recovery key moves the group to a device of the group, or
            // to one that is in none.
            K::ChangeRoot(c) => self.change_root(&c),
            K::Invite(i) => {
                self.host()?;
                self.invite(i)
            }
            K::AdmitRequest(a) => {
                self.host()?;
                self.admit_request(&a)
            }
        }
    }
}
