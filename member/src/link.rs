// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The records' exchange on a member connection of 0.6 (docs/protocol.md,
//! section 9.2, and section 10, "Sync"), without I/O: the caller reads
//! frames from the connection, hands each message to [`Exchange::take`]
//! with the device's set, sends the frames it gets back and saves the set
//! when it changed. The steps are the ones the core's simulator runs:
//!
//! - Each side opens with a `hello` that carries its set digest, and sends
//!   one again after every change of its set ([`hello`]), so two connected
//!   members whose sets differ go on until the digests are equal, never
//!   stopping because nothing was asked.
//! - A side whose digest differs from the peer's hello answers with `have`:
//!   the IDs it gives that peer (`RecordSet::for_peer`).
//! - On every hello it also asks with `want` for what its own records name
//!   and it lacks (`RecordSet::missing`) and for the list a change of root
//!   waits for (`RecordSet::missing_list`); on a `have`, for the IDs it
//!   lacks and for those two again, as a peer that wrote nothing new sends
//!   no hello.
//! - A `want` is answered with `records`, built only from
//!   `RecordSet::for_peer_by_id` and `RecordSet::lists_for_peer`.
//! - The records taken are inserted part by part (`RecordSet::take_part`);
//!   a peer that gets only a root fork's proof gives only that and the
//!   change of root that ends it (`RecordSet::insert_proof`, and the
//!   change's list through `RecordSet::insert_list`). A part changed the
//!   set when its records or its lists did (`RecordSet::version`).
//!
//! A connection answers at most [`MAX_ROUNDS`] hellos whose digest differs;
//! past that it stops and says so once ([`Out::stuck`]), so a fault in the
//! rules shows in the log with both digests instead of a loop.

use cbb_core::format::cbor::Value;
use cbb_core::format::frame;
use cbb_core::join::welcome;
use cbb_core::msg::member as m;
use cbb_core::peer::{Standing, standing};
use cbb_core::records::body::List;
use cbb_core::records::sync::{self, HAVE_IDS};
use cbb_core::records::{KeyHash, Record, RecordId, RecordSet};

use crate::error::{Error, Result};

/// How many hellos whose digest differs one connection answers.
pub const MAX_ROUNDS: u32 = 64;

/// What a message gave: the frames to send back, whether the set changed
/// (save it, then send [`hello`] on every connection), and the type of a
/// message this exchange does not read, for the caller.
#[derive(Debug, Default)]
pub struct Out {
    pub send: Vec<Vec<u8>>,
    pub changed: bool,
    pub other: Option<u64>,
    /// The round bound was passed on this message: the peer's digest and
    /// ours, for the log.
    pub stuck: Option<([u8; 32], [u8; 32])>,
    /// Records went to the peer on this message (`want` answered).
    pub gave: bool,
}

/// One connection's side of the exchange.
pub struct Exchange {
    own: KeyHash,
    peer: [u8; 65],
    peer_hash: KeyHash,
    rounds: u32,
    stuck: bool,
    /// The digest of the peer's last hello.
    theirs: Option<[u8; 32]>,
    /// This side's digest when it last sent its `have` since the peer's
    /// last hello: a set that changed since then sends it again.
    have_sent: Option<[u8; 32]>,
}

/// The frame of a message of type t with fields.
fn write(t: u64, mut fields: Vec<(u16, Value<'_>)>) -> Vec<u8> {
    fields.insert(0, (frame::FIELD_T, Value::Uint(t)));
    frame::write(&Value::Map(fields))
}

/// The hello's fields this exchange fills: the set digest and the count of
/// records. The caller adds the rest of section 9.3 with [`hello_with`].
#[cfg(test)]
pub fn hello(set: &RecordSet) -> Vec<u8> {
    hello_with(set, Vec::new())
}

/// The hello with the set's fields and the caller's (keys above 8, in
/// order).
pub fn hello_with(set: &RecordSet, extra: Vec<(u16, Value<'_>)>) -> Vec<u8> {
    let digest = set.digest();
    let mut fields = vec![(7, Value::Bytes(&digest))];
    if !set.is_empty() {
        fields.push((8, Value::Uint(set.len() as u64)));
    }
    fields.extend(extra);
    write(m::T_HELLO, fields)
}

impl Exchange {
    /// The exchange with the peer whose member key TLS showed, for the
    /// device whose key hash is own.
    pub fn new(own: KeyHash, peer: [u8; 65]) -> Exchange {
        let peer_hash = cbb_core::records::Key::es256(peer.to_vec()).hash();
        Exchange { own, peer, peer_hash, rounds: 0, stuck: false, theirs: None, have_sent: None }
    }

    /// Takes one message (a frame's message, as `frame::read` gives it).
    pub fn take(&mut self, set: &mut RecordSet, msg: &[u8]) -> Result<Out> {
        let (t, v, _) =
            cbb_core::msg::read_noted(msg).map_err(|r| Error::msg(cbb_core::en!("a message breaks {}", r)))?;
        let mut out = Out::default();
        match t {
            m::T_HELLO => self.on_hello(set, &v, &mut out),
            m::T_HAVE => {
                let ids: Vec<RecordId> = ids_of(v.get(2));
                let mut lacking: Vec<RecordId> = ids.into_iter().filter(|id| !set.contains(id)).collect();
                // What its own records name and it lacks, and the list a
                // change of root waits for, it asks too: a peer that wrote
                // nothing new sends no hello that would ask for them.
                for id in set.missing(&set.state()) {
                    if !lacking.contains(&id) {
                        lacking.push(id);
                    }
                }
                want(&lacking, set.missing_list(), &mut out);
                // A peer that answers this side's new hello with its have
                // still lacks what changed here: this side sends its have
                // too, once for each hello of the peer's and each state of
                // its own set, as the peer sends no new hello when only
                // this side wrote.
                let ours = set.digest();
                if self.theirs.is_some_and(|d| d != ours) && self.have_sent != Some(ours) {
                    self.send_have(set, &mut out);
                }
            }
            m::T_WANT => {
                let ids = ids_of(v.get(2));
                let list = v.get(3).and_then(Value::as_bytes).and_then(|b| <[u8; 32]>::try_from(b).ok());
                self.answer(set, &ids, list, &mut out);
            }
            welcome::T_RECORDS => {
                let (records, lists) =
                    welcome::read_part(&v).map_err(|r| Error::msg(cbb_core::en!("records break {}", r)))?;
                out.changed = self.insert(set, records, &lists);
            }
            other => out.other = Some(other),
        }
        Ok(out)
    }

    fn standing(&self, set: &RecordSet) -> Standing {
        standing(&set.state(), &self.own, &self.peer)
    }

    fn on_hello(&mut self, set: &mut RecordSet, v: &Value<'_>, out: &mut Out) {
        let ours = set.digest();
        let theirs = v.get(7).and_then(Value::as_bytes).and_then(|b| <[u8; 32]>::try_from(b).ok());
        self.theirs = theirs;
        self.have_sent = None;
        if theirs.is_some_and(|d| d != ours) {
            self.send_have(set, out);
        }
        let state = set.state();
        // Equal digests say nothing of what both lack: what its records
        // name and the list it waits for, it still asks.
        let lacking = set.missing(&state);
        want(&lacking, set.missing_list(), out);
    }

    /// Sends what this side holds for the peer, in `have` parts, while
    /// the rounds last.
    fn send_have(&mut self, set: &RecordSet, out: &mut Out) {
        self.have_sent = Some(set.digest());
        if self.rounds >= MAX_ROUNDS {
            if !self.stuck {
                self.stuck = true;
                out.stuck = self.theirs.map(|d| (d, set.digest()));
            }
            return;
        }
        self.rounds = self.rounds.saturating_add(1);
        let state = set.state();
        let given: Vec<RecordId> = set.for_peer(&state, &self.peer_hash).iter().map(|r| r.id()).collect();
        for part in sync::have_parts(given.iter()) {
            let ids: Vec<Value<'_>> = part.iter().map(|id| Value::Bytes(&id.0)).collect();
            if !ids.is_empty() {
                out.send.push(write(m::T_HAVE, vec![(2, Value::Array(sorted(ids)))]));
            }
        }
    }

    fn answer(&self, set: &RecordSet, ids: &[RecordId], list: Option<[u8; 32]>, out: &mut Out) {
        let state = set.state();
        let records: Vec<&Record> =
            ids.iter().filter_map(|id| set.for_peer_by_id(&state, &self.peer_hash, id)).collect();
        let lists: Vec<&[u8]> = match list {
            Some(h) => set
                .lists_for_peer(&state, &self.peer_hash)
                .into_iter()
                .filter(|l| List::of(l, &h).is_some())
                .take(1)
                .collect(),
            None => Vec::new(),
        };
        out.gave |= !records.is_empty() || !lists.is_empty();
        for part in sync::split(&records, &lists, sync::PART_RECORDS, sync::PART_BYTES) {
            out.send.push(welcome::part_message(&part));
        }
    }

    /// Takes a part; it reports whether the set changed, a list taken
    /// alone included (`RecordSet::version`): the change of root it
    /// completes is saved, told to the peers and sealed for.
    fn insert(&self, set: &mut RecordSet, records: Vec<Record>, lists: &[Vec<u8>]) -> bool {
        let before = set.version();
        if self.standing(set) == Standing::ForkProof {
            // A peer that gets only the root fork's proof gives that, and
            // the change of root that ends the fork: its recovery record
            // through insert_proof, its list through insert_list, which
            // takes only a list a held recovery record names.
            for r in &records {
                let _ = set.insert_proof(r.clone());
            }
            for l in lists {
                let _ = set.insert_list(l);
            }
            for r in records {
                let _ = set.insert_proof(r);
            }
        } else {
            let lists: Vec<&[u8]> = lists.iter().map(Vec::as_slice).collect();
            set.take_part(&records, &lists);
        }
        set.version() != before
    }
}

/// The record IDs of a set field, as a reader took it.
fn ids_of(v: Option<&Value<'_>>) -> Vec<RecordId> {
    v.and_then(Value::as_array)
        .unwrap_or(&[])
        .iter()
        .filter_map(|x| x.as_bytes().and_then(|b| <[u8; 32]>::try_from(b).ok()).map(RecordId))
        .collect()
}

/// IDs sorted by their bytes, each once, as a set field is written.
fn sorted(mut ids: Vec<Value<'_>>) -> Vec<Value<'_>> {
    ids.sort_by(|a, b| a.as_bytes().cmp(&b.as_bytes()));
    ids.dedup_by(|a, b| a.as_bytes() == b.as_bytes());
    ids
}

/// Asks for ids and list, in messages of at most HAVE_IDS IDs each.
fn want(ids: &[RecordId], list: Option<[u8; 32]>, out: &mut Out) {
    let mut chunks: Vec<&[RecordId]> = ids.chunks(HAVE_IDS).collect();
    if chunks.is_empty() && list.is_some() {
        chunks.push(&[]);
    }
    for (i, chunk) in chunks.iter().enumerate() {
        let mut fields = Vec::new();
        if !chunk.is_empty() {
            fields.push((2, Value::Array(sorted(chunk.iter().map(|id| Value::Bytes(&id.0)).collect()))));
        }
        if i == 0
            && let Some(h) = &list
        {
            fields.push((3, Value::Bytes(h)));
        }
        out.send.push(write(m::T_WANT, fields));
    }
}

/// Reads one frame's message from a connection: its length, checked
/// against the grid and the member connection's limit, then the message.
#[cfg(test)]
pub fn read_frame(r: &mut impl std::io::Read) -> Result<Vec<u8>> {
    let mut head = [0u8; 4];
    r.read_exact(&mut head).map_err(|e| Error::with(cbb_core::en!("cannot read a frame"), e))?;
    let n = frame::length(head, frame::LIMIT_MEMBER)
        .map_err(|rule| Error::msg(cbb_core::en!("a frame breaks {}", rule)))?;
    let mut body = vec![0u8; n];
    r.read_exact(&mut body).map_err(|e| Error::with(cbb_core::en!("cannot read a frame"), e))?;
    frame::message(&body).map_err(|rule| Error::msg(cbb_core::en!("a frame breaks {}", rule)))?;
    Ok(body)
}

/// Runs the exchange on a connection until it ends: a hello first, then
/// each message taken under the set's lock; changed is called with the set
/// after every change (to save it and tell the other connections), and a
/// hello goes after it. A message the exchange does not read goes to
/// other; log takes a line for the log. It returns the error that ended
/// the connection.
#[cfg(test)]
pub fn run(
    conn: &mut (impl std::io::Read + std::io::Write),
    x: &mut Exchange,
    set: &std::sync::Mutex<RecordSet>,
    changed: &mut dyn FnMut(&RecordSet),
    other: &mut dyn FnMut(u64, &[u8]),
    log: &mut dyn FnMut(&str),
) -> Error {
    let first = hello(&set.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
    if let Err(e) = conn.write_all(&first) {
        return Error::with(cbb_core::en!("cannot send the hello"), e);
    }
    loop {
        let msg = match read_frame(conn) {
            Ok(m) => m,
            Err(e) => return e,
        };
        let mut send = Vec::new();
        {
            let mut s = set.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let out = match x.take(&mut s, &msg) {
                Ok(o) => o,
                Err(e) => return e,
            };
            if let Some((theirs, ours)) = out.stuck {
                log(&cbb_core::said!(
                    "the records' exchange passed its {MAX_ROUNDS} rounds: the peer's digest {}, ours {}",
                    hex(&theirs),
                    hex(&ours)
                ));
            }
            send.extend(out.send);
            if out.changed {
                changed(&s);
                send.push(hello(&s));
            }
            if let Some(t) = out.other {
                drop(s);
                other(t, &msg);
            }
        }
        for f in send {
            if let Err(e) = conn.write_all(&f) {
                return Error::with(cbb_core::en!("cannot send"), e);
            }
        }
    }
}

#[cfg(test)]
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[cfg(test)]
mod tests;
