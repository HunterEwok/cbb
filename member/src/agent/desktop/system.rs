// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The session of Linux and FreeBSD, as agent/session.rs asks for it, besides
//! its clipboard.

use std::ffi::OsStr;
use std::fs::{File, TryLockError};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Component, Path, PathBuf};

use crate::fail::{Fail, refuse};

fn set(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// The folder of what programs can make again.
pub fn cache_dir() -> Option<PathBuf> {
    match set("XDG_CACHE_HOME") {
        Some(dir) => Some(dir).filter(|d| d.is_absolute()),
        None => set("HOME").map(|h| h.join(".cache")),
    }
}

/// The user's downloads: the folder that user-dirs.dirs names, or Downloads
/// in the home folder.
pub fn downloads() -> Option<PathBuf> {
    let home = set("HOME")?;
    let named = crate::actions::user_config_dir()
        .and_then(|conf| std::fs::read(conf.join("user-dirs.dirs")).ok())
        .and_then(|conf| xdg_downloads(&conf, &home));
    Some(named.unwrap_or_else(|| home.join("Downloads")))
}

/// Here the service runs the system's quick actions itself.
pub fn preset(_: &str) -> Result<(), Fail> {
    refuse("this session runs no presets: the service runs them")
}

/// Whether this is a login screen's session, as logind says: it has no user
/// whose clipboard the agent could link, and its desktop starts the user units
/// like every other (gdm-greeter).
pub fn login_screen() -> bool {
    let id = std::env::var("XDG_SESSION_ID").ok().filter(|id| !id.is_empty()).unwrap_or_else(|| "auto".into());
    crate::lockcheck::show(&id, &["Class"]).get("Class").is_some_and(|c| c == "greeter")
}

/// What makes this the user's only agent: the user unit and the autostart
/// entry may both start one. It lasts as long as the process; without a
/// runtime directory, running twice beats not running.
struct Only {
    _file: Option<File>,
}

pub fn only() -> Option<impl Sized> {
    let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR").filter(|d| !d.is_empty()) else {
        return Some(Only { _file: None });
    };
    let at = Path::new(&dir).join("cbb-agent.lock");
    let file = File::options().read(true).write(true).create(true).truncate(false).mode(0o600).open(at).ok();
    match file.as_ref().map(File::try_lock) {
        Some(Err(TryLockError::WouldBlock)) => None,
        _ => Some(Only { _file: file }),
    }
}

/// The downloads folder that a user-dirs.dirs names: an absolute path, or
/// one from $HOME; None when it names none, or the home folder itself, which
/// stands for none.
pub(crate) fn xdg_downloads(conf: &[u8], home: &Path) -> Option<PathBuf> {
    conf.split(|b| *b == b'\n').find_map(|line| {
        let mut v = line.trim_ascii().strip_prefix(b"XDG_DOWNLOAD_DIR=")?;
        while let Some(rest) = v.strip_prefix(b"\"") {
            v = rest;
        }
        while let Some(rest) = v.strip_suffix(b"\"") {
            v = rest;
        }
        let dir = match v.strip_prefix(b"$HOME") {
            Some(rest) => [home.as_os_str().as_bytes(), rest].concat(),
            None => v.to_vec(),
        };
        let dir = clean(Path::new(OsStr::from_bytes(&dir)));
        (dir.is_absolute() && dir != clean(home)).then_some(dir)
    })
}

/// The path without ".", ".." and doubled slashes, by its text alone.
pub(crate) fn clean(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir if matches!(out.components().next_back(), Some(Component::Normal(_))) => {
                out.pop();
            }
            Component::ParentDir if out.is_absolute() => {}
            c => out.push(c),
        }
    }
    out
}
