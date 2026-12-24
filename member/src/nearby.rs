// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A device of a group on the local network (docs/bus.md, "Finding each
//! other"): its port, its announcement and the search for the others, in the
//! networks it is told of. The service says which those are on a computer,
//! and cbb-ffi on a phone.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use cbb_engine::cpb::lan::Lan;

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

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicUsize;
    use std::time::Instant;

    use cbb_core::bus::recognition::{Secret, Shared};
    use cbb_core::bus::transport::{Door, Transport};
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
}
