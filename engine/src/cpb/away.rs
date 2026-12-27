// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The device's mailbox at a hub of its group (docs/bus-group.md, "The
//! hub"): it stays open at one hub while this device uses the way over the
//! internet, and moves on to the next one when that hub does not answer. The
//! core gets from here what comes out of it, and gives what goes into those of
//! the others.

use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use cbb_api::v1::{self as api, command_send, response::Result as R};
use cbb_core::bus::DeviceId;
use cbb_core::bus::away::{Away, Hub};
use cbb_core::bus::card::Card;
use cbb_core::bus::limits;
use cbb_core::bus::mail::{self, Came};
use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::ask::Owner;
use cbb_core::mailbox::names::Token;
use cbb_core::mailbox::tiers::Tier;

use super::posts::Posts;
use super::running::Waker;
use super::{Command, Cpb, args, bus_error, lock};
use crate::error::{self, not_written};
use crate::mailbox::{Keeper, News, Start, api_error};
use crate::{Answer, Log};

/// How long a hub may be out of reach before the next one gets its turn.
const PATIENCE: Duration = Duration::from_secs(60);

/// What the group says of the way over the internet.
#[derive(Clone, Default)]
pub struct Want {
    /// The secret of the mailbox; None while the way is off.
    secret: Option<Token>,
    /// The hubs, this device itself first.
    hubs: Vec<(DeviceId, Hub)>,
}

impl Want {
    pub fn of(away: &Away, me: Option<DeviceId>) -> Want {
        let own = me.zip(away.says().cloned());
        let others = away.hubs().map(|(d, h)| (d, h.clone()));
        Want { secret: away.secret().cloned(), hubs: own.into_iter().chain(others).collect() }
    }
}

/// The mailbox at one hub.
struct At {
    hub: DeviceId,
    address: Address,
    /// The same for the other devices.
    says: Address,
    owner: Owner,
    /// What the server takes, as it said at the last opening.
    tier: Option<Tier>,
    /// The entry that the next opening shows.
    entry: Arc<Mutex<Token>>,
    /// None when the system gave no thread for it.
    keeper: Option<Keeper>,
    /// Which opening this is: news of an older one say nothing.
    number: u64,
    connected: bool,
    error: Option<api::Error>,
    /// Since when it has been out of reach.
    since: Option<Instant>,
}

#[derive(Default)]
struct State {
    want: Want,
    /// Where the server of this device itself is, when it is a hub: its
    /// public address may not lead back to it.
    own: Option<Address>,
    at: Option<At>,
    opened: u64,
    /// This device is not on the network now: a phone whose app is not on
    /// the screen.
    quiet: bool,
}

/// What the app shows of the mailbox.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Link {
    pub hub: Option<DeviceId>,
    /// `host:port` of the hub.
    pub address: String,
    pub connected: bool,
    /// The longest text that goes over the server; 0 without a limit.
    pub most_text: u64,
    /// Why the last connection ended, or none came about.
    pub error: Option<api::Error>,
}

struct Shared {
    state: Mutex<State>,
    posts: Posts,
    /// The app has something new to show.
    changed: Box<dyn Fn() + Send + Sync>,
    log: Log,
    patience: Duration,
}

/// The mailbox of this device.
pub struct Mail(Arc<Shared>);

impl Mail {
    /// None is open before [`Mail::want`]. `changed` runs when
    /// [`Mail::link`] answers something else, on a thread of the mailbox too.
    pub fn new(changed: Box<dyn Fn() + Send + Sync>, log: Log) -> Mail {
        Mail::with(changed, log, PATIENCE)
    }

    fn with(changed: Box<dyn Fn() + Send + Sync>, log: Log, patience: Duration) -> Mail {
        Mail(Arc::new(Shared { state: Mutex::default(), posts: Posts::new(log.clone()), changed, log, patience }))
    }

    /// The switch, the hubs or the entry changed.
    pub fn want(&self, want: Want) {
        self.settle(|s| s.want = want);
    }

    /// Where this device reaches its own server, which has just started or
    /// taken another entry.
    pub fn own(&self, own: Option<Address>) {
        self.settle(|s| {
            // Its mailbox need not wait for its next try.
            if let Some(at) = s.at.as_ref().filter(|at| !at.connected && s.own == own) {
                at.keeper.iter().for_each(Keeper::again);
            }
            s.own = own;
        });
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
        if let Some((says, tier)) = s.at.as_ref().filter(|at| at.connected).and_then(|at| Some((&at.says, at.tier?))) {
            self.0.posts.tell(Came::Open(says.clone(), tier));
        }
        Box::new(Carrier(self.0.clone()))
    }

    /// The end, with the connection.
    pub fn close(&self) {
        let at = {
            let mut s = lock(&self.0.state);
            s.want = Want::default();
            s.at.take()
        };
        drop(at);
        self.0.posts.cut();
    }

    pub fn link(&self) -> Link {
        let s = lock(&self.0.state);
        let Some(at) = &s.at else { return Link::default() };
        let hub = s.want.hubs.iter().find(|(d, _)| *d == at.hub);
        Link {
            hub: Some(at.hub),
            address: hub.map_or_else(String::new, |(_, h)| h.address.to_string()),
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
        let at = lock(&self.0.state).nearest(&to.address);
        self.0.posts.post(at, token, to, life, units);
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

impl State {
    /// Where the server of the hub is for this device.
    fn address(&self, hub: DeviceId, says: &Hub) -> Address {
        let own = self.want.hubs.first().is_some_and(|(d, _)| *d == hub).then_some(self.own.as_ref()).flatten();
        own.unwrap_or(&says.address).clone()
    }

    /// The server at `address`, where this device reaches it: its own one is
    /// here.
    fn nearest(&self, address: &Address) -> Address {
        let here = self.want.hubs.iter().find(|(_, h)| h.address == *address);
        here.map_or_else(|| address.clone(), |(d, h)| self.address(*d, h))
    }
}

impl Shared {
    /// Opens the mailbox where the group wants it, unless it is there.
    /// Returns the one that is over.
    fn settle(self: &Arc<Self>, s: &mut State) -> Option<At> {
        if s.quiet || s.want.secret.is_none() {
            return self.over(s);
        }
        let now = s.at.as_ref().and_then(|at| s.want.hubs.iter().find(|(d, _)| *d == at.hub));
        let now = now.map(|(d, h)| (s.address(*d, h), h.address.clone(), h.entry.clone()));
        if let Some((at, (address, says, entry))) = s.at.as_ref().zip(now)
            && (&at.address, &at.says) == (&address, &says)
        {
            let new = core::mem::replace(&mut *lock(&at.entry), entry.clone()) != entry;
            // A mailbox that is open stays so with the old entry.
            if new && !at.connected {
                at.keeper.iter().for_each(Keeper::again);
            }
            return None;
        }
        let old = self.over(s);
        s.at = s.want.hubs.first().cloned().and_then(|(d, h)| self.open(s, d, &h));
        old
    }

    /// The mailbox that was open is over.
    fn over(&self, s: &mut State) -> Option<At> {
        let old = s.at.take();
        if old.as_ref().is_some_and(|at| at.connected) {
            self.posts.tell(Came::Closed);
        }
        old
    }

    fn open(self: &Arc<Self>, s: &mut State, hub: DeviceId, says: &Hub) -> Option<At> {
        let secret = s.want.secret.clone()?;
        s.opened = s.opened.wrapping_add(1);
        let number = s.opened;
        let (address, owner) = (s.address(hub, says), Owner::new(secret));
        let entry = Arc::new(Mutex::new(says.entry.clone()));
        let shows = entry.clone();
        let me: Weak<Shared> = Arc::downgrade(self);
        let start = Start {
            server: address.clone(),
            owner: owner.clone(),
            entry: Box::new(move || Some(lock(&shows).clone())),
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
        (self.log)(&cbb_core::said!("the mailbox of this device is at the hub {hub:?}"));
        let (says, since) = (says.address.clone(), Some(Instant::now()));
        let tier = None;
        Some(At { hub, address, says, owner, tier, entry, keeper, number, connected: false, error, since })
    }

    /// News of the opening `number`, on its keeper's thread.
    fn hear(self: &Arc<Self>, number: u64, news: News) {
        let old = {
            let mut s = lock(&self.state);
            let Some(at) = s.at.as_mut().filter(|at| at.number == number) else { return };
            match news {
                News::Open(tier) => return at.tier = Some(tier),
                News::Here => {
                    (at.connected, at.error, at.since) = (true, None, None);
                    // The mailbox was opened just before.
                    if let Some(tier) = at.tier {
                        self.posts.tell(Came::Open(at.says.clone(), tier));
                    }
                    None
                }
                News::Unit(number, unit) => return self.posts.tell(Came::Unit(number, unit)),
                News::All => return self.posts.tell(Came::All),
                News::Gone(f) => {
                    if core::mem::take(&mut at.connected) {
                        self.posts.tell(Came::Closed);
                    }
                    at.error = Some(api_error(&f));
                    let since = *at.since.get_or_insert_with(Instant::now);
                    let hub = at.hub;
                    if since.elapsed() < self.patience { None } else { self.next(&mut s, hub) }
                }
            }
        };
        end(old);
        (self.changed)();
    }

    /// The server erases what this device has, up to this number.
    fn erase(&self, number: u64) {
        let at = lock(&self.state).at.as_ref().map(|at| (at.address.clone(), at.owner.clone()));
        // Without one it comes once more, and is erased then.
        if let Some((at, owner)) = at {
            self.posts.erase(at, owner, number);
        }
    }

    /// The turn of the hub after `hub`, when there is another one.
    fn next(self: &Arc<Self>, s: &mut State, hub: DeviceId) -> Option<At> {
        let at = s.want.hubs.iter().position(|(d, _)| *d == hub)?;
        let next = s.want.hubs.iter().cycle().nth(at.wrapping_add(1)).filter(|(d, _)| *d != hub).cloned();
        let (d, h) = next?;
        let old = self.over(s);
        s.at = self.open(s, d, &h);
        old
    }
}

impl Cpb {
    /// How the way over the internet stands.
    pub(super) fn away(&self) -> Answer {
        let s = &self.inner;
        let link = s.mail.link();
        let hub = link.hub;
        let (on, serving, hub) =
            s.ask(move |m, _, names| (m.away().on(), m.away().says().is_some(), hub.map(|d| names.device(d))))?;
        let said =
            |e: Option<api::Error>| e.map(|e| (e.message, format!("{}: {}", e.code, e.details))).unwrap_or_default();
        let (error, detail) = said(s.place.hub_error());
        let relay = hub.is_some().then(|| {
            let (error, detail) = said(link.error);
            api::Endpoint {
                endpoint: link.address,
                connected: link.connected,
                most_text: link.most_text,
                error,
                detail,
                ..Default::default()
            }
        });
        Ok(R::Away(api::Away { on, hub, relay, serving, error, detail, ..Default::default() }))
    }

    pub(super) fn internet(&self, a: &api::AwaySet) -> Answer {
        let s = &self.inner;
        s.group()?;
        if a.on && !a.consent {
            return Err(error::refused("away/consent", "Agree to reach a server on the internet first."));
        }
        let on = a.on;
        s.ask(move |m, now, _| m.internet(now, on))?.map_err(|e| bus_error(&e))?;
        s.hub();
        self.away()
    }

    /// Refused when `device`, or this one where it is empty, is the only hub
    /// that this device knows of: a person has to say that it ends all the
    /// same.
    pub fn not_the_last_hub(&self, device: &[u8]) -> Result<(), api::Error> {
        let named = DeviceId::from_reference(device);
        let last = self.inner.ask(move |m, _, _| {
            let me = m.standing().me;
            let own = me.filter(|_| m.away().entry().is_some());
            let mut hubs = own.into_iter().chain(m.away().hubs().map(|(d, _)| d));
            let first = hubs.next();
            first.is_some() && first == named.or(me) && hubs.next().is_none()
        })?;
        if !last {
            return Ok(());
        }
        let why = "The group has no other hub: devices that connect over the internet stop syncing until there is one.";
        Err(error::refused("hub/last", why))
    }

    /// Makes a computer a hub, or ends that: this one, or another one by a
    /// command.
    pub(super) fn serve(&self, a: &api::AwayServe) -> Answer {
        let s = &self.inner;
        s.group()?;
        let hides = a.vless_on || a.vless_off;
        if hides || a.forward_only || !a.forwarder.is_empty() || !a.forwarder_key.is_empty() {
            return Err(not_written("a hub that hides what it is"));
        }
        if !a.on && !a.force {
            self.not_the_last_hub(&a.device)?;
        }
        let me = s.ask(|m, _, _| m.standing().me)?;
        if a.device.is_empty() || DeviceId::from_reference(&a.device).is_some_and(|d| me == Some(d)) {
            s.place.serve(a)?;
            s.hub();
            return self.away();
        }
        if !a.addrs.is_empty() || a.port != 0 {
            return Err(args("Another computer knows its address itself: set it there."));
        }
        let command = Command::Relay(command_send::Relay { on: a.on });
        self.command(api::CommandSend { device: a.device.clone(), command: Some(command) })
    }
}

// Windows runs no server.
#[cfg(all(test, not(windows)))]
mod tests {
    use std::path::PathBuf;
    use std::sync::Condvar;

    use cbb_core::mailbox::names::hash;
    use cbb_mailbox::boxes::Openers;
    use cbb_mailbox::limits::{Tier, Times, Totals};
    use cbb_mailbox::server::{Config, Front, Server};
    use cbb_mailbox::tls::Keys;

    use super::*;

    const LONG: Duration = Duration::from_secs(60);

    fn token(n: u8) -> Token {
        Token::new([n; 32])
    }

    /// The server of a hub, with the entry of `n` bytes.
    struct Serves(Server, PathBuf);

    impl Serves {
        fn new(n: u8) -> Serves {
            let dir = std::env::temp_dir().join(format!("cbb-away-{}-{n}", std::process::id()));
            let dir = dir.join(cbb_core::bytes::hex(&cbb_core::bytes::random_bytes::<8>()));
            let server = Server::start(Config {
                listen: ([127, 0, 0, 1], 0).into(),
                dir: dir.clone(),
                front: Front::Tls(Keys::Own),
                paths: Vec::new(),
                openers: Openers::Group(hash(&token(n))),
                tiers: vec![Tier::HUB],
                totals: Totals::HUB,
                times: Times::PAGE,
                debug: true,
                clock: Arc::new(cbb_mailbox::clock::System),
                log: Arc::new(|_| ()),
            });
            Serves(server.unwrap(), dir)
        }

        fn hub(&self, n: u8) -> Hub {
            Hub { address: Address { key: self.0.key(), ..nowhere(self.0.port()).address }, entry: token(n) }
        }
    }

    impl Drop for Serves {
        fn drop(&mut self) {
            self.0.stop();
            let _ = std::fs::remove_dir_all(&self.1);
        }
    }

    fn nowhere(port: u16) -> Hub {
        Hub { address: Address::typed(&format!("127.0.0.1:{port}")).unwrap(), entry: token(9) }
    }

    const fn device(n: u8) -> DeviceId {
        DeviceId([n; 32])
    }

    /// A mailbox, whose news wake the test.
    struct Watched(Mail, Arc<(Mutex<u64>, Condvar)>);

    impl Watched {
        fn new(patience: Duration) -> Watched {
            let news = Arc::new((Mutex::new(0), Condvar::new()));
            let tell = news.clone();
            let changed = move || {
                *lock(&tell.0) += 1;
                tell.1.notify_all();
            };
            Watched(Mail::with(Box::new(changed), Arc::new(|_| ()), patience), news)
        }

        fn want(&self, hubs: &[(DeviceId, Hub)]) {
            self.0.want(Want { secret: Some(token(1)), hubs: hubs.to_vec() });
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
    fn a_hub_out_of_reach_gives_the_turn_to_the_next_one() {
        let good = Serves::new(2);
        let hubs = [(device(1), nowhere(1)), (device(2), good.hub(2))];
        let mail = Watched::new(Duration::ZERO);
        mail.want(&hubs);
        let link = mail.until(|l| l.connected);
        assert_eq!((link.hub, link.address), (Some(device(2)), good.hub(2).address.to_string()));
        // It stays there although the first one of the list is another.
        mail.want(&hubs);
        assert!(mail.0.link().connected);
        // That one goes from the list: the first one gets its turn, and with
        // nobody after it this device goes on trying there.
        mail.want(&hubs[..1]);
        let link = mail.until(|l| l.error.is_some());
        assert_eq!((link.hub, link.connected), (Some(device(1)), false));
        mail.want(&[]);
        assert_eq!(mail.0.link(), Link::default());
    }

    #[test]
    fn a_hub_is_given_time_before_the_next_one() {
        let good = Serves::new(2);
        let mail = Watched::new(LONG);
        mail.want(&[(device(1), nowhere(1)), (device(2), good.hub(2))]);
        assert_eq!(mail.until(|l| l.error.is_some()).hub, Some(device(1)));
    }

    #[test]
    fn a_new_entry_opens_where_the_old_one_does_not() {
        let good = Serves::new(3);
        let mail = Watched::new(LONG);
        let old = Hub { entry: token(2), ..good.hub(3) };
        mail.want(&[(device(1), old.clone())]);
        assert_eq!(mail.until(|l| l.error.is_some()).error.unwrap().code, "access/entry");
        mail.want(&[(device(1), good.hub(3))]);
        mail.until(|l| l.connected);
        // An open one stays open, whatever the entry of a next opening is.
        mail.want(&[(device(1), old)]);
        assert!(mail.0.link().connected);
        mail.0.quiet(true);
        assert_eq!(mail.0.link(), Link::default());
        mail.0.close();
        mail.0.quiet(false);
        assert_eq!(mail.0.link(), Link::default(), "nothing is wanted any more");
    }

    #[test]
    fn a_hub_reaches_its_own_server_here() {
        let good = Serves::new(2);
        let public = Hub { address: nowhere(1).address, ..good.hub(2) };
        let mail = Watched::new(LONG);
        mail.0.own(Some(good.hub(2).address));
        mail.want(&[(device(1), public.clone())]);
        assert_eq!(mail.until(|l| l.connected).address, public.address.to_string());
    }
}
