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

use crate::discovery::{Change, Finder};
pub use crate::networks::{Interface, of_phone};

pub type Log = Arc<dyn Fn(&str) + Send + Sync>;

pub struct Nearby {
    lan: Lan,
    /// None where this device neither searches nor announces itself.
    finder: Option<Finder>,
    log: Log,
    at: Vec<Interface>,
    port: Option<u16>,
}

impl Nearby {
    /// A device that is nowhere yet.
    pub fn new(lan: Lan, mdns: bool, log: Log) -> Nearby {
        let say = log.clone();
        let finder = mdns.then(|| Finder::new(Box::new(move |l: &str| say(l))));
        Nearby { lan, finder, log, at: Vec::new(), port: None }
    }

    /// The device is in the networks `at`, or in none, and takes connections
    /// at `port`, or takes none. True when that is new.
    pub fn be(&mut self, at: &[Interface], port: Option<u16>) -> bool {
        let port = port.filter(|_| !at.is_empty());
        if self.at == at && self.port == port {
            return false;
        }
        (self.at, self.port) = (at.to_vec(), port);
        self.serve();
        if let Some(f) = &mut self.finder {
            f.go(self.at.clone(), self.lan.port());
        }
        true
    }

    /// Has the port open, or another one when it is taken, or closed. A
    /// failure is no end: this device may still connect to the others.
    fn serve(&self) {
        let Some(port) = self.port else { return self.lan.close_port() };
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
            Some(Change::Found(name, addrs)) => self.lan.found(&name, &addrs),
            Some(Change::Lost(name)) => self.lan.lost(&name),
            None => {}
        }
    }

    /// Addresses the device may connect to besides those the search finds.
    pub fn peers(&self, peers: &[SocketAddr]) {
        peers.iter().for_each(|p| self.lan.found(&p.to_string(), &[*p]));
    }
}
