// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The search and the announcement with sockets of its own.

use std::collections::{BTreeSet, VecDeque};
use std::net::{IpAddr, SocketAddr, SocketAddrV6};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use cbb_core::bus::recognition::Place;
use cbb_core::bytes::{hex, random_bytes};
use mdns_sd::{IfKind, Metrics, Receiver, ScopedIp, ServiceDaemon, ServiceEvent, ServiceInfo};

use super::{At, Change, MAX_NAMES, MAX_PLACES, Marker, Says, VERSION};
use crate::networks::{Interface, within};

const SERVICE: &str = "_cbb._tcp.local.";

/// The most records the mDNS of this device may keep. mdns-sd bounds them by
/// nothing but the times their senders give, so any device on the network
/// could have it grow without end; past this many it starts again empty. A
/// group of 256 devices has seven for each, and twice as many while all of them
/// start again under other names.
const MAX_RECORDS: i64 = 4096;
/// The same for its timers, 8 bytes each. It keeps two for every record that it
/// hears, also of one that it has, until that time has passed: up to 75 minutes.
/// A device that starts has all the others say theirs, and everybody hears it, so
/// they grow with the square of the group: 1,400 when 16 devices join one after
/// another, 7,600 with 48.
const MAX_TIMERS: i64 = 512 * 1024;
/// How often it is asked for the two.
const ASKS: Duration = Duration::from_secs(1);
/// How long it may take to answer: one that is so long behind with what comes is
/// flooded as well. A computer that is only busy answers sooner.
const ANSWERS: Duration = Duration::from_secs(3);
/// How long this device waits after a flood: not at all after the first one,
/// then twice as long after each that comes within `CALM` of the last.
const FIRST_PAUSE: Duration = Duration::from_secs(5);
const MAX_PAUSE: Duration = Duration::from_secs(60);
const CALM: Duration = Duration::from_secs(120);
/// How long the end of mDNS may take.
const GOODBYE: Duration = Duration::from_millis(500);
/// How long after a failure mDNS is started again.
const AGAIN: Duration = Duration::from_secs(10);

/// The sockets opened before the service gave up root (`cbb service -user`):
/// on FreeBSD a socket shares port 5353 with another user's program, such as
/// avahi, only when root opened it.
static OPENED: Mutex<Option<ServiceDaemon>> = Mutex::new(None);

/// Opens the sockets now, for the [`Finder`] to come.
pub fn open_first() -> Result<(), mdns_sd::Error> {
    *OPENED.lock().unwrap_or_else(PoisonError::into_inner) = Some(ServiceDaemon::new()?);
    Ok(())
}

/// Running mDNS, and what it finds.
struct Mdns {
    daemon: ServiceDaemon,
    events: Receiver<ServiceEvent>,
    asked: Asked,
}

/// The question for what it keeps.
struct Asked {
    /// When it was asked last.
    at: Instant,
    /// The answer has to come.
    waits: bool,
    answer: Option<Answer>,
}

/// What it says, once it does.
type Answer = Box<dyn Fn() -> Option<Metrics> + Send>;

/// The announcement of this device.
struct Own {
    place: Place,
    /// Its name as the network has it.
    full: String,
    addrs: Vec<IpAddr>,
    /// What the marks it went out with are of; None before it did.
    of: Option<(u64, u64)>,
}

/// Looks for the devices and announces this one, where it is told to.
pub struct Finder {
    log: Box<dyn Fn(&str) + Send>,
    marker: Marker,
    at: At,
    mdns: Option<Mdns>,
    /// Its sockets were opened before the service gave up root, and the next
    /// one needs them.
    opened: bool,
    own: Option<Own>,
    /// The name it goes on with after a flood, so that nobody has to connect to it
    /// again.
    stays: Option<Place>,
    /// The names this device had, which its own mDNS may still find.
    names: VecDeque<String>,
    places: BTreeSet<String>,
    changes: VecDeque<Change>,
    flood: Flood,
    /// When to start again after a flood or a failure.
    again: Option<Instant>,
    /// Which kinds of it are in the log.
    said: Vec<Trouble>,
}

impl Finder {
    pub fn new(log: Box<dyn Fn(&str) + Send>, marker: Marker) -> Finder {
        Finder {
            log,
            marker,
            at: At::default(),
            mdns: None,
            opened: false,
            own: None,
            stays: None,
            names: VecDeque::new(),
            places: BTreeSet::new(),
            changes: VecDeque::new(),
            flood: Flood::default(),
            again: None,
            said: Vec::new(),
        }
    }

    /// Goes on in other networks, or none. The name changes, and the places
    /// found before are gone.
    pub fn go(&mut self, at: At) {
        let stay: Vec<Interface> = self.at.looks.iter().filter(|f| at.looks.contains(f)).cloned().collect();
        self.leave(&stay);
        (self.at, self.stays) = (at, None);
        self.start();
    }

    /// Takes the announcement back in the networks this device is still in,
    /// and forgets the places.
    fn leave(&mut self, stay: &[Interface]) {
        let own = self.own.take();
        if let Some(m) = &self.mdns {
            use_only(&m.daemon, stay);
            if let Some(own) = own.filter(|o| o.of.is_some()) {
                drop(m.daemon.unregister(&own.full));
            }
            drop(m.daemon.stop_browse(SERVICE));
            use_only(&m.daemon, &[]);
        }
        self.changes.extend(std::mem::take(&mut self.places).into_iter().map(Change::Lost));
    }

    fn start(&mut self) {
        self.again = None;
        if self.at.looks.is_empty() {
            return;
        }
        if let Err(e) = self.try_start().and_then(|()| self.announce()) {
            self.failed(&e);
        }
    }

    fn failed(&mut self, e: &mdns_sd::Error) {
        (self.log)(&cbb_core::said!("the search for devices by mDNS does not start: {}; it is tried again", e));
        (self.mdns, self.own) = (None, None);
        self.again = Some(Instant::now() + AGAIN);
    }

    fn try_start(&mut self) -> Result<(), mdns_sd::Error> {
        let daemon = match self.mdns.take() {
            Some(m) => m.daemon,
            None => match OPENED.lock().unwrap_or_else(PoisonError::into_inner).take() {
                Some(d) => {
                    self.opened = true;
                    d
                }
                None => ServiceDaemon::new()?,
            },
        };
        use_only(&daemon, &self.at.looks);
        let events = daemon.browse(SERVICE)?;
        self.mdns = Some(Mdns { daemon, events, asked: Asked::new(Instant::now()) });
        let addrs = announced(&self.at);
        if let Some((port, _)) = self.at.announces().filter(|_| !addrs.is_empty()) {
            let place = self.stays.take().unwrap_or_else(|| Place { name: random_bytes(), port });
            let full = format!("{}.{SERVICE}", hex(&place.name));
            if !self.names.contains(&full) {
                self.names.push_front(full.clone());
                self.names.truncate(MAX_NAMES);
            }
            self.own = Some(Own { place, full, addrs, of: None });
        }
        Ok(())
    }

    /// Announces this device, and again whenever it says something else. With
    /// nothing to say nobody would connect to it.
    fn announce(&mut self) -> Result<(), mdns_sd::Error> {
        let (Some(m), Some(own)) = (&self.mdns, &mut self.own) else { return Ok(()) };
        let Some((of, says)) = (self.marker)(&own.place).filter(|(of, _)| own.of != Some(*of)) else {
            return Ok(());
        };
        let name = hex(&own.place.name);
        let (host, (key, value)) = (format!("{name}.local."), says.entry());
        let txt = [VERSION, (key, value.as_str())];
        let mut info = ServiceInfo::new(SERVICE, &name, &host, &own.addrs[..], own.place.port, &txt[..])?;
        // Nobody else has this name. Asking the network for it would hold
        // each new announcement back, and mdns-sd keeps what it asked for.
        info.set_requires_probe(false);
        m.daemon.register(info)?;
        if own.of.replace(of).is_none() {
            let shown = own.addrs.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
            (self.log)(&cbb_core::said!("devices find this one by mDNS at {}, port {}", shown, own.place.port));
        }
        Ok(())
    }

    /// The next change, waited for `wait` at most.
    pub fn next(&mut self, wait: Duration) -> Option<Change> {
        if let Some(c) = self.changes.pop_front() {
            return Some(c);
        }
        if self.again.is_some_and(|t| t <= Instant::now()) {
            self.start();
        }
        if let Err(e) = self.announce() {
            self.failed(&e);
        }
        let Some(m) = &mut self.mdns else {
            std::thread::sleep(wait);
            return None;
        };
        let event = m.events.recv_timeout(wait);
        if event.is_err() && m.events.is_disconnected() {
            (self.log)("mDNS ended by itself; it starts again");
            self.end(AGAIN);
            return self.changes.pop_front();
        }
        if let Some(trouble) = m.asked.trouble(Instant::now(), || ask(&m.daemon)) {
            if !self.said.contains(&trouble) {
                (self.log)(&trouble.says());
                self.said.push(trouble);
            }
            let pause = self.flood.pause(Instant::now());
            self.flooded(pause);
            return self.changes.pop_front();
        }
        match event {
            Ok(ServiceEvent::ServiceResolved(s)) => {
                let own = self.names.contains(&s.fullname);
                if own || s.get_property_val_str(VERSION.0) != Some(VERSION.1) {
                    return None;
                }
                if self.places.len() >= MAX_PLACES && !self.places.contains(&s.fullname) {
                    return None;
                }
                let addrs: Vec<SocketAddr> = s.get_addresses().iter().map(|a| dialed(a, s.port)).collect();
                self.places.insert(s.fullname.clone());
                let says = Says::read(|key| s.get_property_val_str(key));
                Some(Change::found(s.fullname.clone(), addrs, s.port, says))
            }
            Ok(ServiceEvent::ServiceRemoved(_, name)) => self.places.remove(&name).then_some(Change::Lost(name)),
            _ => None,
        }
    }

    /// Ends mDNS with everything it keeps, to start again after `pause`.
    fn end(&mut self, pause: Duration) {
        let at = self.at.looks.clone();
        self.leave(&at);
        if let Some(m) = self.mdns.take() {
            self.opened = false;
            drop(m.daemon.shutdown());
        }
        self.again = Some(Instant::now() + pause);
    }

    /// The same after a flood. The others hear no goodbye, and find this device
    /// under the name it had: it is still there.
    fn flooded(&mut self, pause: Duration) {
        self.stays = self.own.take().map(|own| own.place);
        self.end(pause);
    }
}

impl Drop for Finder {
    fn drop(&mut self) {
        let at = self.at.looks.clone();
        self.leave(&at);
        let Some(m) = self.mdns.take() else { return };
        // The goodbye is on its way once either of them answers.
        if self.opened {
            drop(m.daemon.get_metrics().map(|done| done.recv_timeout(GOODBYE)));
            *OPENED.lock().unwrap_or_else(PoisonError::into_inner) = Some(m.daemon);
        } else if let Ok(done) = m.daemon.shutdown() {
            drop(done.recv_timeout(GOODBYE));
        }
    }
}

/// Has mDNS speak and listen on these interfaces alone.
fn use_only(daemon: &ServiceDaemon, at: &[Interface]) {
    drop(daemon.disable_interface(IfKind::All));
    if !at.is_empty() {
        drop(daemon.enable_interface(at.iter().map(|f| IfKind::Name(f.name.clone())).collect::<Vec<_>>()));
    }
}

/// The addresses this device announces itself with. mdns-sd says an address on
/// every interface whose network it fits, so one that fits a network where
/// this device only looks stays out: the link-local ones, above all.
fn announced(at: &At) -> Vec<IpAddr> {
    let own = |f: &[Interface]| f.iter().flat_map(|f| f.prefixes.clone()).collect::<Vec<_>>();
    let quiet: Vec<Interface> = at.looks.iter().filter(|f| !at.serves.contains(f)).cloned().collect();
    let quiet = own(&quiet);
    let serves = at.announces().map_or_else(Vec::new, |(_, serves)| own(serves));
    let mut addrs: Vec<IpAddr> = serves.into_iter().map(|(a, _)| a).collect();
    addrs.retain(|a| !quiet.iter().any(|(net, bits)| within(*a, *net, *bits)));
    addrs.sort();
    addrs.dedup();
    addrs
}

/// Where to connect to an address of a place: a link-local one is of the
/// interface the answer came on.
fn dialed(a: &ScopedIp, port: u16) -> SocketAddr {
    match a {
        ScopedIp::V6(six) if six.addr().is_unicast_link_local() => {
            SocketAddrV6::new(*six.addr(), port, 0, six.scope_id().index).into()
        }
        a => SocketAddr::new(a.to_ip_addr(), port),
    }
}

/// Why mDNS starts again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trouble {
    Records,
    Timers,
    Silent,
}

impl Trouble {
    /// What the `metrics` of mdns-sd say.
    fn of(metrics: &Metrics) -> Option<Trouble> {
        let records: i64 = metrics.iter().filter(|(k, _)| k.starts_with("cached-")).map(|(_, n)| *n).sum();
        let timers = metrics.get("timer").copied().unwrap_or_default();
        (records > MAX_RECORDS).then_some(Trouble::Records).or_else(|| (timers > MAX_TIMERS).then_some(Trouble::Timers))
    }

    fn says(self) -> String {
        match self {
            Trouble::Records => cbb_core::said!(
                "a device on the network floods mDNS (more than {} records): the search starts again, with pauses \
                 while that lasts (said once)",
                MAX_RECORDS
            ),
            Trouble::Timers => cbb_core::said!(
                "mDNS hears too many answers (more than {} timers for them): the search starts again, with pauses \
                 while that lasts (said once)",
                MAX_TIMERS
            ),
            Trouble::Silent => cbb_core::said!(
                "mDNS is {} s behind with what comes from the network: the search starts again, with pauses while \
                 that lasts (said once)",
                ANSWERS.as_secs()
            ),
        }
    }
}

/// None: its queue is full.
fn ask(daemon: &ServiceDaemon) -> Option<Answer> {
    let answer = daemon.get_metrics().ok()?;
    Some(Box::new(move || answer.try_recv().ok()))
}

impl Asked {
    fn new(now: Instant) -> Asked {
        Asked { at: now, waits: false, answer: None }
    }

    /// Asks from time to time, and holds nothing up for the answer.
    fn trouble(&mut self, now: Instant, ask: impl FnOnce() -> Option<Answer>) -> Option<Trouble> {
        if self.answer.is_none() {
            if !self.waits && now.duration_since(self.at) < ASKS {
                return None;
            }
            if !std::mem::replace(&mut self.waits, true) {
                self.at = now;
            }
            // None: it did not even come to the questions before.
            self.answer = ask();
        }
        match self.answer.as_ref().and_then(|answer| answer()) {
            Some(metrics) => {
                (self.answer, self.waits) = (None, false);
                Trouble::of(&metrics)
            }
            None => (now.duration_since(self.at) >= ANSWERS).then_some(Trouble::Silent),
        }
    }
}

/// The floods so far.
#[derive(Default)]
struct Flood {
    pause: Duration,
    last: Option<Instant>,
}

impl Flood {
    /// How long to wait after a flood that ended mDNS at `now`.
    fn pause(&mut self, now: Instant) -> Duration {
        let again = self.last.is_some_and(|t| now.duration_since(t) < CALM + self.pause);
        self.pause = match (again, self.pause.is_zero()) {
            (false, _) => Duration::ZERO,
            (true, true) => FIRST_PAUSE,
            (true, false) => (self.pause * 2).min(MAX_PAUSE),
        };
        self.last = Some(now);
        self.pause
    }
}

#[cfg(test)]
mod tests {
    use mdns_sd::InterfaceId;

    use super::*;

    /// A flood ends mDNS at once the first time, then after ever longer
    /// pauses, until the network is calm.
    #[test]
    fn floods() {
        let mut f = Flood::default();
        let t = Instant::now();
        assert_eq!(f.pause(t), Duration::ZERO);
        let mut pauses = Vec::new();
        for s in 1..=6 {
            pauses.push(f.pause(t + Duration::from_secs(s)).as_secs());
        }
        assert_eq!(pauses, [5, 10, 20, 40, 60, 60]);
        assert_eq!(f.pause(t + Duration::from_secs(6) + CALM + MAX_PAUSE), Duration::ZERO);
    }

    /// What each of `devices` has mDNS keep: PTR, SRV, TXT, NSEC and three
    /// addresses, for each of `names`; and the timers for all that `heard` said it.
    fn kept(devices: i64, names: i64, heard: i64) -> Metrics {
        let each = devices * names;
        let records = [("ptr", 1), ("srv", 1), ("txt", 1), ("nsec", 1), ("addr", 3)];
        let mut all: Metrics = records.iter().map(|(k, n)| (format!("cached-{k}"), n * each)).collect();
        all.insert("timer".into(), devices * heard * 2 * 7);
        all
    }

    /// The largest group whose devices all start at one time is no flood: each has
    /// its name of before and a new one, and those that are there answer each that
    /// comes. More than that is one, and the log says which.
    #[test]
    fn a_large_group_is_no_flood() {
        assert_eq!(Trouble::of(&kept(256, 2, 256 / 2)), None);
        assert_eq!(Trouble::of(&kept(600, 1, 1)), Some(Trouble::Records));
        assert_eq!(Trouble::of(&kept(256, 1, 256)), Some(Trouble::Timers));
        assert!(Trouble::Records.says().contains("more than 4096 records"));
        assert!(Trouble::Timers.says().contains("more than 524288 timers"));
        assert!(Trouble::Silent.says().contains("3 s behind"));
    }

    /// It is asked each second. A late answer is no flood, for the computer may be
    /// busy; none in three seconds is.
    #[test]
    fn a_busy_computer_is_not_flooded() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let quiet = || Some(Box::new(|| None) as Answer);
        let good = || Some(Box::new(|| Some(Metrics::new())) as Answer);
        let flooded = || Some(Box::new(|| Some(kept(600, 1, 1))) as Answer);

        let mut a = Asked::new(start);
        assert_eq!(a.trouble(at(999), flooded), None, "it is not asked yet");
        assert_eq!(a.trouble(at(1000), flooded), Some(Trouble::Records));

        let mut a = Asked::new(start);
        assert_eq!(a.trouble(at(1000), quiet), None);
        assert_eq!(a.trouble(at(3999), quiet), None, "late is not never");
        assert_eq!(a.trouble(at(4000), good), Some(Trouble::Silent), "the first question counts");

        // Its queue is full, then it answers.
        let mut a = Asked::new(start);
        assert_eq!(a.trouble(at(1000), || None), None);
        assert_eq!(a.trouble(at(3900), good), None);
        assert_eq!(a.trouble(at(4100), quiet), None, "the next question comes a second after that");
        assert_eq!(a.trouble(at(4900), quiet), None);
        assert_eq!(a.trouble(at(7900), quiet), Some(Trouble::Silent));
    }

    #[test]
    fn a_link_local_address_has_its_interface() {
        let scoped = |ip: &str| ScopedIp::from(ip.parse::<IpAddr>().unwrap());
        assert_eq!(dialed(&scoped("192.168.0.5"), 8764), "192.168.0.5:8764".parse().unwrap());
        assert_eq!(dialed(&scoped("fd00::5"), 8764), "[fd00::5]:8764".parse().unwrap());
        let ScopedIp::V6(a) = scoped("fe80::5") else { panic!("not IPv6") };
        assert_eq!(*a.scope_id(), InterfaceId::default());
        assert!(matches!(dialed(&ScopedIp::V6(a), 8764), SocketAddr::V6(a) if a.port() == 8764 && a.scope_id() == 0));
    }

    fn finder(marker: Marker) -> (Finder, std::sync::Arc<Mutex<Vec<String>>>) {
        let said = std::sync::Arc::new(Mutex::new(Vec::<String>::new()));
        let l = said.clone();
        (Finder::new(Box::new(move |s| l.lock().unwrap().push(s.into())), marker), said)
    }

    /// On no network it neither speaks nor listens, and what it had is gone.
    #[test]
    fn silent_on_no_network() {
        let (mut f, said) = finder(Box::new(|_| panic!("nothing to mark")));
        f.places.insert("a._cbb._tcp.local.".into());
        f.go(At { port: Some(8764), ..At::default() });
        assert_eq!(f.next(Duration::ZERO), Some(Change::Lost("a._cbb._tcp.local.".into())));
        assert_eq!(f.next(Duration::ZERO), None);
        assert!(f.mdns.is_none() && f.own.is_none() && said.lock().unwrap().is_empty());
    }

    fn at(index: u32, prefixes: &[(&str, u8)]) -> Interface {
        let prefixes = prefixes.iter().map(|(a, bits)| (a.parse().unwrap(), *bits)).collect();
        Interface { index, name: format!("e{index}"), prefixes }
    }

    /// An address of a network where this device only looks is announced
    /// nowhere.
    #[test]
    fn announces_nothing_where_it_only_looks() {
        let home = at(1, &[("192.168.0.5", 24), ("fd00::5", 64), ("fe80::5", 64)]);
        let cafe = at(2, &[("10.0.0.5", 24), ("fe80::6", 64)]);
        let same = at(3, &[("192.168.0.9", 24)]);
        let shown = |looks: &[&Interface], serves: &[&Interface], port| {
            let all = |f: &[&Interface]| f.iter().map(|f| (*f).clone()).collect();
            let a = announced(&At { looks: all(looks), serves: all(serves), port });
            a.iter().map(ToString::to_string).collect::<Vec<_>>()
        };
        assert_eq!(shown(&[&home], &[&home], Some(1)), ["192.168.0.5", "fd00::5", "fe80::5"]);
        assert_eq!(shown(&[&home, &cafe], &[&home], Some(1)), ["192.168.0.5", "fd00::5"]);
        assert_eq!(shown(&[&home, &same], &[&home], Some(1)), ["fd00::5", "fe80::5"]);
        assert!(shown(&[&cafe], &[], Some(1)).is_empty() && shown(&[&home], &[&home], None).is_empty());
    }

    /// Two devices on this computer: the one that only looks finds the other,
    /// hears of each new mark under the same name, also after a flood at that one,
    /// and is found by nobody.
    #[test]
    fn marks_change_under_one_name() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicU64, Ordering};

        use cbb_core::bus::recognition::{MARK, Marks};

        let all = crate::networks::of_phone();
        if all.is_empty() {
            // Without a private address there is nowhere to announce.
            return;
        }
        let step = Arc::new(AtomicU64::new(1));
        let now = step.clone();
        let marks = |n: u64| Marks([[n as u8; MARK], [2; MARK], [3; MARK]]);
        let (mut a, _) = finder(Box::new(move |_| {
            let n = now.load(Ordering::SeqCst);
            Some(((n, 0), Says::Marks(marks(n))))
        }));
        let (mut b, _) = finder(Box::new(|_| panic!("it announces nothing")));
        a.go(At { looks: all.clone(), serves: all.clone(), port: Some(18_770) });
        b.go(At { looks: all, serves: Vec::new(), port: Some(18_771) });
        let mut name = None;
        for n in 1..=4 {
            if n == 4 {
                a.flooded(Duration::ZERO);
            }
            step.store(n, Ordering::SeqCst);
            let until = Instant::now() + Duration::from_secs(30);
            loop {
                assert!(Instant::now() < until, "never: mark {n}");
                assert!(
                    !matches!(a.next(Duration::from_millis(20)), Some(Change::Found(_, a, ..)) if a[0].port() == 18_771)
                );
                let (full, place, m) = match b.next(Duration::from_millis(20)) {
                    Some(Change::Found(full, _, place, m)) => (full, place, m),
                    Some(Change::Lost(full)) => panic!("{full} said goodbye at mark {n}"),
                    None => continue,
                };
                if place.port == 18_770 && m == Says::Marks(marks(n)) {
                    assert_eq!(Place::of(&full, 18_770), Some(place));
                    assert_eq!(*name.get_or_insert(full.clone()), full);
                    break;
                }
            }
        }
    }
}
