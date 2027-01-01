// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The device's mailbox at the server of its group (docs/bus-group.md, "The
//! server of the group"): it stays open there while this device uses the way over
//! the internet. The core gets from here what comes out of it, and gives what
//! goes into those of the others.

use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use cbb_api::v1::{self as api, response::Result as R};
use cbb_core::bus::away::Away;
use cbb_core::bus::card::Card;
use cbb_core::bus::limits;
use cbb_core::bus::mail::{self, Came};
use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::answer::Failure;
use cbb_core::mailbox::ask::Owner;
use cbb_core::mailbox::names::{Name, Token};
use cbb_core::mailbox::tiers::Tier;

use super::posts::Posts;
use super::running::Waker;
use super::{Cpb, bus_error, lock};
use crate::error;
use crate::mailbox::app::{App, Out};
use crate::mailbox::{Client, Clients, Keeper, News, Start, api_error};
use crate::{Answer, Log};

/// What the group wants of its server.
#[derive(Clone, Default)]
pub struct Want {
    /// The mailbox that is open: None while the way is off, or before this device
    /// heard of the server.
    mailbox: Option<(Address, Owner)>,
    /// The door of an invitation.
    door: Option<(Address, Owner)>,
    /// The doors to close, with the secrets by which the core knows them.
    left: Vec<(Address, Token)>,
}

impl Want {
    pub fn of(away: &Away) -> Want {
        let own = |(server, secret): (&Address, Token)| (server.clone(), Owner::new(secret));
        Want {
            mailbox: away.mailbox().map(own),
            door: away.door().map(|(server, secret)| own((server, secret.clone()))),
            left: away.left().to_vec(),
        }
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
    /// Whether that one was ever open, and since when it is wanted.
    met: bool,
    since: Option<Instant>,
    /// Those before it: this device looks into them no more, and closes them.
    former: Vec<(Address, Owner)>,
    at: Option<At>,
    /// The door of an invitation, beside the mailbox.
    door: Option<At>,
    /// Who waits for the first word of the server about the door of this name.
    asks: Option<(Name, Sender<Result<Tier, api::Error>>)>,
    /// The names of the doors that are being closed.
    closing: Vec<Name>,
    opened: u64,
    /// This device is not on the network now: a phone whose app is not on
    /// the screen.
    quiet: bool,
}

impl State {
    fn wants(&mut self, want: Want) {
        if let Some(new) = &want.mailbox {
            let other = |m: &(Address, Owner)| m.0 != new.0 || m.1.name() != new.1.name();
            if self.last.as_ref().is_none_or(other) {
                (self.met, self.since) = (false, Some(Instant::now()));
            }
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
    /// No connection to this server ever came about, for long enough to say so.
    pub never: bool,
}

/// So long a new device tries the server of its invitation before its person hears
/// that nobody answers there.
const PATIENCE: Duration = Duration::from_secs(15);

/// The server says about a new door sooner than that, or that it does not answer.
const ANSWERS: Duration = Duration::from_secs(60);

struct Shared {
    state: Mutex<State>,
    /// The mailbox, the posts and every other request share the connections.
    clients: Clients,
    posts: Posts,
    /// The requests that the app sends, where this device has no sockets.
    app: Option<Arc<App>>,
    /// The app has something new to show.
    changed: Box<dyn Fn() + Send + Sync>,
    log: Log,
}

/// The mailbox of this device.
pub struct Mail(Arc<Shared>);

impl Mail {
    /// None is open before [`Mail::want`]. `changed` runs when
    /// [`Mail::link`] answers something else, on a thread of the mailbox too. With `out`
    /// the app sends all requests.
    pub fn new(changed: Box<dyn Fn() + Send + Sync>, log: Log, out: Option<Out>) -> Mail {
        let app = out.map(App::new);
        let clients = app.clone().map_or_else(Clients::default, Clients::over);
        let posts = Posts::new(clients.clone(), log.clone());
        Mail(Arc::new(Shared { state: Mutex::default(), clients, posts, app, changed, log }))
    }

    /// The requests that the app sends, if it does.
    pub fn app(&self) -> Option<&Arc<App>> {
        self.0.app.as_ref()
    }

    /// The switch or the server changed.
    pub fn want(&self, want: Want) {
        self.settle(|s| s.wants(want));
        self.0.close_doors();
    }

    /// What the door of `secret` takes, once the server opened it: without the server
    /// nobody could come.
    pub fn opens(&self, secret: Token) -> Result<Tier, api::Error> {
        let name = Owner::new(secret).name();
        let (tell, told) = channel();
        {
            let mut s = lock(&self.0.state);
            match s.door.as_ref().filter(|at| at.owner.name() == name) {
                Some(At { tier: Some(tier), .. }) => return Ok(*tier),
                Some(At { error: Some(e), .. }) => return Err(e.clone()),
                _ => s.asks = Some((name, tell)),
            }
        }
        told.recv_timeout(ANSWERS).unwrap_or_else(|_| Err(api_error(&Failure::stopped())))
    }

    /// This device leaves the network, or is back on it.
    pub fn quiet(&self, quiet: bool) {
        self.settle(|s| s.quiet = quiet);
        if quiet {
            self.0.posts.cut();
        } else {
            self.0.close_doors();
        }
    }

    /// The requests to a service at `at`.
    pub fn client(&self, at: &Address) -> Client {
        self.0.clients.to(at)
    }

    /// This device is on another network, or it slept. Off the network nothing goes
    /// out, whatever is still open.
    pub fn moved(&self) {
        let s = lock(&self.0.state);
        if s.at.is_some() || s.door.is_some() {
            drop(s);
            self.0.clients.changed();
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
        let mut doors = {
            let s = lock(&self.0.state);
            let left = s.want.left.iter().map(|(at, secret)| (at.clone(), Owner::new(secret.clone())));
            left.chain(s.want.door.clone()).collect()
        };
        self.ends();
        let mut s = lock(&self.0.state);
        let mut mailboxes = core::mem::take(&mut s.former);
        mailboxes.extend(s.last.take());
        mailboxes.append(&mut doors);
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
            (s.at.take(), s.door.take())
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
            never: at.error.is_some() && !s.met && s.since.is_some_and(|t| t.elapsed() >= PATIENCE),
        }
    }

    fn settle(&self, change: impl FnOnce(&mut State)) {
        let old = {
            let mut s = lock(&self.0.state);
            change(&mut s);
            self.0.settle(&mut s)
        };
        old.into_iter().for_each(end);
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
        self.0.erase(false, number);
    }

    fn took_door(&mut self, number: u64) {
        self.0.erase(true, number);
    }
}

/// Ends a mailbox's connection on a thread of its own: its news may be on
/// their way here, and the group's thread does not wait for them.
fn end(at: At) {
    // Without a thread the keeper is dropped here all the same.
    let _ = std::thread::Builder::new().name("mailbox-end".into()).spawn(move || drop(at));
}

fn is(at: &At, (server, owner): &(Address, Owner)) -> bool {
    at.address == *server && at.owner.name() == owner.name()
}

impl Shared {
    /// Opens the mailbox that the group wants, and the door of its invitation,
    /// unless they are open. Returns those that are over.
    fn settle(self: &Arc<Self>, s: &mut State) -> Vec<At> {
        let open = |at: &Option<At>, want: &Option<(Address, Owner)>| match (at, want) {
            (Some(at), Some(want)) => is(at, want),
            (None, None) => true,
            _ => false,
        };
        let mut over = Vec::new();
        let want = s.want.mailbox.clone().filter(|_| !s.quiet);
        if !open(&s.at, &want) {
            let old = s.at.take();
            if old.as_ref().is_some_and(|at| at.connected) {
                self.posts.tell(Came::Closed);
            }
            if let Some((server, _)) = &want {
                (self.log)(&cbb_core::said!("the mailbox of this device is at the server {server}"));
            }
            s.at = want.map(|(server, owner)| self.open(s, server, owner));
            over.extend(old);
        }
        let want = s.want.door.clone().filter(|_| !s.quiet);
        if !open(&s.door, &want) {
            over.extend(s.door.take());
            s.door = want.map(|(server, owner)| self.open(s, server, owner));
        }
        over
    }

    /// Closes the doors that nobody may come to any more, and tells the core which
    /// ones are. What fails is tried again once the mailbox is open anew.
    fn close_doors(self: &Arc<Self>) {
        let left: Vec<(Address, Token, Name)> = {
            let mut s = lock(&self.state);
            if s.quiet || s.want.mailbox.is_none() {
                return;
            }
            let named = s.want.left.iter().map(|(at, t)| (at.clone(), t.clone(), Owner::new(t.clone()).name()));
            let left: Vec<_> = named.filter(|(.., name)| !s.closing.contains(name)).collect();
            s.closing.extend(left.iter().map(|(.., name)| *name));
            left
        };
        for (at, secret, name) in left {
            let me = self.clone();
            self.posts.close(&at, &Owner::new(secret.clone()), move |closed| {
                lock(&me.state).closing.retain(|n| *n != name);
                if closed {
                    me.posts.tell(Came::Shut(secret));
                }
            });
        }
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
        At { address, owner, tier: None, _keeper: keeper, number, connected: false, error }
    }

    /// News of the opening `number`, on its keeper's thread.
    fn hear(self: &Arc<Self>, number: u64, news: News) {
        let here = matches!(news, News::Here);
        {
            let mut state = lock(&self.state);
            let s = &mut *state;
            if let Some(door) = s.door.as_mut().filter(|at| at.number == number) {
                let first = match &news {
                    News::Open(tier) => Some(Ok(*tier)),
                    News::Gone(f) => Some(Err(api_error(f))),
                    _ => None,
                };
                let name = door.owner.name();
                if let Some((first, (_, asks))) = first.zip(s.asks.take_if(|(n, _)| *n == name)) {
                    // Who asked may wait no more.
                    let _ = asks.send(first);
                }
                match news {
                    News::Open(tier) => (door.tier, door.error) = (Some(tier), None),
                    News::Unit(number, unit) => self.posts.tell(Came::Door(number, unit)),
                    News::Here => door.connected = true,
                    News::All => {}
                    News::Gone(f) => {
                        (door.connected, door.error) = (false, Some(api_error(&f)));
                        (self.log)(&cbb_core::said!("the door of the invitation: {f}"));
                    }
                }
                return;
            }
            let Some(at) = s.at.as_mut().filter(|at| at.number == number) else { return };
            match news {
                News::Open(tier) => {
                    at.tier = Some(tier);
                    let former = core::mem::take(&mut s.former);
                    return self.shut(former);
                }
                News::Here => {
                    (at.connected, at.error) = (true, None);
                    s.met = true;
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
        if here {
            self.close_doors();
        }
        (self.changed)();
    }

    /// Closes mailboxes that this device had, once: who does not know yet that it
    /// moved hears that nothing is taken there.
    fn shut(&self, mailboxes: Vec<(Address, Owner)>) {
        mailboxes.into_iter().for_each(|(at, owner)| self.posts.close(&at, &owner, drop));
    }

    /// The server erases what this device has, up to this number, in its mailbox or
    /// behind the door.
    fn erase(&self, door: bool, number: u64) {
        let s = lock(&self.state);
        let at = if door { &s.door } else { &s.at }.as_ref().map(|at| (at.address.clone(), at.owner.clone()));
        drop(s);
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

pub(super) fn agreed(consent: bool) -> Result<(), api::Error> {
    if consent { Ok(()) } else { Err(error::refused("away/consent", "Agree to reach a server on the internet first.")) }
}

// Windows runs no server.
#[cfg(all(test, not(windows)))]
mod tests {
    use std::sync::Condvar;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

    use cbb_core::mailbox::ask::Putter;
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
            Watched(Mail::new(Box::new(changed), Arc::new(|_| ()), None), news)
        }

        fn want(&self, server: Address, secret: u8) {
            self.0.want(Want { mailbox: Some((server, own(secret))), ..Want::default() });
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

    /// A server that hangs up at once, and how often one connected to it.
    fn hangs_up() -> (Address, Arc<AtomicUsize>) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = Address::typed(&l.local_addr().unwrap().to_string()).unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let n = calls.clone();
        std::thread::spawn(move || {
            while l.accept().is_ok() {
                n.fetch_add(1, SeqCst);
            }
        });
        (address, calls)
    }

    fn comes_to(calls: &AtomicUsize, n: usize) {
        let end = Instant::now() + LONG;
        while calls.load(SeqCst) < n {
            assert!(Instant::now() < end, "it never connects");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// A device that is off the network, or has no mailbox, stays silent when its
    /// network changes.
    #[test]
    fn another_network_wakes_nobody_who_is_off() {
        let (address, calls) = hangs_up();
        let mail = Mail::new(Box::new(|| ()), Arc::new(|_: &str| ()), None);
        let silent = || {
            let before = calls.load(SeqCst);
            for _ in 0..3 {
                mail.moved();
                std::thread::sleep(Duration::from_millis(500));
            }
            assert_eq!(calls.load(SeqCst), before);
        };
        silent();
        mail.want(Want { mailbox: Some((address, own(7))), ..Want::default() });
        comes_to(&calls, 1);
        mail.quiet(true);
        silent();
        mail.quiet(false);
        mail.want(Want::default());
        std::thread::sleep(Duration::from_millis(1500));
        silent();
        mail.close();
    }

    /// The door of an invitation is open also where no mailbox is, and whoever comes
    /// must find it on the other network too.
    #[test]
    fn another_network_wakes_the_door_alone() {
        let (address, calls) = hangs_up();
        let mail = Mail::new(Box::new(|| ()), Arc::new(|_: &str| ()), None);
        mail.want(Want { door: Some((address, own(8))), ..Want::default() });
        // The next wait is 4 seconds long.
        comes_to(&calls, 3);
        std::thread::sleep(Duration::from_millis(200));
        let from = Instant::now();
        mail.moved();
        comes_to(&calls, 4);
        assert!(from.elapsed() < Duration::from_millis(2500), "{:?}", from.elapsed());
        mail.close();
    }
}
