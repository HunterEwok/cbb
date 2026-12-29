// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The files that another device sent to this one, until the person has them
//! (docs/bus-exchange.md, "Files and long texts"). They lie sealed: the content of
//! each lot under a key of its own, and that one, with the names of the files,
//! under the key of the folder, which the vault keeps as it keeps that of the
//! records ([`super::disk`]). Each lot is in a folder of its own, which gets its
//! name once all of it is on the disk: a power cut leaves nothing that looks
//! whole.

use std::fs::{self, DirBuilder, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use cbb_api::v1 as api;
use cbb_core::bus::message::Id;
use cbb_core::bus::sealed::{Closed, StoreKey};
use cbb_core::bytes::hex;
use cbb_core::media::Manifest;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use super::content::{Fetched, Opens, shown};
use super::disk::{self, How, KEY_LOST};
use super::{Place, lock};
use crate::error::{self, Details as _};
use crate::{Log, whole};

/// What a folder says of its files, and what opens them.
const ABOUT: &str = "about";
/// Where their content is in it.
const CONTENT: &str = "content";
/// What the name of a folder ends with that is not whole.
const PART: &str = ".part";
const MODE: u32 = 0o600;

#[derive(Serialize, Deserialize)]
struct About {
    /// The ID of the device that sent them, in hex, and its name then.
    from: String,
    name: String,
    time_ms: u64,
    media: Manifest,
    /// None when all of the files are empty.
    opens: Option<Opens>,
}

/// The key of the folder, once it was needed, and which folder that is.
#[derive(Default)]
pub(super) struct Key(Mutex<Option<(PathBuf, Arc<StoreKey>)>>);

/// The folder of this device for them.
pub(super) struct Received<'a> {
    at: PathBuf,
    place: &'a dyn Place,
    key: &'a Key,
    log: &'a Log,
}

fn unkept(at: &Path) -> impl Fn(io::Error) -> api::Error {
    move |e| {
        let details = format!("{}: {e}", at.display());
        if error::no_room(&e) {
            return error::full(details);
        }
        error::failed("clip/files", "The images or files cannot be saved.").details(details)
    }
}

/// What failed with the key of the folder, for those who send and save files.
fn unsealed(e: &api::Error) -> api::Error {
    let details = format!("the key of the received files: {}: {} ({})", e.code, e.message, e.details);
    error::failed("clip/files", "The images or files cannot be saved.").details(details)
}

/// Has what is in the folder `at` be there after a power cut.
fn settle(at: &Path) -> io::Result<()> {
    // Windows does this by itself, and opens no folder as a file.
    if cfg!(unix) { File::open(at)?.sync_all() } else { Ok(()) }
}

/// The name that the lot `id` is sealed under.
fn sealed_as(id: Id) -> String {
    format!("received {}", hex(&id.0))
}

impl<'a> Received<'a> {
    /// The folder `at`, which is made with the first files.
    pub fn new(at: PathBuf, place: &'a dyn Place, key: &'a Key, log: &'a Log) -> Received<'a> {
        Received { at, place, key, log }
    }

    /// Removes what is not whole. Only before anything comes.
    pub fn clean(&self) {
        for (path, name) in folders(&self.at) {
            if name.ends_with(PART) {
                // It goes at the next start if not now.
                drop(fs::remove_dir_all(path));
            }
        }
    }

    /// The key of the folder; None without one. For what is `kept` now a new one is
    /// made where there is none, or where the system lost the one it was under:
    /// what was sealed with that nobody opens any more.
    fn key(&self, kept: bool) -> Result<Option<Arc<StoreKey>>, api::Error> {
        let mut held = lock(&self.key.0);
        if let Some((_, key)) = held.as_ref().filter(|(at, _)| *at == self.at) {
            return Ok(Some(key.clone()));
        }
        let vault = self.place.home()?.vault;
        let there = disk::read_key(&self.at)?.map(|how| how.key(&*vault)).transpose();
        let key = match there {
            Ok(Some(Some((key, _)))) => key,
            Ok(_) if !kept => return Ok(None),
            Err(e) if !kept || e.code != KEY_LOST => return Err(e),
            Ok(_) | Err(_) => {
                for (path, name) in folders(&self.at).into_iter().filter(|(_, name)| !name.ends_with(PART)) {
                    (self.log)(&cbb_core::said!("the files {name} go: their key is not on this device any more"));
                    fs::remove_dir_all(&path).map_err(unkept(&path))?;
                }
                let key = StoreKey::random().map_err(|e| super::bus_error(&e))?;
                disk::write_key(&self.at, &How::of(&key, &*vault)?)?;
                key
            }
        };
        let key = Arc::new(key);
        *held = Some((self.at.clone(), key.clone()));
        Ok(Some(key))
    }

    /// Keeps `media`, which `from` sent as `id`.
    pub fn keep(&self, id: Id, from: &api::DeviceRef, media: &Fetched, time_ms: u64) -> Result<api::Files, api::Error> {
        let name = hex(&id.0);
        let (part, whole) = (self.at.join(format!("{name}{PART}")), self.at.join(&name));
        let mut make = DirBuilder::new();
        make.recursive(true);
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
        make.create(&part).map_err(unkept(&part))?;
        let write = || {
            let key = self.key(true).map_err(|e| unsealed(&e))?;
            let key = key.ok_or_else(|| error::bug("clip/files", "no key for the received files"))?;
            let at = part.join(CONTENT);
            let about = About {
                from: hex(&from.id),
                name: from.name.clone(),
                time_ms,
                media: Manifest::clone(&media.manifest),
                opens: media.keep(&at).map_err(unkept(&at))?,
            };
            let bytes = serde_json::to_vec(&about).map(Zeroizing::new);
            let bytes = bytes.map_err(|e| error::bug("clip/files", e.to_string()))?;
            let sealed = key.seal(&sealed_as(id), &bytes).map_err(|e| super::bus_error(&e))?;
            let at = part.join(ABOUT);
            whole::write(&at, &sealed, MODE).map_err(unkept(&at))?;
            settle(&part).map_err(unkept(&part))?;
            fs::rename(&part, &whole).map_err(unkept(&whole))?;
            settle(&self.at).map_err(unkept(&self.at))?;
            Ok(files(id, &about))
        };
        write().inspect_err(|_| drop(fs::remove_dir_all(&part)))
    }

    /// The lot `id`, if it is here and opens. The log says why one does not.
    fn about(&self, id: Id) -> Option<About> {
        let at = self.at.join(hex(&id.0)).join(ABOUT);
        let sealed = match fs::read(&at) {
            Ok(sealed) => sealed,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return None,
            Err(e) => return self.unread(&at, &e.to_string()),
        };
        let key = match self.key(false) {
            Ok(Some(key)) => key,
            Ok(None) => return self.unread(&at, "the key of the folder is not there"),
            Err(e) => return self.unread(&at, &format!("{}: {}", e.code, e.details)),
        };
        match key.open(&sealed_as(id), &sealed) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(about) => Some(about),
                Err(e) => self.unread(&at, &e.to_string()),
            },
            Err(Closed::Newer(v)) => self.unread(&at, &format!("a newer CBB sealed it, version {v}")),
            Err(Closed::Damaged) => self.unread(&at, "it is damaged"),
        }
    }

    fn unread(&self, at: &Path, why: &str) -> Option<About> {
        (self.log)(&cbb_core::said!("received files do not open: {}: {why}", at.display()));
        None
    }

    /// What waits here, the oldest first.
    pub fn list(&self) -> Vec<api::Files> {
        let ids = folders(&self.at).into_iter().filter_map(|(_, name)| id_of(&name));
        let mut all: Vec<_> = ids.filter_map(|id| Some(files(id, &self.about(id)?))).collect();
        all.sort_by_key(|f| f.time_ms);
        all
    }

    /// How many bytes wait here, with what does not open.
    pub fn size(&self) -> u64 {
        let of = |path: PathBuf| fs::metadata(path.join(CONTENT)).map_or(0, |m| m.len());
        folders(&self.at).into_iter().map(|(path, _)| of(path)).fold(0, u64::saturating_add)
    }

    pub fn get(&self, id: Id) -> Option<Fetched> {
        let about = self.about(id)?;
        let at = self.at.join(hex(&id.0)).join(CONTENT);
        match Fetched::kept(about.media, &at, about.opens) {
            Ok(media) => Some(media),
            Err(e) => {
                self.unread(&at, &e.to_string());
                None
            }
        }
    }

    /// The person has them; false when there are none with this ID.
    pub fn took(&self, id: Id) -> Result<bool, api::Error> {
        let (whole, gone) = (self.at.join(hex(&id.0)), self.at.join(format!("{}{PART}", hex(&id.0))));
        match fs::rename(&whole, &gone) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
            renamed => renamed.map_err(unkept(&whole))?,
        }
        // The next start removes what stays.
        drop(fs::remove_dir_all(&gone));
        Ok(true)
    }
}

fn folders(at: &Path) -> Vec<(PathBuf, String)> {
    let Ok(all) = fs::read_dir(at) else { return Vec::new() };
    let all = all.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir()));
    all.filter_map(|e| Some((e.path(), e.file_name().into_string().ok()?))).collect()
}

fn id_of(name: &str) -> Option<Id> {
    unhex(name)?.try_into().ok().map(Id)
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    let pairs = text.as_bytes().chunks(2);
    pairs.map(|p| u8::from_str_radix(std::str::from_utf8(p).ok().filter(|p| p.len() == 2)?, 16).ok()).collect()
}

fn files(id: Id, a: &About) -> api::Files {
    api::Files {
        id: id.0.to_vec(),
        origin: Some(api::DeviceRef { id: unhex(&a.from).unwrap_or_default(), name: a.name.clone() }),
        parts: a.media.parts.iter().map(shown).collect(),
        time_ms: a.time_ms,
    }
}
