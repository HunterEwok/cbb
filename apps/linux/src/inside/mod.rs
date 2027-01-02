// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The engine inside the app, for a sandbox without the service, and what
//! this computer gives to it: a key of the desktop's key store, the
//! clipboard, and the news of the network and of its sleep.

use std::cell::Cell;
use std::io::Read;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::Ordering;

use cbb_desk::api::{EngineConfig, ErrorMode};
use cbb_desk::engine::Engine;
use cbb_desk::log::Log;
use cbb_desk::model::told::Teller;
use cbb_desk::settings::Settings;
use cbb_desk::system::System;
use cbb_desk::{Later, aside};
use futures_channel::mpsc;
use gtk::gio::prelude::*;
use gtk::{gdk, gio, glib};

use crate::shell::desktop::Desktop;
use crate::shell::portal;
use alone::{Alone, Around, Item};
use board::Board;
use core::Core;

pub mod alone;
pub mod board;
pub mod card;
pub mod core;

/// What the engine shows and does for the app beside its own (docs/api.md, "The engine inside the app").
const HOST: [&str; 2] = ["media.receive", "recovery.card"];

pub fn engine(desktop: &Desktop, settings: &Rc<Settings>, log: &Rc<Log>) -> Rc<dyn Engine> {
    let folder = glib::user_data_dir().join("cbb/engine");
    let surroundings = Rc::new(Surroundings {
        desktop: desktop.clone(),
        board: gdk::Display::default().map(|display| Board::new(&display, log.clone())),
        last: Cell::default(),
    });
    // What an app that ended in between left there.
    let incoming = desktop.incoming();
    if incoming.exists()
        && let Err(e) = std::fs::remove_dir_all(&incoming)
    {
        log.write(&format!("the files of the last time stay in {}: {e}", incoming.display()));
    }
    if let Err(e) = private(&folder) {
        log.write(&format!("the folder of the engine, {}: {e}", folder.display()));
    }
    let config = config(&folder, settings, log);
    let says = lines(log);
    let open_keys = desktop.open_keys();
    let opens = Box::new(move || {
        let folder_key = folder_key(&says);
        open_keys.store(folder_key.is_empty(), Ordering::Relaxed);
        EngineConfig { folder_key, ..config.clone() }
    });
    let inner = Core::new(opens, lines(log));
    let alone = Alone::new(Rc::new(inner), surroundings.clone(), log.clone());
    if let Some(board) = &surroundings.board {
        let copied = alone.clone();
        board.on_copied(move || copied.copied());
        let board = board.clone();
        desktop.on_active(move |now| board.active(now));
    }
    follow(&alone);
    Rc::new(alone)
}

/// What the engine opens with, but for the key of its folder.
pub fn config(folder: &Path, settings: &Rc<Settings>, log: &Rc<Log>) -> EngineConfig {
    let named = settings.device_name();
    let name = if named.is_empty() { glib::host_name().to_string() } else { named };
    let details = Teller::new(settings.clone(), log.clone()).details();
    EngineConfig {
        dir: folder.to_string_lossy().into_owned(),
        name: name_of(&name),
        os: "linux".into(),
        os_version: system_name(Path::new("/run/host/os-release")),
        version: VERSION.into(),
        errors: if details { ErrorMode::Debug } else { ErrorMode::Release } as i32,
        host: HOST.map(str::to_owned).to_vec(),
        // A sandbox has no way to the security chip.
        keys_in_file: true,
        ..EngineConfig::default()
    }
}

/// The version of the release, which its build gives; "dev" for another one.
pub const VERSION: &str = match option_env!("CBB_VERSION") {
    Some(version) => version,
    None => "dev",
};

/// A name that the records of a group take: 1 to 64 bytes without control characters.
fn name_of(name: &str) -> String {
    let mut short = String::new();
    for c in name.trim().chars().filter(|c| !c.is_control()) {
        if short.len() + c.len_utf8() > 64 {
            break;
        }
        short.push(c);
    }
    if short.is_empty() { "Linux".to_owned() } else { short }
}

/// The system of the computer, whose sandbox has a system of its own inside.
fn system_name(host: &Path) -> String {
    let inside = || glib::os_info("PRETTY_NAME").map(String::from);
    let host = std::fs::read_to_string(host).ok();
    let named = host.iter().flat_map(|all| all.lines()).find_map(|line| line.strip_prefix("PRETTY_NAME="));
    named.map(|name| name.trim_matches(['"', '\'']).to_owned()).or_else(inside).unwrap_or_default()
}

/// Only this user reads what is in the folder.
fn private(folder: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(folder)?;
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700))
}

/// The lines of the engine's threads, written by the window's.
fn lines(log: &Rc<Log>) -> core::Logs {
    let (send, mut lines) = mpsc::unbounded::<String>();
    let log = log.clone();
    glib::spawn_future_local(async move {
        while let Ok(line) = lines.recv().await {
            log.write(&line);
        }
    });
    Box::new(move |line| _ = send.unbounded_send(line.to_owned()))
}

// MARK: The key of the engine's folder

/// The key under which the engine's files are sealed, from the secret that
/// the desktop's key store keeps for this app alone. Without a key store the
/// files are open to who reads the folder, as a key beside them would be, and
/// the card of this device says so.
fn folder_key(log: &core::Logs) -> Vec<u8> {
    let context = glib::MainContext::new();
    let asked = context.with_thread_default(|| context.block_on(secret()));
    match asked.unwrap_or_else(|e| Err(e.to_string())) {
        Ok(secret) => key_of(&secret),
        Err(why) => {
            log(&format!("no key store gives the key of the engine's folder: {why}"));
            Vec::new()
        }
    }
}

async fn secret() -> Result<Vec<u8>, String> {
    let bus = portal::bus().await.map_err(|e| e.to_string())?;
    let (mut read, write) = std::io::pipe().map_err(|e| e.to_string())?;
    let fd = OwnedFd::from(write);
    let handle = glib::variant::Handle(0).to_variant();
    let options = glib::VariantDict::new(None);
    portal::ask(&bus, "Secret", "RetrieveSecret", vec![handle], Some(fd), options).await.map_err(|e| e.to_string())?;
    let mut secret = Vec::new();
    read.read_to_end(&mut secret).map_err(|e| e.to_string())?;
    // The portal gives 64 random bytes; fewer than a key has are no secret.
    if secret.len() < 32 { Err(format!("the secret has {} bytes", secret.len())) } else { Ok(secret) }
}

/// The secret serves the whole app, so this key has its own name in it.
fn key_of(secret: &[u8]) -> Vec<u8> {
    let mut hash = glib::Checksum::new(glib::ChecksumType::Sha256).expect("GLib has SHA-256");
    hash.update(b"cbb engine folder v1\n");
    hash.update(secret);
    hash.digest()
}

// MARK: What the system says by itself

fn follow(engine: &Alone) {
    let network = gio::NetworkMonitor::default();
    let changed = engine.clone();
    network.connect_network_changed(move |_, _| changed.network_changed());
    // It goes on for as long as the app.
    std::mem::forget(network);
    let sleeps = engine.clone();
    glib::spawn_future_local(async move {
        let Ok(bus) = gio::bus_get_future(gio::BusType::System).await else { return };
        let hears = bus.subscribe_to_signal(
            Some("org.freedesktop.login1"),
            Some("org.freedesktop.login1.Manager"),
            Some("PrepareForSleep"),
            Some("/org/freedesktop/login1"),
            None,
            gio::DBusSignalFlags::NONE,
            move |signal| {
                if let Some((now,)) = signal.parameters.get::<(bool,)>() {
                    sleeps.sleeps(now);
                }
            },
        );
        std::mem::forget(hears);
    });
}

// MARK: What the engine asks for

struct Surroundings {
    desktop: Desktop,
    /// Nothing without a display.
    board: Option<Rc<Board>>,
    last: Cell<u32>,
}

impl Around for Surroundings {
    fn read(&self) -> Later<Option<Item>> {
        let board = self.board.clone();
        Box::pin(async move { board?.read().await })
    }

    fn write(&self, item: Item) {
        if let Some(board) = &self.board {
            board.write(&item);
        }
    }

    fn clear_if_unchanged(&self) {
        if let Some(board) = &self.board {
            board.clear_if_unchanged();
        }
    }

    fn has_camera(&self) -> bool {
        self.desktop.has_camera()
    }

    fn new_folder(&self) -> std::io::Result<PathBuf> {
        self.last.set(self.last.get() + 1);
        let folder = self.desktop.incoming().join(format!("copy-{}", self.last.get()));
        private(&folder).map(|()| folder)
    }

    fn model(&self) -> String {
        let read = |name: &str| std::fs::read_to_string(format!("/sys/class/dmi/id/{name}")).unwrap_or_default();
        format!("{} {}", read("sys_vendor").trim(), read("product_name").trim()).trim().to_owned()
    }

    fn version(&self) -> String {
        VERSION.to_owned()
    }

    fn post(&self, url: String, body: Vec<u8>) -> Later<Result<Vec<u8>, String>> {
        aside(move || cbb_member::bugs::post(&url, &body).map_err(|e| e.for_log()))
    }
}

#[cfg(test)]
mod tests;
