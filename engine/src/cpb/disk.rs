// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The records of a device in a folder of their own (docs/bus.md, "Records
//! on a disk").
//!
//! Each record is a file, sealed under one key of the folder
//! ([`cbb_core::bus::sealed`]); the [`Vault`] keeps that key under a key of
//! the system, where there is one. The index names the records there are: one
//! that is missing stops the start, since the bus would take a device without
//! its boot count for a copy of its key. One program at a time has the
//! folder, for the same reason.
//!
//! A write is done once the file and its place in the index are on the disk.
//! What was cut short before that is not in the index, and the next start
//! removes it.
//!
//! A group that is only begun ([`Disk::create`]) has its key in memory alone,
//! until it stands ([`Disk::stand`]): the next start erases one that does not.

use std::collections::BTreeSet;
use std::fs::{self, File, TryLockError};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use cbb_api::v1 as api;
use cbb_core::bus::memory::Room;
use cbb_core::bus::records::{RecordError, RecordName, Records, Stored};
use cbb_core::bus::sealed::{Closed, StoreKey};
use cbb_core::bytes::b64;
use serde::{Deserialize, Deserializer, Serialize};
use zeroize::Zeroizing;

use super::bus_error;
use crate::error::{self, Details as _};
use crate::whole;

/// The folder, in the folder of the app or the service.
pub const FOLDER: &str = "bus";
/// The key of the folder, as the vault keeps it. It goes first when the group
/// goes, and comes last when a group stands.
const KEY: &str = "key.json";
const INDEX: &str = "index";
const LOCK: &str = "lock";
const RECORD: &str = ".record";
/// The version of [`KeyFile`].
const VERSION: u32 = 1;
const MODE: u32 = 0o600;

/// The key of a folder, wrapped by a vault: how, in a word for the log, and
/// what the vault needs to unwrap it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wrapped {
    /// The system's key it is under: "tpm", "secure-enclave", "key-store".
    pub by: String,
    /// What the vault made.
    #[serde(with = "b64")]
    pub key: Vec<u8>,
}

/// Why a vault does not unwrap a key, with what failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unopened {
    /// The system does not give it back now. It may another time.
    Now(String),
    /// The key of the system that it is under is not on this device.
    Lost(String),
    /// What the vault made was changed.
    Damaged(String),
    /// The person did not confirm it.
    Declined,
}

impl From<String> for Unopened {
    fn from(why: String) -> Unopened {
        Unopened::Now(why)
    }
}

impl From<&str> for Unopened {
    fn from(why: &str) -> Unopened {
        Unopened::Now(why.into())
    }
}

/// Keeps the key of a folder under a key of the system that does not leave
/// the device.
pub trait Vault: Send + Sync {
    /// Wraps `key`; None on a device that has nothing to wrap it with: its key
    /// lies in a file that only the program and the system's administrator
    /// read.
    fn wrap(&self, key: &[u8]) -> Result<Option<Wrapped>, Unopened>;

    /// Unwraps what [`Vault::wrap`] made on this device.
    fn unwrap(&self, wrapped: &Wrapped) -> Result<Zeroizing<Vec<u8>>, Unopened>;
}

/// The vault of an app: the key its system's key store gave it at the start
/// (EngineConfig.folder_key).
pub struct KeyStore {
    key: Option<StoreKey>,
    /// The app keeps its keys in files: its system has no key store for it.
    in_files: bool,
}

/// The word for the key store in [`Wrapped::by`], and the name its wrap is
/// sealed under.
const KEY_STORE: &str = "key-store";

impl KeyStore {
    /// `key` is empty when the key store gave none.
    pub fn new(key: &[u8], in_files: bool) -> Result<KeyStore, api::Error> {
        let read = StoreKey::from_bytes(key);
        if read.is_none() && !key.is_empty() {
            return Err(error::refused("api/args", "The key of the engine's folder is 32 bytes."));
        }
        Ok(KeyStore { key: read, in_files })
    }
}

impl Vault for KeyStore {
    fn wrap(&self, key: &[u8]) -> Result<Option<Wrapped>, Unopened> {
        match &self.key {
            Some(k) => {
                let sealed = k.seal(KEY_STORE, key).map_err(|e| e.details())?;
                Ok(Some(Wrapped { by: KEY_STORE.into(), key: sealed }))
            }
            None if self.in_files => Ok(None),
            // The key of a group never lies open where it should not.
            None => Err("the key store of the system gave no key".into()),
        }
    }

    fn unwrap(&self, wrapped: &Wrapped) -> Result<Zeroizing<Vec<u8>>, Unopened> {
        let k = self.key.as_ref().ok_or("the key store of the system gave no key")?;
        // The app makes a new key only where its key store has none.
        k.open(KEY_STORE, &wrapped.key).map_err(|e| Unopened::Lost(format!("it is under another key: {e:?}")))
    }
}

/// How a folder's key lies in it.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum How {
    /// Wrapped by the vault.
    Wrapped(Wrapped),
    /// As it is.
    Open(#[serde(serialize_with = "b64::serialize", deserialize_with = "unwrapped")] Zeroizing<Vec<u8>>),
    /// The group is being erased, or is: then the folder has this alone, for
    /// as long as the device says why. Or the next one is only begun.
    Erased { over: Option<Over> },
}

/// Why a group is over for a device that did not leave it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Over {
    /// The group owner removed the device.
    Removed,
    /// The group owner closed the group.
    Closed,
}

impl How {
    /// `key` as `vault` keeps it.
    pub(super) fn of(key: &StoreKey, vault: &dyn Vault) -> Result<How, api::Error> {
        let wrapped = vault.wrap(key.as_bytes()).map_err(|e| unopened("", e))?;
        Ok(wrapped.map_or_else(|| How::Open(Zeroizing::new(key.as_bytes().to_vec())), How::Wrapped))
    }

    /// The key back from `vault`, and what it was under; None when it is
    /// erased.
    pub(super) fn key(&self, vault: &dyn Vault) -> Result<Option<(StoreKey, Option<String>)>, api::Error> {
        let (key, by) = match self {
            How::Open(key) => (key.clone(), None),
            How::Wrapped(w) => {
                let key = vault.unwrap(w).map_err(|e| unopened(&w.by, e))?;
                (key, Some(w.by.clone()))
            }
            How::Erased { .. } => return Ok(None),
        };
        let read = StoreKey::from_bytes(&key);
        let read = read.ok_or_else(|| vault_error(format!("the key is {} bytes long", key.len())))?;
        Ok(Some((read, by)))
    }
}

fn unwrapped<'de, D: Deserializer<'de>>(d: D) -> Result<Zeroizing<Vec<u8>>, D::Error> {
    b64::deserialize(d).map(Zeroizing::new)
}

#[derive(Deserialize)]
struct KeyFile {
    version: u32,
    key: How,
}

/// A group that is only begun.
struct Begun {
    /// Its key, as the vault keeps it.
    how: How,
    /// Why the one before is over.
    over: Option<Over>,
}

/// The records of a device in a folder.
pub struct Disk {
    folder: PathBuf,
    key: StoreKey,
    names: BTreeSet<String>,
    /// What the vault has the key under.
    by: Option<String>,
    /// What the start read, until the bus takes it.
    loaded: Option<Vec<Stored>>,
    /// There while the group is only begun.
    begun: Arc<Mutex<Option<Begun>>>,
    /// Held as long as the records are.
    _lock: Option<Held>,
}

fn file_name(name: RecordName) -> String {
    match name {
        RecordName::Bus { kind, index } => format!("{kind}-{index}"),
        RecordName::Copies => "copies".into(),
        RecordName::Switch => "switch".into(),
        RecordName::Settings => "settings".into(),
        RecordName::Local => "local".into(),
        RecordName::Away => "away".into(),
        RecordName::Devices => "devices".into(),
        RecordName::GroupCopy => "group-copy".into(),
        RecordName::Owner => "owner".into(),
    }
}

/// The record `name` of the index is; None for one a later CBB keeps.
fn record_name(name: &str) -> Option<RecordName> {
    match name {
        "copies" => return Some(RecordName::Copies),
        "switch" => return Some(RecordName::Switch),
        "settings" => return Some(RecordName::Settings),
        "local" => return Some(RecordName::Local),
        "away" => return Some(RecordName::Away),
        "devices" => return Some(RecordName::Devices),
        "group-copy" => return Some(RecordName::GroupCopy),
        "owner" => return Some(RecordName::Owner),
        _ => {}
    }
    let (kind, index) = name.split_once('-')?;
    let read = RecordName::Bus { kind: kind.parse().ok()?, index: index.parse().ok()? };
    (file_name(read) == name).then_some(read)
}

fn files_error(doing: &str, path: &Path, e: &std::io::Error) -> api::Error {
    error::failed("records/files", "This device cannot read its saved group.").details(format!(
        "{doing} {}: {e} ({:?})",
        path.display(),
        e.kind()
    ))
}

pub(super) fn unsaved(what: impl Into<String>) -> api::Error {
    error::failed("records/files", "This device cannot save its group.").details(what)
}

pub(super) fn damaged(what: impl Into<String>) -> api::Error {
    error::failed("records/damaged", "The saved group of this device is damaged.").details(what)
}

pub(super) fn newer(what: impl Into<String>) -> api::Error {
    error::refused("records/newer", "A newer CBB saved the group of this device. Update CBB.").details(what)
}

fn vault_error(what: impl Into<String>) -> api::Error {
    error::failed("records/key", "This device cannot open its saved group.").details(what)
}

/// The code of a key that the system lost for good ([`Unopened::Lost`]).
pub const KEY_LOST: &str = "records/key_lost";

/// The error of a vault that does not take a key, or that has it `by`
/// something and does not give it back.
fn unopened(by: &str, why: Unopened) -> api::Error {
    let (e, why) = match why {
        Unopened::Now(why) => (vault_error(""), why),
        Unopened::Lost(why) => {
            let m = "This device's security chip does not have the key to its saved group.";
            (error::refused(KEY_LOST, m), why)
        }
        Unopened::Damaged(why) => (damaged(""), why),
        Unopened::Declined => return error::refused("owner/declined", "You did not confirm it, so nothing changed."),
    };
    e.details(if by.is_empty() { why } else { format!("the key is under {by}: {why}") })
}

fn read(path: &Path) -> Result<Option<Zeroizing<Vec<u8>>>, api::Error> {
    match fs::read(path) {
        Ok(b) => Ok(Some(Zeroizing::new(b))),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(files_error("read", path, &e)),
    }
}

/// The folder is this program's as long as this value lives.
struct Held(File);

impl Drop for Held {
    fn drop(&mut self) {
        // Closing the file is not enough: a program that this one is starting
        // just now has it open too, until its own code runs.
        let _ = self.0.unlock();
    }
}

/// Takes the folder for this program.
fn lock(folder: &Path) -> Result<Option<Held>, api::Error> {
    // The system runs an app of a phone of Apple's once, and ends one that
    // goes to the background with a lock on a file its extensions share.
    if cfg!(any(target_os = "ios", target_os = "watchos")) {
        return Ok(None);
    }
    let path = folder.join(LOCK);
    let f = File::options().create(true).truncate(false).write(true).open(&path);
    let f = f.map_err(|e| files_error("open", &path, &e))?;
    match f.try_lock() {
        Ok(()) => Ok(Some(Held(f))),
        Err(TryLockError::WouldBlock) => Err(error::refused("records/in_use", "CBB runs on this device already.")
            .details(format!(
                "another program holds {}: two with one device key would look like a copied key",
                path.display()
            ))),
        Err(TryLockError::Error(e)) => Err(files_error("lock", &path, &e)),
    }
}

/// Removes every file of the folder but the lock, the key and those to keep.
fn sweep(folder: &Path, keep: impl Fn(&str) -> bool) -> Result<(), api::Error> {
    for entry in fs::read_dir(folder).map_err(|e| files_error("list", folder, &e))? {
        let entry = entry.map_err(|e| files_error("list", folder, &e))?;
        let name = entry.file_name();
        if name.to_str().is_none_or(|n| n != LOCK && n != KEY && !keep(n)) {
            whole::remove(&entry.path()).map_err(|e| files_error("remove", &entry.path(), &e))?;
        }
    }
    Ok(())
}

impl Disk {
    /// The records in `dir`; None when the device is in no group. A damaged
    /// folder is an error, and stays as it is.
    pub fn open(dir: &Path, vault: &dyn Vault) -> Result<Option<Disk>, api::Error> {
        let folder = dir.join(FOLDER);
        if fs::symlink_metadata(&folder).is_err_and(|e| e.kind() == ErrorKind::NotFound) {
            return Ok(None);
        }
        let held = lock(&folder)?;
        let path = folder.join(KEY);
        let Some(kept) = read(&path)? else {
            let mut files = fs::read_dir(&folder).map_err(|e| files_error("list", &folder, &e))?;
            if files.any(|f| is_record(&f)) {
                return Err(damaged(format!("{} is missing", path.display())));
            }
            // The coming of a group was cut short, or the end of one's erasing.
            return sweep(&folder, |_| false).map(|()| None);
        };
        let file: KeyFile = serde_json::from_slice(&kept).map_err(|e| {
            #[derive(Deserialize)]
            struct Version {
                version: u32,
            }
            match serde_json::from_slice::<Version>(&kept) {
                Ok(v) if v.version > VERSION => newer(format!("{} is of version {}", path.display(), v.version)),
                _ => damaged(format!("{}: {e}", path.display())),
            }
        })?;
        if file.version > VERSION {
            return Err(newer(format!("{} is of version {}", path.display(), file.version)));
        }
        if let How::Erased { over } = file.key {
            finish(&folder, over)?;
            return Ok(None);
        }
        let Some((key, by)) = file.key.key(vault)? else { return Ok(None) };
        let mut disk =
            Disk { folder, key, names: BTreeSet::new(), by, loaded: None, begun: Arc::default(), _lock: held };
        let index = disk.sealed(INDEX, &disk.folder.join(INDEX))?;
        let index = std::str::from_utf8(&index).map_err(|e| damaged(format!("the index: {e}")))?;
        disk.names = index.lines().map(str::to_owned).collect();
        if disk.names.is_empty() {
            // A group that was never there: its first record was cut short.
            erase(&disk.folder, None)?;
            return Ok(None);
        }
        disk.loaded = Some(disk.read_all()?);
        sweep(&disk.folder, |n| n == INDEX || n.strip_suffix(RECORD).is_some_and(|n| disk.names.contains(n)))?;
        Ok(Some(disk))
    }

    /// An empty folder in `dir` for the records of a device that comes into a
    /// group. One that is in a group already is refused. The group is begun
    /// and has to [stand](Disk::stand): else it goes with this value, or with
    /// the next start.
    pub fn create(dir: &Path, vault: &dyn Vault) -> Result<Disk, api::Error> {
        if Disk::open(dir, vault)?.is_some() {
            return Err(error::refused("group/already", "This device is already in a group.")
                .details(format!("{} has its records", dir.join(FOLDER).display())));
        }
        let folder = dir.join(FOLDER);
        fs::create_dir_all(&folder).map_err(|e| files_error("make", &folder, &e))?;
        #[cfg(unix)]
        {
            let mode = std::os::unix::fs::PermissionsExt::from_mode(0o700);
            fs::set_permissions(&folder, mode).map_err(|e| files_error("close", &folder, &e))?;
        }
        let held = lock(&folder)?;
        let key = StoreKey::random().map_err(|e| bus_error(&e))?;
        let how = How::of(&key, vault)?;
        let by = if let How::Wrapped(w) = &how { Some(w.by.clone()) } else { None };
        // Why the last group is over is said until this one stands.
        let over = Disk::over(dir);
        write_key(&folder, &How::Erased { over })?;
        let begun = Arc::new(Mutex::new(Some(Begun { how, over })));
        let disk = Disk { folder, key, names: BTreeSet::new(), by, loaded: None, begun, _lock: held };
        disk.write_index(&disk.names).map_err(|e| unsaved(e.to_string()))?;
        Ok(disk)
    }

    /// The group that was begun here stays from now on. After an error it is
    /// begun still.
    pub fn stand(&mut self) -> Result<(), api::Error> {
        let mut begun = super::lock(&self.begun);
        if let Some(b) = &*begun {
            self.loaded = Some(self.read_all()?);
            write_key(&self.folder, &b.how)?;
            *begun = None;
        }
        Ok(())
    }

    /// Has the group that is begun here stay while a device runs from it.
    pub(super) fn begins(&self) -> Begins {
        Begins { folder: self.folder.clone(), begun: self.begun.clone() }
    }

    /// What the system keeps the key of the records under, in a word; None for
    /// a file.
    pub fn kept_by(&self) -> Option<&str> {
        self.by.as_deref()
    }

    /// What the start read as the record `name`, until the bus takes it.
    pub(super) fn read(&self, name: RecordName) -> Option<&[u8]> {
        self.loaded.iter().flatten().find(|(n, _)| *n == name).map(|(_, bytes)| bytes.as_slice())
    }

    /// The folder. A file in it that is no record goes at the next start.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Room for the group the folder keeps.
    pub fn room(&self) -> Room {
        Room::of(self.loaded.as_deref().unwrap_or_default())
    }

    /// Erases the group in `dir`, also one that does not open. Nobody may
    /// have it open: that is `records/in_use`. One cut short goes on at the
    /// next start. `over` stays there for [`Disk::over`] until the device
    /// comes into another group; None: the device left by itself.
    pub fn erase(dir: &Path, over: Option<Over>) -> Result<(), api::Error> {
        let folder = dir.join(FOLDER);
        if fs::symlink_metadata(&folder).is_err_and(|e| e.kind() == ErrorKind::NotFound) {
            return Ok(());
        }
        let _held = lock(&folder)?;
        erase(&folder, over)
    }

    /// Why the last group in `dir` was over for this device; None when it left
    /// by itself, was in none, or is in one.
    pub fn over(dir: &Path) -> Option<Over> {
        let kept = read(&dir.join(FOLDER).join(KEY)).ok()??;
        match serde_json::from_slice::<KeyFile>(&kept).ok()?.key {
            How::Erased { over } => over,
            _ => None,
        }
    }

    fn sealed(&self, name: &str, path: &Path) -> Result<Zeroizing<Vec<u8>>, api::Error> {
        let Some(bytes) = read(path)? else {
            return Err(damaged(format!("{} is missing", path.display())));
        };
        self.key.open(name, &bytes).map_err(|e| match e {
            Closed::Newer(v) => newer(format!("{} is of version {v}", path.display())),
            Closed::Damaged => damaged(format!("{} does not open, {} bytes", path.display(), bytes.len())),
        })
    }

    fn write_sealed(&self, name: &str, file: &str, bytes: &[u8]) -> Result<(), RecordError> {
        let sealed = self.key.seal(name, bytes).map_err(|_| RecordError { code: 0, doing: "seal" })?;
        whole::write(&self.folder.join(file), &sealed, MODE).map_err(|e| failed("write", &e))
    }

    fn write_index(&self, names: &BTreeSet<String>) -> Result<(), RecordError> {
        let lines: String = names.iter().flat_map(|n| [n, "\n"]).collect();
        self.write_sealed(INDEX, INDEX, lines.as_bytes())
    }

    fn read_all(&self) -> Result<Vec<Stored>, api::Error> {
        let one = |n: &String| {
            let bytes = self.sealed(n, &self.folder.join(format!("{n}{RECORD}")))?;
            let name = record_name(n).ok_or_else(|| newer(format!("the index names the record {n}")))?;
            Ok((name, bytes))
        };
        self.names.iter().map(one).collect()
    }
}

fn is_record(entry: &std::io::Result<fs::DirEntry>) -> bool {
    entry.as_ref().is_ok_and(|e| e.file_name().to_str().is_some_and(|n| n.ends_with(RECORD) && !n.starts_with('.')))
}

fn write_key(folder: &Path, how: &How) -> Result<(), api::Error> {
    #[derive(Serialize)]
    struct Written<'a> {
        version: u32,
        key: &'a How,
    }
    let path = folder.join(KEY);
    let file = serde_json::to_vec(&Written { version: VERSION, key: how });
    let file = Zeroizing::new(file.map_err(|e| error::bug("records/key", e.to_string()))?);
    whole::write(&path, &file, MODE).map_err(|e| unsaved(format!("write {}: {e} ({:?})", path.display(), e.kind())))
}

/// Erases the group of `folder`: first the key, without which nothing here
/// opens.
fn erase(folder: &Path, over: Option<Over>) -> Result<(), api::Error> {
    if write_key(folder, &How::Erased { over }).is_err() {
        // A full disk takes no mark, and lets the key go.
        let key = folder.join(KEY);
        whole::remove(&key).map_err(|e| files_error("remove", &key, &e))?;
        if over.is_some() {
            // Now it has room. The group is gone also when only the word
            // why cannot be kept.
            sweep(folder, |_| false)?;
            let _ = write_key(folder, &How::Erased { over });
        }
    }
    finish(folder, over)
}

/// Removes what an erased group left; its mark goes last, and stays when it
/// has something to say.
fn finish(folder: &Path, over: Option<Over>) -> Result<(), api::Error> {
    sweep(folder, |_| false)?;
    if over.is_some() {
        return Ok(());
    }
    let mark = folder.join(KEY);
    whole::remove(&mark).map_err(|e| files_error("remove", &mark, &e))
}

fn failed(doing: &'static str, e: &std::io::Error) -> RecordError {
    RecordError { code: e.raw_os_error().unwrap_or(0), doing }
}

/// The group that a running device begins in a [`Disk`], for the engine to
/// have it stay.
pub(super) struct Begins {
    folder: PathBuf,
    begun: Arc<Mutex<Option<Begun>>>,
}

impl Begins {
    /// As [`Disk::stand`]. An error when the disk is gone already, and the group
    /// with it.
    pub(super) fn stand(&self) -> Result<(), api::Error> {
        let mut begun = super::lock(&self.begun);
        let b = begun.as_ref().ok_or_else(|| unsaved("the group that was begun is gone"))?;
        write_key(&self.folder, &b.how)?;
        *begun = None;
        Ok(())
    }
}

/// Records that two have: the core that makes a group, and the engine that
/// then has it stand.
#[derive(Clone)]
pub(super) struct Shared(Arc<Mutex<Disk>>);

impl Shared {
    pub(super) fn new(disk: Disk) -> Shared {
        Shared(Arc::new(Mutex::new(disk)))
    }

    /// The records, once nobody else has them.
    pub(super) fn alone(self) -> Option<Disk> {
        Arc::try_unwrap(self.0).ok().map(|m| m.into_inner().unwrap_or_else(PoisonError::into_inner))
    }
}

impl Records for Shared {
    fn load(&mut self) -> Result<Vec<Stored>, RecordError> {
        super::lock(&self.0).load()
    }

    fn write(&mut self, name: RecordName, secret: bool, bytes: &[u8]) -> Result<(), RecordError> {
        super::lock(&self.0).write(name, secret, bytes)
    }

    fn delete(&mut self, name: RecordName) -> Result<(), RecordError> {
        super::lock(&self.0).delete(name)
    }
}

impl Drop for Disk {
    fn drop(&mut self) {
        if let Some(b) = super::lock(&self.begun).take() {
            // The key may be there already: `stand` can fail after it wrote it.
            // What stays has none, and the next start removes it.
            let _ = erase(&self.folder, b.over);
        }
    }
}

impl Records for Disk {
    fn load(&mut self) -> Result<Vec<Stored>, RecordError> {
        match self.loaded.take() {
            Some(read) => Ok(read),
            None => self.read_all().map_err(|_| RecordError { code: 0, doing: "read" }),
        }
    }

    fn write(&mut self, name: RecordName, _secret: bool, bytes: &[u8]) -> Result<(), RecordError> {
        let name = file_name(name);
        self.write_sealed(&name, &format!("{name}{RECORD}"), bytes)?;
        if self.names.contains(&name) {
            return Ok(());
        }
        let mut names = self.names.clone();
        names.insert(name);
        self.write_index(&names)?;
        self.names = names;
        Ok(())
    }

    fn delete(&mut self, name: RecordName) -> Result<(), RecordError> {
        let name = file_name(name);
        if !self.names.contains(&name) {
            return Ok(());
        }
        let mut names = self.names.clone();
        names.remove(&name);
        self.write_index(&names)?;
        self.names = names;
        whole::remove(&self.folder.join(format!("{name}{RECORD}"))).map_err(|e| failed("delete", &e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// A key store of a system: it opens what it wrapped, until it is gone.
    #[derive(Default)]
    struct Store(Mutex<Option<Unopened>>);

    impl Vault for Store {
        fn wrap(&self, key: &[u8]) -> Result<Option<Wrapped>, Unopened> {
            Ok(Some(Wrapped { by: "tpm".into(), key: key.iter().map(|b| b ^ 0x55).collect() }))
        }

        fn unwrap(&self, wrapped: &Wrapped) -> Result<Zeroizing<Vec<u8>>, Unopened> {
            if let Some(why) = self.0.lock().unwrap().clone() {
                return Err(why);
            }
            Ok(Zeroizing::new(wrapped.key.iter().map(|b| b ^ 0x55).collect()))
        }
    }

    /// A device without one.
    struct Nothing;

    impl Vault for Nothing {
        fn wrap(&self, _: &[u8]) -> Result<Option<Wrapped>, Unopened> {
            Ok(None)
        }

        fn unwrap(&self, _: &Wrapped) -> Result<Zeroizing<Vec<u8>>, Unopened> {
            Err("there is no key store".into())
        }
    }

    #[test]
    fn the_key_of_an_app_opens_only_with_its_key_store() {
        let vault = |key: &[u8], in_files| KeyStore::new(key, in_files).unwrap();
        let wrapped = vault(&[7; 32], false).wrap(b"a key").unwrap().unwrap();
        assert_eq!(wrapped.by, "key-store");
        assert_eq!(vault(&[7; 32], false).unwrap(&wrapped).unwrap().as_slice(), b"a key");
        let other = vault(&[8; 32], false).unwrap(&wrapped).unwrap_err();
        assert!(matches!(&other, Unopened::Lost(why) if why.contains("another key")), "{other:?}");
        // A key store that is locked now, and a system without one.
        for none in [vault(&[], false).wrap(b"a key").unwrap_err(), vault(&[], false).unwrap(&wrapped).unwrap_err()] {
            assert!(matches!(&none, Unopened::Now(why) if why.contains("gave no key")), "{none:?}");
        }
        assert_eq!(vault(&[], true).wrap(b"a key").unwrap(), None);
        assert_eq!(KeyStore::new(&[1; 5], false).err().unwrap().code, "api/args");
    }

    const BOOTS: RecordName = RecordName::Bus { kind: 2, index: 0 };
    const STATE: RecordName = RecordName::Bus { kind: 4, index: 7 };

    struct Dir(PathBuf);

    impl Dir {
        fn new(tag: &str) -> Dir {
            let d = std::env::temp_dir().join(format!("cbb-engine-disk-{tag}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            fs::create_dir_all(&d).unwrap();
            Dir(d)
        }

        fn at(&self, name: &str) -> PathBuf {
            self.0.join(FOLDER).join(name)
        }

        fn files(&self) -> Vec<String> {
            let d = fs::read_dir(self.0.join(FOLDER)).unwrap();
            let mut names: Vec<String> = d.map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
            names.sort();
            names
        }

        /// A folder with three records.
        fn group(&self) {
            let mut d = Disk::create(&self.0, &Nothing).unwrap();
            d.write(BOOTS, true, b"boots 1").unwrap();
            d.write(STATE, false, b"the state").unwrap();
            d.write(RecordName::Copies, false, b"copies").unwrap();
            d.stand().unwrap();
        }

        fn open(&self) -> Result<Option<Disk>, api::Error> {
            Disk::open(&self.0, &Nothing)
        }

        fn code(&self) -> String {
            self.open().err().expect("the folder does not open").code
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn kept(d: &mut Disk) -> Vec<(RecordName, Vec<u8>)> {
        let mut all: Vec<_> = d.load().unwrap().into_iter().map(|(n, b)| (n, b.to_vec())).collect();
        all.sort();
        all
    }

    #[test]
    fn records_come_back_after_a_start() {
        let dir = Dir::new("back");
        assert!(dir.open().unwrap().is_none(), "no folder, no group");
        let store = Store::default();
        let mut d = Disk::create(&dir.0, &store).unwrap();
        assert_eq!(d.kept_by(), Some("tpm"));
        d.write(BOOTS, true, b"boots 1").unwrap();
        d.write(STATE, false, b"the state").unwrap();
        d.write(RecordName::Copies, false, b"copies").unwrap();
        d.write(BOOTS, true, b"boots 2").unwrap();
        d.delete(STATE).unwrap();
        d.delete(STATE).unwrap();
        d.stand().unwrap();
        let want = vec![(BOOTS, b"boots 2".to_vec()), (RecordName::Copies, b"copies".to_vec())];
        assert_eq!(kept(&mut d), want);
        drop(d);
        let mut d = Disk::open(&dir.0, &store).unwrap().unwrap();
        assert_eq!(kept(&mut d), want);
        assert_eq!(kept(&mut d), want, "a second look reads them again");
        assert_eq!(d.kept_by(), Some("tpm"));
        assert_eq!(dir.files(), ["2-0.record", "copies.record", "index", "key.json", "lock"]);
        for f in dir.files() {
            let bytes = fs::read(dir.at(&f)).unwrap();
            assert!(!bytes.windows(5).any(|w| w == b"boots"), "{f} is sealed");
        }
    }

    #[test]
    fn one_program_has_the_folder() {
        let dir = Dir::new("lock");
        dir.group();
        let first = dir.open().unwrap();
        assert_eq!(dir.code(), "records/in_use");
        assert_eq!(Disk::create(&dir.0, &Nothing).err().unwrap().code, "records/in_use");
        drop(first);
        assert!(dir.open().unwrap().is_some());
        assert_eq!(Disk::create(&dir.0, &Nothing).err().unwrap().code, "group/already");
    }

    #[test]
    fn a_program_that_is_just_starting_does_not_keep_the_folder() {
        let dir = Dir::new("starting");
        dir.group();
        let first = dir.open().unwrap().unwrap();
        // What a new process has of this one before its own code runs.
        let started = first._lock.as_ref().unwrap().0.try_clone().unwrap();
        drop(first);
        assert!(dir.open().unwrap().is_some());
        drop(started);
    }

    #[test]
    fn a_key_the_system_does_not_give_back_opens_nothing() {
        let dir = Dir::new("vault");
        let store = Store::default();
        let mut d = Disk::create(&dir.0, &store).unwrap();
        d.write(BOOTS, true, b"boots").unwrap();
        d.stand().unwrap();
        drop(d);
        let cases = [
            (Unopened::Now as fn(String) -> Unopened, "records/key"),
            (Unopened::Lost, "records/key_lost"),
            (Unopened::Damaged, "records/damaged"),
        ];
        for (why, code) in cases {
            *store.0.lock().unwrap() = Some(why("TPM_RC_HANDLE".into()));
            let e = Disk::open(&dir.0, &store).err().unwrap();
            assert_eq!(e.code, code);
            assert!(e.details.contains("tpm") && e.details.contains("TPM_RC_HANDLE"), "{}", e.details);
        }
        // On another device, as a copy of the folder would be.
        assert_eq!(dir.code(), "records/key");
        *store.0.lock().unwrap() = None;
        assert!(Disk::open(&dir.0, &store).unwrap().is_some(), "the folder stayed as it was");
    }

    #[test]
    fn a_damaged_folder_says_so_and_stays() {
        type Damage = fn(&Dir);
        let cases: [(&str, Damage, &str); 9] = [
            ("a record is gone", |d| fs::remove_file(d.at("2-0.record")).unwrap(), "records/damaged"),
            ("a record is cut", |d| fs::write(d.at("copies.record"), [1, 2, 3]).unwrap(), "records/damaged"),
            (
                "a record is another",
                |d| assert!(fs::copy(d.at("4-7.record"), d.at("2-0.record")).is_ok()),
                "records/damaged",
            ),
            ("the index is gone", |d| fs::remove_file(d.at("index")).unwrap(), "records/damaged"),
            ("the key is gone", |d| fs::remove_file(d.at("key.json")).unwrap(), "records/damaged"),
            ("the key is no key", |d| fs::write(d.at("key.json"), b"{").unwrap(), "records/damaged"),
            (
                "a short key",
                |d| fs::write(d.at("key.json"), br#"{"version":1,"key":{"open":"AAAA"}}"#).unwrap(),
                "records/key",
            ),
            (
                "a key of a later CBB",
                |d| fs::write(d.at("key.json"), br#"{"version":2,"other":1}"#).unwrap(),
                "records/newer",
            ),
            (
                "a record of a later CBB",
                |d| fs::write(d.at("copies.record"), [&b"cbb\x09"[..], &[0; 40]].concat()).unwrap(),
                "records/newer",
            ),
        ];
        for (n, (what, damage, code)) in cases.into_iter().enumerate() {
            let dir = Dir::new(&format!("damage-{n}"));
            dir.group();
            damage(&dir);
            let before = dir.files();
            for _ in 0..2 {
                let e = dir.open().err().unwrap_or_else(|| panic!("{what}: it opens"));
                assert_eq!(e.code, code, "{what}: {}", e.details);
                assert!(!e.details.is_empty(), "{what}");
            }
            assert_eq!(dir.files(), before, "{what}: nothing is touched");
        }
    }

    #[test]
    fn an_index_of_a_later_cbb_is_not_read_as_damaged() {
        let dir = Dir::new("later");
        dir.group();
        let d = dir.open().unwrap().unwrap();
        d.write_sealed("pairs", "pairs.record", b"x").unwrap();
        d.write_index(&d.names.iter().cloned().chain(["pairs".into()]).collect()).unwrap();
        drop(d);
        assert_eq!(dir.code(), "records/newer");
    }

    #[test]
    fn what_a_write_cut_short_left_goes() {
        let dir = Dir::new("cut");
        dir.group();
        // The file was there, its place in the index not yet.
        let d = dir.open().unwrap().unwrap();
        d.write_sealed("9-9", "9-9.record", b"x").unwrap();
        drop(d);
        fs::write(dir.at(".2-0.record.0123456789abcdef.tmp"), b"half").unwrap();
        let mut d = dir.open().unwrap().unwrap();
        assert_eq!(kept(&mut d).len(), 3);
        assert_eq!(dir.files(), ["2-0.record", "4-7.record", "copies.record", "index", "key.json", "lock"]);
    }

    #[test]
    fn a_group_that_came_or_went_halfway_is_none() {
        // The key came, no record did.
        let dir = Dir::new("half");
        Disk::create(&dir.0, &Nothing).unwrap().stand().unwrap();
        assert!(dir.open().unwrap().is_none());
        assert_eq!(dir.files(), ["lock"]);
        // The index came, no key did.
        Disk::create(&dir.0, &Nothing).unwrap().stand().unwrap();
        fs::remove_file(dir.at("key.json")).unwrap();
        assert!(dir.open().unwrap().is_none());
        // The mark of the erasing came, the rest did not.
        dir.group();
        write_key(&dir.0.join(FOLDER), &How::Erased { over: None }).unwrap();
        assert!(dir.open().unwrap().is_none());
        assert_eq!(dir.files(), ["lock"]);
        dir.group();
        Disk::erase(&dir.0, None).unwrap();
        assert_eq!(dir.files(), ["lock"]);
        assert!(dir.open().unwrap().is_none());
    }

    /// The disk refuses at any step, the last one after the key is there: the
    /// group goes with its owner, and why the one before ended stays.
    #[test]
    fn a_group_that_did_not_come_to_stand_goes() {
        let dir = Dir::new("unstood");
        for over in [None, Some(Over::Removed)] {
            for step in 0.. {
                dir.group();
                Disk::erase(&dir.0, over).unwrap();
                let mut d = Disk::create(&dir.0, &Nothing).unwrap();
                d.write(BOOTS, true, b"boots 1").unwrap();
                whole::faults::at(step, whole::faults::How::Fails);
                let stood = d.stand();
                let never = whole::faults::off();
                assert_eq!(stood.is_ok(), never, "step {step}");
                drop(d);
                if never {
                    assert!(dir.open().unwrap().is_some());
                    break;
                }
                assert!(dir.open().unwrap_or_else(|e| panic!("step {step}: {e:?}")).is_none());
                assert_eq!(Disk::over(&dir.0), over, "step {step}");
            }
            Disk::erase(&dir.0, None).unwrap();
        }
    }

    #[test]
    fn a_group_that_is_only_begun_goes() {
        let dir = Dir::new("begun");
        let mut d = Disk::create(&dir.0, &Nothing).unwrap();
        d.write(BOOTS, true, b"boots 1").unwrap();
        let mark = fs::read_to_string(dir.at("key.json")).unwrap();
        assert_eq!(mark, r#"{"version":1,"key":{"erased":{"over":null}}}"#, "no key is on the disk");
        drop(d);
        assert_eq!(dir.files(), ["lock"], "it goes with its owner");

        // The power went: nobody tidied up.
        let mut d = Disk::create(&dir.0, &Nothing).unwrap();
        d.write(BOOTS, true, b"boots 1").unwrap();
        *d.begun.lock().unwrap() = None;
        drop(d);
        assert_eq!(dir.files(), ["2-0.record", "index", "key.json", "lock"]);
        assert!(dir.open().unwrap().is_none());
        assert_eq!(dir.files(), ["lock"], "the next start erases it");

        // It stands, or stays begun when the key does not go to the disk.
        let mut d = Disk::create(&dir.0, &Nothing).unwrap();
        d.write(BOOTS, true, b"boots 1").unwrap();
        fs::remove_file(dir.at("key.json")).unwrap();
        fs::create_dir_all(dir.at("key.json/x")).unwrap();
        assert_eq!(d.stand().unwrap_err().code, "records/files");
        fs::remove_dir_all(dir.at("key.json")).unwrap();
        d.stand().unwrap();
        assert_eq!(d.room(), Room::of(&[]));
        drop(d);
        assert_eq!(kept(&mut dir.open().unwrap().unwrap()), [(BOOTS, b"boots 1".to_vec())]);
    }

    #[test]
    fn a_disk_that_does_not_write_keeps_the_old_record() {
        let dir = Dir::new("fails");
        dir.group();
        let mut d = dir.open().unwrap().unwrap();
        // A folder in the place of a file fails on every system, for root too.
        fs::remove_file(dir.at("copies.record")).unwrap();
        fs::create_dir_all(dir.at("copies.record/x")).unwrap();
        let e = d.write(RecordName::Copies, false, b"new").unwrap_err();
        assert_eq!(e.doing, "write");
        assert_ne!(e.code, 0, "the code of the system");
        // The index does not take a new name: the record is not there.
        fs::remove_file(dir.at("index")).unwrap();
        fs::create_dir_all(dir.at("index/x")).unwrap();
        assert!(d.write(RecordName::Bus { kind: 9, index: 0 }, false, b"x").is_err());
        assert!(d.delete(STATE).is_err());
        assert!(!d.names.contains("9-0") && d.names.contains("4-7"));
    }
}
