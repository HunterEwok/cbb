// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Which addresses wake no phone any more. When a device is removed from a group,
//! the phones of the group ask for new addresses and say that the old ones are
//! over; the service then keeps since when a phone's addresses count, and nothing
//! else. A phone that never said so is not here.
//!
//! The file is a list of records, the later one of a phone counting: its name
//! ([`super::address::Keys::name`], 32 bytes), the time (8 bytes, milliseconds) and
//! the first 4 bytes of the SHA-256 of both. A record that a power loss cut is left
//! out at the next start: its phone got no answer, so it asks again.

use std::collections::{HashMap, VecDeque};
use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};

use sha2::{Digest as _, Sha256};

use crate::error::{Context as _, Result};

const RECORD: usize = 32 + 8 + 4;

type Name = [u8; 32];

pub struct Voids {
    path: PathBuf,
    file: File,
    since: HashMap<Name, u64>,
    /// The names as they came, the oldest first; one that came again stands twice,
    /// each time with its time.
    order: VecDeque<(Name, u64)>,
    max: usize,
    /// The records in the file.
    written: usize,
}

fn record(name: &Name, since: u64) -> [u8; RECORD] {
    let mut r = [0u8; RECORD];
    r[..32].copy_from_slice(name);
    r[32..40].copy_from_slice(&since.to_be_bytes());
    let sum = Sha256::digest(&r[..40]);
    r[40..].copy_from_slice(&sum[..4]);
    r
}

fn read(r: &[u8; RECORD]) -> Option<(Name, u64)> {
    let (name, rest) = r.split_first_chunk::<32>()?;
    let since = u64::from_be_bytes(*rest.first_chunk::<8>()?);
    (record(name, since) == *r).then_some((*name, since))
}

impl Voids {
    /// Reads the file. What was said before `oldest_ms` is left out: the addresses
    /// of that time are over by their age.
    pub fn open(path: &Path, max: usize, oldest_ms: u64) -> Result<Voids> {
        let bytes = match std::fs::read(path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            r => r.context(format!("cannot read {}", path.display()))?,
        };
        let mut all: Vec<(Name, u64)> = bytes.as_chunks::<RECORD>().0.iter().filter_map(read).collect();
        all.retain(|(_, since)| *since >= oldest_ms);
        // Written anew, so that the next record begins where one does.
        let file = write(path, &[])?;
        let mut v = Voids { path: path.into(), file, since: HashMap::new(), order: VecDeque::new(), max, written: 0 };
        for (name, since) in all {
            v.keep(name, since);
        }
        v.compact()?;
        Ok(v)
    }

    /// Since when the addresses of the phone count, if it ever said so.
    pub fn since(&self, name: &Name) -> Option<u64> {
        self.since.get(name).copied()
    }

    /// The addresses of the phone count since then; it is on the disk when this
    /// returns.
    pub fn say(&mut self, name: Name, since: u64) -> Result<()> {
        if self.written >= 2 * self.max.max(16) {
            self.compact()?;
        }
        let put = self.file.write_all(&record(&name, since)).and_then(|()| self.file.sync_data());
        if let Err(e) = put {
            // Part of a record may be there, and what follows it would not be read.
            self.written = usize::MAX;
            return Err(crate::files::cannot_write(&self.path, e));
        }
        self.written += 1;
        self.keep(name, since);
        Ok(())
    }

    fn keep(&mut self, name: Name, since: u64) {
        self.since.insert(name, since);
        self.order.push_back((name, since));
        while self.since.len() > self.max.max(1) {
            let Some((name, since)) = self.order.pop_front() else { break };
            if self.since.get(&name) == Some(&since) {
                self.since.remove(&name);
            }
        }
        if self.order.len() > 2 * self.since.len() + 16 {
            self.order.retain(|(name, since)| self.since.get(name) == Some(since));
        }
    }

    fn compact(&mut self) -> Result<()> {
        self.order.retain(|(name, since)| self.since.get(name) == Some(since));
        let all: Vec<u8> = self.order.iter().flat_map(|(name, since)| record(name, *since)).collect();
        self.file = write(&self.path, &all)?;
        self.written = self.order.len();
        Ok(())
    }
}

/// The file with these bytes, open at its end.
fn write(path: &Path, bytes: &[u8]) -> Result<File> {
    crate::files::write_atomic(path, bytes, 0o600)?;
    OpenOptions::new().append(true).open(path).context(format!("cannot open {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(i: u32) -> Name {
        let mut n = [0; 32];
        n[..4].copy_from_slice(&i.to_be_bytes());
        n
    }

    #[test]
    fn what_a_phone_said_is_there_after_a_start() {
        let dir = crate::pushd::tests::Folder::new();
        let file = dir.0.join("voids");
        let mut v = Voids::open(&file, 100, 0).unwrap();
        assert_eq!(v.since(&n(1)), None);
        v.say(n(1), 10).unwrap();
        v.say(n(2), 20).unwrap();
        v.say(n(1), 30).unwrap();
        drop(v);
        let v = Voids::open(&file, 100, 0).unwrap();
        assert_eq!((v.since(&n(1)), v.since(&n(2))), (Some(30), Some(20)));
        assert_eq!(std::fs::metadata(&file).unwrap().len(), 2 * RECORD as u64, "each phone once");
        drop(v);
        let v = Voids::open(&file, 100, 25).unwrap();
        assert_eq!((v.since(&n(1)), v.since(&n(2))), (Some(30), None), "over by its age");
    }

    #[test]
    fn a_record_cut_short_or_changed_takes_no_other_with_it() {
        let dir = crate::pushd::tests::Folder::new();
        let file = dir.0.join("voids");
        let mut v = Voids::open(&file, 100, 0).unwrap();
        for i in 1..=3 {
            v.say(n(i), 10).unwrap();
        }
        drop(v);
        let mut bytes = std::fs::read(&file).unwrap();
        bytes[RECORD + 5] ^= 1;
        bytes.truncate(3 * RECORD - 1);
        std::fs::write(&file, &bytes).unwrap();
        let mut v = Voids::open(&file, 100, 0).unwrap();
        assert_eq!([1, 2, 3].map(|i| v.since(&n(i))), [Some(10), None, None]);
        v.say(n(4), 11).unwrap();
        drop(v);
        let v = Voids::open(&file, 100, 0).unwrap();
        assert_eq!([1, 4].map(|i| v.since(&n(i))), [Some(10), Some(11)]);
    }

    #[test]
    fn a_full_list_loses_the_oldest_and_the_file_stays_small() {
        let dir = crate::pushd::tests::Folder::new();
        let file = dir.0.join("voids");
        let mut v = Voids::open(&file, 20, 0).unwrap();
        for i in 0..200 {
            v.say(n(i), 10).unwrap();
            v.say(n(1000), u64::from(i)).unwrap();
        }
        assert_eq!(
            (v.since.len(), v.since(&n(1000)), v.since(&n(199)), v.since(&n(100))),
            (20, Some(199), Some(10), None)
        );
        assert!(std::fs::metadata(&file).unwrap().len() <= 41 * RECORD as u64);
        assert!(v.order.len() <= 2 * 20 + 17);
    }
}
