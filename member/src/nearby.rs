// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A device of a group on the local network (docs/bus.md, "Finding each
//! other"): its port, its announcement and the search for the others, in the
//! networks it is told of. The service says which those are on a computer,
//! and cbb-ffi on a phone.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use cbb_engine::cpb::lan::Lan;

pub use crate::discovery::At;
use crate::discovery::{Change, Finder};
pub use crate::networks::{Interface, of_phone};

pub type Log = Arc<dyn Fn(&str) + Send + Sync>;

pub struct Nearby {
    lan: Lan,
    /// None where this device neither searches nor announces itself.
    finder: Option<Finder>,
    log: Log,
    at: At,
}

impl Nearby {
    /// A device that is nowhere yet.
    pub fn new(lan: Lan, mdns: bool, log: Log) -> Nearby {
        let say = log.clone();
        let marks = lan.clone();
        let marker = move |place: &_| marks.marks(place);
        let finder = mdns.then(|| Finder::new(Box::new(move |l: &str| say(l)), Box::new(marker)));
        Nearby { lan, finder, log, at: At::default() }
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
        if let Some(f) = &mut self.finder {
            f.go(At { port: self.lan.port(), ..self.at.clone() });
        }
        true
    }

    /// Has the port open, or another one when it is taken, or closed. A
    /// failure is no end: this device may still connect to the others.
    fn serve(&self) {
        let Some(port) = self.at.port else { return self.lan.close_port() };
        if self.lan.port().is_some() {
            return;
        }
        let opened = self.lan.listen(port).or_else(|e| {
            (self.log)(&cbb_core::said!("port {} is not free, so another one opens: {}", port, e));
            self.lan.listen(0)
        });
        match opened {
            Ok(p) => (self.log)(&cbb_core::said!("devices of the group reach this one at port {}", p)),
            Err(e) => (self.log)(&cbb_core::said!("no port for the group: {}", e)),
        }
    }

    /// Passes on what the search found, waiting for it for `wait` at most.
    pub fn step(&mut self, wait: Duration) {
        let Some(f) = &mut self.finder else { return std::thread::sleep(wait) };
        match f.next(wait) {
            Some(Change::Found(name, addrs, place, marks)) => self.lan.announced(&name, &addrs, place, marks),
            Some(Change::Lost(name)) => self.lan.lost(&name),
            None => {}
        }
    }

    /// Addresses the device may connect to besides those the search finds.
    pub fn peers(&self, peers: &[SocketAddr]) {
        peers.iter().for_each(|p| self.lan.found(&p.to_string(), &[*p]));
    }
}
