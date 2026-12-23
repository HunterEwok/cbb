// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The device's side of the server with mailboxes (docs/mailbox.md, and
//! docs/mailbox-client.md for this side): connections to a server, what the
//! owner of a mailbox and a sender ask of it, and the live connection of an
//! owner. The format itself is the core's ([`cbb_core::mailbox`]).
//!
//! What goes through here is sealed before and opened after; nothing here
//! knows a key of the group.

mod conn;
mod keeper;
mod trust;

use std::time::{Duration, Instant};

use cbb_core::http::Body;
use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::answer::{self, About, Failure, Group, Kept, List};
use cbb_core::mailbox::ask::{Ask, Owner, Putter};
use cbb_core::mailbox::code::Kind;
use cbb_core::mailbox::names::{Id, Place, Tag};
use cbb_core::mailbox::place::{self, Entry, Mover, Note};
use cbb_core::mailbox::tiers::{Slot, Tier};

pub use conn::Stop;
use conn::{Answer, Conn};
pub use keeper::{Keeper, News, Start};

use crate::error;

/// How often in a row a *get* goes on after the connection broke off without
/// much of the item.
const TRIES: u32 = 3;
/// Fewer bytes than this count as none: every try costs a handshake.
const PROGRESS: usize = 4 << 10;

/// The API's error of a failure: the same code and kind, and what the server
/// said as the details.
pub fn api_error(f: &Failure) -> cbb_api::v1::Error {
    use crate::error::Details;
    match f.kind {
        Kind::Refused | Kind::Unavailable => error::refused(&f.code, &f.message).details(&f.details),
        Kind::Failed => error::failed(&f.code, &f.message).details(&f.details),
        Kind::Bug => error::bug(&f.code, format!("{} {}", f.message, f.details)),
    }
}

/// An item that was fetched.
#[derive(Debug)]
pub struct Got {
    pub id: Id,
    /// How long it lay with the server and on its way, until now.
    pub lay: Duration,
    pub bytes: Vec<u8>,
}

/// Requests to one server, one after another over one connection, which
/// stays open for the next.
pub struct Client {
    to: Address,
    stop: Stop,
    conn: Option<Conn>,
}

impl Client {
    /// Nothing is sent before the first request. `stop` ends whatever waits.
    pub fn new(to: Address, stop: Stop) -> Client {
        Client { to, stop, conn: None }
    }

    pub fn address(&self) -> &Address {
        &self.to
    }

    /// Runs `f` on a connection. When one that was used before turns out to
    /// be dead and asking twice is harmless, a new one gets the request.
    fn on<T>(
        &mut self,
        repeats: bool,
        mut f: impl FnMut(&mut Conn, &Address) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        let mut old = self.conn.take().filter(|_| !self.stop.told());
        if !old.as_mut().is_some_and(Conn::is_free) {
            old = None;
        }
        let used = old.is_some();
        let mut c = match old {
            Some(c) => c,
            None => Conn::open(&self.to, &self.stop)?,
        };
        let mut r = f(&mut c, &self.to);
        if used && repeats && !self.stop.told() && matches!(&r, Err(e) if e.code == "server/cut") {
            c = Conn::open(&self.to, &self.stop)?;
            r = f(&mut c, &self.to);
        }
        self.conn = Some(c);
        r.map_err(|e| if self.stop.told() { Failure::stopped() } else { e })
    }

    /// Asks, and turns an error of the server into a failure.
    fn ask(&mut self, ask: &Ask, body: &[u8]) -> Result<Vec<u8>, Failure> {
        self.asks(ask, body, answer::SMALL)
    }

    /// The same for an answer of at most `most` bytes.
    fn asks(&mut self, ask: &Ask, body: &[u8], most: usize) -> Result<Vec<u8>, Failure> {
        let a: Answer = self.on(ask.repeats, |c, to| c.ask(to, ask, body, most))?;
        if a.head.done() { Ok(a.body) } else { Err(a.head.failure(&a.body)) }
    }

    /// What the server takes, and how long its answer took.
    pub fn about(&mut self) -> Result<(About, Duration), Failure> {
        let ask = Ask::about();
        let (a, took) = self.on(true, |c, to| {
            let from = Instant::now();
            let a = c.ask(to, &ask, &[], answer::SMALL)?;
            let took = a.at.saturating_duration_since(from);
            Ok((a, took))
        })?;
        if !a.head.done() {
            return Err(a.head.failure(&a.body));
        }
        Ok((answer::about(&a.body)?, took))
    }

    /// Opens the owner's mailbox or prolongs it; a hub wants its entry.
    pub fn open(&mut self, owner: &Owner, entry: Option<&Entry>) -> Result<Tier, Failure> {
        answer::opened(&self.ask(&owner.open(entry), &[])?)
    }

    /// Closes the mailbox with everything in it.
    pub fn close(&mut self, owner: &Owner) -> Result<(), Failure> {
        self.ask(&owner.close(), &[]).map(drop)
    }

    /// Passes a message to the owner of a mailbox, if it is connected now.
    /// After `server/cut` nobody knows whether it arrived.
    pub fn send(&mut self, to: &Putter, message: &[u8]) -> Result<(), Failure> {
        self.ask(&to.send(), message).map(drop)
    }

    /// Keeps an item in a mailbox for `life` seconds, in place of the one of
    /// the same tag and slot.
    pub fn put(&mut self, to: &Putter, slot: Slot, tag: &Tag, life: u64, item: &[u8]) -> Result<Kept, Failure> {
        answer::kept(&self.ask(&to.put(slot, tag, life), item)?)
    }

    /// What lies in the owner's mailbox.
    pub fn list(&mut self, owner: &Owner) -> Result<List, Failure> {
        answer::list(&self.ask(&owner.list(), &[])?)
    }

    /// Fetches an item of at most `most` bytes. When the connection breaks
    /// off, it goes on where it was, as long as bytes come.
    pub fn get(&mut self, owner: &Owner, slot: Slot, tag: &Tag, most: usize) -> Result<Got, Failure> {
        let mut bytes = Vec::new();
        let mut id: Option<Id> = None;
        let mut silent = 0;
        loop {
            let before = bytes.len();
            let rest = id.as_ref().filter(|_| before > 0).map(|i| (before as u64, i));
            let ask = owner.get(slot, tag, rest);
            let r = self.on(false, |c, to| {
                let head = c.begin(to, &ask, &[])?;
                let at = Instant::now();
                if !head.done() {
                    let mut b = Vec::new();
                    c.body(&head, answer::SMALL, &mut b)?;
                    return Err(head.failure(&b));
                }
                // The rest of the same item, or the whole of a newer one.
                if head.http.status != 206 {
                    bytes.clear();
                } else if head.from != Some(before as u64) || head.id != id {
                    return Err(Failure::unread("another part of the item than the one asked for"));
                }
                let (Some(new), Some(lay)) = (head.id, head.lay) else {
                    return Err(Failure::unread("an item without its ID and its time"));
                };
                id = Some(new);
                c.body(&head, most, &mut bytes)?;
                Ok((new, Duration::from_millis(lay) + at.elapsed()))
            });
            match r {
                Ok((id, lay)) => return Ok(Got { id, lay, bytes }),
                Err(f) if f.code == "server/cut" => {
                    silent = if bytes.len() >= before + PROGRESS { 0 } else { silent + 1 };
                    if silent == TRIES {
                        return Err(f);
                    }
                }
                Err(f) => return Err(f),
            }
        }
    }

    /// Drops an item, unless a newer one took its place.
    pub fn drop_item(&mut self, owner: &Owner, slot: Slot, tag: &Tag, id: &Id) -> Result<(), Failure> {
        self.ask(&owner.drop_item(slot, tag, id), &[]).map(drop)
    }

    /// Keeps the copy of the group, in place of the one with this ID or of
    /// any; `entry` makes the place on a hub. The copy is on the server's
    /// disk when this returns its ID. After `server/cut` and
    /// `group/changed` only [`Client::group`] says whose copy lies there.
    pub fn put_copy(
        &mut self,
        host: &place::Keeper,
        entry: Option<&Entry>,
        instead: Option<&Id>,
        copy: &[u8],
    ) -> Result<Id, Failure> {
        answer::changed(&self.ask(&host.copy(entry, instead), copy)?)
    }

    /// The copy of a group, which has at most `most` bytes, with its notes.
    pub fn group(&mut self, place: &Place, most: usize) -> Result<Group, Failure> {
        answer::group(&self.asks(&place::get(place), &[], most.saturating_add(Group::AROUND))?)
    }

    /// Puts a note beside the copy, in place of the one with this ID or
    /// where there is none, as [`Client::put_copy`] does.
    pub fn put_note(
        &mut self,
        mover: &Mover,
        note: Note,
        entry: Option<&Entry>,
        instead: Option<&Id>,
        text: &[u8],
    ) -> Result<Id, Failure> {
        answer::changed(&self.ask(&mover.note(note, entry, instead), text)?)
    }

    /// Takes the note that a move began away, if it is still this one.
    pub fn drop_began(&mut self, mover: &Mover, id: &Id) -> Result<(), Failure> {
        self.ask(&mover.not_begun(id), &[]).map(drop)
    }

    /// The connection that carries the owner's live answer from now on; the
    /// next request gets another one.
    fn live(&mut self, owner: &Owner) -> Result<Conn, Failure> {
        let ask = owner.live();
        let head = self.on(true, |c, to| {
            let head = c.begin(to, &ask, &[])?;
            if head.done() && head.http.body == Body::Chunked {
                return Ok(());
            }
            let mut b = Vec::new();
            c.body(&head, answer::SMALL, &mut b)?;
            Err(if head.done() { Failure::unread("a live connection that ends") } else { head.failure(&b) })
        });
        let c = self.conn.take();
        head?;
        c.ok_or_else(Failure::stopped)
    }
}
