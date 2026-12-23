// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The service on the local network (docs/bus.md, "Finding each other"): one
//! thread looks where this computer is. It looks for the others in every
//! network; only in one of its group does it open the port and announce this
//! device.

use std::thread::JoinHandle;

use cbb_engine::cpb::lan::Lan;

use super::*;
use crate::nearby::{At, Nearby};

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
        let log = self.log.clone();
        let nearby = Nearby::new(lan, mdns, Arc::new(move |l: &str| log(&cbb_core::said!("cbb: {}", l))));
        nearby.peers(peers);
        let svc = self.clone();
        Some(std::thread::spawn(move || svc.follow_network(nearby, port)))
    }

    fn follow_network(&self, mut nearby: Nearby, port: Option<u16>) {
        let mut looked: Option<Instant> = None;
        while !STOP.load(Ordering::SeqCst) {
            if !self.in_group() {
                // The group is over for this device, and its networks with it.
                nearby.be(At::default());
                self.port.store(0, Ordering::SeqCst);
                self.forget_networks();
                return;
            }
            if looked.is_none_or(|t| t.elapsed() >= LOOK) {
                self.networks.look();
                self.look_for_address();
                looked = Some(Instant::now());
            }
            let serves = self.networks.here();
            let looks = serves.iter().cloned().chain(self.networks.strange()).collect();
            if nearby.be(At { looks, serves, port }) {
                self.port.store(self.lan.get().and_then(Lan::port).unwrap_or(0).into(), Ordering::SeqCst);
                self.say_where();
            }
            nearby.step(STEP);
        }
    }

    /// The list of networks goes with the group.
    pub(super) fn forget_networks(&self) {
        if let Err(e) = self.networks.erase() {
            (self.log)(&cbb_core::said!("cbb: networks.json stays: {}", e));
        }
    }

    fn say_where(&self) {
        let strange = self.quiet();
        if !strange.is_empty() {
            (self.log)(&cbb_core::said!(
                "cbb: this network ({}) is none of the group's: this device looks for the others here, but opens no \
                 port for them; cbb network changes that",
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
    /// its group's and so nobody can connect to it.
    pub(super) fn quiet(&self) -> Vec<String> {
        let strange = if self.networks.here().is_empty() { self.networks.strange() } else { Vec::new() };
        strange.into_iter().map(|f| f.name).collect()
    }
}
