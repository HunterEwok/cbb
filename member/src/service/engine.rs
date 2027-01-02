// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The service's engine (docs/api.md, "The engine on the bus"):
//! `cbb_engine::cpb` has the group and the clipboard, and the service is the
//! place around it: it keeps the order of the tiles, carries out the
//! commands for this computer and gives its own answers on the sockets
//! before the engine is asked (`api`, `group`).
//!
//! The records of the group are in the service's state folder
//! (`cbb_engine::cpb::disk`), and `network` has the group's other devices.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Weak;

use cbb_api::v1::{self as api, event::Event as E, request::Op};
use cbb_core::bus::group::Recovery;
use cbb_core::bus::message::{Carries, Release};
use cbb_core::bus::moving::Key;
use cbb_core::sheet::secret;
use cbb_core::sheet::yubikey::{self, Which};
use cbb_engine::cpb::disk::{Disk, FOLDER, Over, Vault};
use cbb_engine::cpb::lan::Lan;
use cbb_engine::cpb::moving::{Copies, Own};
use cbb_engine::cpb::{Command, Commander, Copied, Cpb, Home, Place, Setup, Start};
use cbb_engine::error::{self, Details};
use cbb_engine::{Answer, Engine, capability};

use super::clipboard::{self, Put};
use super::*;
use crate::piv;
use zeroize::Zeroizing;

/// The order of the tiles, in the service's state folder.
const ARRANGEMENT: &str = "arrangement.json";
/// The files of other devices that nobody took yet, in the same folder.
const RECEIVED: &str = "received";

/// The service as the engine's place. The engine belongs to the service, so
/// it holds it weakly.
struct Around(Weak<Service>);

impl Around {
    fn service(&self) -> Result<Arc<Service>, api::Error> {
        self.0.upgrade().ok_or_else(|| error::refused("engine/closed", "The engine stopped."))
    }
}

/// The one management key of a YubiKey that the person gave; a card that turns
/// it down takes no more.
fn typed(card: &api::process_answer::Card) -> impl FnMut(u8) -> Option<Zeroizing<Vec<u8>>> {
    let management = Zeroizing::new(card.management.clone());
    move |n| (n == 1 && !management.is_empty()).then(|| management.clone())
}

fn of_card(e: &crate::error::Error) -> api::Error {
    error::failed("recovery/card", e.message()).details(e.for_log())
}

impl Place for Around {
    /// The service answers what is its own before it asks the engine, so
    /// what comes here nobody on a computer does.
    fn call(&self, _: Op, _: &dyn Fn() -> Vec<String>) -> Answer {
        Err(error::unavailable("this is for the phones' apps"))
    }

    fn capabilities(&self) -> Vec<String> {
        let mut caps = vec![capability::PASTE_RECEIVE, capability::TV_REMOTE, capability::ACTIONS_RUN];
        if crate::admin::keys_allowed().is_ok() {
            caps.push(capability::GROUP_CREATE);
        }
        if cfg!(target_os = "linux") {
            caps.push(capability::KEYBOARD_BLUETOOTH);
        }
        if crate::confirm::supported() {
            caps.push(capability::ADMIN_CONFIRM);
        }
        caps.into_iter().map(str::to_owned).collect()
    }

    fn quiet_on(&self) -> Vec<String> {
        self.0.upgrade().map(|s| s.quiet()).unwrap_or_default()
    }

    fn strange(&self) -> Vec<String> {
        self.0.upgrade().map(|s| s.strange()).unwrap_or_default()
    }

    fn bug_waits(&self) -> bool {
        self.0.upgrade().is_some_and(|s| s.bugs.waiting())
    }

    fn arrangement(&self) -> Option<Vec<u8>> {
        std::fs::read(self.0.upgrade()?.state_dir.join(ARRANGEMENT)).ok()
    }

    fn keep_arrangement(&self, bytes: &[u8]) -> Result<(), api::Error> {
        files::write_atomic(&self.service()?.state_dir.join(ARRANGEMENT), bytes, 0o600)
            .map_err(|e| files::not_kept("devices/arrange", "The order of the devices could not be kept.", &e))
    }

    fn forget_group(&self, over: Option<Over>) -> Result<(), api::Error> {
        self.service()?.forget_group(over)
    }

    fn over(&self) -> Option<Over> {
        Disk::over(&self.0.upgrade()?.state_dir)
    }

    fn home(&self) -> Result<Home, api::Error> {
        let s = self.service()?;
        Ok(Home { dir: s.state_dir.clone(), vault: Box::new(crate::vault::Hardware::here(s.log.clone())) })
    }

    fn owner(&self) -> Result<Box<dyn Vault>, api::Error> {
        let s = self.service()?;
        crate::admin::keys_allowed().map_err(|e| error::refused("group/keys", e.message()).details(e.details()))?;
        Ok(Box::new(crate::vault::Hardware::here(s.log.clone())))
    }

    #[cfg(unix)]
    fn chip(&self) -> Result<Arc<dyn cbb_engine::cpb::chip::OwnerChip>, String> {
        self.0.upgrade().ok_or("the engine stopped")?.chip()
    }

    fn keys_in_file(&self) -> bool {
        crate::admin::keys_in_file()
    }

    fn reached(&self, lan: &Lan) -> Vec<SocketAddr> {
        self.0.upgrade().map(|s| s.reached(lan)).unwrap_or_default()
    }

    fn start(&self, disk: Disk) -> Result<Start, api::Error> {
        self.service()?.start_of(disk)
    }

    /// The networks this computer is on are those of its new group, or of the
    /// one that it joins. Those of a group it was in already stay as they are:
    /// it may be moved to this computer anywhere.
    fn runs(&self, new: bool) {
        if let Some(s) = self.0.upgrade() {
            if new {
                s.networks.learn();
            }
            s.serve_network();
        }
    }

    fn joined(&self) {
        if let Some(s) = self.0.upgrade() {
            s.allow_all();
        }
    }

    fn seal(&self, card: &api::process_answer::Card, recovery: &Recovery) -> Result<yubikey::Place, api::Error> {
        let tag = recovery.tag();
        let sealed = piv::one_piv_card()
            .and_then(|mut c| piv::recovery::seal(c.as_mut(), &card.pin, &recovery.seed, &tag, &mut typed(card)));
        sealed.map(|s| s.place).map_err(|e| of_card(&e))
    }

    fn unseal(&self, card: &api::process_answer::Card, which: Which<'_>) -> Result<Key, api::Error> {
        let opened = piv::recovery::open_one_of(&card.pin, which).map_err(|e| of_card(&e))?;
        Ok(Key { seed: secret(&opened.secret), place: Some(opened.place) })
    }

    fn erase(
        &self,
        card: &api::process_answer::Card,
        place: &yubikey::Place,
        is: &dyn Fn(&[u8; 32]) -> bool,
    ) -> Result<(), api::Error> {
        piv::recovery::erase_one(&card.pin, place, is, &mut typed(card)).map_err(|e| of_card(&e))
    }

    fn copies(&self) -> Box<dyn Copies> {
        let Some(s) = self.0.upgrade() else { return Box::new(Own) };
        #[cfg(test)]
        if let Some(copies) = s.copies.lock().unwrap().take() {
            return copies;
        }
        let log = s.log.clone();
        Box::new(crate::nearby::Around {
            // The person asks for it here and now, so any local network will do.
            at: s.networks.every(),
            peers: s.reach.peers.clone(),
            mdns: s.reach.mdns,
            home: crate::interfaces::home(),
            log: Arc::new(move |l: &str| log(&cbb_core::said!("cbb: {}", l))),
        })
    }

    fn notices(&self) -> Vec<api::Notice> {
        self.0.upgrade().map(|s| s.refusals.notices(uptime::wall_ms())).unwrap_or_default()
    }

    fn dismiss(&self, id: &str) -> bool {
        self.0.upgrade().is_some_and(|s| s.refusals.dismiss(id))
    }

    fn carries(&self) -> Carries {
        self.0.upgrade().map(|s| s.carries()).unwrap_or_default()
    }

    fn received(&self) -> Option<PathBuf> {
        self.0.upgrade().map(|s| s.state_dir.join(RECEIVED))
    }

    fn most(&self) -> (u64, u64) {
        let limits = self.0.upgrade().map(|s| *s.limits.lock().unwrap()).unwrap_or_default();
        let bytes = |n: i64| u64::try_from(n).unwrap_or(0);
        (bytes(limits.home), bytes(limits.away))
    }

    fn release(&self) -> Option<Release> {
        self.0.upgrade()?.releases.for_group(uptime::wall_ms())
    }

    fn release_file(&self, sha256: &[u8; 32]) -> Option<PathBuf> {
        self.0.upgrade()?.releases.file_for_group(sha256, uptime::wall_ms())
    }

    fn wants_release(&self, r: &Release) -> bool {
        self.0.upgrade().is_some_and(|s| s.releases.wants(r, uptime::wall_ms()))
    }

    fn takes_release(&self, set: &[u8]) -> Result<bool, String> {
        let s = self.0.upgrade().ok_or("the engine stopped")?;
        let set: Box<serde_json::value::RawValue> = serde_json::from_slice(set).map_err(|e| e.to_string())?;
        s.releases.take(&set, uptime::wall_ms()).map_err(|e| e.for_log())
    }

    fn command(&self, from: &Commander, command: Command) -> Result<(), api::Error> {
        self.service()?.carry_out(from, command)
    }
}

impl Service {
    /// What the group in the state folder starts with; None in no group.
    pub(super) fn saved_group(&self, vault: &crate::vault::Hardware) -> Option<Result<Start, api::Error>> {
        // A restart may start this service before the one it replaces is gone.
        let until = Instant::now() + OLD_SERVICE_WAIT;
        let disk = loop {
            match Disk::open(&self.state_dir, vault) {
                Err(e) if e.code == "records/in_use" && Instant::now() < until && !STOP.load(Ordering::SeqCst) => {
                    std::thread::sleep(Duration::from_millis(100));
                }
                opened => break opened,
            }
        };
        let disk = match disk {
            Ok(disk) => disk?,
            Err(e) => return Some(Err(e)),
        };
        Some(self.start_of(disk))
    }

    /// What the group on `disk` starts with.
    fn start_of(&self, disk: Disk) -> Result<Start, api::Error> {
        let by = disk.kept_by().unwrap_or("file").to_owned();
        (self.log)(&cbb_core::said!("cbb: the group's records are open, their key is in: {}", by));
        *self.keys_in.lock().unwrap() = by;
        if let Err(e) = crate::vault::leave_out_of_backups(&self.state_dir.join(FOLDER)) {
            (self.log)(&cbb_core::said!("cbb: a backup may take the group's records: {}", e));
        }
        let clock = Arc::new(|| u64::try_from(uptime::now().as_millis()).unwrap_or(u64::MAX));
        let log = self.log.clone();
        let log = Arc::new(move |l: &str| log(&cbb_core::said!("cbb: {}", l)));
        let start = Start::of(disk, Box::new(crate::interfaces::Reach::new(self.networks.clone())), clock, log);
        *self.lan.lock().unwrap() = start.as_ref().ok().and_then(|s| s.lan.clone());
        start
    }

    /// Opens the engine, in the group `start` gives it or in none.
    pub(super) fn open_engine(self: &Arc<Self>, start: Option<Result<Start, api::Error>>) -> Cpb {
        let events = Arc::downgrade(self);
        let log = self.log.clone();
        let setup = Setup {
            place: "service",
            name: self.name.clone(),
            about: crate::admin::about(),
            events: Arc::new(move |e: api::Event| {
                if let (Some(s), Some(e)) = (events.upgrade(), e.event) {
                    s.heard(e);
                }
            }),
            log: Arc::new(move |l: &str| log(&cbb_core::said!("cbb: {}", l))),
        };
        Cpb::open(setup, Box::new(Around(Arc::downgrade(self))), start)
    }

    /// The engine, which the service opens before it serves anybody.
    pub(super) fn engine(&self) -> &Cpb {
        self.engine.get().expect("the service serves before its engine is open")
    }

    /// An event of the engine: a copy of another device goes into this
    /// computer's clipboard, and every event to the API's subscribers. It
    /// may run on the group's thread, so it asks the engine nothing.
    fn heard(self: &Arc<Self>, e: E) {
        match &e {
            E::ClipArrived(c) => self.arrived(c),
            E::ClipFilesArrived(f) => self.files_arrived(f),
            E::ClipFilesMoving(m) => return self.files_moving(m),
            // How a process ended, for the programs of who began it.
            E::Process(s) => return self.tell_process(s),
            _ => {}
        }
        self.api.emit(e);
    }

    fn arrived(&self, c: &api::Copy) {
        let from = c.origin.as_ref().map(|o| o.name.clone()).unwrap_or_default();
        if !c.media.is_empty() {
            // The formatting of the text, which a watcher fetches.
            let kinds = c.media.iter().map(|p| (p.r#type.as_str(), !p.path.is_empty()));
            if self.put(c, Some(media::Forms::of(kinds)), Via::Copy, None) {
                (self.log)(&cbb_core::said!("cbb: a formatted text of {} bytes, from {from}", c.text.len()));
            }
            return;
        }
        if !c.text.is_empty() && self.put(c, None, Via::Copy, None) {
            let kind = kind_name(clipboard::kind(c));
            (self.log)(&cbb_core::said!("cbb: wrote a {} of {} bytes from {from}", kind, c.text.len()));
        }
    }

    /// Puts the copy `c` of the group, with its images or files `media`, into
    /// this computer's clipboard; false when nothing is written, since it is
    /// there or a newer copy is. `seen` is given for a copy that a watcher
    /// reports: the last write that the clipboard had then. One after it goes
    /// over the copy, which is newer and has to come back.
    ///
    /// A copy of another device comes on the group's thread while the user
    /// copies here on another, so one lock holds what is newer and the order of
    /// the writes.
    pub(super) fn put(&self, c: &api::Copy, media: Option<media::Forms>, via: Via, seen: Option<u64>) -> bool {
        let mut latest = self.latest.lock().unwrap();
        let covered = seen.is_some_and(|n| n < *latest);
        let writes = match media {
            Some(_) => self.clipboard.media(c) && (covered || seen.is_none()),
            None => match self.clipboard.write(c) {
                Put::New => true,
                Put::There => covered,
                Put::Older => false,
            },
        };
        if writes {
            *latest += 1;
            let kind = if media.is_some() { Kind::Media } else { clipboard::kind(c) };
            let ttl = (kind == Kind::Secret).then(|| Duration::from_millis(c.ttl_ms.saturating_sub(c.age_ms).max(1)));
            self.deliver(WriteReq { text: c.text.clone(), kind, media, via, seq: *latest, ttl });
        }
        writes
    }

    /// Sends `text` to the group and puts it into this computer's
    /// clipboard, unless it is there.
    pub(super) fn send(&self, text: String, kind: Kind, via: Via) -> Result<Option<api::Copy>, api::Error> {
        crate::clip::check_text(&text).map_err(|e| error::refused("clip/text", e.message()).details(e.details()))?;
        let Copied { copy, over_limit } = self.engine().copy_text(text, kind == Kind::Secret)?;
        if let Some(c) = &copy {
            self.put(c, None, via, None);
        }
        // It is this computer's copy also when it is too long for the others.
        over_limit.map_or(Ok(copy), Err)
    }

    /// A watcher reported a copy of this computer's user, made after the write
    /// `seen`.
    pub(super) fn copied(&self, text: &str, kind: Kind, via: Via, seen: u64) -> Result<()> {
        crate::clip::check_text(text)?;
        if !self.clipboard.copied(text, kind) || !self.in_group() {
            return Ok(());
        }
        // Nobody is here to hear that it is too long for the others; the log says that.
        let copied = self.engine().copy_text(text.to_owned(), kind == Kind::Secret).map_err(group::error)?;
        if let Some(c) = &copied.copy {
            self.put(c, None, via, Some(seen));
        }
        Ok(())
    }

    /// The refusals the user may lift are others now.
    pub(super) fn notices_changed(&self) {
        if let Some(e) = self.engine.get() {
            e.notices_changed();
        }
    }

    /// What this computer's user lets the other devices do here. Settings that
    /// do not read let them do nothing; a command says why.
    fn carries(&self) -> Carries {
        let paste = remotepaste::load(&self.state_dir).is_ok_and(|s| s.on);
        let actions = actions::load(&self.state_dir).is_ok_and(|s| s.all().iter().any(|a| a.on));
        Carries { paste, actions }
    }

    /// Keeps the settings of remote paste.
    pub(super) fn save_paste(&self, set: remotepaste::Settings) -> Result<()> {
        remotepaste::save(&self.state_dir, set)?;
        self.carries_changed();
        Ok(())
    }

    /// Keeps the quick actions.
    pub(super) fn save_actions(&self, set: &actions::Settings) -> Result<()> {
        actions::save(&self.state_dir, set)?;
        self.carries_changed();
        Ok(())
    }

    /// The others hear what this computer carries out now.
    pub(super) fn carries_changed(&self) {
        if let Some(e) = self.engine.get() {
            e.carries_changed();
        }
    }

    /// Lets the other devices do everything here, as every device of a group is its
    /// owner's: remote paste with Enter and the consoles, and all quick actions, the
    /// user's own among them. An install without root has no consoles and only the
    /// actions that need no right. The user turns off what they do not want.
    fn allow_all(&self) {
        let rootless = crate::rootless::is();
        let paste = remotepaste::Settings { on: true, enter: true, console: !rootless, no_lock_check: false };
        // The device is in the group all the same, and the user can turn on what failed.
        if let Err(e) = self.save_paste(paste) {
            (self.log)(&cbb_core::said!("cbb: remote paste could not be turned on: {}", e.for_log()));
        }
        let actions = actions::load(&self.state_dir).and_then(|mut set| {
            set.all_on(rootless);
            self.save_actions(&set)
        });
        if let Err(e) = actions {
            (self.log)(&cbb_core::said!("cbb: the quick actions could not be turned on: {}", e.for_log()));
        }
    }

    /// Forgets the group: its records, and what this computer kept of it.
    /// Remote paste and the quick actions turn off, since they were allowed to
    /// the devices of the group that is left; the other settings stay.
    fn forget_group(&self, over: Option<Over>) -> Result<(), api::Error> {
        Disk::erase(&self.state_dir, over)?;
        *self.lan.lock().unwrap() = None;
        self.keys_in.lock().unwrap().clear();
        // It looks for networks, which it would note once more.
        self.leave_network();
        self.forget_networks();
        self.refusals.clear();
        for name in [ARRANGEMENT, remotepaste::LOG_FILE, actions::LOG_FILE] {
            let path = self.state_dir.join(name);
            if let Err(e) = std::fs::remove_file(&path).or_else(|e| match e.kind() {
                std::io::ErrorKind::NotFound => Ok(()),
                _ => Err(e),
            }) {
                (self.log)(&cbb_core::said!("cbb: {} of the group that is left stays: {}", path.display(), e));
            }
        }
        // The group is gone, so what fails here only goes to the log.
        if let Err(e) = self.save_paste(remotepaste::Settings::default()) {
            (self.log)(&cbb_core::said!("cbb: remote paste could not be turned off: {}", e.for_log()));
        }
        if let Err(e) = self.actions_off() {
            (self.log)(&cbb_core::said!("cbb: the quick actions could not be turned off: {}", e.for_log()));
        }
        Ok(())
    }

    pub(super) fn in_group(&self) -> bool {
        self.engine().hello(&api::EngineHello::default()).in_group
    }

    /// Err, in the user's words, while the device is in no group.
    pub(super) fn needs_group(&self) -> Result<()> {
        if self.in_group() { Ok(()) } else { Err(group::error(error::no_group())) }
    }
}

#[cfg(all(test, unix))]
pub(super) mod tests;
