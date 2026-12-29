// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The images and files on this device (docs/bus-exchange.md, "Files and long
//! texts"): those the person copied or sends here, and those that come from
//! another device. They may have a gigabyte, so its content is in a file:
//! sealed, under a key that is only in memory. The file goes with the copy,
//! and one that a power cut leaves nobody can open; the next start removes
//! it. Of what waits for the person ([`super::received`]) the key is kept, sealed.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read as _, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use cbb_api::v1 as api;
use cbb_core::bus::clip::Held;
use cbb_core::bus::content::{Contents, Item, Sink};
use cbb_core::bus::error::Error;
use cbb_core::bus::message::Id;
use cbb_core::bus::records::RecordError;
use cbb_core::bus::sealed::{OVERHEAD, StoreKey};
use cbb_core::bytes::b64;
use cbb_core::media::{MAX_MEDIA, MAX_PARTS, Manifest, Part, save_path};
use cbb_core::names::sent_path;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use zeroize::Zeroizing;

use super::disk::unwrapped;
use super::{bus_error, lock};
use crate::error::{self, Details as _};

/// The largest copy a device takes unless its person says otherwise.
pub const MAX_COPY: u64 = 100 << 20;
/// The content is sealed in pieces of this length, the last one shorter.
const SEGMENT: usize = 64 << 10;
/// Content of a copy that is over stays this long after another device or a
/// program here read it last: it may be in the middle of it.
const STAYS: Duration = Duration::from_secs(60);

type Hash = [u8; 32];

/// The type of a text's formatting.
pub(super) const HTML: &str = "text/html";

pub(super) fn system(doing: &'static str) -> impl Fn(io::Error) -> RecordError {
    move |e| RecordError { code: e.raw_os_error().unwrap_or(0), doing }
}

/// The error of the files that hold the content.
fn keep(e: RecordError) -> api::Error {
    bus_error(&Error::Keep(e))
}

fn segment(n: u64) -> String {
    format!("content-{n}")
}

/// A new file for sealed content, which no other user reads.
fn new_file(at: &Path) -> io::Result<File> {
    let mut open = OpenOptions::new();
    open.read(true).write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut open, 0o600);
    open.open(at)
}

/// A file that goes with this.
struct Temporary(PathBuf);

impl Drop for Temporary {
    fn drop(&mut self) {
        // The next start removes what stays.
        drop(fs::remove_file(&self.0));
    }
}

/// The content of a copy, sealed in a file.
pub(super) struct Blob {
    file: Mutex<File>,
    key: StoreKey,
    length: u64,
    /// Where each image or file begins.
    items: BTreeMap<Hash, (u64, u64)>,
    /// The file goes with this, unless it waits for the person.
    goes: Mutex<Option<Temporary>>,
}

/// What opens a [`Blob`] that waits for the person. It is secret.
#[derive(Serialize, Deserialize)]
pub(super) struct Opens {
    #[serde(serialize_with = "b64::serialize", deserialize_with = "unwrapped")]
    key: Zeroizing<Vec<u8>>,
    length: u64,
    /// Each image or file: its SHA-256 in base64, where it begins and its size.
    items: Vec<(String, u64, u64)>,
}

impl Blob {
    /// Has the file at `at`, where a power cut takes nothing of it. What opens
    /// it there. The file moves there, so that it needs its room on the disk only
    /// once; one that waits for the person already, and one on another disk, is
    /// copied.
    fn keep(&self, at: &Path) -> io::Result<Opens> {
        let mut file = lock(&self.file);
        let moved = lock(&self.goes).take_if(|t| fs::rename(&t.0, at).is_ok());
        if moved.is_some() {
            file.sync_all()?;
        } else {
            let mut copy = new_file(at)?;
            file.seek(SeekFrom::Start(0))?;
            io::copy(&mut *file, &mut copy)?;
            copy.sync_all()?;
        }
        drop(file);
        let items = self.items.iter().map(|(sha256, (begins, size))| (b64::encode(sha256), *begins, *size));
        Ok(Opens { key: Zeroizing::new(self.key.as_bytes().to_vec()), length: self.length, items: items.collect() })
    }

    /// The file at `at`, as it was [kept](Blob::keep).
    fn kept(at: &Path, opens: &Opens) -> io::Result<Blob> {
        let other = || io::Error::new(io::ErrorKind::InvalidData, "what opens it is of another form");
        let item = |(sha256, begins, size): &(String, u64, u64)| {
            let begins = (*begins, begins.checked_add(*size).filter(|end| *end <= opens.length).map(|_| *size)?);
            Some((b64::decode_str(sha256)?.try_into().ok()?, begins))
        };
        Ok(Blob {
            file: Mutex::new(File::open(at)?),
            key: StoreKey::from_bytes(&opens.key).ok_or_else(other)?,
            length: opens.length,
            items: opens.items.iter().map(item).collect::<Option<_>>().ok_or_else(other)?,
            goes: Mutex::default(),
        })
    }

    /// `length` bytes from `offset` of an image or a file, fewer at its end;
    /// None when it is not here.
    fn read(&self, sha256: &Hash, offset: u64, length: usize) -> Result<Option<Zeroizing<Vec<u8>>>, RecordError> {
        let Some(&(begins, size)) = self.items.get(sha256) else { return Ok(None) };
        let length = size.saturating_sub(offset).min(length as u64);
        let mut out = Zeroizing::new(Vec::with_capacity(length as usize));
        let (mut at, end) = (begins + offset.min(size), begins + offset.min(size) + length);
        let segments = SEGMENT as u64;
        while at < end {
            let n = at / segments;
            let plain = self.segment(n)?;
            let from = (at % segments) as usize;
            let to = plain.len().min((end - n * segments) as usize);
            out.extend_from_slice(&plain[from..to]);
            at = n * segments + to as u64;
        }
        Ok(Some(out))
    }

    fn segment(&self, n: u64) -> Result<Zeroizing<Vec<u8>>, RecordError> {
        let sealed = SEGMENT + OVERHEAD;
        let length = (self.length - n * SEGMENT as u64).min(SEGMENT as u64) as usize + OVERHEAD;
        let mut bytes = vec![0; length];
        let mut file = lock(&self.file);
        file.seek(SeekFrom::Start(n * sealed as u64))
            .and_then(|_| file.read_exact(&mut bytes))
            .map_err(system("read"))?;
        drop(file);
        self.key.open(&segment(n), &bytes).map_err(|_| RecordError { code: 0, doing: "open" })
    }
}

/// Writes a [`Blob`], one image or file after another.
struct Writer {
    file: File,
    key: StoreKey,
    /// What is not a whole segment yet.
    rest: Zeroizing<Vec<u8>>,
    length: u64,
    /// Where the image or file begins that is written now.
    begins: u64,
    items: BTreeMap<Hash, (u64, u64)>,
    path: Temporary,
}

impl Writer {
    fn new(folder: &Path) -> Result<Writer, Error> {
        let mut random = [0; 8];
        getrandom::fill(&mut random).map_err(|e| Error::Random(e.to_string()))?;
        let path = folder.join(format!("{:016x}.content", u64::from_be_bytes(random)));
        let file = new_file(&path).map_err(|e| Error::Keep(system("create")(e)))?;
        Ok(Writer {
            file,
            key: StoreKey::random()?,
            rest: Zeroizing::new(Vec::with_capacity(SEGMENT)),
            length: 0,
            begins: 0,
            items: BTreeMap::new(),
            path: Temporary(path),
        })
    }

    fn write(&mut self, mut bytes: &[u8]) -> Result<(), RecordError> {
        while !bytes.is_empty() {
            let (now, later) = bytes.split_at(bytes.len().min(SEGMENT - self.rest.len()));
            self.rest.extend_from_slice(now);
            self.length += now.len() as u64;
            bytes = later;
            if self.rest.len() == SEGMENT {
                self.seal()?;
            }
        }
        Ok(())
    }

    fn seal(&mut self) -> Result<(), RecordError> {
        let n = self.length.div_ceil(SEGMENT as u64) - 1;
        let sealed = self.key.seal(&segment(n), &self.rest);
        let sealed = sealed.map_err(|_| RecordError { code: 0, doing: "seal" })?;
        self.file.write_all(&sealed).map_err(system("write"))?;
        self.rest.clear();
        Ok(())
    }

    /// The image or file is whole. Its size.
    fn ends(&mut self, sha256: Hash) -> u64 {
        let size = self.length - self.begins;
        self.items.insert(sha256, (self.begins, size));
        self.begins = self.length;
        size
    }

    fn finish(mut self) -> Result<Blob, RecordError> {
        if !self.rest.is_empty() {
            self.seal()?;
        }
        let Writer { file, key, length, items, path, .. } = self;
        Ok(Blob { file: Mutex::new(file), key, length, items, goes: Mutex::new(Some(path)) })
    }
}

/// The images and files the person copies on this device, as they come: each
/// part with its bytes after it.
pub struct Outgoing {
    writer: Writer,
    parts: Vec<Part>,
    size: u64,
    max: u64,
    /// The image or file that comes now.
    hash: Option<Sha256>,
}

fn too_large(max: u64) -> api::Error {
    error::refused("clip/too_large", "The images or files are too large for this device.")
        .details(format!("more than {max} bytes"))
}

/// Refuses what is longer than `max` bytes.
pub(super) fn fits(m: &Manifest, max: u64) -> Result<(), api::Error> {
    if u64::try_from(m.size).is_ok_and(|size| size > max) {
        return Err(too_large(max).details(format!("{} bytes, at most {max}", m.size)));
    }
    Ok(())
}

impl Outgoing {
    /// An image, by its type, or a file, which goes under names every system
    /// takes.
    pub fn part(&mut self, kind: &str, path: &str) -> Result<(), api::Error> {
        self.ends();
        self.hash = Some(Sha256::new());
        let path = if path.is_empty() { String::new() } else { sent_path(path) };
        self.push(Part { kind: kind.into(), path, ..Part::default() })
    }

    pub fn folder(&mut self, path: &str) -> Result<(), api::Error> {
        self.ends();
        self.push(Part { path: sent_path(path), dir: true, ..Part::default() })
    }

    fn push(&mut self, part: Part) -> Result<(), api::Error> {
        if self.parts.len() == MAX_PARTS {
            return Err(error::refused("clip/too_many", "The copy has too many files.")
                .details(format!("more than {MAX_PARTS} files and folders")));
        }
        self.parts.push(part);
        Ok(())
    }

    /// The next bytes of the part.
    pub fn write(&mut self, bytes: &[u8]) -> Result<(), api::Error> {
        let hash = self.hash.as_mut().ok_or_else(|| error::bug("clip/part", "bytes of no image and no file"))?;
        self.size = self.size.saturating_add(bytes.len() as u64);
        if self.size > self.max {
            return Err(too_large(self.max));
        }
        hash.update(bytes);
        self.writer.write(bytes).map_err(keep)
    }

    /// The bytes of the part from the file `at`.
    pub fn file(&mut self, at: &Path) -> Result<(), api::Error> {
        let unread = |e: io::Error| unread(at, &e);
        let mut file = File::open(at).map_err(unread)?;
        let mut bytes = Zeroizing::new(vec![0; SEGMENT]);
        loop {
            match file.read(&mut bytes).map_err(unread)? {
                0 => return Ok(()),
                n => self.write(&bytes[..n])?,
            }
        }
    }

    fn ends(&mut self) {
        if let (Some(hash), Some(part)) = (self.hash.take(), self.parts.last_mut()) {
            let sum: Hash = hash.finalize().into();
            part.sha256 = Some(sum.to_vec());
            part.size = self.writer.ends(sum) as i64;
        }
    }

    fn finish(mut self) -> Result<(Arc<Manifest>, Blob), api::Error> {
        self.ends();
        let manifest = Manifest { size: self.size as i64, parts: self.parts };
        Ok((Arc::new(manifest), self.writer.finish().map_err(keep)?))
    }
}

struct Shelved {
    blob: Arc<Blob>,
    /// When it goes; None while the current copy has it.
    until: Option<Instant>,
}

#[derive(Default)]
struct Inside {
    blobs: Vec<Shelved>,
    /// The copy whose content stays, once that was looked at.
    current: Option<Id>,
}

/// What this device has of the copies' content.
#[derive(Clone)]
pub struct Shelf {
    folder: PathBuf,
    inside: Arc<Mutex<Inside>>,
    /// The lists whose content comes now, by their first item, and
    /// who waits for the end of one.
    coming: Arc<(Mutex<Vec<Item>>, Condvar)>,
}

/// Content that comes, until this is gone.
struct Coming<'s>(&'s Shelf, Item);

impl Drop for Coming<'_> {
    fn drop(&mut self) {
        let (coming, over) = &*self.0.coming;
        lock(coming).retain(|i| *i != self.1);
        over.notify_all();
    }
}

/// The images and files of a copy as they are to be asked for: each once, and
/// none that is empty.
fn items(m: &Manifest) -> Vec<Item> {
    let mut all = BTreeMap::new();
    for (n, p) in m.parts.iter().enumerate() {
        if let (Some(sha256), Ok(size @ 1..)) = (hash(p), u64::try_from(p.size)) {
            all.entry(sha256).or_insert((n, size));
        }
    }
    let mut all: Vec<_> = all.into_iter().collect();
    all.sort_by_key(|(_, (n, _))| *n);
    all.into_iter().map(|(sha256, (_, size))| Item { sha256, size }).collect()
}

fn hash(p: &Part) -> Option<Hash> {
    p.sha256.as_deref()?.try_into().ok()
}

impl Shelf {
    pub fn new(folder: PathBuf) -> Shelf {
        Shelf { folder, inside: Arc::default(), coming: Arc::default() }
    }

    /// Images and files of at most `max` bytes that the person copies here.
    pub fn outgoing(&self, max: u64) -> Result<Outgoing, api::Error> {
        let writer = Writer::new(&self.folder).map_err(|e| bus_error(&e))?;
        Ok(Outgoing { writer, parts: Vec::new(), size: 0, max: max.min(MAX_MEDIA as u64), hash: None })
    }

    /// Keeps what the person copied: its list, once the content can be given.
    pub fn put(&self, o: Outgoing) -> Result<Arc<Manifest>, api::Error> {
        let (manifest, blob) = o.finish()?;
        self.shelve(Arc::new(blob));
        Ok(manifest)
    }

    /// The formatting in the content `m`, which is here; None without one, and
    /// when files are in it.
    pub(super) fn html(&self, m: &Manifest) -> Option<Zeroizing<String>> {
        let part = m.parts.iter().find(|p| p.kind == HTML).filter(|_| !m.files())?;
        let sha256 = hash(part)?;
        let blob = self.whole(&[Item { sha256, size: u64::try_from(part.size).ok()? }])?;
        let bytes = blob.read(&sha256, 0, usize::try_from(part.size).ok()?).ok()??;
        std::str::from_utf8(&bytes).ok().map(|t| Zeroizing::new(t.to_owned()))
    }

    fn shelve(&self, blob: Arc<Blob>) {
        let mut inside = lock(&self.inside);
        inside.blobs.push(Shelved { blob, until: Some(Instant::now() + STAYS) });
        inside.current = None;
    }

    /// The content with all of `items`, if it is here.
    fn whole(&self, items: &[Item]) -> Option<Arc<Blob>> {
        let all = |b: &&Shelved| items.iter().all(|i| b.blob.items.contains_key(&i.sha256));
        lock(&self.inside).blobs.iter().find(all).map(|b| b.blob.clone())
    }

    /// The content of a copy with the list `m`, at most `max` bytes of it;
    /// None when there is nothing in it. What is not here `ask` asks another
    /// device for.
    pub(super) fn fetch(
        &self,
        m: &Manifest,
        max: u64,
        ask: impl FnOnce(Vec<Item>, Box<dyn Sink>) -> Result<(), api::Error>,
    ) -> Result<Option<Arc<Blob>>, api::Error> {
        fits(m, max)?;
        let items = items(m);
        let Some(first) = items.first().copied() else { return Ok(None) };
        // Two programs that want the same content wait for one transfer.
        let _one = self.alone(first);
        if let Some(blob) = self.whole(&items) {
            return Ok(Some(blob));
        }
        let (done, came) = channel();
        let basket = self.basket(items.clone(), done).map_err(|e| bus_error(&e))?;
        ask(items, Box::new(basket))?;
        let blob = came.recv().map_err(|_| error::closed())?;
        blob.map(Some).map_err(|e| bus_error(&e))
    }

    fn alone(&self, first: Item) -> Coming<'_> {
        let (coming, over) = &*self.coming;
        let others = over.wait_while(lock(coming), |c| c.contains(&first));
        others.unwrap_or_else(PoisonError::into_inner).push(first);
        Coming(self, first)
    }

    /// Where `items` go when they come from another device: `done` gets how
    /// that ended.
    fn basket(&self, items: Vec<Item>, done: Sender<Result<Arc<Blob>, Error>>) -> Result<Basket, Error> {
        Ok(Basket { shelf: self.clone(), writer: Some(Writer::new(&self.folder)?), items, at: 0, done })
    }

    /// Keeps the content of the `current` copy and removes what nobody needs
    /// any more. When to look again.
    pub(super) fn tidy(&self, current: Option<&Held>) -> Option<Duration> {
        self.tidy_at(Instant::now(), current.and_then(|h| Some((h.id, &**h.media.as_ref()?))))
    }

    fn tidy_at(&self, now: Instant, current: Option<(Id, &Manifest)>) -> Option<Duration> {
        let mut inside = lock(&self.inside);
        if inside.current != current.map(|c| c.0) || current.is_none() {
            let items = current.map(|(_, m)| items(m)).unwrap_or_default();
            for b in &mut inside.blobs {
                let stays = items.iter().any(|i| b.blob.items.contains_key(&i.sha256));
                b.until = if stays { None } else { b.until.or(Some(now + STAYS)) };
            }
            inside.current = current.map(|c| c.0);
        }
        inside.blobs.retain(|b| b.until.is_none_or(|t| t > now));
        inside.blobs.iter().filter_map(|b| b.until).min().map(|t| t - now)
    }
}

impl Contents for Shelf {
    fn read(&mut self, sha: &Hash, offset: u64, length: usize) -> Result<Option<Zeroizing<Vec<u8>>>, RecordError> {
        let blob = {
            let mut inside = lock(&self.inside);
            let Some(b) = inside.blobs.iter_mut().find(|b| b.blob.items.contains_key(sha)) else { return Ok(None) };
            b.until = b.until.map(|_| Instant::now() + STAYS);
            b.blob.clone()
        };
        blob.read(sha, offset, length)
    }
}

/// Takes what comes from another device.
struct Basket {
    shelf: Shelf,
    writer: Option<Writer>,
    items: Vec<Item>,
    /// The item that comes now.
    at: usize,
    done: Sender<Result<Arc<Blob>, Error>>,
}

impl Basket {
    /// The items before `item` are whole.
    fn whole_to(&mut self, item: usize) {
        if let Some(w) = &mut self.writer {
            for i in &self.items[self.at.min(item)..item] {
                w.ends(i.sha256);
            }
        }
        self.at = item;
    }
}

impl Sink for Basket {
    fn write(&mut self, item: usize, bytes: &[u8]) -> Result<(), RecordError> {
        self.whole_to(item);
        self.writer.as_mut().map_or(Ok(()), |w| w.write(bytes))
    }

    fn end(&mut self, result: Result<(), Error>) {
        self.whole_to(self.items.len());
        let Some(writer) = self.writer.take() else { return };
        let blob = result.and_then(|()| writer.finish().map(Arc::new).map_err(Error::Keep));
        if let Ok(b) = &blob {
            self.shelf.shelve(b.clone());
        }
        // One who no longer waits needs no answer.
        drop(self.done.send(blob));
    }
}

/// Where the bytes are.
#[derive(Clone)]
enum Lies {
    /// Sealed in a file; None when there is nothing in them.
    Sealed(Option<Arc<Blob>>),
    /// In memory: the formatting of a text, the only part.
    Here(Zeroizing<Vec<u8>>),
}

/// The images or files of a copy, or the formatting of a text, on this device.
#[derive(Clone)]
pub struct Fetched {
    /// What programs that take no images paste.
    pub text: Zeroizing<String>,
    pub manifest: Arc<Manifest>,
    lies: Lies,
}

/// The formatting of a text as a part of a copy.
pub(super) fn html(bytes: usize) -> Part {
    Part { kind: HTML.into(), size: i64::try_from(bytes).unwrap_or(i64::MAX), ..Part::default() }
}

impl Fetched {
    pub(super) fn sealed(manifest: Arc<Manifest>, blob: Option<Arc<Blob>>) -> Fetched {
        Fetched { text: Zeroizing::default(), manifest, lies: Lies::Sealed(blob) }
    }

    pub(super) fn formatted(text: Zeroizing<String>, bytes: &str) -> Fetched {
        let part = html(bytes.len());
        let manifest = Arc::new(Manifest { size: part.size, parts: vec![part] });
        Fetched { text, manifest, lies: Lies::Here(Zeroizing::new(bytes.as_bytes().to_vec())) }
    }

    /// Keeps the content for the person in the file `at`. What opens it there; None
    /// when there is nothing in it, and no file.
    pub(super) fn keep(&self, at: &Path) -> io::Result<Option<Opens>> {
        match &self.lies {
            Lies::Sealed(blob) => blob.as_ref().map(|b| b.keep(at)).transpose(),
            Lies::Here(_) => Err(io::Error::other("the formatting of a text is no file")),
        }
    }

    /// The content in the file `at`, as it was [kept](Fetched::keep).
    pub(super) fn kept(manifest: Manifest, at: &Path, opens: Option<Opens>) -> io::Result<Fetched> {
        let blob = opens.map(|o| Blob::kept(at, &o).map(Arc::new)).transpose()?;
        Ok(Fetched::sealed(Arc::new(manifest), blob))
    }

    /// `length` bytes from `offset` of a part, fewer at its end.
    pub fn read(&self, part: &Part, offset: u64, length: usize) -> Result<Zeroizing<Vec<u8>>, api::Error> {
        if part.size <= 0 {
            return Ok(Zeroizing::default());
        }
        let gone = || error::bug("clip/part", "a part that did not come");
        match &self.lies {
            Lies::Sealed(blob) => {
                let (blob, sha256) = blob.as_ref().zip(hash(part)).ok_or_else(gone)?;
                blob.read(&sha256, offset, length).map_err(keep)?.ok_or_else(gone)
            }
            Lies::Here(bytes) => {
                let from = usize::try_from(offset).unwrap_or(usize::MAX).min(bytes.len());
                let to = from.saturating_add(length).min(bytes.len());
                Ok(Zeroizing::new(bytes[from..to].to_vec()))
            }
        }
    }

    /// Writes the parts into the new folder `into`: images as `part-<n>`,
    /// files and folders under their names as this system takes them. Each
    /// part with where it is. After an error there is no folder.
    pub fn save(&self, into: &Path) -> Result<Vec<api::MediaPart>, api::Error> {
        // The folder it goes in, such as a phone's Downloads/CBB, may not be
        // there yet.
        into.parent().map_or(Ok(()), fs::create_dir_all).map_err(unsaved(into))?;
        fs::create_dir(into).map_err(unsaved(into))?;
        let saved: Result<_, _> =
            self.manifest.parts.iter().enumerate().map(|(n, p)| self.save_part(n, p, into)).collect();
        if saved.is_err() {
            drop(fs::remove_dir_all(into));
        }
        saved
    }

    fn save_part(&self, n: usize, p: &Part, into: &Path) -> Result<api::MediaPart, api::Error> {
        let at = at(n, p, into);
        let part = api::MediaPart { file: at.to_string_lossy().into_owned(), ..shown(p) };
        if p.dir {
            fs::create_dir_all(&at).map_err(unsaved(&at))?;
            return Ok(part);
        }
        at.parent().map_or(Ok(()), fs::create_dir_all).map_err(unsaved(&at))?;
        // The folder is new, so nothing there may be a link to follow.
        let mut f = OpenOptions::new().write(true).create_new(true).open(&at).map_err(unsaved(&at))?;
        let mut offset = 0;
        while offset < part.size {
            let bytes = self.read(p, offset, SEGMENT)?;
            f.write_all(&bytes).map_err(unsaved(&at))?;
            offset += bytes.len() as u64;
        }
        Ok(part)
    }
}

/// Where the part `n` is in the folder they are saved in.
fn at(n: usize, p: &Part, into: &Path) -> PathBuf {
    into.join(if p.path.is_empty() { format!("part-{n}") } else { save_path(&p.path) })
}

fn unread(at: &Path, e: &io::Error) -> api::Error {
    error::failed("clip/files", "The images or files cannot be read.").details(format!("{}: {e}", at.display()))
}

fn unsaved(at: &Path) -> impl Fn(io::Error) -> api::Error {
    move |e| {
        let details = format!("{}: {e}", at.display());
        if error::no_room(&e) {
            return error::full(details);
        }
        error::failed("clip/files", "The images or files cannot be saved.").details(details)
    }
}

/// A part as the app API says it.
pub(super) fn shown(p: &Part) -> api::MediaPart {
    api::MediaPart {
        r#type: p.kind.clone(),
        path: p.path.clone(),
        dir: p.dir,
        size: u64::try_from(p.size).unwrap_or(0),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Folder {
            let at = std::env::temp_dir().join(format!("cbb-content-{name}-{}", std::process::id()));
            drop(fs::remove_dir_all(&at));
            fs::create_dir_all(&at).unwrap();
            Folder(at)
        }

        fn files(&self) -> Vec<PathBuf> {
            fs::read_dir(&self.0).unwrap().map(|f| f.unwrap().path()).collect()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            drop(fs::remove_dir_all(&self.0));
        }
    }

    fn sum(bytes: &[u8]) -> Hash {
        Sha256::digest(bytes).into()
    }

    fn copy(shelf: &Shelf, files: &[&[u8]]) -> Arc<Manifest> {
        let mut o = shelf.outgoing(u64::MAX).unwrap();
        for (n, f) in files.iter().enumerate() {
            o.part("", &format!("file {n}")).unwrap();
            f.chunks(1000).for_each(|c| o.write(c).unwrap());
        }
        shelf.put(o).unwrap()
    }

    #[test]
    fn a_range_is_what_was_written_and_the_file_shows_nothing() {
        let at = Folder::new("ranges");
        let mut shelf = Shelf::new(at.0.clone());
        let long: Vec<u8> = (0..SEGMENT * 2 + 5).map(|n| (n % 251) as u8).collect();
        let exact = vec![7; SEGMENT];
        let short = b"not for anybody".to_vec();
        copy(&shelf, &[&short, &long, b"", &exact]);
        for whole in [&short, &long, &exact] {
            let n = whole.len();
            for (offset, length) in [(0, n), (0, n + 1), (1, 1), (n - 1, 9), (n, 1), (n + 9, 9), (n / 2, SEGMENT)] {
                let got = shelf.read(&sum(whole), offset as u64, length).unwrap().unwrap();
                let want = &whole[offset.min(n)..(offset + length).min(n)];
                assert!(got.as_slice() == want, "{offset} and {length} of {n}");
            }
        }
        assert_eq!(shelf.read(&[1; 32], 0, 9), Ok(None));
        let [file] = &at.files()[..] else { panic!("one file for a copy") };
        let kept = fs::read(file).unwrap();
        assert!(!kept.windows(short.len()).any(|w| w == short), "it is sealed");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            assert_eq!(fs::metadata(file).unwrap().permissions().mode() & 0o777, 0o600);
        }

        // A changed file and a short one are errors, not other bytes.
        let mut changed = kept.clone();
        changed[SEGMENT / 2] ^= 1;
        fs::write(file, &changed).unwrap();
        assert_eq!(shelf.read(&sum(&short), 0, 9), Err(RecordError { code: 0, doing: "open" }));
        File::options().write(true).open(file).unwrap().set_len(9).unwrap();
        assert_eq!(shelf.read(&sum(&short), 0, 9).unwrap_err().doing, "read");
    }

    #[test]
    fn content_goes_with_its_copy_once_nobody_reads_it() {
        let at = Folder::new("tidy");
        let mut shelf = Shelf::new(at.0.clone());
        let now = Instant::now();
        let (id, other) = (Id([1; 16]), Id([2; 16]));
        let first = copy(&shelf, &[b"one", b"two"]);
        assert_eq!(shelf.tidy_at(now, Some((id, &first))), None, "the current copy stays");
        let second = copy(&shelf, &[b"three"]);
        assert_eq!(shelf.tidy_at(now, Some((other, &second))), Some(STAYS));
        // Somebody still takes the first.
        shelf.read(&sum(b"two"), 0, 3).unwrap().unwrap();
        assert!(shelf.tidy_at(now, Some((other, &second))) >= Some(STAYS));
        assert_eq!(at.files().len(), 2);
        let later = Instant::now() + STAYS;
        assert_eq!(shelf.tidy_at(later, Some((other, &second))), None);
        assert_eq!((at.files().len(), shelf.read(&sum(b"one"), 0, 3)), (1, Ok(None)));
        // The second is over, and one who has it reads it to its end.
        assert_eq!(shelf.tidy_at(later, None), Some(STAYS));
        let blob = shelf.whole(&items(&second)).unwrap();
        assert_eq!(shelf.tidy_at(later + STAYS, None), None);
        assert_eq!(blob.read(&sum(b"three"), 0, 9).unwrap().unwrap().as_slice(), b"three");
        drop(blob);
        assert!(at.files().is_empty());
    }

    /// Two who want the same content wait for one transfer; one that does not
    /// end leaves nothing.
    #[test]
    fn the_same_content_comes_once() {
        let at = Folder::new("once");
        let shelf = Shelf::new(at.0.clone());
        let part = |path: &str, of: &[u8]| Part {
            path: path.into(),
            size: of.len() as i64,
            sha256: Some(sum(of).to_vec()),
            ..Part::default()
        };
        let parts = vec![part("a", b"one"), part("empty", b""), part("b", b"two"), part("a again", b"one")];
        let m = Manifest { size: 9, parts };
        let (asked, comes) = channel::<(Vec<Item>, Box<dyn Sink>)>();
        std::thread::scope(|threads| {
            let one = |asked: Sender<_>| {
                let (shelf, m) = (&shelf, &m);
                move || {
                    shelf
                        .fetch(m, 9, |items, sink| {
                            asked.send((items, sink)).unwrap();
                            Ok(())
                        })
                        .unwrap()
                        .unwrap()
                }
            };
            let both = [threads.spawn(one(asked.clone())), threads.spawn(one(asked.clone()))];
            let (items, mut sink) = comes.recv().unwrap();
            assert_eq!(items.iter().map(|i| i.size).collect::<Vec<_>>(), [3, 3], "each once");
            for (n, bytes) in [(0, &b"o"[..]), (0, b"ne"), (1, b"two")] {
                sink.write(n, bytes).unwrap();
            }
            sink.end(Ok(()));
            for b in both.map(|t| t.join().unwrap()) {
                assert_eq!(b.read(&sum(b"two"), 1, 9).unwrap().unwrap().as_slice(), b"wo");
            }
        });
        assert!(comes.try_recv().is_err(), "it was asked for once");

        let other = Manifest { size: 3, parts: vec![part("c", b"new")] };
        let failed = shelf.fetch(&other, 9, |_, mut sink| {
            sink.write(0, b"ne").unwrap();
            sink.end(Err(Error::Away));
            Ok(())
        });
        assert_eq!(failed.err().unwrap().code, "clip/away");
        let closed = shelf.fetch(&other, 9, |_, _| Ok(()));
        assert_eq!(closed.err().unwrap().code, "engine/closed");
        assert_eq!(shelf.fetch(&m, 8, |_, _| Ok(())).err().unwrap().code, "clip/too_large");
        assert_eq!(at.files().len(), 1);
    }
}
