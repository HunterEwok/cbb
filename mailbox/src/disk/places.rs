// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The files of the places for groups: a folder for each, with the copy and
//! a file `state` that has everything else and names the copy. A change is
//! the renaming of `state`, so it is there whole or not at all; a file that
//! no `state` names goes at the next start.

use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;

use cbb_core::bytes::{hex, sha256};
use cbb_core::cbor::{Encoder, Value, decode};
use cbb_core::error::{Error, Result};
use cbb_core::mailbox::names::{Id, Name, Place, unhex};

use super::{Disk, HEAD, Item, Upload, entries, first_bytes, missing_ok, private_dir, private_file, sync_dir};
use crate::limits::Slot;

const MAGIC: &[u8; 8] = b"cbbplac1";

/// A note and its ID.
pub type Noted = (Id, Vec<u8>);

/// What the disk says about a place.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct State {
    /// The SHA-256 of the put token and of the move token.
    pub put: [u8; 32],
    pub mover: [u8; 32],
    /// The end of its life by the server's clock, in milliseconds.
    pub until: u64,
    /// The copy, whose file has the rest.
    pub copy: Option<Id>,
    pub began: Option<Noted>,
    pub used: Option<Noted>,
    /// It made the next place.
    pub closed: bool,
    /// The mailbox that it opened.
    pub opened: Option<Name>,
    /// The place that it follows, which it closed.
    pub from: Option<Place>,
}

impl State {
    fn encode(&self) -> Vec<u8> {
        fn note(n: &Option<Noted>) -> Option<Value<'_>> {
            n.as_ref().map(|(id, b)| Value::Array(vec![Value::Bytes(&id.0), Value::Bytes(b)]))
        }
        let all = [
            Some(Value::Bytes(&self.put)),
            Some(Value::Bytes(&self.mover)),
            Some(Value::Uint(self.until)),
            self.copy.as_ref().map(|i| Value::Bytes(&i.0)),
            note(&self.began),
            note(&self.used),
            self.closed.then_some(Value::Uint(1)),
            self.opened.as_ref().map(|n| Value::Bytes(&n.0)),
            self.from.as_ref().map(|p| Value::Bytes(&p.0)),
        ];
        let map = all.into_iter().zip(0u16..).filter_map(|(v, k)| Some((k, v?))).collect();
        let mut e = Encoder::new();
        e.value(&Value::Map(map));
        let body = e.finish();
        [&MAGIC[..], &body, &sha256(&body)[..8]].concat()
    }

    fn decode(b: &[u8]) -> Option<State> {
        let (body, check) = b.strip_prefix(MAGIC)?.split_last_chunk::<8>()?;
        if sha256(body)[..8] != check[..] {
            return None;
        }
        let v = decode(body).ok()?;
        fn bytes<const N: usize>(v: &Value<'_>) -> Option<[u8; N]> {
            v.as_bytes()?.try_into().ok()
        }
        let note = |k| {
            let [id, b] = v.get(k)?.as_array()? else { return None };
            Some((Id(bytes(id)?), b.as_bytes()?.to_vec()))
        };
        Some(State {
            put: bytes(v.get(0)?)?,
            mover: bytes(v.get(1)?)?,
            until: v.get(2)?.as_uint()?,
            copy: v.get(3).and_then(bytes).map(Id),
            began: note(4),
            used: note(5),
            closed: v.get(6).is_some(),
            opened: v.get(7).and_then(bytes).map(Name),
            from: v.get(8).and_then(bytes).map(Place),
        })
    }
}

/// What goes again if a change does not come into place. What stays all the
/// same goes at the next start.
struct Left(Vec<PathBuf>);

impl Drop for Left {
    fn drop(&mut self) {
        for f in &self.0 {
            let _ = if f.is_dir() { fs::remove_dir_all(f) } else { fs::remove_file(f) };
        }
    }
}

/// What a start found of one place.
pub struct Found {
    pub place: Place,
    pub state: State,
    pub copy: Option<Item>,
}

impl Disk {
    fn place_dir(&self, p: &Place) -> PathBuf {
        let h = hex(&p.0);
        self.dir.join("groups").join(&h[..2]).join(h)
    }

    fn copy_path(&self, p: &Place, id: &Id) -> PathBuf {
        self.place_dir(p).join(format!("copy-{}", hex(&id.0)))
    }

    /// Begins the file of a copy.
    pub fn begin_copy(&self, item: &Item) -> io::Result<Upload<'_>> {
        // Its bytes have to be on the disk, like those of a group's state.
        self.begin(Slot::State, item)
    }

    /// Writes the state of a place, with a new copy that it names, and has
    /// both on the disk. After an error the place is as before, or, if the
    /// disk took the change and not its last word, as the state says.
    pub fn write_place(&self, p: &Place, state: &State, copy: Option<&mut Upload<'_>>, new: bool) -> io::Result<()> {
        let (dir, tmp) = (self.place_dir(p), self.tmp());
        let mut left = Left(vec![tmp.clone()]);
        self.step()?;
        if new {
            private_dir(&tmp)?;
        }
        if let (Some(up), Some(id)) = (copy, state.copy) {
            let to = if new { &tmp } else { &dir }.join(format!("copy-{}", hex(&id.0)));
            up.rename(&to)?;
            left.0.push(to);
        }
        let mut f = private_file(&if new { tmp.join("state") } else { tmp.clone() })?;
        f.write_all(&state.encode())?;
        self.step()?;
        f.sync_all()?;
        drop(f);
        // The copy's name is there before the state that has it.
        sync_dir(if new { &tmp } else { &dir })?;
        self.step()?;
        if !new {
            fs::rename(&tmp, dir.join("state"))?;
            left.0.clear();
            self.step()?;
            return sync_dir(&dir);
        }
        let above = dir.parent().unwrap_or(&self.dir);
        private_dir(above)?;
        // What an error left of an earlier try.
        missing_ok(fs::rename(&dir, self.tmp()))?;
        fs::rename(&tmp, &dir)?;
        left.0.clear();
        self.step()?;
        sync_dir(above)?;
        sync_dir(&self.dir.join("groups"))
    }

    pub fn read_state(&self, p: &Place) -> io::Result<State> {
        self.step()?;
        State::decode(&fs::read(self.place_dir(p).join("state"))?).ok_or_else(|| io::ErrorKind::InvalidData.into())
    }

    /// Opens the bytes of a copy.
    pub fn read_copy(&self, p: &Place, id: &Id) -> io::Result<File> {
        self.step()?;
        let mut f = File::open(self.copy_path(p, id))?;
        f.seek(SeekFrom::Start(HEAD as u64))?;
        Ok(f)
    }

    /// Deletes a copy that no state names any more.
    pub fn remove_copy(&self, p: &Place, id: &Id) -> io::Result<()> {
        self.step()?;
        missing_ok(fs::remove_file(self.copy_path(p, id)))
    }

    /// Deletes a place, which is out of sight in one step.
    pub fn remove_place(&self, p: &Place) -> io::Result<()> {
        self.step()?;
        let (dir, tmp) = (self.place_dir(p), self.tmp());
        missing_ok(fs::rename(&dir, &tmp))?;
        if let Some(above) = dir.parent() {
            missing_ok(sync_dir(above))?;
        }
        missing_ok(fs::remove_dir_all(&tmp))
    }

    /// Reads all places. What is not whole is thrown away and counted.
    pub fn load_places(&self) -> Result<(Vec<Found>, usize)> {
        let (mut all, mut spoiled) = (Vec::new(), 0);
        let mut load = || -> io::Result<()> {
            for above in entries(&self.dir.join("groups"))? {
                for dir in entries(&above)? {
                    let place = dir.file_name().and_then(|n| n.to_str()).and_then(unhex).map(Place);
                    match place.map(|p| self.load_place(p, &mut spoiled)).transpose()?.flatten() {
                        Some(f) => all.push(f),
                        None => {
                            spoiled += 1;
                            fs::rename(&dir, self.tmp())?;
                        }
                    }
                }
            }
            Ok(())
        };
        load().map_err(|e| Error::with(cbb_core::en!("cannot read the places of the groups"), e))?;
        Ok((all, spoiled))
    }

    fn load_place(&self, place: Place, spoiled: &mut usize) -> io::Result<Option<Found>> {
        let dir = self.place_dir(&place);
        let mut b = Vec::new();
        match File::open(dir.join("state")) {
            Err(e) if e.kind() == io::ErrorKind::NotFound || !dir.is_dir() => return Ok(None),
            f => f?.read_to_end(&mut b)?,
        };
        let Some(mut state) = State::decode(&b) else { return Ok(None) };
        let named = state.copy.map(|i| format!("copy-{}", hex(&i.0)));
        let mut copy = None;
        for path in entries(&dir)? {
            let name = path.file_name().and_then(|n| n.to_str()).map(str::to_string);
            if name.as_deref() == Some("state") {
                continue;
            }
            if name.is_some() && name == named {
                let (b, len) = first_bytes(&path)?;
                copy =
                    Item::read(&b).filter(|i| Some(i.id) == state.copy && Some(len) == i.size.checked_add(HEAD as u64));
            }
            // Another one was replaced, or never got its state.
            if copy.is_none() || name != named {
                fs::remove_file(&path)?;
            }
        }
        if copy.is_none() && state.copy.take().is_some() {
            *spoiled += 1;
        }
        Ok(Some(Found { place, state, copy }))
    }
}
