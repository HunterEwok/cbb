// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The server's folder (docs/mailbox.md, "What the server writes down").
//! Every change becomes visible in one rename, so a stop at any moment
//! leaves the old state or the new one. The units alone are cells of one file,
//! which nobody reads after a stop:
//!
//! ```text
//! lock                          held while a server uses the folder
//! clock                         the server's clock and the date
//! key.p8, cert.der              the server's own key (crate::tls)
//! boxes/44/442c..               one mailbox
//! units                         what waits for devices; empty at each start
//! tmp/                          what is being written
//! ```
//!
//! No error that leaves this module names a file: a mailbox's name must not
//! reach the log.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use cbb_core::bytes::{hex, random_bytes, sha256};
use cbb_core::error::{Error, Result};

use cbb_core::mailbox::names::{Name, unhex};
use cbb_core::mailbox::unit::UNIT;

use crate::lock;

/// The head of a file: eight bytes that say what it is, 48 bytes of fields,
/// and the start of their SHA-256.
const HEAD: usize = 64;
const META: &[u8; 8] = b"cbbmbox1";
const CLOCK: &[u8; 8] = b"cbbtime1";

/// What the disk says about a mailbox.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Meta {
    pub put_hash: [u8; 32],
    pub tier: u8,
    /// The end of its life by the server's clock, in milliseconds.
    pub until: u64,
}

/// The cells of the file of units: each unit has one, and one that is free takes
/// the next unit.
#[derive(Default)]
struct Cells {
    free: BinaryHeap<Reverse<u32>>,
    /// How many the file has.
    all: u32,
}

/// Where a cell begins.
fn place(cell: u32) -> u64 {
    u64::from(cell) * UNIT as u64
}

pub struct Disk {
    dir: PathBuf,
    units: File,
    cells: Mutex<Cells>,
    /// Held until the server ends; the system gives it back.
    lock: File,
    /// How many steps the tests let it do.
    #[cfg(test)]
    pub steps: std::sync::atomic::AtomicI64,
    /// Whether it has no room, in the tests.
    #[cfg(test)]
    pub full: std::sync::atomic::AtomicBool,
    /// What a test does at a step, after so many others.
    #[cfg(test)]
    hook: std::sync::Mutex<Option<Hook>>,
}

#[cfg(test)]
type Hook = (u32, Box<dyn FnOnce() + Send>);

fn head(magic: &[u8; 8], fields: &[&[u8]]) -> [u8; HEAD] {
    let mut out = [0u8; HEAD];
    let all = std::iter::once(&magic[..]).chain(fields.iter().copied()).flatten();
    for (to, from) in out[..HEAD - 8].iter_mut().zip(all) {
        *to = *from;
    }
    let check = sha256(&out[..HEAD - 8]);
    out[HEAD - 8..].copy_from_slice(&check[..8]);
    out
}

fn fields(magic: &[u8; 8], b: &[u8]) -> Option<[u8; HEAD - 16]> {
    let b: &[u8; HEAD] = b.try_into().ok()?;
    let sound = b[..8] == magic[..] && b[HEAD - 8..] == sha256(&b[..HEAD - 8])[..8];
    sound.then(|| std::array::from_fn(|i| b[i + 8]))
}

fn u64_at(b: &[u8], at: usize) -> u64 {
    b.get(at..at + 8).and_then(|b| b.try_into().ok()).map_or(0, u64::from_be_bytes)
}

impl Meta {
    fn head(&self) -> [u8; HEAD] {
        head(META, &[&self.put_hash, &self.until.to_be_bytes(), &[self.tier]])
    }

    fn read(b: &[u8]) -> Option<Meta> {
        let f = fields(META, b)?;
        Some(Meta { put_hash: std::array::from_fn(|i| f[i]), until: u64_at(&f, 32), tier: f[40] })
    }
}

/// Makes dir and its parents, for the server's own user only.
pub fn private_dir(dir: &Path) -> io::Result<()> {
    let mut b = fs::DirBuilder::new();
    b.recursive(true);
    std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
    b.create(dir)
}

/// Makes a new file that only the server's own user reads.
pub fn private_file(path: &Path) -> io::Result<File> {
    let mut o = OpenOptions::new();
    o.write(true).create_new(true);
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    o.open(path)
}

/// Reads a file of the server's own, or makes it whole.
pub fn read_or_make(
    path: &Path,
    make: impl FnOnce() -> cbb_core::error::Result<Vec<u8>>,
) -> cbb_core::error::Result<Vec<u8>> {
    let at = |what: &str| cbb_core::en!("cannot {} {}", what, path.display());
    match fs::read(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        r => return r.map_err(|e| Error::with(at("read"), e)),
    }
    let b = make()?;
    let tmp = path.with_extension("new");
    let write = || {
        let _ = fs::remove_file(&tmp);
        let mut f = private_file(&tmp)?;
        f.write_all(&b)?;
        f.sync_all()?;
        fs::rename(&tmp, path)
    };
    write().map_err(|e| Error::with(at("write"), e))?;
    Ok(b)
}

/// Has the system write a folder's entries: a rename is on the disk only
/// then.
fn sync_dir(dir: &Path) -> io::Result<()> {
    File::open(dir)?.sync_all()
}

fn missing_ok(r: io::Result<()>) -> io::Result<()> {
    match r {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        r => r,
    }
}

fn entries(dir: &Path) -> io::Result<Vec<PathBuf>> {
    match fs::read_dir(dir) {
        Ok(d) => d.map(|e| Ok(e?.path())).collect(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

/// The whole of a file that has a head and no more; None for a longer one.
fn small(path: &Path) -> io::Result<Option<Vec<u8>>> {
    let mut b = Vec::new();
    File::open(path)?.take(HEAD as u64 + 1).read_to_end(&mut b)?;
    Ok((b.len() <= HEAD).then_some(b))
}

/// Throws the old units and the half-done files away, and makes the file of the
/// new ones.
fn clean(dir: &Path) -> io::Result<File> {
    missing_ok(fs::remove_dir_all(dir.join("tmp")))?;
    missing_ok(fs::remove_file(dir.join("units")))?;
    for new in ["boxes", "tmp"] {
        private_dir(&dir.join(new))?;
    }
    let mut o = OpenOptions::new();
    o.read(true).write(true).create_new(true);
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let units = o.open(dir.join("units"))?;
    sync_dir(dir)?;
    Ok(units)
}

impl Disk {
    /// Takes the folder for one server and throws away what does not outlive
    /// a start: the units and what was half done.
    pub fn open(dir: &Path) -> Result<Disk> {
        let at = |what: &str| cbb_core::en!("cannot {} the folder {}", what, dir.display());
        private_dir(dir).map_err(|e| Error::with(at("make"), e))?;
        let mut o = OpenOptions::new();
        o.write(true).create(true).truncate(false);
        std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
        let lock = o.open(dir.join("lock")).map_err(|e| Error::with(at("use"), e))?;
        match lock.try_lock() {
            Ok(()) => {}
            Err(fs::TryLockError::WouldBlock) => {
                return Err(Error::msg(cbb_core::en!("another server uses the folder {}", dir.display())));
            }
            Err(fs::TryLockError::Error(e)) => return Err(Error::with(at("lock"), e)),
        }
        let units = clean(dir).map_err(|e| Error::with(at("clean"), e))?;
        Ok(Disk {
            dir: dir.to_path_buf(),
            units,
            cells: Mutex::default(),
            lock,
            #[cfg(test)]
            steps: std::sync::atomic::AtomicI64::new(i64::MAX),
            #[cfg(test)]
            full: std::sync::atomic::AtomicBool::new(false),
            #[cfg(test)]
            hook: std::sync::Mutex::new(None),
        })
    }

    /// The tests stop the disk at any step: everything after it fails, as
    /// after a stop of the machine.
    fn step(&self) -> io::Result<()> {
        #[cfg(test)]
        self.run_hook();
        #[cfg(test)]
        if self.steps.fetch_sub(1, std::sync::atomic::Ordering::SeqCst) <= 0 {
            return Err(io::Error::other("the disk stopped"));
        }
        #[cfg(test)]
        if self.full.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(io::ErrorKind::StorageFull.into());
        }
        Ok(())
    }

    #[cfg(test)]
    pub fn at_step(&self, after: u32, f: impl FnOnce() + Send + 'static) {
        *lock(&self.hook) = Some((after, Box::new(f)));
    }

    #[cfg(test)]
    fn run_hook(&self) {
        let due = {
            let mut h = lock(&self.hook);
            match h.take() {
                Some((0, f)) => Some(f),
                other => {
                    *h = other.map(|(n, f)| (n - 1, f));
                    None
                }
            }
        };
        if let Some(f) = due {
            f();
        }
    }

    fn box_path(&self, name: &Name) -> PathBuf {
        let h = hex(&name.0);
        self.dir.join("boxes").join(&h[..2]).join(h)
    }

    fn tmp(&self) -> PathBuf {
        self.dir.join("tmp").join(hex(&random_bytes::<16>()))
    }

    /// Writes the state of a mailbox. It is not visible before
    /// [`Written::show`].
    pub fn write_meta(&self, name: &Name, meta: &Meta) -> io::Result<Written<'_>> {
        self.step()?;
        let w = Written { disk: self, to: self.box_path(name), tmp: self.tmp(), done: false };
        let mut f = private_file(&w.tmp)?;
        f.write_all(&meta.head())?;
        self.step()?;
        f.sync_all()?;
        Ok(w)
    }

    /// Writes a unit into a free cell, which is its own until [`Disk::free`].
    pub fn write(&self, unit: &[u8; UNIT]) -> io::Result<u32> {
        self.step()?;
        let cell = {
            let mut c = lock(&self.cells);
            match c.free.pop() {
                Some(Reverse(cell)) => cell,
                None => {
                    let cell = c.all;
                    c.all = cell.checked_add(1).ok_or(io::ErrorKind::StorageFull)?;
                    cell
                }
            }
        };
        self.units.write_all_at(unit, place(cell)).inspect_err(|_| {
            // It holds nothing.
            let _ = self.free([cell]);
        })?;
        Ok(cell)
    }

    /// The unit of a cell.
    pub fn read(&self, cell: u32) -> io::Result<Vec<u8>> {
        self.step()?;
        let mut b = vec![0; UNIT];
        self.units.read_exact_at(&mut b, place(cell))?;
        Ok(b)
    }

    /// Gives cells back. The disk gets its room back once none is in use.
    pub fn free(&self, cells: impl IntoIterator<Item = u32>) -> io::Result<()> {
        let mut c = lock(&self.cells);
        c.free.extend(cells.into_iter().map(Reverse));
        if c.all == 0 || c.free.len() < c.all as usize {
            return Ok(());
        }
        *c = Cells::default();
        self.units.set_len(0)
    }

    /// How many cells are in use, and how many the file has.
    #[cfg(test)]
    pub fn cells(&self) -> (usize, usize) {
        let c = lock(&self.cells);
        (c.all as usize - c.free.len(), c.all as usize)
    }

    /// Removes a mailbox.
    pub fn remove_box(&self, name: &Name) -> io::Result<()> {
        self.step()?;
        missing_ok(fs::remove_file(self.box_path(name)))
    }

    /// Makes the going of a mailbox last.
    pub fn settle(&self, name: &Name) -> io::Result<()> {
        self.step()?;
        self.box_path(name).parent().map_or(Ok(()), |above| missing_ok(sync_dir(above)))
    }

    /// Gives the folder back before the program ends.
    pub fn unlock(&self) {
        // If the system refuses, it does so at the end.
        let _ = self.lock.unlock();
    }

    /// Writes the server's clock and the date beside it, both in
    /// milliseconds.
    pub fn save_clock(&self, clock: u64, date: u64) -> io::Result<()> {
        self.step()?;
        let tmp = self.tmp();
        let mut f = private_file(&tmp)?;
        f.write_all(&head(CLOCK, &[&clock.to_be_bytes(), &date.to_be_bytes()]))?;
        f.sync_all()?;
        fs::rename(&tmp, self.dir.join("clock"))?;
        sync_dir(&self.dir)
    }

    /// The clock and the date that the last server wrote.
    pub fn saved_clock(&self) -> io::Result<Option<(u64, u64)>> {
        match small(&self.dir.join("clock")) {
            Ok(b) => Ok(b.and_then(|b| fields(CLOCK, &b)).map(|f| (u64_at(&f, 0), u64_at(&f, 8)))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Reads all mailboxes. What is not whole is thrown away and counted; a
    /// file that cannot be read stops the start instead, because the disk
    /// may give it back.
    pub fn load(&self) -> Result<(Vec<(Name, Meta)>, usize)> {
        let (mut all, mut spoiled) = (Vec::new(), 0);
        let mut load = || -> io::Result<()> {
            for above in entries(&self.dir.join("boxes"))? {
                let inside = if fs::metadata(&above)?.is_dir() { entries(&above)? } else { vec![above] };
                for path in inside {
                    match one_box(&path)? {
                        Some(b) => all.push(b),
                        None => {
                            spoiled += 1;
                            // What lies in tmp goes at the next start.
                            fs::rename(&path, self.tmp())?;
                        }
                    }
                }
            }
            Ok(())
        };
        load().map_err(|e| Error::with(cbb_core::en!("cannot read the mailboxes"), e))?;
        Ok((all, spoiled))
    }
}

/// The mailbox of a file, if its name and its head are whole.
fn one_box(path: &Path) -> io::Result<Option<(Name, Meta)>> {
    let Some(name) = path.file_name().and_then(|n| n.to_str()).and_then(unhex).map(Name) else { return Ok(None) };
    if !fs::metadata(path)?.is_file() {
        return Ok(None);
    }
    Ok(small(path)?.and_then(|b| Meta::read(&b)).map(|m| (name, m)))
}

/// The state of a mailbox that is written and not yet visible.
pub struct Written<'a> {
    disk: &'a Disk,
    tmp: PathBuf,
    to: PathBuf,
    done: bool,
}

impl Written<'_> {
    /// Makes it the mailbox's state, in one step.
    pub fn show(&mut self) -> io::Result<()> {
        self.disk.step()?;
        if let Some(above) = self.to.parent() {
            private_dir(above)?;
        }
        fs::rename(&self.tmp, &self.to)?;
        self.done = true;
        Ok(())
    }

    /// Has it on the disk.
    pub fn keep(&self) -> io::Result<()> {
        self.disk.step()?;
        if let Some(above) = self.to.parent() {
            sync_dir(above)?;
        }
        // The folder above it may be new too.
        sync_dir(&self.disk.dir.join("boxes"))
    }
}

impl Drop for Written<'_> {
    fn drop(&mut self) {
        if !self.done {
            // What stays goes at the next start.
            let _ = fs::remove_file(&self.tmp);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A folder of its own that goes with the test.
    pub struct Folder(pub PathBuf);

    impl Folder {
        pub fn new() -> Folder {
            Folder(std::env::temp_dir().join(format!("cbb-mailbox-{}", hex(&random_bytes::<8>()))))
        }

        /// The names of all files under it.
        pub fn files(&self) -> Vec<String> {
            fn walk(dir: &Path, out: &mut Vec<String>) {
                for p in entries(dir).unwrap() {
                    if p.is_dir() { walk(&p, out) } else { out.push(p.display().to_string()) }
                }
            }
            let mut out = Vec::new();
            walk(&self.0, &mut out);
            out.sort();
            out
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_folder_has_one_server() {
        let f = Folder::new();
        let d = Disk::open(&f.0).unwrap();
        let e = Disk::open(&f.0).err().unwrap();
        assert!(e.message().contains("another server"), "{}", e.message());
        drop(d);
        assert!(Disk::open(&f.0).is_ok());
        assert!(Disk::open(&f.0.join("lock")).is_err(), "a file is no folder");
    }

    #[test]
    fn only_its_user_reads_the_files() {
        use std::os::unix::fs::PermissionsExt;
        let f = Folder::new();
        let d = Disk::open(&f.0).unwrap();
        d.save_clock(1, 2).unwrap();
        for p in [f.0.clone(), f.0.join("lock"), f.0.join("clock"), f.0.join("boxes"), f.0.join("units")] {
            let mode = fs::metadata(&p).unwrap().permissions().mode();
            assert_eq!(mode & 0o077, 0, "{}: {mode:o}", p.display());
        }
    }

    /// What is not whole is thrown away, and everything else stays.
    #[test]
    fn a_spoiled_file_goes_alone() {
        let f = Folder::new();
        let d = Disk::open(&f.0).unwrap();
        let meta = Meta { put_hash: [1; 32], tier: 7, until: 99 };
        for n in 1u8..=4 {
            let mut w = d.write_meta(&Name([n; 32]), &meta).unwrap();
            w.show().unwrap();
            w.keep().unwrap();
        }
        let of = |n: &str| f.0.join("boxes").join(n).join(n.repeat(32));
        fs::write(of("01"), b"nothing").unwrap();
        fs::write(of("02"), [&meta.head()[..], b"more"].concat()).unwrap();
        fs::write(f.0.join("boxes/03/stray"), b"?").unwrap();
        fs::write(f.0.join("boxes/stray"), b"?").unwrap();
        // A folder where a mailbox has its file.
        fs::create_dir(f.0.join("boxes/04").join("05".repeat(32))).unwrap();
        let (mut all, spoiled) = d.load().unwrap();
        all.sort_by_key(|b| b.0);
        assert_eq!((all, spoiled), (vec![(Name([3; 32]), meta), (Name([4; 32]), meta)], 5));
        assert_eq!(d.load().unwrap().1, 0, "they are gone");
    }

    /// A free cell takes the next unit, the lowest first, and the file is empty
    /// once none is in use, and at each start.
    #[test]
    fn a_free_cell_takes_the_next_unit() {
        let f = Folder::new();
        let d = Disk::open(&f.0).unwrap();
        let size = || fs::metadata(f.0.join("units")).unwrap().len() / UNIT as u64;
        for n in 0..5u8 {
            assert_eq!(d.write(&[n; UNIT]).unwrap(), u32::from(n));
        }
        d.free([3, 1]).unwrap();
        assert_eq!((d.cells(), size()), ((3, 5), 5));
        assert_eq!([7, 8, 9].map(|n| d.write(&[n; UNIT]).unwrap()), [1, 3, 5]);
        for (cell, n) in [(0, 0), (1, 7), (2, 2), (3, 8), (4, 4), (5, 9)] {
            assert_eq!(d.read(cell).unwrap(), [n; UNIT]);
        }
        d.free(0..6).unwrap();
        assert_eq!((d.cells(), size()), ((0, 0), 0));
        assert!(d.read(0).is_err());
        d.free([]).unwrap();
        assert_eq!(d.write(&[1; UNIT]).unwrap(), 0);
        drop(d);
        let d = Disk::open(&f.0).unwrap();
        assert_eq!((d.cells(), size()), ((0, 0), 0));
    }

    /// A unit that the disk does not take leaves its cell free.
    #[test]
    fn a_failed_write_keeps_no_cell() {
        let f = Folder::new();
        let d = Disk::open(&f.0).unwrap();
        d.write(&[1; UNIT]).unwrap();
        d.full.store(true, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(d.write(&[2; UNIT]).unwrap_err().kind(), io::ErrorKind::StorageFull);
        assert_eq!(d.cells(), (1, 1));
    }

    #[test]
    fn the_clock_is_kept() {
        let f = Folder::new();
        let d = Disk::open(&f.0).unwrap();
        assert_eq!(d.saved_clock().unwrap(), None);
        d.save_clock(12, 34).unwrap();
        d.save_clock(56, 78).unwrap();
        assert_eq!(d.saved_clock().unwrap(), Some((56, 78)));
        fs::write(f.0.join("clock"), b"spoiled").unwrap();
        assert_eq!(d.saved_clock().unwrap(), None);
    }
}
