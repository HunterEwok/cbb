// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Files that another device sends to this one (docs/design.md, "Images and
//! files") wait at the service, which says so with a files message. The
//! agent saves each lot in the folder CBB of the user's downloads, and only
//! then does the service forget it.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};
use std::sync::mpsc;

use super::Log;
use super::client::Client;
use super::media::temp_dir;
use super::stop::Stop;
use crate::control::{Header, Message};
use crate::error::{Context, Error, Result};
use crate::mediafile;

/// How the folder begins that a lot is in until it is whole.
const PART_FOLDER: &str = ".cbb-part-";

/// The folder where the agent saves the files that other devices send to
/// this one: CBB in the user's downloads, which are the ones user-dirs.dirs
/// names, or Downloads in the home folder. None saves none, and they wait
/// for cbb paste -o.
pub fn folder() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME").filter(|h| !h.is_empty())?);
    let named = crate::actions::user_config_dir()
        .and_then(|conf| std::fs::read(conf.join("user-dirs.dirs")).ok())
        .and_then(|conf| xdg_downloads(&conf, &home));
    Some(named.unwrap_or_else(|| home.join("Downloads")).join("CBB"))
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

/// Saves the files that wait at the service, on the side.
pub struct Saver(Option<mpsc::SyncSender<()>>);

impl Saver {
    /// Saves into dir until stop; with no dir the files stay where they are.
    pub fn start(socket: PathBuf, dir: Option<PathBuf>, stop: Stop, log: Log) -> Saver {
        let Some(dir) = dir else { return Saver(None) };
        let (tx, told) = mpsc::sync_channel(1);
        std::thread::spawn(move || {
            while told.recv().is_ok() && !stop.stopped() {
                if let Err(e) = save_waiting(&socket, &dir, &stop, &log)
                    && !stop.stopped()
                {
                    log(&cbb_core::said!("cbb: files of another device stay at the service: {}", e.for_log()));
                }
            }
        });
        Saver(Some(tx))
    }

    /// The service says that files wait.
    pub fn look(&self) {
        if let Some(tx) = &self.0 {
            let _ = tx.try_send(()); // full: it looks for them already
        }
    }
}

/// Saves the files that wait at the service into dir, one lot after the
/// other, until none is left or stop.
fn save_waiting(socket: &Path, dir: &Path, stop: &Stop, log: &Log) -> Result<()> {
    let op = |op: &str, value: &str| Header { op: op.into(), value: value.into(), ..Default::default() };
    loop {
        let next = Client::ask(socket, op("files", ""), stop)?.header;
        if next.value.is_empty() {
            return Ok(());
        }
        let saved = save_lot(socket, dir, &next.value, stop)?;
        Client::ask(socket, op("files_took", &next.value), stop)?;
        log(&cbb_core::said!("cbb: saved {} files and folders of {} in the downloads", saved, next.name));
    }
}

/// Saves the lot id into dir: whole in a folder of its own first, on the
/// disk, then each file and folder under a name that is free. It returns how
/// many these are.
fn save_lot(socket: &Path, dir: &Path, id: &str, stop: &Stop) -> Result<usize> {
    std::fs::create_dir_all(dir).context(cbb_core::en!("cannot make {}", dir.display()))?;
    let part = temp_dir(dir, PART_FOLDER)?;
    let saved = save_whole(socket, dir, &part, id, stop);
    let _ = std::fs::remove_dir_all(&part);
    saved
}

fn save_whole(socket: &Path, dir: &Path, part: &Path, id: &str, stop: &Stop) -> Result<usize> {
    let (mut c, _closes) = Client::dial(socket, stop)?;
    let h = Header { op: "paste_media".into(), value: id.into(), ..Default::default() };
    c.request(&Message::new(h, Vec::new()))?;
    let top = mediafile::save(&mut || Ok(c.receive()?), part)?;
    for from in &top {
        let name = from.file_name().and_then(OsStr::to_str);
        let name = name.ok_or_else(|| Error::msg(format!("{} has no name to save it by", from.display())))?;
        let to = mediafile::free_name(dir, name);
        std::fs::rename(from, &to).context(cbb_core::en!("cannot save {}", to.display()))?;
    }
    Ok(top.len())
}
