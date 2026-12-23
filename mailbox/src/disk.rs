// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The server's folder (docs/mailbox.md, "What the server writes down").
//! Every change becomes visible in one rename, so a stop at any moment
//! leaves the old state or the new one:
//!
//! ```text
//! lock                          held while a server uses the folder
//! clock                         the server's clock and the date
//! key.p8, cert.der              the server's own key (crate::tls)
//! boxes/44/442c../meta          one mailbox
//! boxes/44/442c../state-TAG-ID  one item beside copies
//! copies/9f/9f3a..              one item in copy; gone at each start
//! tmp/                          what is being written, and what goes
//! ```
//!
//! No error that leaves this module names a file: a mailbox's name must not
//! reach the log.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use cbb_core::bytes::{hex, random_bytes, sha256};
use cbb_core::error::{Error, Result};

pub mod places;

use crate::limits::{Room, Slot};
use cbb_core::mailbox::names::{Id, Name, Tag, unhex};

/// The head of a file: eight bytes that say what it is, 48 bytes of fields,
/// and the start of their SHA-256.
const HEAD: usize = 64;
const ITEM: &[u8; 8] = b"cbbitem1";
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

/// What the disk says about an item; the times are the server's clock, in
/// milliseconds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Item {
    pub id: Id,
    pub order: u64,
    pub arrived: u64,
    pub until: u64,
    pub size: u64,
}

/// What a start found of one mailbox.
pub struct Found {
    pub name: Name,
    pub meta: Meta,
    pub items: Vec<(Slot, Tag, Item)>,
}

pub struct Disk {
    dir: PathBuf,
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

impl Item {
    fn head(&self) -> [u8; HEAD] {
        let n = |v: u64| v.to_be_bytes();
        head(ITEM, &[&n(self.order), &n(self.arrived), &n(self.until), &n(self.size), &self.id.0])
    }

    fn read(b: &[u8]) -> Option<Item> {
        let f = fields(ITEM, b)?;
        let id = Id(std::array::from_fn(|i| f[i + 32]));
        Some(Item { id, order: u64_at(&f, 0), arrived: u64_at(&f, 8), until: u64_at(&f, 16), size: u64_at(&f, 24) })
    }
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

/// Makes dir and its parents, for the server's own user only. On Windows a
/// folder has the access list of the one above it.
pub fn private_dir(dir: &Path) -> io::Result<()> {
    let mut b = fs::DirBuilder::new();
    b.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
    b.create(dir)
}

/// Makes a new file that only the server's own user reads.
pub fn private_file(path: &Path) -> io::Result<File> {
    let mut o = OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    o.open(path)
}

/// Has the system write a folder's entries: a rename is on the disk only
/// then. Windows writes them itself and opens no folder as a file.
fn sync_dir(dir: &Path) -> io::Result<()> {
    if cfg!(windows) {
        return Ok(());
    }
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

/// The first bytes of a file, as many as a head has or the file.
fn first_bytes(path: &Path) -> io::Result<(Vec<u8>, u64)> {
    let mut f = File::open(path)?;
    let mut b = Vec::new();
    io::Read::by_ref(&mut f).take(HEAD as u64).read_to_end(&mut b)?;
    Ok((b, f.metadata()?.len()))
}

impl Disk {
    /// Takes the folder for one server and throws away what does not outlive
    /// a start: the copies and what was half done.
    pub fn open(dir: &Path) -> Result<Disk> {
        let at = |what: &str| cbb_core::en!("cannot {} the folder {}", what, dir.display());
        private_dir(dir).map_err(|e| Error::with(at("make"), e))?;
        let mut o = OpenOptions::new();
        o.write(true).create(true).truncate(false);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
        let lock = o.open(dir.join("lock")).map_err(|e| Error::with(at("use"), e))?;
        match lock.try_lock() {
            Ok(()) => {}
            Err(fs::TryLockError::WouldBlock) => {
                return Err(Error::msg(cbb_core::en!("another server uses the folder {}", dir.display())));
            }
            Err(fs::TryLockError::Error(e)) => return Err(Error::with(at("lock"), e)),
        }
        let d = Disk {
            dir: dir.to_path_buf(),
            lock,
            #[cfg(test)]
            steps: std::sync::atomic::AtomicI64::new(i64::MAX),
            #[cfg(test)]
            full: std::sync::atomic::AtomicBool::new(false),
            #[cfg(test)]
            hook: std::sync::Mutex::new(None),
        };
        d.clean().map_err(|e| Error::with(at("clean"), e))?;
        Ok(d)
    }

    fn clean(&self) -> io::Result<()> {
        for old in ["copies", "tmp"] {
            missing_ok(fs::remove_dir_all(self.dir.join(old)))?;
        }
        for new in ["boxes", "copies", "groups", "tmp"] {
            private_dir(&self.dir.join(new))?;
        }
        sync_dir(&self.dir)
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
        *crate::lock(&self.hook) = Some((after, Box::new(f)));
    }

    #[cfg(test)]
    fn run_hook(&self) {
        let due = {
            let mut h = crate::lock(&self.hook);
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

    fn box_dir(&self, name: &Name) -> PathBuf {
        let h = hex(&name.0);
        self.dir.join("boxes").join(&h[..2]).join(h)
    }

    fn item_path(&self, name: &Name, slot: Slot, tag: &Tag, id: &Id) -> PathBuf {
        let id = hex(&id.0);
        match Room::of(slot) {
            Room::Copies => self.dir.join("copies").join(&id[..2]).join(id),
            Room::Others => self.box_dir(name).join(format!("{}-{}-{id}", slot.text(), hex(&tag.0))),
        }
    }

    fn tmp(&self) -> PathBuf {
        self.dir.join("tmp").join(hex(&random_bytes::<16>()))
    }

    /// Writes the state of a mailbox; a new one is there whole or not at all.
    /// It is not visible before [`Written::show`].
    pub fn write_meta(&self, name: &Name, meta: &Meta, new: bool) -> io::Result<Written<'_>> {
        let tmp = self.tmp();
        let w = Written { disk: self, to: self.box_dir(name), tmp, new, done: false };
        self.step()?;
        let file = if new {
            private_dir(&w.tmp)?;
            w.tmp.join("meta")
        } else {
            w.tmp.clone()
        };
        let mut f = private_file(&file)?;
        f.write_all(&meta.head())?;
        self.step()?;
        f.sync_all()?;
        if new {
            sync_dir(&w.tmp)?;
        }
        Ok(w)
    }

    /// Begins the file of an item.
    pub fn begin(&self, slot: Slot, item: &Item) -> io::Result<Upload<'_>> {
        self.step()?;
        let tmp = self.tmp();
        let mut file = private_file(&tmp)?;
        let up = |file| Upload { disk: self, tmp, file, slot, left: item.size, done: false };
        let r = file.write_all(&item.head());
        let up = up(file);
        r.map(|()| up)
    }

    /// Opens an item's bytes from its byte `from` on.
    pub fn read(&self, name: &Name, slot: Slot, tag: &Tag, id: &Id, from: u64) -> io::Result<File> {
        self.step()?;
        let mut f = File::open(self.item_path(name, slot, tag, id))?;
        f.seek(SeekFrom::Start(HEAD as u64 + from))?;
        Ok(f)
    }

    /// Removes an item's file. A removal that has to hold is on the disk
    /// when this returns.
    pub fn remove(&self, name: &Name, slot: Slot, tag: &Tag, id: &Id, holds: bool) -> io::Result<()> {
        self.step()?;
        missing_ok(fs::remove_file(self.item_path(name, slot, tag, id)))?;
        if holds && Room::of(slot) == Room::Others {
            return match sync_dir(&self.box_dir(name)) {
                // The mailbox went meanwhile, and the item with it.
                Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
                r => r,
            };
        }
        Ok(())
    }

    /// Takes a mailbox out of sight in one step; what it held beside copies
    /// is thrown away with [`Disk::throw`].
    pub fn hide_box(&self, name: &Name) -> io::Result<PathBuf> {
        self.step()?;
        let (from, to) = (self.box_dir(name), self.tmp());
        missing_ok(fs::rename(&from, &to))?;
        Ok(to)
    }

    /// Deletes what hide_box put aside, and makes its going last.
    pub fn throw(&self, name: &Name, hidden: &Path) -> io::Result<()> {
        self.step()?;
        if let Some(above) = self.box_dir(name).parent() {
            missing_ok(sync_dir(above))?;
        }
        missing_ok(fs::remove_dir_all(hidden))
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
        match first_bytes(&self.dir.join("clock")) {
            Ok((b, _)) => Ok(fields(CLOCK, &b).map(|f| (u64_at(&f, 0), u64_at(&f, 8)))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Reads all mailboxes. What is not whole is thrown away and counted; a
    /// file that cannot be read stops the start instead, because the disk
    /// may give it back.
    pub fn load(&self) -> Result<(Vec<Found>, usize)> {
        let (mut all, mut spoiled) = (Vec::new(), 0);
        let mut load = || -> io::Result<()> {
            for above in entries(&self.dir.join("boxes"))? {
                for dir in entries(&above)? {
                    match self.load_box(&dir, &mut spoiled)? {
                        Some(b) => all.push(b),
                        None => {
                            spoiled += 1;
                            fs::rename(&dir, self.tmp())?;
                        }
                    }
                }
            }
            Ok(())
        };
        load().map_err(|e| Error::with(cbb_core::en!("cannot read the mailboxes"), e))?;
        Ok((all, spoiled))
    }

    fn load_box(&self, dir: &Path, spoiled: &mut usize) -> io::Result<Option<Found>> {
        let Some(name) = dir.file_name().and_then(|n| n.to_str()).and_then(unhex).map(Name) else { return Ok(None) };
        if !dir.is_dir() {
            return Ok(None);
        }
        let mut found = Found { name, meta: Meta { put_hash: [0; 32], tier: 0, until: 0 }, items: Vec::new() };
        let mut open = false;
        for path in entries(dir)? {
            let (b, len) = first_bytes(&path)?;
            let file = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            if file == "meta" {
                if let Some(m) = Meta::read(&b) {
                    (found.meta, open) = (m, true);
                }
                continue;
            }
            match whole_item(file, &b, len) {
                Some(i) => found.items.push(i),
                None => {
                    *spoiled += 1;
                    fs::remove_file(&path)?;
                }
            }
        }
        Ok(open.then_some(found))
    }
}

/// The item of a file, if its name, head and length agree.
fn whole_item(file: &str, b: &[u8], len: u64) -> Option<(Slot, Tag, Item)> {
    let mut parts = file.split('-');
    let (slot, tag, id) = (Slot::of(parts.next()?)?, unhex(parts.next()?)?, unhex(parts.next()?)?);
    let item = Item::read(b)?;
    let whole = parts.next().is_none() && item.id == Id(id) && Some(len) == item.size.checked_add(HEAD as u64);
    whole.then_some((slot, Tag(tag), item))
}

/// The state of a mailbox that is written and not yet visible.
pub struct Written<'a> {
    disk: &'a Disk,
    tmp: PathBuf,
    to: PathBuf,
    new: bool,
    done: bool,
}

impl Written<'_> {
    /// Makes it the mailbox's state, in one step.
    pub fn show(&mut self) -> io::Result<()> {
        self.disk.step()?;
        if self.new {
            if let Some(above) = self.to.parent() {
                private_dir(above)?;
            }
            fs::rename(&self.tmp, &self.to)?;
        } else {
            fs::rename(&self.tmp, self.to.join("meta"))?;
        }
        self.done = true;
        Ok(())
    }

    /// Has it on the disk.
    pub fn keep(&self) -> io::Result<()> {
        self.disk.step()?;
        let above = if self.new { self.to.parent() } else { Some(&*self.to) };
        if let Some(above) = above {
            missing_ok(sync_dir(above))?;
        }
        if self.new {
            // The folder above it may be new too.
            sync_dir(&self.disk.dir.join("boxes"))?;
        }
        Ok(())
    }
}

impl Drop for Written<'_> {
    fn drop(&mut self) {
        if !self.done {
            // What stays goes at the next start.
            let _ = if self.new { fs::remove_dir_all(&self.tmp) } else { fs::remove_file(&self.tmp) };
        }
    }
}

/// An item that is being written; it is gone if nobody shows it.
pub struct Upload<'a> {
    disk: &'a Disk,
    tmp: PathBuf,
    file: File,
    slot: Slot,
    left: u64,
    done: bool,
}

impl Upload<'_> {
    pub fn write(&mut self, b: &[u8]) -> io::Result<()> {
        self.disk.step()?;
        self.left = self.left.checked_sub(b.len() as u64).ok_or(io::ErrorKind::InvalidData)?;
        self.file.write_all(b)
    }

    /// Has the bytes on the disk, where the slot asks for it.
    pub fn sync(&mut self) -> io::Result<()> {
        self.disk.step()?;
        if self.left > 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if Room::of(self.slot) == Room::Others { self.file.sync_all() } else { Ok(()) }
    }

    /// Makes it the mailbox's item, in one step.
    pub fn show(&mut self, name: &Name, tag: &Tag, id: &Id) -> io::Result<()> {
        self.disk.step()?;
        let to = self.disk.item_path(name, self.slot, tag, id);
        if Room::of(self.slot) == Room::Copies
            && let Some(above) = to.parent()
        {
            private_dir(above)?;
        }
        self.rename(&to)
    }

    fn rename(&mut self, to: &Path) -> io::Result<()> {
        fs::rename(&self.tmp, to)?;
        self.done = true;
        Ok(())
    }

    /// Has the change on the disk, where the slot asks for it.
    pub fn keep(&self, name: &Name) -> io::Result<()> {
        self.disk.step()?;
        if Room::of(self.slot) == Room::Others {
            missing_ok(sync_dir(&self.disk.box_dir(name)))?;
        }
        Ok(())
    }
}

impl Drop for Upload<'_> {
    fn drop(&mut self) {
        if !self.done {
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

    fn item(size: u64) -> Item {
        Item { id: Id([3; 16]), order: 4, arrived: 5, until: 6, size }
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

    #[cfg(unix)]
    #[test]
    fn only_its_user_reads_the_files() {
        use std::os::unix::fs::PermissionsExt;
        let f = Folder::new();
        let d = Disk::open(&f.0).unwrap();
        d.save_clock(1, 2).unwrap();
        for p in [f.0.clone(), f.0.join("lock"), f.0.join("clock"), f.0.join("boxes")] {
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
        for n in [1u8, 2, 3] {
            let mut w = d.write_meta(&Name([n; 32]), &meta, true).unwrap();
            w.show().unwrap();
            w.keep().unwrap();
            for t in [1u8, 2, 3] {
                let mut u = d.begin(Slot::Card, &item(5)).unwrap();
                u.write(b"hello").unwrap();
                u.sync().unwrap();
                u.show(&Name([n; 32]), &Tag([t; 16]), &Id([3; 16])).unwrap();
            }
        }
        let files = f.files();
        let of = |n: &str, what: &str| files.iter().find(|p| p.contains(&n.repeat(32)) && p.contains(what)).unwrap();
        fs::write(of("01", "card-01"), b"short").unwrap();
        fs::write(of("01", "card-02"), [&item(5).head()[..], b"hell"].concat()).unwrap();
        fs::write(of("02", "meta"), b"nothing").unwrap();
        fs::write(f.0.join("boxes/01/stray"), b"?").unwrap();
        let (mut all, spoiled) = d.load().unwrap();
        all.sort_by_key(|b| b.name);
        assert_eq!(spoiled, 4);
        assert_eq!(
            all.iter().map(|b| (b.name.0[0], b.meta, b.items.len())).collect::<Vec<_>>(),
            [(1, meta, 1), (3, meta, 3)]
        );
        assert_eq!(all[0].items[0], (Slot::Card, Tag([3; 16]), item(5)));
        assert_eq!(d.load().unwrap().1, 0, "they are gone");
    }

    #[test]
    fn an_upload_is_whole_or_gone() {
        let f = Folder::new();
        let d = Disk::open(&f.0).unwrap();
        let before = f.files();
        let mut u = d.begin(Slot::Copy, &item(3)).unwrap();
        u.write(b"ab").unwrap();
        assert!(u.sync().is_err(), "a byte is missing");
        assert!(u.write(b"cd").is_err(), "a byte too much");
        drop(u);
        assert_eq!(f.files(), before);
        let mut u = d.begin(Slot::Copy, &item(3)).unwrap();
        u.write(b"abc").unwrap();
        u.sync().unwrap();
        let (n, t, id) = (Name([1; 32]), Tag([2; 16]), Id([3; 16]));
        u.show(&n, &t, &id).unwrap();
        u.keep(&n).unwrap();
        let mut s = String::new();
        d.read(&n, Slot::Copy, &t, &id, 1).unwrap().read_to_string(&mut s).unwrap();
        assert_eq!(s, "bc");
        d.remove(&n, Slot::Copy, &t, &id, true).unwrap();
        d.remove(&n, Slot::Copy, &t, &id, true).unwrap();
        assert_eq!(f.files(), before);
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
