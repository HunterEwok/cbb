// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The files and folders that a person picked, as one copy of files carries
//! them (docs/protocol.md, section 1): each under a name that every system
//! takes, a folder with all that is in it. Links and devices are neither
//! followed nor sent.

use std::collections::HashSet;
use std::fmt;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use super::names;
use crate::api::MediaPart;

/// The largest copy, all its files together, as in the core.
pub const MOST_SIZE: u64 = 1 << 30;
/// The most files and folders of a copy, and the most bytes of all their paths.
pub const MOST_PARTS: usize = 10_000;
pub const MOST_PATHS: usize = 2 << 20;

/// Why the files that a person picked do not go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// There is no file and no folder among them.
    Nothing,
    TooLarge,
    TooMany,
    /// A path, or all of them together, is longer than a copy takes.
    LongPath,
    /// It cannot be read, or changed while it was read.
    Unread,
}

#[derive(Debug, Clone)]
pub struct Refused {
    pub why: Why,
    pub details: String,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.why, self.details)
    }
}

fn refused<T>(why: Why, details: impl Into<String>) -> Result<T, Refused> {
    Err(Refused { why, details: details.into() })
}

/// The files and folders as the engine and the screens take them, each with where it is.
pub fn parts(paths: &[PathBuf]) -> Result<Vec<MediaPart>, Refused> {
    let mut tree = Tree::default();
    let mut taken = HashSet::new();
    for path in paths {
        tree.add(path, "", &mut taken)?;
    }
    if tree.parts.is_empty() { refused(Why::Nothing, "") } else { Ok(tree.parts) }
}

#[derive(Default)]
struct Tree {
    parts: Vec<MediaPart>,
    size: u64,
    paths: usize,
}

impl Tree {
    fn add(&mut self, file: &Path, folder: &str, taken: &mut HashSet<String>) -> Result<(), Refused> {
        let name = file.file_name().unwrap_or(file.as_os_str()).to_string_lossy();
        let unread = |e: std::io::Error| Refused { why: Why::Unread, details: format!("{name}: {e}") };
        let what = fs::symlink_metadata(file).map_err(unread)?;
        if !what.is_dir() && !what.is_file() {
            return Ok(());
        }
        // The engine takes the place of a file as text.
        let Some(place) = file.to_str() else {
            return refused(Why::Unread, format!("{name}: its path is no Unicode text"));
        };
        let path = format!("{folder}{}", names::free(&name, taken));
        self.put(MediaPart {
            path: path.clone(),
            file: place.to_owned(),
            dir: what.is_dir(),
            size: if what.is_dir() { 0 } else { what.len() },
            ..Default::default()
        })?;
        if what.is_dir() {
            let entries =
                fs::read_dir(file).and_then(|all| all.map(|e| e.map(|e| e.path())).collect::<Result<Vec<_>, _>>());
            let mut entries = entries.map_err(unread)?;
            entries.sort();
            // Two names may become one, as "a:b" and "a_b" do.
            let mut inside = HashSet::new();
            for entry in entries {
                self.add(&entry, &format!("{path}/"), &mut inside)?;
            }
        }
        Ok(())
    }

    fn put(&mut self, part: MediaPart) -> Result<(), Refused> {
        self.paths += part.path.len();
        if !names::path_fits(&part.path) || self.paths > MOST_PATHS {
            return refused(Why::LongPath, part.path);
        }
        if self.parts.len() >= MOST_PARTS {
            return refused(Why::TooMany, "");
        }
        self.size = self.size.saturating_add(part.size);
        if self.size > MOST_SIZE {
            return refused(Why::TooLarge, format!("{} bytes", self.size));
        }
        self.parts.push(part);
        Ok(())
    }
}

/// The bytes of a file, at most a mebibyte at a time; one that has not as
/// many as it had is refused.
pub struct Reader {
    file: File,
    path: String,
    left: u64,
    buffer: Vec<u8>,
}

impl Reader {
    pub fn open(part: &MediaPart) -> Result<Reader, Refused> {
        let file =
            File::open(&part.file).map_err(|e| Refused { why: Why::Unread, details: format!("{}: {e}", part.path) })?;
        Ok(Reader { file, path: part.path.clone(), left: part.size, buffer: vec![0; 1 << 20] })
    }

    pub fn more(&mut self) -> Result<Option<&[u8]>, Refused> {
        if self.left == 0 {
            return Ok(None);
        }
        let most = self.buffer.len().min(usize::try_from(self.left).unwrap_or(usize::MAX));
        let n = match self.file.read(&mut self.buffer[..most]) {
            Ok(0) => return refused(Why::Unread, format!("{}: it got shorter by {} bytes", self.path, self.left)),
            Ok(n) => n,
            Err(e) => return refused(Why::Unread, format!("{}: {e}", self.path)),
        };
        self.left -= n as u64;
        Ok(Some(&self.buffer[..n]))
    }
}
