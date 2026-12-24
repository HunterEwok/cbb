// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Writing a file whole or not at all: after a power cut at any moment its
//! path has the old file or the new one, and once the write returned, the new
//! one.

use std::fs::{self, File, OpenOptions};
use std::io::{Error, Result, Write as _};
use std::path::{Path, PathBuf};

/// What a write cut short leaves beside the file: `.NAME.<16 hex digits>.tmp`.
/// The random part is new each time, so nothing that lies there already, such
/// as a link, is written.
fn beside(path: &Path) -> Result<PathBuf> {
    let mut random = [0; 8];
    getrandom::fill(&mut random).map_err(|e| Error::other(e.to_string()))?;
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    Ok(folder(path).join(format!(".{name}.{:016x}.tmp", u64::from_be_bytes(random))))
}

fn folder(path: &Path) -> &Path {
    path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."))
}

/// Writes `bytes` to `path`. On a system with file modes the file has `mode`.
pub fn write(path: &Path, bytes: &[u8], mode: u32) -> Result<()> {
    #[cfg(any(test, feature = "faults"))]
    faults::dead()?;
    let beside = beside(path)?;
    #[cfg(any(test, feature = "faults"))]
    if let Some(cut) = faults::take(bytes.len()) {
        return faults::write(cut, &beside, path, bytes, mode);
    }
    let written = put(&beside, bytes, mode).and_then(|()| fs::rename(&beside, path));
    if let Err(e) = written {
        // The error of the write says more than one of the clean-up.
        let _ = fs::remove_file(&beside);
        return Err(e);
    }
    stay(path)
}

/// Removes `path`; one that is not there is no error.
pub fn remove(path: &Path) -> Result<()> {
    #[cfg(any(test, feature = "faults"))]
    faults::dead()?;
    match fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    folder_stays(folder(path))
}

fn put(path: &Path, bytes: &[u8], mode: u32) -> Result<()> {
    let mut open = OpenOptions::new();
    open.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut open, mode);
    #[cfg(not(unix))]
    let _ = mode;
    let mut f: File = open.open(path)?;
    f.write_all(bytes)?;
    f.sync_all()
}

/// Returns once the new name of `path` is on the disk.
fn stay(path: &Path) -> Result<()> {
    if cfg!(windows) {
        // Windows gives no way to sync a folder. NTFS writes its journal in
        // order, so what syncs the renamed file syncs the renaming before it.
        return OpenOptions::new().write(true).open(path)?.sync_all();
    }
    folder_stays(folder(path))
}

fn folder_stays(folder: &Path) -> Result<()> {
    // Miri syncs files, never a folder.
    if cfg!(any(windows, miri)) {
        return Ok(());
    }
    match File::open(folder)?.sync_all() {
        // A file system that syncs no folder, as some network ones, says so.
        Err(e) if e.kind() == std::io::ErrorKind::InvalidInput || e.kind() == std::io::ErrorKind::Unsupported => Ok(()),
        synced => synced,
    }
}

/// Cuts in [`write`] for the tests of a power cut (docs/testing.md, "Power
/// loss"): a write on this thread stops at a step, either as a program that
/// dies there, whose file beside the other stays, or with an error of the
/// system. Steps 0 to the length: so many bytes are written; one more: all
/// are, and not on the disk; two more: on the disk under the other name;
/// three more: the file is the new one. The write is done then, or the system
/// refused to sync the folder.
#[cfg(any(test, feature = "faults"))]
pub mod faults {
    use std::cell::Cell;
    use std::fs;
    use std::io::{Error, Result};
    use std::path::Path;

    /// How a write ends early.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum How {
        /// The program dies: this thread writes and removes nothing more
        /// until [`off`].
        Dies,
        /// The system refuses.
        Fails,
    }

    thread_local! {
        /// The steps until the cut, over all the writes of this thread.
        static NEXT: Cell<Option<(usize, How)>> = const { Cell::new(None) };
        static DEAD: Cell<bool> = const { Cell::new(false) };
    }

    /// Cuts the writing on this thread at `step`, counted from now on over
    /// as many writes as it takes.
    pub fn at(step: usize, how: How) {
        DEAD.set(false);
        NEXT.set(Some((step, how)));
    }

    /// Cuts nothing any more; says whether the cut did not come.
    pub fn off() -> bool {
        DEAD.set(false);
        NEXT.take().is_some()
    }

    /// The error of a program that died.
    pub(super) fn dead() -> Result<()> {
        if DEAD.get() { Err(Error::other("the program died")) } else { Ok(()) }
    }

    pub(super) fn take(length: usize) -> Option<(usize, How)> {
        let (step, how) = NEXT.take()?;
        let whole = length.saturating_add(3);
        if step > whole {
            NEXT.set(Some((step - whole, how)));
            return None;
        }
        Some((step, how))
    }

    pub(super) fn write(cut: (usize, How), beside: &Path, path: &Path, bytes: &[u8], mode: u32) -> Result<()> {
        let (step, how) = cut;
        super::put(beside, bytes.get(..step).unwrap_or(bytes), mode)?;
        if step == bytes.len().saturating_add(3) {
            fs::rename(beside, path)?;
            super::stay(path)?;
            if how == How::Dies {
                return Ok(());
            }
            return Err(Error::other("the folder is not synced"));
        }
        match how {
            How::Dies => DEAD.set(true),
            How::Fails => drop(fs::remove_file(beside)),
        }
        Err(Error::other(format!("cut at step {step} ({how:?})")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_the_old_one_or_the_new_one() {
        let dir = std::env::temp_dir().join(format!("cbb-engine-whole-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("file");
        write(&path, b"old", 0o600).unwrap();
        write(&path, b"new", 0o600).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        }
        // A folder stands where the file should go.
        fs::create_dir_all(dir.join("taken/inside")).unwrap();
        assert!(write(&dir.join("taken"), b"x", 0o600).is_err());
        let mut names: Vec<_> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
        names.sort();
        assert_eq!(names, ["file", "taken"], "nothing is left beside them");
        remove(&path).unwrap();
        remove(&path).unwrap();
        assert!(!path.exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
