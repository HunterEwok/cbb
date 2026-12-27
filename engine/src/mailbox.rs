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

    /// Opens the owner's mailbox or prolongs it.
    pub fn open(&mut self, owner: &Owner) -> Result<Tier, Failure> {
        answer::opened(&self.ask(&owner.open(), &[])?)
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
    pub(crate) fn live(&mut self, owner: &Owner) -> Result<Conn, Failure> {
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

// Windows runs no server.
#[cfg(all(test, not(windows)))]
pub(crate) mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use cbb_core::bus::away::Away;
    use cbb_core::mailbox::address::SecretPath;
    use cbb_core::mailbox::tiers::HOUR;
    use cbb_mailbox::limits::{Times, Totals};
    use cbb_mailbox::server::{Config, Front, Server};
    use cbb_mailbox::tls::Keys;

    use super::*;

    /// A server of a person's own, with a path that only its link names.
    pub struct Serves(Server, SecretPath, PathBuf);

    impl Serves {
        pub fn new() -> Serves {
            let random = || cbb_core::bytes::hex(&cbb_core::bytes::random_bytes::<8>());
            let dir = std::env::temp_dir().join(format!("cbb-server-{}", random()));
            let path = SecretPath::read(&random()).unwrap();
            let server = Server::start(Config {
                listen: ([127, 0, 0, 1], 0).into(),
                dir: dir.clone(),
                front: Front::Tls(Keys::Own),
                paths: vec![path.clone()],
                shares: false,
                tiers: vec![Tier::OWN],
                totals: Totals::OWN,
                times: Times::PAGE,
                debug: true,
                clock: Arc::new(cbb_mailbox::clock::System),
                log: Arc::new(|_| ()),
            });
            Serves(server.unwrap(), path, dir)
        }

        pub fn address(&self) -> Address {
            let at = Address::typed(&format!("127.0.0.1:{}", self.0.port())).unwrap();
            Address { key: self.0.key(), path: Some(self.1.clone()), ..at }
        }

        pub fn client(&self) -> Client {
            Client::new(self.address(), Stop::default())
        }
    }

    impl Drop for Serves {
        fn drop(&mut self) {
            self.0.stop();
            let _ = std::fs::remove_dir_all(&self.2);
        }
    }

    #[test]
    fn without_its_path_a_server_is_none() {
        let own = Serves::new();
        let me = Owner::new(cbb_core::mailbox::names::Token::new([1; 32]));
        own.client().open(&me).unwrap();
        for path in [None, SecretPath::read("another_path")] {
            let mut c = Client::new(Address { path, ..own.address() }, Stop::default());
            assert_eq!(c.about().unwrap_err().code, "server/between");
            assert_eq!(c.open(&me).unwrap_err().code, "server/between");
        }
    }

    /// The server that the group had before knows the secret of the mailbox there.
    /// It does nothing with it at the next server, not even when it finds out the
    /// name of the mailbox there.
    #[test]
    fn what_the_server_before_heard_is_refused_at_the_next_one() {
        let (before, now) = (Serves::new(), Serves::new());
        let mut away = Away::default();
        away.turn(true).unwrap();
        let mut moves = |to: &Serves, changes| {
            away.at(&to.address(), changes).unwrap();
            let me = Owner::new(away.mailbox().unwrap().1);
            let tier = to.client().open(&me).unwrap();
            (me.clone(), me.putter(&tier))
        };
        let ((heard, putter), (me, to)) = (moves(&before, 0), moves(&now, 1));
        assert!(heard.name() != me.name() && *putter.token != *to.token);
        let mut c = now.client();
        assert!(!c.put(&to, HOUR, &[7; UNIT]).unwrap());

        // Its own mailbox is not there.
        assert_eq!(c.erase(&heard, 1).unwrap_err().code, "mailbox/closed");
        assert_eq!(c.live(&heard).err().unwrap().code, "mailbox/closed");
        assert!(c.put(&putter, HOUR, &[7; UNIT]).is_err());
        // The one that is there takes neither of the two words.
        let life = to.put(HOUR).headers.remove(1);
        for word in [heard.close().headers.remove(0), putter.put(HOUR).headers.remove(0)] {
            for ask in [me.open(), me.live(), me.erase(u64::MAX), me.close(), to.put(HOUR)] {
                let body: &[u8] = if ask.method == "POST" { &[7; UNIT] } else { &[] };
                let f = c.ask(&Ask { headers: vec![word.clone(), life.clone()], ..ask }, body).unwrap_err();
                assert_eq!(f.code, "access/refused", "{f}");
            }
        }
        // It is there still, with what lay in it.
        assert!(!c.put(&to, 0, &[7; UNIT]).is_ok_and(|passed| passed));
        c.erase(&me, u64::MAX).unwrap();
        c.close(&me).unwrap();
        assert!(before.client().open(&heard).is_ok());
    }
}
