// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A device of a group on the local network (docs/bus.md, "Finding each
//! other"): its port, its announcement and the search for the others, in the
//! networks it is told of. The service says which those are on a computer,
//! and cbb-ffi on a phone.

use std::collections::BTreeSet;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use cbb_api::v1 as api;
use cbb_core::bus::group_copy::{Answered, Opens};
use cbb_core::bus::owner::SEED;
use cbb_engine::cpb::lan::{Gate as _, Home, Lan, copies};
use cbb_engine::cpb::moving::{Copies, Found};

pub use crate::discovery::At;
use crate::discovery::{Change, Finder, Says};
pub use crate::networks::{Interface, of_phone};

pub type Log = Arc<dyn Fn(&str) + Send + Sync>;

/// Opens the port of a device, and says so.
fn open(lan: &Lan, port: u16, log: &dyn Fn(&str)) -> Option<u16> {
    match lan.open(port) {
        Ok(p) => {
            log(&cbb_core::said!("devices of the group reach this one at port {}", p));
            Some(p)
        }
        Err(e) => {
            log(&cbb_core::said!("no port for the group: {}", e));
            None
        }
    }
}

/// Where a new device reaches this one, which is in the networks `at`, the best
/// address first; it opens `port` or another one for that.
pub fn reached(lan: &Lan, at: &[Interface], port: u16, log: &dyn Fn(&str)) -> Vec<SocketAddr> {
    let mut ips: Vec<IpAddr> = at.iter().flat_map(|f| f.prefixes.iter().map(|(ip, _)| *ip)).collect();
    // A link-local address means nothing to another device without its
    // interface.
    ips.retain(|ip| !matches!(ip, IpAddr::V6(a) if a.is_unicast_link_local()));
    ips.sort_by_key(|ip| match ip {
        IpAddr::V4(a) => u8::from(a.is_link_local()) * 2,
        IpAddr::V6(_) => 1,
    });
    if ips.is_empty() {
        return Vec::new();
    }
    let port = lan.port().or_else(|| open(lan, port, log));
    port.map(|p| ips.into_iter().map(|ip| SocketAddr::new(ip, p)).collect()).unwrap_or_default()
}

pub struct Nearby {
    lan: Lan,
    /// None where this device neither searches nor announces itself.
    finder: Option<Finder>,
    log: Log,
    at: At,
    /// This device is in no group yet and says so: under this name nothing
    /// else.
    new: Arc<AtomicBool>,
}

impl Nearby {
    /// A device that is nowhere yet.
    pub fn new(lan: Lan, mdns: bool, log: Log) -> Nearby {
        let say = log.clone();
        let (marks, new) = (lan.clone(), Arc::new(AtomicBool::new(lan.is_new())));
        let is_new = new.clone();
        let marker = move |place: &_| {
            if is_new.load(Ordering::SeqCst) {
                return Some(((0, 0), Says::New));
            }
            marks.marks(place).map(|(of, marks)| (of, Says::Marks(marks)))
        };
        let finder = mdns.then(|| Finder::new(Box::new(move |l: &str| say(l)), Box::new(marker)));
        Nearby { lan, finder, log, at: At::default(), new }
    }

    /// The device looks for the others and serves them at `at`; without a
    /// network to serve in it opens no port. True when that is new.
    pub fn be(&mut self, mut at: At) -> bool {
        at.port = at.port.filter(|_| !at.serves.is_empty());
        if self.at == at {
            return false;
        }
        self.at = at;
        self.serve();
        self.go();
        true
    }

    /// Searches, and announces this device under another name.
    fn go(&mut self) {
        self.new.store(self.lan.is_new(), Ordering::SeqCst);
        if let Some(f) = &mut self.finder {
            f.go(At { port: self.lan.port(), ..self.at.clone() });
        }
    }

    /// Has the port open, or another one when it is taken, or closed. A
    /// failure is no end: this device may still connect to the others.
    fn serve(&self) {
        let Some(port) = self.at.port else { return self.lan.close_port() };
        if self.lan.port().is_some() {
            return;
        }
        open(&self.lan, port, &*self.log);
    }

    /// Passes on what the search found, waiting for it for `wait` at most.
    pub fn step(&mut self, wait: Duration) {
        if self.new.load(Ordering::SeqCst) != self.lan.is_new() {
            self.go();
        }
        let Some(f) = &mut self.finder else { return std::thread::sleep(wait) };
        match f.next(wait) {
            Some(Change::Found(name, addrs, place, Says::Marks(marks))) => {
                self.lan.announced(&name, &addrs, place, marks);
            }
            Some(Change::Found(name, addrs, _, Says::New)) => self.lan.announced_new(&name, &addrs),
            Some(Change::Lost(name)) => self.lan.lost(&name),
            None => {}
        }
    }

    /// Addresses the device may connect to besides those the search finds.
    pub fn peers(&self, peers: &[SocketAddr]) {
        peers.iter().for_each(|p| self.lan.found(&p.to_string(), &[*p]));
    }
}

/// How long the search for the copies of the group goes on: at least so long,
/// since a newer one may come behind the first, and so long when no other device has
/// one. What this device keeps itself says nothing of the others.
const SHORT: Duration = Duration::from_secs(3);
const LONG: Duration = Duration::from_secs(10);
const STEP: Duration = Duration::from_millis(100);
/// How long it goes on with these answers.
fn lasts(found: &[Found]) -> Duration {
    if found.iter().all(|f| f.own) { LONG } else { SHORT }
}

/// The places asked at most.
const MAX_ASKED: usize = 256;

/// The copies of a group that the devices on the local network keep
/// (docs/bus-owner.md, "The copy of the group"). It asks every device with
/// CBB, of whatever group it is.
pub struct Around {
    /// The networks to look in.
    pub at: Vec<Interface>,
    /// Addresses to ask besides those the search finds.
    pub peers: Vec<SocketAddr>,
    /// Whether to search by mDNS.
    pub mdns: bool,
    /// Which addresses are local ones.
    pub home: Home,
    pub log: Log,
}

/// The answer of one place, None where there was nothing.
type Came = Option<Found>;

impl Around {
    /// Whether `at` is this device itself, whose port is `port`.
    fn is_me(&self, at: SocketAddr, port: Option<u16>) -> bool {
        let ip = at.ip().to_canonical();
        let mine = || self.at.iter().flat_map(|f| &f.prefixes).any(|(own, _)| *own == ip);
        port == Some(at.port()) && (ip.is_loopback() || mine())
    }

    /// Asks the place at `addrs`, on a thread of its own. False when there is
    /// nobody to ask.
    fn ask(&self, addrs: Vec<SocketAddr>, opens: &Arc<Opens>, tell: &Sender<Came>) -> bool {
        let addrs: Vec<_> = addrs.into_iter().filter(|a| self.home.dials(a.ip())).collect();
        if addrs.is_empty() {
            return false;
        }
        let (opens, tell, log) = (opens.clone(), tell.clone(), self.log.clone());
        let asks = move || drop(tell.send(first(&addrs, &opens, &*log)));
        match std::thread::Builder::new().name("cbb-asks".into()).spawn(asks) {
            Ok(_) => true,
            Err(e) => {
                (self.log)(&cbb_core::said!("cannot ask for the copy of the group: {}", e));
                false
            }
        }
    }
}

/// What the first of the addresses of a place that has a copy says. A computer of
/// another group may have one of them too.
fn first(addrs: &[SocketAddr], opens: &Opens, log: &dyn Fn(&str)) -> Came {
    for at in addrs {
        match copies::ask(*at, opens) {
            Ok(None) => {}
            Ok(Some(Answered::Copy { from, state, local, copy })) => {
                return Some(Found { own: false, from, state, local, copy: Some(copy) });
            }
            Ok(Some(Answered::Used)) => {
                return Some(Found { own: false, from: at.to_string(), state: (0, 0), local: None, copy: None });
            }
            Err(e) => log(&cbb_core::said!("no copy of the group from {}: {}", at, e.for_log())),
        }
    }
    None
}

impl Copies for Around {
    fn find(&self, key: &[u8; SEED], own: Option<Found>, lan: Option<&Lan>) -> Result<Vec<Found>, api::Error> {
        let opens = Arc::new(Opens::of(key));
        let (tell, came) = channel();
        let (mut waits, mut asked) = (0, BTreeSet::new());
        // One place says its marks anew now and then, and may have another address by
        // then. This device has nothing to tell itself.
        let mut ask = |addrs: Vec<SocketAddr>| {
            let port = lan.and_then(Lan::port);
            let is_new = |a: &SocketAddr| !self.is_me(*a, port) && asked.len() < MAX_ASKED && asked.insert(*a);
            let new = addrs.into_iter().filter(is_new).collect();
            usize::from(self.ask(new, &opens, &tell))
        };
        let log = self.log.clone();
        // It says nothing of this device.
        let mut finder = self.mdns.then(|| Finder::new(Box::new(move |l: &str| log(l)), Box::new(|_| None)));
        if let Some(f) = &mut finder {
            f.go(At { looks: self.at.clone(), ..At::default() });
        }
        let since = Instant::now();
        let mut found = Vec::from_iter(own);
        loop {
            // The group on this device knows the others long before a new search does.
            let known = lan.map(Lan::places).unwrap_or_default();
            waits += known.into_iter().chain(self.peers.iter().map(|p| vec![*p])).map(&mut ask).sum::<usize>();
            for answer in came.try_iter() {
                waits -= 1;
                found.extend(answer);
            }
            if waits == 0 && (since.elapsed() >= lasts(&found) || finder.is_none()) {
                break;
            }
            let Some(f) = &mut finder else {
                std::thread::sleep(STEP);
                continue;
            };
            if let Some(Change::Found(_, addrs, _, Says::Marks(_))) = f.next(STEP) {
                waits += ask(addrs);
            }
        }
        let others = found.iter().filter(|f| !f.own).count();
        (self.log)(&cbb_core::said!("other devices that know the recovery key: {}", others));
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicUsize;
    use std::time::Instant;

    use cbb_core::bus::group_copy::{Beside, Edition, Held, Recoveries};
    use cbb_core::bus::recognition::{Secret, Shared};
    use cbb_core::bus::settings::Settings;
    use cbb_core::bus::transport::{Door, Transport};
    use cbb_engine::cpb::lan::copies::Gives;
    use cbb_engine::cpb::lan::{Gate, Home};

    use super::*;

    /// Takes everybody, and counts them.
    struct Counts(Arc<AtomicUsize>);

    impl Gate for Counts {
        fn takes(&self, _: SocketAddr, _: SocketAddr) -> bool {
            self.0.fetch_add(1, Ordering::SeqCst);
            true
        }

        fn dials(&self, remote: IpAddr) -> bool {
            Home { cgnat: false }.dials(remote)
        }
    }

    /// The host finds a new device while that one waits for it, and goes there
    /// once a person typed digits. As soon as the device is in the group, it is
    /// one of the others, under another name.
    #[test]
    fn the_host_finds_a_new_device() {
        let at = of_phone();
        if at.is_empty() {
            // Without a private address there is nowhere to announce.
            return;
        }
        let (since, came) = (Instant::now(), Arc::new(AtomicUsize::new(0)));
        let lan = || {
            let clock = Arc::new(move || u64::try_from(since.elapsed().as_millis()).unwrap() + 1);
            let log = Arc::new(|l: &str| println!("{l}"));
            Lan::new(clock, Arc::new(|| {}), Box::new(Counts(came.clone())), log).unwrap()
        };
        let (mut host, mut new) = (lan(), lan());
        let secret = Shared::default();
        secret.lock().know(Some(&Secret::new([1; 32])), None, None);
        host.recognizes(&secret);
        new.recognizes(&Shared::default());
        let log: Log = Arc::new(|l: &str| println!("{l}"));
        let (mut a, mut b) = (Nearby::new(host.clone(), true, log.clone()), Nearby::new(new.clone(), true, log));
        let here = |port| At { looks: at.clone(), serves: at.clone(), port: Some(port) };
        assert!(a.be(here(18_772)) && b.be(here(18_773)));
        let mut until = |what: &str, done: &dyn Fn() -> bool| {
            let end = Instant::now() + Duration::from_secs(30);
            while !done() {
                assert!(Instant::now() < end, "never: {what}");
                a.step(Duration::from_millis(20));
                b.step(Duration::from_millis(20));
            }
        };

        new.door(Door::Open);
        assert!(new.is_new() && !host.is_new());
        host.door(Door::Search);
        until("the host is at the door", &|| new.guests().len() == 1 && host.guests().len() == 1);

        new.door(Door::Closed);
        host.door(Door::Closed);
        let before = came.load(Ordering::SeqCst);
        new.recognizes(&secret);
        assert!(!new.is_new());
        until("they know each other by their marks", &|| came.load(Ordering::SeqCst) > before);
    }

    fn lan() -> Lan {
        let since = Instant::now();
        let clock = Arc::new(move || u64::try_from(since.elapsed().as_millis()).unwrap() + 1);
        let lan = Lan::new(clock, Arc::new(|| {}), Box::new(Home { cgnat: false }), Arc::new(|l| println!("{l}")));
        let mut lan = lan.unwrap();
        lan.recognizes(&Shared::default());
        lan
    }

    /// A device of the group with this recovery key, or of one that used it.
    fn gives(name: &str, key: &[u8; SEED], used: bool) -> Lan {
        let recoveries = Recoveries::new(Some(key));
        let recoveries = if used { recoveries.moved(key, None, None) } else { recoveries };
        let edition = Edition { epoch: 2, state: 3 };
        let copy = Arc::new(Held::new(edition, 5, &Settings::default(), &recoveries, b"the group").unwrap());
        let lan = lan();
        let beside = Beside { name: name.into(), state: (2, 3), settings: Settings::default(), local: None };
        lan.gives(Some(Gives { copy, beside }));
        lan
    }

    fn around(at: Vec<Interface>, peers: Vec<SocketAddr>, mdns: bool) -> Around {
        let log: Log = Arc::new(|l| println!("{l}"));
        Around { at, peers, mdns, home: Home { cgnat: false }, log }
    }

    /// It asks every place that it knows, and one that does not answer keeps
    /// nobody waiting for the others.
    #[test]
    fn it_asks_the_devices_around_for_the_copy_of_the_group() {
        const KEY: [u8; SEED] = [4; SEED];
        let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let there = [gives("one", &KEY, false), gives("two", &KEY, true), gives("three", &[5; SEED], false), lan()];
        let port = |l: &Lan| (std::net::Ipv4Addr::LOCALHOST, l.open(0).unwrap()).into();
        let mut peers: Vec<SocketAddr> = there.iter().map(port).collect();
        peers.push(closed);
        let own = Found { own: true, from: "own".into(), state: (2, 2), local: None, copy: None };
        let since = Instant::now();
        let mut found = around(Vec::new(), peers, false).find(&KEY, Some(own), None).unwrap();
        assert!(since.elapsed() < LONG);
        found.sort_by(|a, b| a.from.cmp(&b.from));
        // One that says only that the key was used gives no name.
        let used = there[1].open(0).unwrap();
        let got: Vec<_> = found.iter().map(|f| (f.from.clone(), f.state, f.copy.is_some())).collect();
        let used = (format!("127.0.0.1:{used}"), (0, 0), false);
        assert_eq!(got, [used, ("one".into(), (2, 3), true), ("own".into(), (2, 2), false)]);
        assert!(around(Vec::new(), Vec::new(), false).find(&KEY, None, None).unwrap().is_empty());
        there.iter().for_each(Lan::close);
    }

    /// It asks the devices that the group on this device knows, without a search, and
    /// not this device: its own answer says nothing of the others.
    #[test]
    fn it_asks_whom_the_group_knows_and_not_itself() {
        const KEY: [u8; SEED] = [9; SEED];
        let (me, other) = (gives("me", &KEY, false), gives("other", &KEY, true));
        let at = |l: &Lan| SocketAddr::from((std::net::Ipv4Addr::LOCALHOST, l.open(0).unwrap()));
        let (mine, theirs) = (at(&me), at(&other));
        me.found("me", &[mine]);
        me.found("other", &[theirs]);
        let own = Found { own: true, from: "me".into(), state: (2, 3), local: None, copy: None };
        let found = around(Vec::new(), vec![mine], false).find(&KEY, Some(own), Some(&me)).unwrap();
        let got: Vec<_> = found.iter().map(|f| (f.own, f.from.clone())).collect();
        assert_eq!(got, [(true, "me".into()), (false, theirs.to_string())]);
        // Another CBB of this computer has another port.
        let here = Interface { index: 1, name: "eth0".into(), prefixes: vec![([192, 168, 0, 2].into(), 24)] };
        let around = around(vec![here], Vec::new(), false);
        let is = |at: &str| around.is_me(at.parse().unwrap(), Some(8_764));
        assert!(is("192.168.0.2:8764") && is("[::ffff:192.168.0.2]:8764") && is("[::1]:8764"));
        assert!(!is("192.168.0.2:8765") && !is("192.168.0.3:8764") && !around.is_me(mine, None));
        [me, other].iter().for_each(Lan::close);
    }

    /// Only an answer of another device makes the search a short one.
    #[test]
    fn an_own_copy_ends_no_search() {
        let of = |own| Found { own, from: "one".into(), state: (2, 3), local: None, copy: None };
        assert_eq!([lasts(&[]), lasts(&[of(true)]), lasts(&[of(true), of(false)])], [LONG, LONG, SHORT]);
    }

    /// A computer of another group at one address of a place hides no copy at the next.
    #[test]
    fn another_group_at_one_address_hides_no_copy() {
        const KEY: [u8; SEED] = [7; SEED];
        let there = [gives("other", &[8; SEED], false), gives("one", &KEY, false)];
        let at = there.each_ref().map(|l| (std::net::Ipv4Addr::LOCALHOST, l.open(0).unwrap()).into());
        let got = first(&at, &Opens::of(&KEY), &|l| println!("{l}"));
        assert_eq!(got.map(|f| f.from).as_deref(), Some("one"));
        there.iter().for_each(Lan::close);
    }

    /// The search finds a device of the group by its announcement, whatever
    /// group that is of.
    #[test]
    fn it_finds_the_devices_of_a_group_it_does_not_know() {
        const KEY: [u8; SEED] = [6; SEED];
        let at = of_phone();
        if at.is_empty() {
            return;
        }
        let mut one = gives("one", &KEY, false);
        let secret = Shared::default();
        secret.lock().know(Some(&Secret::new([1; 32])), None, None);
        one.recognizes(&secret);
        let mut a = Nearby::new(one.clone(), true, Arc::new(|l| println!("{l}")));
        assert!(a.be(At { looks: at.clone(), serves: at.clone(), port: Some(18_774) }));
        let found = std::thread::scope(|s| {
            let looks = s.spawn(|| around(at.clone(), Vec::new(), true).find(&KEY, None, None).unwrap());
            while !looks.is_finished() {
                a.step(Duration::from_millis(20));
            }
            looks.join().unwrap()
        });
        assert_eq!(found.iter().map(|f| f.from.as_str()).collect::<Vec<_>>(), ["one"]);
        one.close();
    }
}
