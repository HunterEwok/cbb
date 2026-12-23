// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The service on the local network (docs/bus.md, "Finding each other"): one
//! thread looks where this computer is. On a network of its group it opens
//! the port, announces this device and looks for the others; on any other one
//! it does nothing of it.

use std::thread::JoinHandle;

use cbb_engine::cpb::lan::Lan;

use super::*;
use crate::discovery::{Change, Finder};
use crate::networks::Interface;

/// How often the thread asks the system for its networks, and how soon it
/// sees that a person made one known.
const LOOK: Duration = Duration::from_secs(3);
const STEP: Duration = Duration::from_millis(250);

impl Service {
    /// Connects to `peers`, wherever they are, and has the thread start, which
    /// says goodbye to the network when the service stops.
    pub(super) fn serve_network(
        self: &Arc<Self>,
        port: Option<u16>,
        mdns: bool,
        peers: &[std::net::SocketAddr],
    ) -> Option<JoinHandle<()>> {
        // None when the group's records do not open.
        let lan = self.lan.get().cloned()?;
        let only = crate::interfaces::only();
        if !only.is_empty() {
            (self.log)(&cbb_core::said!("cbb: devices connect only through {} (CBB_INTERFACES)", only.join(", ")));
        }
        peers.iter().for_each(|p| lan.found(&p.to_string(), &[*p]));
        let svc = self.clone();
        Some(std::thread::spawn(move || svc.follow_network(&lan, port, mdns)))
    }

    fn follow_network(&self, lan: &Lan, port: Option<u16>, mdns: bool) {
        let log = self.log.clone();
        let mut finder = mdns.then(|| Finder::new(Box::new(move |l: &str| log(&cbb_core::said!("cbb: {}", l)))));
        let mut at: Vec<Interface> = Vec::new();
        let mut looked: Option<Instant> = None;
        while !STOP.load(Ordering::SeqCst) {
            if !self.in_group() {
                // The group is over for this device, and its networks with it.
                self.leave_network(lan);
                return;
            }
            if looked.is_none_or(|t| t.elapsed() >= LOOK) {
                self.networks.look();
                looked = Some(Instant::now());
            }
            let here = self.networks.here();
            if here != at {
                self.serve_port(lan, port.filter(|_| !here.is_empty()));
                if let Some(f) = &mut finder {
                    f.go(here.clone(), lan.port());
                }
                self.say_where(&here);
                at = here;
            }
            let Some(f) = &mut finder else {
                std::thread::sleep(STEP);
                continue;
            };
            match f.next(STEP) {
                Some(Change::Found(name, addrs)) => lan.found(&name, &addrs),
                Some(Change::Lost(name)) => lan.lost(&name),
                None => {}
            }
        }
    }

    fn leave_network(&self, lan: &Lan) {
        lan.close_port();
        self.port.store(0, Ordering::SeqCst);
        self.forget_networks();
    }

    /// The list of networks goes with the group.
    pub(super) fn forget_networks(&self) {
        if let Err(e) = self.networks.erase() {
            (self.log)(&cbb_core::said!("cbb: networks.json stays: {}", e));
        }
    }

    /// Has the port open, or another one when it is taken, or closed. A
    /// failure is no end: this device may still connect to the others.
    fn serve_port(&self, lan: &Lan, port: Option<u16>) {
        let Some(port) = port else {
            lan.close_port();
            self.port.store(0, Ordering::SeqCst);
            return;
        };
        if lan.port().is_some() {
            return;
        }
        let opened = lan.listen(port).or_else(|e| {
            (self.log)(&cbb_core::said!("cbb: port {} is not free, so another one opens: {}", port, e));
            lan.listen(0)
        });
        match opened {
            Ok(p) => {
                self.port.store(p.into(), Ordering::SeqCst);
                (self.log)(&cbb_core::said!("cbb: devices of the group reach this one at port {}", p));
            }
            Err(e) => (self.log)(&cbb_core::said!("cbb: no port for the group: {}", e)),
        }
    }

    fn say_where(&self, here: &[Interface]) {
        let strange = self.networks.strange();
        if here.is_empty() && !strange.is_empty() {
            (self.log)(&cbb_core::said!(
                "cbb: this network ({}) is none of the group's: this device is silent here; cbb network changes that",
                strange.join(", ")
            ));
        }
    }

    /// cbb network: the group is on the networks this computer is on.
    pub(super) fn network_is_home(&self) -> Result<Message> {
        self.needs_group()?;
        if !self.networks.learn() {
            return Err(Error::msg(cbb_core::en!("this computer is on no local network now")));
        }
        Ok(control::reply(Header::default(), Vec::new()))
    }

    /// The interfaces in other networks, while this computer is on none of
    /// its group's.
    pub(super) fn quiet(&self) -> Vec<String> {
        if self.networks.here().is_empty() { self.networks.strange() } else { Vec::new() }
    }
}
