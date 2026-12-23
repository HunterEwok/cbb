// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Finds the devices with CBB on the local network by mDNS, and lets them
//! find this one (docs/bus.md, "Finding each other").
//!
//! A device announces its port and its addresses under a random name, a new
//! one at each start and in each network. Nothing of the device or its group
//! is in it: who is at a place shows only once the group's bus talks to it.

use std::collections::{BTreeSet, VecDeque};
use std::net::{IpAddr, SocketAddr, SocketAddrV6};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use cbb_core::bytes::{hex, random_bytes};
use mdns_sd::{IfKind, Receiver, ScopedIp, ServiceDaemon, ServiceEvent, ServiceInfo};

use crate::networks::Interface;

const SERVICE: &str = "_cbb._tcp.local.";

/// What the devices speak that announce themselves so: CBB 0.6, on the same
/// service, says 1. A place that says nothing is tried.
const VERSION: (&str, &str) = ("v", "2");

/// The places kept at once, and this device's own last names.
const MAX_PLACES: usize = 1024;
const MAX_NAMES: usize = 8;

/// The most records the mDNS of this device may keep. mdns-sd bounds them by
/// nothing but the times their senders give, so any device on the network
/// could have it grow without end; past this many it starts again empty.
const MAX_RECORDS: i64 = 1024;
/// How long it may take to answer, and how often in a row it may not: too
/// busy for that long is flooded as well.
const ANSWERS: Duration = Duration::from_millis(100);
const MAX_MISSES: u32 = 10;
/// How long this device waits after a flood: not at all after the first one,
/// then twice as long after each that comes within `CALM` of the last.
const FIRST_PAUSE: Duration = Duration::from_secs(5);
const MAX_PAUSE: Duration = Duration::from_secs(60);
const CALM: Duration = Duration::from_secs(120);
/// How long the end of mDNS may take.
const GOODBYE: Duration = Duration::from_millis(500);
/// How long after a failure mDNS is started again.
const AGAIN: Duration = Duration::from_secs(10);

/// What the network has, or no longer has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Found(String, Vec<SocketAddr>),
    Lost(String),
}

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
}

/// Looks for the devices and announces this one, where it is told to.
pub struct Finder {
    log: Box<dyn Fn(&str) + Send>,
    /// Where: the interfaces, and the port to announce, if any.
    at: Vec<Interface>,
    port: Option<u16>,
    mdns: Option<Mdns>,
    /// This device's name now, and those it had, which its own mDNS may
    /// still find.
    name: Option<String>,
    names: VecDeque<String>,
    places: BTreeSet<String>,
    changes: VecDeque<Change>,
    flood: Flood,
    /// When to start again after a flood or a failure.
    again: Option<Instant>,
    said: bool,
}

impl Finder {
    pub fn new(log: Box<dyn Fn(&str) + Send>) -> Finder {
        Finder {
            log,
            at: Vec::new(),
            port: None,
            mdns: None,
            name: None,
            names: VecDeque::new(),
            places: BTreeSet::new(),
            changes: VecDeque::new(),
            flood: Flood::default(),
            again: None,
            said: false,
        }
    }

    /// Goes on in other networks, or none, with another port, or none. The
    /// name changes, and the places found before are gone.
    pub fn go(&mut self, at: Vec<Interface>, port: Option<u16>) {
        let stay: Vec<Interface> = self.at.iter().filter(|f| at.contains(f)).cloned().collect();
        self.leave(&stay);
        (self.at, self.port) = (at, port);
        self.start();
    }

    /// Takes the announcement back in the networks this device is still in,
    /// and forgets the places.
    fn leave(&mut self, stay: &[Interface]) {
        if let Some(m) = &self.mdns {
            use_only(&m.daemon, stay);
            if let Some(name) = self.name.take() {
                drop(m.daemon.unregister(&name));
            }
            drop(m.daemon.stop_browse(SERVICE));
            use_only(&m.daemon, &[]);
        }
        self.changes.extend(std::mem::take(&mut self.places).into_iter().map(Change::Lost));
    }

    fn start(&mut self) {
        self.again = None;
        if self.at.is_empty() {
            return;
        }
        if let Err(e) = self.try_start() {
            (self.log)(&cbb_core::said!("the search for devices by mDNS does not start: {}; it is tried again", e));
            self.mdns = None;
            self.again = Some(Instant::now() + AGAIN);
        }
    }

    fn try_start(&mut self) -> Result<(), mdns_sd::Error> {
        let daemon = match self.mdns.take() {
            Some(m) => m.daemon,
            None => match OPENED.lock().unwrap_or_else(PoisonError::into_inner).take() {
                Some(d) => d,
                None => ServiceDaemon::new()?,
            },
        };
        use_only(&daemon, &self.at);
        if let Some(port) = self.port {
            let name = hex(&random_bytes::<8>());
            let mut addrs: Vec<IpAddr> = self.at.iter().flat_map(|f| &f.prefixes).map(|(a, _)| *a).collect();
            addrs.sort();
            addrs.dedup();
            let host = format!("{name}.local.");
            let info = ServiceInfo::new(SERVICE, &name, &host, &addrs[..], port, &[VERSION][..])?;
            let full = info.get_fullname().to_owned();
            daemon.register(info)?;
            let shown = addrs.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
            (self.log)(&cbb_core::said!("devices find this one by mDNS at {}, port {}", shown, port));
            self.names.push_front(full.clone());
            self.names.truncate(MAX_NAMES);
            self.name = Some(full);
        }
        let events = daemon.browse(SERVICE)?;
        self.mdns = Some(Mdns { daemon, events });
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
        let Some(m) = &self.mdns else {
            std::thread::sleep(wait);
            return None;
        };
        let event = m.events.recv_timeout(wait);
        if event.is_err() && m.events.is_disconnected() {
            (self.log)("mDNS ended by itself; it starts again");
            self.end(AGAIN);
            return self.changes.pop_front();
        }
        if self.flood.is_one(records(&m.daemon)) {
            if !std::mem::replace(&mut self.said, true) {
                (self.log)(&cbb_core::said!(
                    "a device on the network floods mDNS (more than {} records): the search starts again, with pauses \
                     while that lasts (said once)",
                    MAX_RECORDS
                ));
            }
            let pause = self.flood.pause(Instant::now());
            self.end(pause);
            return self.changes.pop_front();
        }
        match event {
            Ok(ServiceEvent::ServiceResolved(s)) => {
                let own = self.names.contains(&s.fullname);
                if own || !s.get_property_val_str(VERSION.0).is_none_or(|v| v == VERSION.1) {
                    return None;
                }
                if self.places.len() >= MAX_PLACES && !self.places.contains(&s.fullname) {
                    return None;
                }
                let addrs: Vec<SocketAddr> = s.get_addresses().iter().map(|a| dialed(a, s.port)).collect();
                self.places.insert(s.fullname.clone());
                Some(Change::Found(s.fullname.clone(), addrs))
            }
            Ok(ServiceEvent::ServiceRemoved(_, name)) => self.places.remove(&name).then_some(Change::Lost(name)),
            _ => None,
        }
    }

    /// Ends mDNS with everything it keeps, to start again after `pause`.
    fn end(&mut self, pause: Duration) {
        let at = self.at.clone();
        self.leave(&at);
        if let Some(m) = self.mdns.take() {
            drop(m.daemon.shutdown());
        }
        self.again = Some(Instant::now() + pause);
    }
}

impl Drop for Finder {
    fn drop(&mut self) {
        let at = self.at.clone();
        self.leave(&at);
        if let Some(m) = self.mdns.take()
            && let Ok(done) = m.daemon.shutdown()
        {
            // The goodbye is on its way by then.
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

/// The records mDNS keeps and its timers for them; None when it does not
/// answer in time.
fn records(daemon: &ServiceDaemon) -> Option<i64> {
    let m = daemon.get_metrics().ok()?.recv_timeout(ANSWERS).ok()?;
    Some(m.iter().filter(|(k, _)| k.starts_with("cached-") || k.as_str() == "timer").map(|(_, n)| *n).sum())
}

/// The floods so far.
#[derive(Default)]
struct Flood {
    misses: u32,
    pause: Duration,
    last: Option<Instant>,
}

impl Flood {
    /// Whether this many records, or no answer, mean a flood.
    fn is_one(&mut self, records: Option<i64>) -> bool {
        self.misses = if records.is_some() { 0 } else { self.misses + 1 };
        records.is_some_and(|n| n > MAX_RECORDS) || self.misses >= MAX_MISSES
    }

    /// How long to wait after a flood that ended mDNS at `now`.
    fn pause(&mut self, now: Instant) -> Duration {
        self.misses = 0;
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
        assert!(!f.is_one(Some(MAX_RECORDS)));
        assert!(f.is_one(Some(MAX_RECORDS + 1)));
        for _ in 1..MAX_MISSES {
            assert!(!f.is_one(None));
        }
        assert!(f.is_one(None), "it is too busy to answer");
        let t = Instant::now();
        assert_eq!(f.pause(t), Duration::ZERO);
        assert!(!f.is_one(None), "the count starts again");
        let mut pauses = Vec::new();
        for s in 1..=6 {
            pauses.push(f.pause(t + Duration::from_secs(s)).as_secs());
        }
        assert_eq!(pauses, [5, 10, 20, 40, 60, 60]);
        assert_eq!(f.pause(t + Duration::from_secs(6) + CALM + MAX_PAUSE), Duration::ZERO);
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

    /// On no network it neither speaks nor listens, and what it had is gone.
    #[test]
    fn silent_on_no_network() {
        let said = std::sync::Arc::new(Mutex::new(Vec::<String>::new()));
        let l = said.clone();
        let mut f = Finder::new(Box::new(move |s| l.lock().unwrap().push(s.into())));
        f.places.insert("a._cbb._tcp.local.".into());
        f.go(Vec::new(), Some(8764));
        assert_eq!(f.next(Duration::ZERO), Some(Change::Lost("a._cbb._tcp.local.".into())));
        assert_eq!(f.next(Duration::ZERO), None);
        assert!(f.mdns.is_none() && f.name.is_none() && said.lock().unwrap().is_empty());
    }
}
