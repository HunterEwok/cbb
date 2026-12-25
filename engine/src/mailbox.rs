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
use cbb_core::mailbox::answer::{self, About, Failure};
use cbb_core::mailbox::ask::{Ask, Owner, Putter};
use cbb_core::mailbox::code::Kind;
use cbb_core::mailbox::names::Token;
use cbb_core::mailbox::tiers::Tier;
use cbb_core::mailbox::unit::UNIT;

pub use conn::Stop;
use conn::{Answer, Conn};
pub use keeper::{Keeper, News, Start};

use crate::error;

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
        let a: Answer = self.on(ask.repeats, |c, to| c.ask(to, ask, body, answer::SMALL))?;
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
    pub fn open(&mut self, owner: &Owner, entry: Option<&Token>) -> Result<Tier, Failure> {
        answer::opened(&self.ask(&owner.open(entry), &[])?)
    }

    /// Closes the mailbox with everything in it.
    pub fn close(&mut self, owner: &Owner) -> Result<(), Failure> {
        self.ask(&owner.close(), &[]).map(drop)
    }

    /// Gives units to the owner of a mailbox, which keeps them for `life`
    /// seconds; with 0 they are only passed on, to an owner who is connected
    /// now. It says whether the owner is. More than the mailbox takes at once
    /// are not sent.
    pub fn put(&mut self, to: &Putter, life: u64, units: &[u8]) -> Result<bool, Failure> {
        let (n, most) = ((units.len() / UNIT) as u64, to.most(life));
        if n > most {
            return Err(Failure::too_long(n, most));
        }
        answer::put(&self.ask(&to.put(life), units)?)
    }

    /// Erases what the owner has taken: the unit of this number and all before
    /// it.
    pub fn erase(&mut self, owner: &Owner, number: u64) -> Result<(), Failure> {
        self.ask(&owner.erase(number), &[]).map(drop)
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
