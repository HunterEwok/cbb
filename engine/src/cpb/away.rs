// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The device's mailbox at the server of its group (docs/bus-group.md, "The
//! server of the group"): it stays open there while this device uses the way over
//! the internet. The core gets from here what comes out of it, and gives what
//! goes into those of the others.

use std::sync::{Arc, Mutex, Weak};

use cbb_api::v1::{self as api, response::Result as R};
use cbb_core::bus::away::Away;
use cbb_core::bus::card::Card;
use cbb_core::bus::limits;
use cbb_core::bus::mail::{self, Came};
use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::ask::Owner;
use cbb_core::mailbox::tiers::Tier;

use super::posts::Posts;
use super::running::Waker;
use super::{Cpb, bus_error, lock};
use crate::error;
use crate::mailbox::{Clients, Keeper, News, Start, api_error};
use crate::{Answer, Log};

/// The mailbox that the group wants open: None while the way is off, or before
/// this device heard of the server.
#[derive(Clone, Default)]
pub struct Want(Option<(Address, Owner)>);

impl Want {
    pub fn of(away: &Away) -> Want {
        Want(away.mailbox().map(|(server, secret)| (server.clone(), Owner::new(secret))))
    }
}

/// The mailbox at the server.
struct At {
    address: Address,
    owner: Owner,
    /// What the server takes, as it said at the last opening.
    tier: Option<Tier>,
    /// None when the system gave no thread for it.
    _keeper: Option<Keeper>,
    /// Which opening this is: news of an older one say nothing.
    number: u64,
    connected: bool,
    error: Option<api::Error>,
}

#[derive(Default)]
struct State {
    want: Want,
    /// The mailbox that was wanted last, also while none is.
    last: Option<(Address, Owner)>,
    /// Those before it: this device looks into them no more, and closes them.
    former: Vec<(Address, Owner)>,
    at: Option<At>,
    opened: u64,
    /// This device is not on the network now: a phone whose app is not on
    /// the screen.
    quiet: bool,
}

impl State {
    fn wants(&mut self, want: Want) {
        if let Some(new) = &want.0 {
            let other = |m: &(Address, Owner)| m.0 != new.0 || m.1.name() != new.1.name();
            self.former.extend(self.last.replace(new.clone()));
            self.former.retain(other);
        }
        self.want = want;
    }
}

/// What the app shows of the mailbox.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Link {
    pub connected: bool,
    /// The longest text that goes over the server; 0 without a limit.
    pub most_text: u64,
    /// Why the last connection ended, or none came about.
    pub error: Option<api::Error>,
}

struct Shared {
    state: Mutex<State>,
    /// The mailbox, the posts and every other request share the connections.
    clients: Clients,
    posts: Posts,
    /// The app has something new to show.
    changed: Box<dyn Fn() + Send + Sync>,
    log: Log,
}

/// The mailbox of this device.
pub struct Mail(Arc<Shared>);

impl Mail {
    /// None is open before [`Mail::want`]. `changed` runs when
    /// [`Mail::link`] answers something else, on a thread of the mailbox too.
    pub fn new(changed: Box<dyn Fn() + Send + Sync>, log: Log) -> Mail {
        let clients = Clients::default();
        let posts = Posts::new(clients.clone(), log.clone());
        Mail(Arc::new(Shared { state: Mutex::default(), clients, posts, changed, log }))
    }

    /// The switch or the server changed.
    pub fn want(&self, want: Want) {
        self.settle(|s| s.wants(want));
    }

    /// This device leaves the network, or is back on it.
    pub fn quiet(&self, quiet: bool) {
        self.settle(|s| s.quiet = quiet);
        if quiet {
            self.0.posts.cut();
        }
    }

    /// The way over the servers for the core of a group that begins to run;
    /// `waker` has it look what came.
    pub fn carrier(&self, waker: Waker) -> Box<dyn mail::Mail> {
        self.0.posts.begin(waker);
        // What is open already is news to this core.
        let s = lock(&self.0.state);
        if let Some((at, tier)) = s.at.as_ref().filter(|at| at.connected).and_then(|at| Some((&at.address, at.tier?))) {
            self.0.posts.tell(Came::Open(at.clone(), tier));
        }
        Box::new(Carrier(self.0.clone()))
    }

    /// This device is in the group no more: nobody gets a word that something
    /// lies in its mailbox, where nobody looks for it.
    pub fn over(&self) {
        self.ends();
        let mut s = lock(&self.0.state);
        let mut mailboxes = core::mem::take(&mut s.former);
        mailboxes.extend(s.last.take());
        drop(s);
        self.0.shut(mailboxes);
    }

    /// The end, with the connections.
    pub fn close(&self) {
        self.ends();
        self.0.posts.cut();
    }

    /// Nobody listens to the mailbox any more.
    fn ends(&self) {
        let at = {
            let mut s = lock(&self.0.state);
            s.want = Want::default();
            s.at.take()
        };
        // Outside of the lock: its news may be on their way here.
        drop(at);
    }

    pub fn link(&self) -> Link {
        let s = lock(&self.0.state);
        let Some(at) = &s.at else { return Link::default() };
        Link {
            connected: at.connected,
            most_text: at
                .tier
                .filter(|t| t.packets < u64::from(limits::MESSAGE))
                .map_or(0, |t| limits::room(t.packets) as u64),
            error: at.error.clone(),
        }
    }

    fn settle(&self, change: impl FnOnce(&mut State)) {
        let old = {
            let mut s = lock(&self.0.state);
            change(&mut s);
            self.0.settle(&mut s)
        };
        end(old);
        (self.0.changed)();
    }
}

/// What the core of the group speaks to.
struct Carrier(Arc<Shared>);

impl mail::Mail for Carrier {
    fn post(&mut self, token: u64, to: &Card, life: u64, units: Vec<u8>) {
        self.0.posts.post(&to.address, token, to.putter(), life, units);
    }

    fn came(&mut self) -> Option<Came> {
        self.0.posts.next()
    }

    fn took(&mut self, number: u64) {
        self.0.erase(number);
    }
}

/// Ends a mailbox's connection on a thread of its own: its news may be on
/// their way here, and the group's thread does not wait for them.
fn end(at: Option<At>) {
    if let Some(at) = at {
        // Without a thread the keeper is dropped here all the same.
        let _ = std::thread::Builder::new().name("mailbox-end".into()).spawn(move || drop(at));
    }
}

impl Shared {
    /// Opens the mailbox that the group wants, unless it is open. Returns the
    /// one that is over.
    fn settle(self: &Arc<Self>, s: &mut State) -> Option<At> {
        let want = s.want.0.clone().filter(|_| !s.quiet);
        let is = |at: &At, (server, owner): &(Address, Owner)| at.address == *server && at.owner.name() == owner.name();
        if s.at.as_ref().zip(want.as_ref()).is_some_and(|(at, want)| is(at, want)) {
            return None;
        }
        let old = s.at.take();
        if old.as_ref().is_some_and(|at| at.connected) {
            self.posts.tell(Came::Closed);
        }
        s.at = want.map(|(server, owner)| self.open(s, server, owner));
        old
    }

    fn open(self: &Arc<Self>, s: &mut State, address: Address, owner: Owner) -> At {
        s.opened = s.opened.wrapping_add(1);
        let number = s.opened;
        let me: Weak<Shared> = Arc::downgrade(self);
        let start = Start {
            client: self.clients.to(&address),
            owner: owner.clone(),
            hear: Box::new(move |n| {
                if let Some(me) = me.upgrade() {
                    me.hear(number, n);
                }
            }),
            log: self.log.clone(),
        };
        let (keeper, error) = match Keeper::start(start) {
            Ok(k) => (Some(k), None),
            Err(e) => (None, Some(error::bug("engine/thread", e.to_string()))),
        };
        (self.log)(&cbb_core::said!("the mailbox of this device is at the server {address}"));
        At { address, owner, tier: None, _keeper: keeper, number, connected: false, error }
    }

    /// News of the opening `number`, on its keeper's thread.
    fn hear(&self, number: u64, news: News) {
        {
            let mut s = lock(&self.state);
            let Some(at) = s.at.as_mut().filter(|at| at.number == number) else { return };
            match news {
                News::Open(tier) => {
                    at.tier = Some(tier);
                    let former = core::mem::take(&mut s.former);
                    return self.shut(former);
                }
                News::Here => {
                    (at.connected, at.error) = (true, None);
                    // The mailbox was opened just before.
                    if let Some(tier) = at.tier {
                        self.posts.tell(Came::Open(at.address.clone(), tier));
                    }
                }
                News::Unit(number, unit) => return self.posts.tell(Came::Unit(number, unit)),
                News::All => return self.posts.tell(Came::All),
                News::Gone(f) => {
                    if core::mem::take(&mut at.connected) {
                        self.posts.tell(Came::Closed);
                    }
                    at.error = Some(api_error(&f));
                }
            }
        }
        (self.changed)();
    }

    /// Closes mailboxes that this device had, once: who does not know yet that it
    /// moved hears that nothing is taken there.
    fn shut(&self, mailboxes: Vec<(Address, Owner)>) {
        mailboxes.into_iter().for_each(|(at, owner)| self.posts.close(&at, &owner));
    }

    /// The server erases what this device has, up to this number.
    fn erase(&self, number: u64) {
        let at = lock(&self.state).at.as_ref().map(|at| (at.address.clone(), at.owner.clone()));
        // Without one it comes once more, and is erased then.
        if let Some((at, owner)) = at {
            self.posts.erase(&at, owner, number);
        }
    }
}

impl Cpb {
    /// How the way over the internet stands.
    pub(super) fn away(&self) -> Answer {
        let s = &self.inner;
        let link = s.mail.link();
        let (on, server) = s.ask(|m, _, _| (m.away().on(), m.settings().server()))?;
        let (error, detail) = link.error.map(|e| (e.message, format!("{}: {}", e.code, e.details))).unwrap_or_default();
        let server = api::Endpoint {
            endpoint: server.to_string(),
            connected: link.connected,
            error,
            detail,
            project: server == Address::project(),
            most_text: link.most_text,
            secret_path: server.path.is_some(),
        };
        Ok(R::Away(api::Away { on, server: Some(server) }))
    }

    pub(super) fn internet(&self, a: &api::AwaySet) -> Answer {
        let s = &self.inner;
        s.group()?;
        if a.on {
            agreed(a.consent)?;
        }
        let on = a.on;
        s.ask(move |m, now, _| m.internet(now, on))?.map_err(|e| bus_error(&e))?;
        self.away()
    }

    /// The person names the server of the group. One of their own has to answer
    /// first: the whole group goes there.
    pub(super) fn server(&self, a: &api::AwayServer) -> Answer {
        self.host()?;
        let link = a.link.trim();
        let server = if link.is_empty() { Address::project() } else { error::server_link(link)? };
        if self.inner.ask(|m, _, _| m.settings().server())? != server {
            if server != Address::project() {
                agreed(a.consent)?;
                self.inner.mail.0.clients.to(&server).about().map_err(|f| api_error(&f))?;
            }
            self.sign(move |m, now, key| m.set_server(now, key, server), |_, _| ())?;
        }
        self.away()
    }
}

fn agreed(consent: bool) -> Result<(), api::Error> {
    if consent { Ok(()) } else { Err(error::refused("away/consent", "Agree to reach a server on the internet first.")) }
}

// Windows runs no server.
#[cfg(all(test, not(windows)))]
mod tests {
    use std::sync::Condvar;
    use std::time::{Duration, Instant};

    use cbb_core::mailbox::ask::Putter;
    use cbb_core::mailbox::names::Token;
    use cbb_core::mailbox::unit::UNIT;

    use super::*;
    use crate::mailbox::tests::{Serves, live};

    const LONG: Duration = Duration::from_secs(60);

    fn own(secret: u8) -> Owner {
        Owner::new(Token::new([secret; 32]))
    }

    /// A mailbox, whose news wake the test.
    struct Watched(Mail, Arc<(Mutex<u64>, Condvar)>);

    impl Watched {
        fn new() -> Watched {
            let news = Arc::new((Mutex::new(0), Condvar::new()));
            let tell = news.clone();
            let changed = move || {
                *lock(&tell.0) += 1;
                tell.1.notify_all();
            };
            Watched(Mail::new(Box::new(changed), Arc::new(|_| ())), news)
        }

        fn want(&self, server: Address, secret: u8) {
            self.0.want(Want(Some((server, own(secret)))));
        }

        #[track_caller]
        fn until(&self, f: impl Fn(&Link) -> bool) -> Link {
            let end = Instant::now() + LONG;
            loop {
                let before = *lock(&self.1.0);
                let link = self.0.link();
                if f(&link) {
                    return link;
                }
                let left = end.saturating_duration_since(Instant::now());
                assert!(!left.is_zero(), "never: {link:?}");
                drop(self.1.1.wait_timeout_while(lock(&self.1.0), left, |n| *n == before));
            }
        }
    }

    #[test]
    fn a_mailbox_goes_with_the_group_to_its_server() {
        let (one, two) = (Serves::new(), Serves::new());
        let mail = Watched::new();
        assert_eq!(mail.0.link(), Link::default());
        mail.want(one.address(), 1);
        assert_eq!(mail.until(|l| l.connected), Link { connected: true, ..Link::default() });
        // The same once more is nothing new.
        mail.want(one.address(), 1);
        assert!(mail.0.link().connected);
        // One that does not answer: the person sees why, and no other server is
        // tried in its place.
        mail.want(Address::typed("127.0.0.1:1").unwrap(), 2);
        let link = mail.until(|l| l.error.is_some());
        assert_eq!((link.connected, link.error.unwrap().code.as_str()), (false, "server/unreachable"));
        mail.want(two.address(), 3);
        mail.until(|l| l.connected);
        // A phone off the screen keeps no connection.
        mail.0.quiet(true);
        assert_eq!(mail.0.link(), Link::default());
        mail.0.quiet(false);
        mail.until(|l| l.connected);
        mail.0.close();
        assert_eq!(mail.0.link(), Link::default(), "nothing is wanted any more");
    }

    /// Waits until the mailbox of `secret` at `server` is closed, and has a
    /// neighbour that knows nothing of it put something there.
    #[track_caller]
    fn closed(server: &Serves, secret: u8, to: &Putter) {
        // It is closed already, or the end of the answer says when.
        match live(&server.client(), &own(secret)) {
            Err(f) => assert_eq!(f.code, "mailbox/closed"),
            Ok(live) => {
                let end = Instant::now() + LONG;
                while live.take().end.is_none() {
                    assert!(Instant::now() < end, "it stays open");
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
        }
        let refused = server.client().put(to, 3600, &[7; UNIT]).unwrap_err();
        // The server tells nobody but the owner that the mailbox was there.
        assert_eq!(refused.code, "access/refused");
    }

    /// A neighbour that did not hear yet that the group has another server is
    /// refused at the one before, and does not hear that its text lies there. So
    /// it is when this device leaves the group. One that only stops keeps its
    /// mailbox.
    #[test]
    fn a_mailbox_that_nobody_looks_into_takes_nothing() {
        let (one, two) = (Serves::new(), Serves::new());
        let mail = Watched::new();
        let neighbour = |s: &Serves, secret| own(secret).putter(&s.client().open(&own(secret)).unwrap());
        mail.want(one.address(), 1);
        mail.until(|l| l.connected);
        let to = neighbour(&one, 1);
        assert!(one.client().put(&to, 3600, &[7; UNIT]).unwrap());
        // It stays while the next server does not answer.
        mail.want(Address::typed("127.0.0.1:1").unwrap(), 2);
        mail.until(|l| l.error.is_some());
        assert!(one.client().put(&to, 3600, &[7; UNIT]).is_ok());
        mail.want(two.address(), 3);
        mail.until(|l| l.connected);
        closed(&one, 1, &to);

        let to = neighbour(&two, 3);
        mail.0.close();
        assert!(two.client().put(&to, 3600, &[7; UNIT]).is_ok());
        mail.0.over();
        closed(&two, 3, &to);
    }
}
