// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The files that another device sent to this one, until the person has them
//! (docs/bus-exchange.md, "Files and long texts"). Each lot is in a folder of its own,
//! which gets its name once all of it is on the disk: a power cut leaves
//! nothing that looks whole.

use std::fs::{self, DirBuilder, File};
use std::io;
use std::path::{Path, PathBuf};

use cbb_api::v1 as api;
use cbb_core::bus::message::Id;
use cbb_core::bytes::hex;
use cbb_core::media::Manifest;
use serde::{Deserialize, Serialize};

use super::content::{Fetched, shown};
use crate::error::{self, Details as _};

/// What a folder says of its files.
const ABOUT: &str = "about.json";
/// Where they are in it.
const FILES: &str = "files";
/// What the name of a folder ends with that is not whole.
const PART: &str = ".part";

#[derive(Serialize, Deserialize)]
struct About {
    /// The ID of the device that sent them, in hex, and its name then.
    from: String,
    name: String,
    time_ms: u64,
    media: Manifest,
}

/// The folder of this device for them.
#[derive(Clone)]
pub(super) struct Received(PathBuf);

fn unkept(at: &Path) -> impl Fn(io::Error) -> api::Error {
    move |e| {
        error::failed("clip/files", "The images or files cannot be saved.").details(format!("{}: {e}", at.display()))
    }
}

/// Has what is in the folder `at` be there after a power cut.
fn settle(at: &Path) -> io::Result<()> {
    // Windows does this by itself, and opens no folder as a file.
    if cfg!(unix) { File::open(at)?.sync_all() } else { Ok(()) }
}

impl Received {
    /// The folder `at`, which is made with the first files.
    pub fn new(at: PathBuf) -> Received {
        Received(at)
    }

    /// Removes what is not whole. Only before anything comes.
    pub fn clean(&self) {
        for (path, name) in folders(&self.0) {
            if name.ends_with(PART) {
                // It goes at the next start if not now.
                drop(fs::remove_dir_all(path));
            }
        }
    }

    /// Keeps `media`, which `from` sent as `id`.
    pub fn keep(&self, id: Id, from: &api::DeviceRef, media: &Fetched, time_ms: u64) -> Result<api::Files, api::Error> {
        let name = hex(&id.0);
        let (part, whole) = (self.0.join(format!("{name}{PART}")), self.0.join(&name));
        let mut make = DirBuilder::new();
        make.recursive(true);
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
        make.create(&part).map_err(unkept(&part))?;
        let about =
            About { from: hex(&from.id), name: from.name.clone(), time_ms, media: Manifest::clone(&media.manifest) };
        let write = || {
            media.save_for_good(&part.join(FILES))?;
            let bytes = serde_json::to_vec(&about).map_err(|e| error::bug("clip/files", e.to_string()))?;
            let at = part.join(ABOUT);
            fs::write(&at, bytes).and_then(|()| File::open(&at)?.sync_all()).map_err(unkept(&at))?;
            settle(&part.join(FILES)).and_then(|()| settle(&part)).map_err(unkept(&part))?;
            fs::rename(&part, &whole).map_err(unkept(&whole))?;
            settle(&self.0).map_err(unkept(&self.0))
        };
        write().inspect_err(|_| drop(fs::remove_dir_all(&part)))?;
        Ok(files(id, &about))
    }

    fn about(&self, id: Id) -> Option<About> {
        serde_json::from_slice(&fs::read(self.0.join(hex(&id.0)).join(ABOUT)).ok()?).ok()
    }

    /// What waits here, the oldest first.
    pub fn list(&self) -> Vec<api::Files> {
        let ids = folders(&self.0).into_iter().filter_map(|(_, name)| id_of(&name));
        let mut all: Vec<_> = ids.filter_map(|id| Some(files(id, &self.about(id)?))).collect();
        all.sort_by_key(|f| f.time_ms);
        all
    }

    /// How many bytes wait here.
    pub fn size(&self) -> u64 {
        self.list().iter().flat_map(|f| &f.parts).map(|p| p.size).fold(0, u64::saturating_add)
    }

    pub fn get(&self, id: Id) -> Option<Fetched> {
        let about = self.about(id)?;
        Some(Fetched::saved(about.media, self.0.join(hex(&id.0)).join(FILES)))
    }

    /// The person has them; false when there are none with this ID.
    pub fn took(&self, id: Id) -> Result<bool, api::Error> {
        if self.about(id).is_none() {
            return Ok(false);
        }
        let (whole, gone) = (self.0.join(hex(&id.0)), self.0.join(format!("{}{PART}", hex(&id.0))));
        fs::rename(&whole, &gone).map_err(unkept(&whole))?;
        // The next start removes what stays.
        drop(fs::remove_dir_all(&gone));
        Ok(true)
    }
}

fn folders(at: &Path) -> Vec<(PathBuf, String)> {
    let Ok(all) = fs::read_dir(at) else { return Vec::new() };
    all.flatten().filter_map(|e| Some((e.path(), e.file_name().into_string().ok()?))).collect()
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
