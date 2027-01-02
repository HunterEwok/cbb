// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The engine inside an app (docs/api.md, "The engine inside the app"):
//! `cbb_engine::cpb` for the group and the clipboard, and here what the app
//! gives it, its folder for the bug reports and the order of the tiles, and
//! its way to a YubiKey.
//!
//! The records of the group are in the app's folder
//! (`cbb_engine::cpb::disk`). It finds the devices of its local network itself
//! ([`near`]), unless the app does (`EngineConfig.no_mdns`).

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use cbb_api::v1::{self as api, process_answer, request::Op, response::Result as R};
use cbb_core::bus::group::Recovery;
use cbb_core::bus::mark::KeyPlace;
use cbb_core::bus::member::About;
use cbb_core::bus::moving::Key;
use cbb_core::bytes::b64;
use cbb_core::sheet::secret;
use cbb_core::sheet::yubikey::{self, Which};
use cbb_engine::cpb::chip::OwnerChip;
use cbb_engine::cpb::disk::{Disk, KeyStore, Over, Vault};
use cbb_engine::cpb::lan::{Home as Local, Lan, PORT};
use cbb_engine::cpb::moving::Copies;
use cbb_engine::cpb::{Cpb, Home, Place, Setup, Start};
use cbb_engine::error::{self, Details};
use cbb_engine::json::{At, Kind, b64_field, core_error, json_answer, put};
use cbb_engine::{Answer, Log, capability};
use cbb_member::bugs::Bugs;
use cbb_member::copies::Limits;
use cbb_member::nearby::{self, Around};
use serde_json::{Value, json};
use zeroize::Zeroizing;

use super::chip::Chip;
use super::near::{Near, Own, OwnNetworks, System};
use super::owner::Person;
use super::{Host, host};

/// The order of the tiles, in the app's folder.
const ARRANGEMENT: &str = "arrangement.json";
/// The files of other devices that nobody took yet, in the same folder.
const RECEIVED: &str = "received";

/// An app as the engine's place.
struct App {
    dir: PathBuf,
    host: Host,
    chip: Option<Arc<Chip>>,
    log: Log,
    bugs: Bugs,
    os: String,
    os_version: String,
    version: String,
    /// What the app says it provides (EngineConfig.host).
    provides: Vec<String>,
    /// How the app opened the engine.
    config: api::EngineConfig,
    /// The addresses of this phone, for the door of its group.
    own: Own,
    /// The phone on the local network; None in no group, or where the app
    /// looks for the devices itself.
    near: Mutex<Option<Near>>,
}

impl App {
    fn new(
        c: &api::EngineConfig,
        host: Host,
        chip: Option<Arc<Chip>>,
        dir: PathBuf,
        own: Own,
        near: Option<Near>,
    ) -> Result<App, api::Error> {
        Ok(App {
            bugs: Bugs::in_app(&dir),
            dir,
            host,
            chip,
            log: host.log(),
            os: c.os.clone(),
            os_version: c.os_version.clone(),
            version: c.version.clone(),
            provides: c.host.clone(),
            config: c.clone(),
            own,
            near: Mutex::new(near),
        })
    }
}

/// What the group on `disk` starts with.
fn start_of(disk: Disk, c: &api::EngineConfig, own: &Own, log: &Log) -> Result<Start, api::Error> {
    let clock = Arc::new(|| u64::try_from(cbb_member::uptime::now().as_millis()).unwrap_or(u64::MAX));
    let gate = OwnNetworks { own: own.clone(), anywhere: c.no_mdns };
    let mut start = Start::of(disk, Box::new(gate), clock, log.clone())?;
    if c.keys_in_file {
        // The key of the folder may lie with the system, which on this phone
        // keeps it in software: only the app knows that.
        start.key = KeyPlace::File;
    }
    Ok(start)
}

fn key_store(c: &api::EngineConfig) -> Result<KeyStore, api::Error> {
    KeyStore::new(&c.folder_key, c.keys_in_file)
}

/// Whether this phone may hold the keys of a group: never in a file, but for a
/// debug build on an emulator, which has no hardware for them.
fn may_own(c: &api::EngineConfig) -> bool {
    !c.keys_in_file || c.emulator
}

/// What the group in the app's folder starts with; None in no group.
fn saved_group(
    dir: &Path,
    c: &api::EngineConfig,
    own: &Own,
    log: &Log,
) -> Result<Option<Result<Start, api::Error>>, api::Error> {
    let disk = match Disk::open(dir, &key_store(c)?) {
        Ok(disk) => disk,
        // The key store does not answer now, as before the first unlock: the
        // app opens the engine again once it does.
        Err(e) if e.code == "records/key" && c.folder_key.is_empty() => return Err(e),
        Err(e) => return Ok(Some(Err(e))),
    };
    Ok(disk.map(|d| start_of(d, c, own, log)))
}

/// The phone on the network of the group `start` begins with.
fn near(start: &Start, c: &api::EngineConfig, own: Own, log: &Log) -> Result<Option<Near>, api::Error> {
    let Some(lan) = &start.lan else { return Ok(None) };
    for p in &c.peers {
        match p.parse() {
            Ok(at) => lan.found(p, &[at]),
            Err(e) => log(&cbb_core::said!("engine: {} is no address of a device: {}", p, e)),
        }
    }
    if c.no_mdns {
        return Ok(None);
    }
    // Android's foreground service keeps the app at work, and Aurora OS and
    // Sailfish OS let one that is minimized run; iOS and HarmonyOS stop it
    // soon after it left the screen.
    let goes_on = matches!(c.os.as_str(), "android" | "aurora" | "sailfish");
    let near = Near::start(lan.clone(), own, goes_on, System::PHONE, log.clone());
    near.map(Some).map_err(|e| error::bug("engine/thread", e.to_string()))
}

/// What this device says of itself. The systems of phones and watches, and the
/// sandbox of a computer's app, keep the address of the network card to
/// themselves, so it names none.
fn about(c: &api::EngineConfig) -> About {
    let form = match c.os.as_str() {
        "watchos" => "watch",
        "macos" => "laptop",
        "windows" | "linux" => "desktop",
        _ => "phone",
    };
    About {
        version: c.version.clone(),
        form: form.into(),
        os: c.os.clone(),
        os_version: c.os_version.clone(),
        ..Default::default()
    }
}

pub(super) fn open(c: &api::EngineConfig, host: Host, chip: Option<Arc<Chip>>) -> Result<Cpb, api::Error> {
    if c.dir.is_empty() {
        return Err(error::refused("api/args", "The engine needs the app's folder."));
    }
    let dir = PathBuf::from(&c.dir);
    let log = host.log();
    match cbb_engine::erase::group_of_0_6(&dir) {
        Ok(false) => {}
        Ok(true) => log("engine: the group of CBB 0.6 is erased"),
        // The next start goes on with it.
        Err(e) => log(&cbb_core::said!("engine: the group of CBB 0.6 is not erased yet: {}", e)),
    }
    let own = Own::default();
    let start = saved_group(&dir, c, &own, &log)?;
    let near = match &start {
        Some(Ok(s)) => near(s, c, own.clone(), &log)?,
        _ => None,
    };
    let app = App::new(c, host, chip, dir, own, near)?;
    // A report the person allowed always goes now, one the core would not
    // make again stops waiting.
    app.bugs.start(&[], &*log);
    let setup = Setup { place: "inapp", name: c.name.clone(), about: about(c), events: host.events(), log };
    Ok(Cpb::open(setup, Box::new(app), start))
}

/// A bug report's file that could not be read or written.
fn bug_error(e: cbb_member::error::Error) -> api::Error {
    error::failed("bug/files", "The bug report could not be kept.").details(e.for_log())
}

/// What the YubiKey did not do for a process, under the code every client has
/// for it.
fn of_card(e: api::Error) -> api::Error {
    if e.code == "core/failed" { api::Error { code: "recovery/card".into(), ..e } } else { e }
}

/// The limits as the app API says them.
fn shown(l: Limits) -> api::Settings {
    let bytes = |n: i64| u64::try_from(n).unwrap_or(0);
    api::Settings { max_copy: bytes(l.home), max_copy_away: bytes(l.away) }
}

/// Where the recovery key is, as a step on the YubiKey says.
fn place_of(answer: &Value) -> Result<yubikey::Place, api::Error> {
    let place = b64_field(answer.at("place")).as_slice().try_into().ok().and_then(yubikey::Place::read);
    place.ok_or_else(|| error::bug("recovery/card", "the YubiKey step names no place"))
}

impl Place for App {
    fn sends_requests(&self) -> bool {
        self.provides(capability::REQUESTS)
    }

    fn call(&self, op: Op, names: &dyn Fn() -> Vec<String>) -> Answer {
        let done = || Ok(R::Done(api::Done {}));
        match op {
            Op::EngineBug(_) => Ok(R::EngineBug(self.bugs.answer(&names()).map_err(bug_error)?)),
            Op::EngineBugAnswer(a) if a.allow => {
                self.bugs.allow(a.always, &names()).map_err(bug_error)?;
                done()
            }
            Op::EngineBugAnswer(_) => {
                self.bugs.cancel();
                done()
            }
            Op::EngineBugReport(r) => {
                self.file_bug(r, &names());
                Ok(R::EngineBug(self.bugs.answer(&names()).map_err(bug_error)?))
            }
            Op::HostBugOutbox(_) => {
                let posts = self.bugs.outbox().map_err(bug_error)?;
                let post = |(fingerprint, version, url, body): (String, String, String, String)| {
                    api::host_bug_outbox_result::Post { fingerprint, version, url, body: body.into_bytes() }
                };
                Ok(R::HostBugOutbox(api::HostBugOutboxResult { posts: posts.into_iter().map(post).collect() }))
            }
            Op::HostBugSent(b) => {
                self.bugs.sent(&b.fingerprint, b.ok, &b.fixed_in).map_err(|e| {
                    error::refused("bug/unknown", "No report with this fingerprint waits.").details(e.for_log())
                })?;
                done()
            }
            Op::SettingsGet(_) => Ok(R::Settings(shown(self.limits()))),
            Op::SettingsSet(s) => Ok(R::Settings(shown(self.set_limits(s)?))),
            Op::HostCard(c) => Ok(R::HostCard(self.card(c)?)),
            op => host::call(op),
        }
    }

    fn capabilities(&self) -> Vec<String> {
        let creates = self.host.owner.is_some() && may_own(&self.config);
        let own = [capability::RECOVERY_CARD, capability::PRESENCE, capability::MEDIA_RECEIVE];
        let own = own.into_iter().filter(|o| self.provides(o));
        [capability::QR_READ, capability::MEDIA_SEND]
            .into_iter()
            .chain(creates.then_some(capability::GROUP_CREATE))
            .chain(own)
            .map(str::to_owned)
            .collect()
    }

    /// Only an app that shows them to the person takes files: others would lie
    /// here unseen.
    fn received(&self) -> Option<PathBuf> {
        self.provides(capability::MEDIA_RECEIVE).then(|| self.dir.join(RECEIVED))
    }

    fn most(&self) -> (u64, u64) {
        let limits = shown(self.limits());
        (limits.max_copy, limits.max_copy_away)
    }

    fn on_screen(&self, on: bool) -> bool {
        self.near().as_ref().map_or(on, |n| n.on_screen(on))
    }

    fn exchanges(&self, on: bool) -> Option<bool> {
        self.near().as_ref().map(|n| n.exchanges(on))
    }

    fn moved(&self) {
        if let Some(near) = self.near().as_ref() {
            near.moved();
        }
    }

    fn bug_waits(&self) -> bool {
        self.bugs.waiting()
    }

    fn arrangement(&self) -> Option<Vec<u8>> {
        std::fs::read(self.dir.join(ARRANGEMENT)).ok()
    }

    fn keep_arrangement(&self, bytes: &[u8]) -> Result<(), api::Error> {
        use cbb_member::files;
        files::write_atomic(&self.dir.join(ARRANGEMENT), bytes, 0o600)
            .map_err(|e| files::not_kept("devices/arrange", "The order of the devices could not be kept.", &e))
    }

    fn qr_rows(&self, text: &str) -> Vec<String> {
        crate::answer::modules(text).unwrap_or_else(|e| {
            (self.log)(&cbb_core::said!("engine: a QR code: {}", e));
            Vec::new()
        })
    }

    fn home(&self) -> Result<Home, api::Error> {
        Ok(Home { dir: self.dir.clone(), vault: Box::new(key_store(&self.config)?) })
    }

    fn owner(&self) -> Result<Box<dyn Vault>, api::Error> {
        if !may_own(&self.config) {
            let m = "This device keeps its keys in a file, so it can be in a group and cannot make one.";
            return Err(error::refused("group/keys", m));
        }
        Ok(Box::new(Person(self.host)))
    }

    fn chip(&self) -> Result<Arc<dyn OwnerChip>, String> {
        let chip = self.chip.clone().ok_or("the app of this system uses no chip that makes such keys")?;
        Ok(chip)
    }

    fn copies(&self) -> Box<dyn Copies> {
        // An app that finds the devices itself names them as its peers.
        let peers = self.config.peers.iter().filter_map(|p| p.parse().ok()).collect();
        let (at, mdns) = ((System::PHONE.networks)(), System::PHONE.mdns && !self.config.no_mdns);
        Box::new(Around { at, peers, mdns, home: Local { cgnat: false }, log: self.log.clone() })
    }

    fn reached(&self, lan: &Lan) -> Vec<SocketAddr> {
        nearby::reached(lan, &(System::PHONE.networks)(), PORT, &*self.log)
    }

    fn start(&self, disk: Disk) -> Result<Start, api::Error> {
        let start = start_of(disk, &self.config, &self.own, &self.log)?;
        let near = near(&start, &self.config, self.own.clone(), &self.log)?;
        // The person who made the group is looking at it.
        if let Some(n) = &near {
            n.on_screen(true);
        }
        *self.near() = near;
        Ok(start)
    }

    fn seal(&self, card: &process_answer::Card, recovery: &Recovery) -> Result<yubikey::Place, api::Error> {
        let mut req = json!({
            "op": "seal", "pin": card.pin, "recovery": { "secret": b64::encode(recovery.seed.as_slice()) },
            "management": (!card.management.is_empty()).then(|| b64::encode(&card.management)),
        });
        let sealed = self.on_card(&mut req, &recovery.tag(), &card.transport).map_err(of_card)?;
        place_of(&sealed)
    }

    fn unseal(&self, card: &process_answer::Card, which: Which<'_>) -> Result<Key, api::Error> {
        let mut req = json!({ "op": "open", "pin": card.pin, "not": which.not, "slot": which.slot });
        let opened = self.on_card(&mut req, which.tag.unwrap_or_default(), &card.transport).map_err(of_card)?;
        let seed = Zeroizing::new(b64_field(opened.at("secret")));
        let seed = seed.as_slice().try_into().map(secret);
        let seed = seed.map_err(|_| error::bug("recovery/card", "the secret is not 32 bytes"))?;
        Ok(Key { seed, place: Some(place_of(&opened)?) })
    }

    fn erase(
        &self,
        card: &process_answer::Card,
        place: &yubikey::Place,
        is: &dyn Fn(&[u8; 32]) -> bool,
    ) -> Result<(), api::Error> {
        let app = (self.transmit()?, self.host.ctx as usize);
        crate::piv::erase(card, place, is, app)
            .map_err(|e| error::failed("recovery/card", e.message()).details(e.for_log()))
    }

    fn over(&self) -> Option<Over> {
        Disk::over(&self.dir)
    }

    fn forget_group(&self, over: Option<Over>) -> Result<(), api::Error> {
        *self.near() = None;
        Disk::erase(&self.dir, over)?;
        let tiles = self.dir.join(ARRANGEMENT);
        if let Err(e) = std::fs::remove_file(&tiles)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            // The group is gone, so this only goes to the log.
            (self.log)(&cbb_core::said!("engine: {} stays: {}", tiles.display(), e));
        }
        Ok(())
    }
}

impl App {
    /// Whether the app says that it provides this.
    fn provides(&self, capability: &str) -> bool {
        self.provides.iter().any(|p| p == capability)
    }

    /// The largest copy of images or files. Limits that do not read are those of
    /// a new device; the log says why.
    fn limits(&self) -> Limits {
        Limits::load(&self.dir).unwrap_or_else(|e| {
            (self.log)(&cbb_core::said!("engine: the largest copy: {}", e.for_log()));
            Limits::default()
        })
    }

    fn set_limits(&self, s: api::SettingsSet) -> Result<Limits, api::Error> {
        for (name, bytes) in [("max-copy", s.max_copy), ("max-copy-away", s.max_copy_away)] {
            if let Some(n) = bytes {
                Limits::set(&self.dir, name, &n.to_string()).map_err(|e| {
                    core_error(&json!({ "message": e.message(), "details": e.details() }), Kind::Refused)
                })?;
            }
        }
        Ok(self.limits())
    }

    /// Files a break's report (docs/api.md, "Bug reports"), as this app.
    fn file_bug(&self, r: api::EngineBugReport, names: &[String]) {
        let e = r.error.unwrap_or_default();
        let input = json!({
            "kind": r.kind, "name": e.code, "message": e.message, "details": e.details,
            "app": if r.app.is_empty() { self.os.clone() } else { r.app }, "version": self.version, "build": r.build,
            "os": self.os, "os_version": self.os_version, "model": r.model, "arch": r.arch,
            "log": cbb_core::bug::recent(), "names": r.names,
        });
        match self.bugs.report(input) {
            Ok(()) => self.bugs.start(names, &*self.log),
            Err(err) => (self.log)(&cbb_core::said!("engine: a bug report not kept: {}", err.for_log())),
        }
    }

    fn near(&self) -> MutexGuard<'_, Option<Near>> {
        self.near.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn transmit(&self) -> Result<crate::piv::TransmitFn, api::Error> {
        self.host.transmit.ok_or_else(|| error::unavailable("recovery.card: the app has no card callback"))
    }

    /// One step on the YubiKey at the phone, for the group with this tag.
    fn on_card(&self, req: &mut Value, group: &str, transport: &str) -> Result<Value, api::Error> {
        put(req, "group", json!(group));
        put(req, "transport", json!(if transport.is_empty() { "apdu" } else { transport }));
        let transmit = self.transmit()?;
        let asked = Zeroizing::new(req.to_string());
        json_answer(&crate::piv::run(asked.as_bytes(), transmit, self.host.ctx as usize), Kind::Failed)
    }

    /// host.card: seals or opens the recovery secret on a YubiKey.
    fn card(&self, c: api::HostCard) -> Result<api::HostCardResult, api::Error> {
        use api::host_card::Op;
        let mut req = match c.op.ok_or_else(|| error::refused("api/args", "Say whether to seal or open."))? {
            Op::Seal(s) => {
                let kind = if s.recovery.starts_with("CBBR") { "qr" } else { "text" };
                json!({
                    "op": "seal", "pin": s.pin, "recovery": { kind: s.recovery },
                    "management": (!s.management.is_empty()).then(|| b64::encode(&s.management)),
                })
            }
            Op::Open(o) => json!({ "op": "open", "pin": o.pin }),
        };
        let r = self.on_card(&mut req, &c.group, &c.transport)?;
        Ok(api::HostCardResult {
            slot: r.at("slot").as_u64().unwrap_or_default() as u32,
            default_key: r.at("default_key").as_bool().unwrap_or(false),
            secret: b64_field(r.at("secret")),
        })
    }
}

#[cfg(test)]
mod tests;
