// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The service's engine (docs/api.md, "The engine on the bus"):
//! `cbb_engine::cpb` has the group and the clipboard, and the service is the
//! place around it: it keeps the order of the tiles, carries out the
//! commands for this computer and gives its own answers on the sockets
//! before the engine is asked (`api`, `group`).
//!
//! The records of the group are in the service's state folder
//! (`cbb_engine::cpb::disk`), and `serve_network` opens the port where the
//! group's other devices reach this one.

use std::sync::Weak;

use cbb_api::v1::{self as api, event::Event as E, request::Op};
use cbb_engine::cpb::disk::{Disk, FOLDER};
use cbb_engine::cpb::{Command, Commander, Cpb, Place, Setup, Start};
use cbb_engine::error::{self, Details};
use cbb_engine::{Answer, Engine, capability};

use super::*;

/// The order of the tiles, in the service's state folder.
const ARRANGEMENT: &str = "arrangement.json";

/// The service as the engine's place. The engine belongs to the service, so
/// it holds it weakly.
struct Around(Weak<Service>);

impl Around {
    fn service(&self) -> Result<Arc<Service>, api::Error> {
        self.0.upgrade().ok_or_else(|| error::refused("engine/closed", "The engine stopped."))
    }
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

    fn bug_waits(&self) -> bool {
        self.0.upgrade().is_some_and(|s| s.bugs.waiting())
    }

    fn arrangement(&self) -> Option<Vec<u8>> {
        std::fs::read(self.0.upgrade()?.state_dir.join(ARRANGEMENT)).ok()
    }

    fn keep_arrangement(&self, bytes: &[u8]) -> Result<(), api::Error> {
        files::write_atomic(&self.service()?.state_dir.join(ARRANGEMENT), bytes, 0o600).map_err(|e| {
            error::failed("devices/arrange", "The order of the devices could not be kept.").details(e.for_log())
        })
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
        let by = disk.kept_by().unwrap_or("file").to_owned();
        (self.log)(&cbb_core::said!("cbb: the group's records are open, their key is in: {}", by));
        let _ = self.keys_in.set(by);
        if let Err(e) = crate::vault::leave_out_of_backups(&self.state_dir.join(FOLDER)) {
            (self.log)(&cbb_core::said!("cbb: a backup may take the group's records: {}", e));
        }
        let clock = Arc::new(|| u64::try_from(uptime::now().as_millis()).unwrap_or(u64::MAX));
        let log = self.log.clone();
        let log = Arc::new(move |l: &str| log(&cbb_core::said!("cbb: {}", l)));
        Some(Start::of(disk, Box::new(crate::interfaces::Reach::new()), clock, log))
    }

    /// Opens the port to the local network, or another one when it is taken,
    /// and connects to `peers`. A failure is no end: this device may still
    /// connect to the others.
    pub(super) fn serve_network(&self, port: Option<u16>, peers: &[std::net::SocketAddr]) {
        let only = crate::interfaces::only();
        if !only.is_empty() {
            (self.log)(&cbb_core::said!("cbb: devices connect only through {} (CBB_INTERFACES)", only.join(", ")));
        }
        for p in peers {
            let found = api::HostFound { key: p.to_string(), addrs: vec![p.to_string()], ..Default::default() };
            if let Err(e) = self.engine().call(Op::HostFound(found)) {
                (self.log)(&cbb_core::said!("cbb: no connection to {}: {}", p, group::error(e).for_log()));
            }
        }
        let Some(port) = port else { return };
        let listen = |port: u16| match self.engine().call(Op::HostListen(api::HostListen { port: port.into() })) {
            Ok(cbb_api::v1::response::Result::HostListen(l)) => Ok(l.port),
            Ok(_) => Err(error::bug("engine/answer", "host.listen")),
            Err(e) => Err(e),
        };
        let opened = listen(port).or_else(|e| {
            (self.log)(&cbb_core::said!("cbb: port {} is not free, so another one opens: {}", port, e.details));
            listen(0)
        });
        match opened {
            Ok(p) => {
                self.port.store(p, Ordering::SeqCst);
                (self.log)(&cbb_core::said!("cbb: devices of the group reach this one at port {}", p));
            }
            Err(e) => (self.log)(&cbb_core::said!("cbb: no port for the group: {}", group::error(e).for_log())),
        }
    }

    /// Opens the engine, in the group `start` gives it or in none.
    pub(super) fn open_engine(self: &Arc<Self>, start: Option<Result<Start, api::Error>>) -> Cpb {
        let events = Arc::downgrade(self);
        let log = self.log.clone();
        let setup = Setup {
            place: "service",
            name: self.name.clone(),
            os: crate::admin::os_name().into(),
            os_version: crate::admin::os_version(),
            about: cbb_core::bus::member::About { version: VERSION.into(), form: crate::admin::form().into() },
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
    fn heard(&self, e: E) {
        if let E::ClipArrived(c) = &e {
            self.arrived(c);
        }
        self.api.emit(e);
    }

    fn arrived(&self, c: &api::Copy) {
        let kind = if c.kind == api::CopyKind::Secret as i32 { Kind::Secret } else { Kind::Text };
        let from = c.origin.as_ref().map(|o| o.name.clone()).unwrap_or_default();
        if c.text.is_empty() || !self.clipboard.write(&c.text, kind) {
            return;
        }
        (self.log)(&cbb_core::said!("cbb: wrote a {} of {} bytes from {from}", kind_name(kind), c.text.len()));
        self.deliver(WriteReq {
            text: c.text.clone(),
            kind,
            via: Via::Copy,
            seq: self.next_write(),
            ttl: (kind == Kind::Secret).then(|| Duration::from_millis(c.ttl_ms)),
        });
    }

    /// Sends `text` to the group and puts it into this computer's
    /// clipboard, unless it is there.
    pub(super) fn send(&self, text: String, kind: Kind, via: Via) -> Result<Option<api::Copy>, api::Error> {
        crate::clip::check_text(&text).map_err(|e| error::refused("clip/text", e.message()).details(e.details()))?;
        let sent = self.engine().call(Op::ClipSend(api::ClipSend { text: text.clone(), secret: kind == Kind::Secret }));
        let cbb_api::v1::response::Result::ClipSend(sent) = sent? else {
            return Err(error::bug("engine/answer", "clip.send"));
        };
        if self.clipboard.write(&text, kind) {
            self.deliver(WriteReq { text, kind, via, seq: self.next_write(), ttl: None });
        }
        Ok(sent.copy)
    }

    /// A watcher reported a copy of this computer's user.
    pub(super) fn copied(&self, text: &str, kind: Kind) -> Result<()> {
        crate::clip::check_text(text)?;
        if !self.clipboard.copied(text, kind) || !self.in_group() {
            return Ok(());
        }
        let c = api::ClipSend { text: text.to_owned(), secret: kind == Kind::Secret };
        self.engine().call(Op::ClipSend(c)).map(drop).map_err(group::error)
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
mod tests;
