// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The device's side of the server with mailboxes (docs/mailbox.md, and
//! docs/mailbox-client.md for this side): connections to a server, what the
//! owner of a mailbox and a sender ask of it, and the live connection of an
//! owner. The format itself is the core's ([`cbb_core::mailbox`]).
//!
//! What goes through here is sealed before and opened after; nothing here
//! knows a key of the group.

pub(crate) mod app;
mod keeper;
mod link;
pub mod trust;
mod wire;

use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::Duration;

use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::answer::{self, About, Failure};
use cbb_core::mailbox::ask::{Ask, Owner, Putter};
use cbb_core::mailbox::code::Kind;
use cbb_core::mailbox::tiers::Tier;
use cbb_core::mailbox::unit::UNIT;
use cbb_core::wake::{REGISTER, WAKE, read_address};

pub use keeper::{Keeper, News, Start};
use link::{Hears, Link, Links};
pub(crate) use wire::this_device;
use wire::{Answer, Live, Question, Wants};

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

/// Requests to one server. All of them, and those of its clones, go side by side
/// over one connection.
#[derive(Clone)]
pub struct Client(Arc<Link>);

/// The clients of all servers that this device talks to: one connection to each,
/// whoever asks.
#[derive(Clone, Default)]
pub(crate) struct Clients(Links);

impl Clients {
    /// Where the app sends the requests.
    pub fn over(app: Arc<app::App>) -> Clients {
        Clients(Links::over(app))
    }

    pub fn to(&self, at: &Address) -> Client {
        Client(self.0.to(at))
    }

    /// Ends all connections, and whatever waits.
    pub fn cut(&self) {
        self.0.cut();
    }

    /// The network of this device is another one, or the device slept.
    pub fn changed(&self) {
        self.0.changed();
    }
}

impl Client {
    /// One with a connection of its own. Nothing is sent before the first request.
    pub fn new(to: Address) -> Client {
        Client(Link::new(to, None))
    }

    pub fn address(&self) -> &Address {
        self.0.address()
    }

    /// Ends the connection, and whatever waits. The next request gets a new one.
    pub fn cut(&self) {
        self.0.cut(&Failure::stopped());
    }

    /// Asks. `opens` says whether it is worth a new connection when none is there.
    fn asks(&self, ask: Ask, body: Vec<u8>, opens: bool, wants: Wants) {
        self.0.ask(Question { ask, body, wants, opens, tried: 0, since: None });
    }

    /// Asks, and turns an error of the server into a failure.
    fn sends(&self, ask: Ask, body: Vec<u8>, opens: bool, done: impl FnOnce(Result<Answer, Failure>) + Send + 'static) {
        let done = move |r: Result<Answer, Failure>| {
            done(r.and_then(|a| if a.head.done() { Ok(a) } else { Err(a.head.failure(&a.body)) }));
        };
        self.asks(ask, body, opens, Wants::Whole(Box::new(done)));
    }

    /// Asks, and waits for the answer.
    fn ask(&self, ask: Ask, body: &[u8]) -> Result<Answer, Failure> {
        let (tell, told) = channel();
        // Whoever asked waits below.
        self.sends(ask, body.to_vec(), true, move |r| drop(tell.send(r)));
        told.recv().unwrap_or_else(|_| Err(Failure::stopped()))
    }

    /// What the server takes, and how long its answer took.
    pub fn about(&self) -> Result<(About, Duration), Failure> {
        let a = self.ask(Ask::about(), &[])?;
        Ok((answer::about(&a.body)?, a.took))
    }

    /// Opens the owner's mailbox or prolongs it.
    pub fn open(&self, owner: &Owner) -> Result<Tier, Failure> {
        answer::opened(&self.ask(owner.open(), &[])?.body)
    }

    fn opens(&self, owner: &Owner, done: impl FnOnce(Result<Tier, Failure>) + Send + 'static) {
        self.sends(owner.open(), Vec::new(), true, |r| done(r.and_then(|a| answer::opened(&a.body))));
    }

    /// Closes the mailbox with everything in it.
    pub fn close(&self, owner: &Owner) -> Result<(), Failure> {
        self.ask(owner.close(), &[]).map(drop)
    }

    pub(crate) fn closes(&self, owner: &Owner, done: impl FnOnce(Result<(), Failure>) + Send + 'static) {
        self.sends(owner.close(), Vec::new(), true, |r| done(r.map(drop)));
    }

    /// Gives units to the owner of a mailbox, which keeps them for `life`
    /// seconds; with 0 they are only passed on, to an owner who is connected
    /// now. It says whether the owner is. More than the mailbox takes at once
    /// are not sent.
    pub fn put(&self, to: &Putter, life: u64, units: &[u8]) -> Result<bool, Failure> {
        let (tell, told) = channel();
        self.puts(to, life, units.to_vec(), move |r| drop(tell.send(r)));
        told.recv().unwrap_or_else(|_| Err(Failure::stopped()))
    }

    pub(crate) fn puts(
        &self,
        to: &Putter,
        life: u64,
        units: Vec<u8>,
        done: impl FnOnce(Result<bool, Failure>) + Send + 'static,
    ) {
        let (n, most) = ((units.len() / UNIT) as u64, to.most(life));
        if n > most {
            return done(Err(Failure::too_long(n, most)));
        }
        self.sends(to.put(life), units, true, |r| done(r.and_then(|a| answer::put(&a.body))));
    }

    /// Asks the service that wakes phones for one push (docs/wake.md): `body` says which
    /// phone. Once: the service may have done it when its answer does not come.
    pub(crate) fn wake(&self, body: Vec<u8>, done: impl FnOnce(Result<(), Failure>) + Send + 'static) {
        self.sends(Ask::post(WAKE), body, true, |r| done(r.map(drop)));
    }

    /// Asks the same service for an address of this phone: `body` has its token.
    pub(crate) fn registers(&self, body: Vec<u8>, done: impl FnOnce(Result<Vec<u8>, Failure>) + Send + 'static) {
        let address = |a: Answer| read_address(&a.body).ok_or_else(|| Failure::unread("no address of a phone"));
        self.sends(Ask::post(REGISTER), body, true, move |r| done(r.and_then(address)));
    }

    /// Erases what the owner has taken: the unit of this number and all before
    /// it.
    pub fn erase(&self, owner: &Owner, number: u64) -> Result<(), Failure> {
        self.ask(owner.erase(number), &[]).map(drop)
    }

    /// The same if a connection is there. Without one it can wait: the units come
    /// with the next live answer once more.
    pub(crate) fn erases(&self, owner: &Owner, number: u64, done: impl FnOnce(Result<(), Failure>) + Send + 'static) {
        self.sends(owner.erase(number), Vec::new(), false, |r| done(r.map(drop)));
    }

    /// The live answer of an owner; `wake` is called whenever there is something
    /// to take from it.
    pub(crate) fn lives(
        &self,
        owner: &Owner,
        wake: impl Fn() + Send + Sync + 'static,
        done: impl FnOnce(Result<Live, Failure>) + Send + 'static,
    ) {
        self.asks(owner.live(), Vec::new(), true, Wants::Live(Box::new(wake), Box::new(done)));
    }

    /// The network of this device is another one, or the device slept. The
    /// connection has to give a sign of life before it takes a request, and whoever
    /// waits to connect does so now.
    pub fn changed(&self) {
        self.0.changed();
    }

    /// Calls `hears` with what happens, for as long as it is there.
    fn tells(&self, hears: &Hears) {
        self.0.tells(hears);
    }

    /// How many connections there were.
    pub(crate) fn opened(&self) -> u64 {
        self.0.opened()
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
            Client::new(self.address())
        }
    }

    impl Drop for Serves {
        fn drop(&mut self) {
            self.0.stop();
            let _ = std::fs::remove_dir_all(&self.2);
        }
    }

    /// The live answer, waited for.
    pub fn live(c: &Client, owner: &Owner) -> Result<Live, Failure> {
        let (tell, told) = channel();
        c.lives(owner, || (), move |r| drop(tell.send(r)));
        told.recv().unwrap()
    }

    #[test]
    fn without_its_path_a_server_is_none() {
        let own = Serves::new();
        let me = Owner::new(cbb_core::mailbox::names::Token::new([1; 32]));
        own.client().open(&me).unwrap();
        for path in [None, SecretPath::read("another_path")] {
            let c = Client::new(Address { path, ..own.address() });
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
        let c = now.client();
        assert!(!c.put(&to, HOUR, &[7; UNIT]).unwrap());

        // Its own mailbox is not there.
        assert_eq!(c.erase(&heard, 1).unwrap_err().code, "mailbox/closed");
        assert_eq!(live(&c, &heard).err().unwrap().code, "mailbox/closed");
        assert!(c.put(&putter, HOUR, &[7; UNIT]).is_err());
        // The one that is there takes neither of the two words.
        let life = to.put(HOUR).headers.remove(1);
        for word in [heard.close().headers.remove(0), putter.put(HOUR).headers.remove(0)] {
            for ask in [me.open(), me.live(), me.erase(u64::MAX), me.close(), to.put(HOUR)] {
                let body: &[u8] = if ask.method == "POST" { &[7; UNIT] } else { &[] };
                let f = c.ask(Ask { headers: vec![word.clone(), life.clone()], ..ask }, body).unwrap_err();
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
