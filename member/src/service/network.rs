// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The service on the local network (docs/bus.md, "Finding each other"): one
//! thread looks where this computer is. It looks for the others in every
//! network; only in one of its group does it open the port and announce this
//! device.

use cbb_api::v1::{HostNetwork, request::Op};
use cbb_engine::Engine as _;
use cbb_engine::cpb::lan::Lan;

use super::*;
use crate::nearby::{At, Nearby};

/// How often the thread asks the system for its networks, and how soon it
/// sees that a person made one known.
const LOOK: Duration = Duration::from_secs(3);
const STEP: Duration = Duration::from_millis(250);

/// How this computer and the others of its group reach each other.
pub(super) struct Reach {
    /// The port for them; None opens none.
    pub port: Option<u16>,
    /// Whether it searches for them and announces itself.
    pub mdns: bool,
    /// Addresses it connects to besides those the search finds.
    pub peers: Vec<std::net::SocketAddr>,
}

impl Service {
    /// Connects to the devices named to this computer, wherever they are, and
    /// has the thread start, which says goodbye to the network when the
    /// service stops.
    pub(super) fn serve_network(self: &Arc<Self>) {
        // None when the group's records do not open.
        let Some(lan) = self.lan() else { return };
        // The thread of a group this computer left ends by itself.
        self.leave_network();
        let Reach { port, mdns, peers } = &self.reach;
        let only = crate::interfaces::only();
        if !only.is_empty() {
            (self.log)(&cbb_core::said!("cbb: devices connect only through {} (CBB_INTERFACES)", only.join(", ")));
        }
        let log = self.log.clone();
        let nearby = Nearby::new(lan.clone(), *mdns, Arc::new(move |l: &str| log(&cbb_core::said!("cbb: {}", l))));
        nearby.peers(peers);
        let (svc, port) = (self.clone(), *port);
        *self.network.lock().unwrap() = Some(std::thread::spawn(move || svc.follow_network(&lan, nearby, port)));
    }

    /// Waits for the thread, which ends with the service or its group.
    pub(super) fn leave_network(&self) {
        let thread = self.network.lock().unwrap().take();
        if let Some(t) = thread {
            let _ = t.join();
        }
    }

    pub(super) fn lan(&self) -> Option<Lan> {
        self.lan.lock().unwrap().clone()
    }

    fn follow_network(&self, lan: &Lan, mut nearby: Nearby, port: Option<u16>) {
        let mut looked: Option<Instant> = None;
        while !STOP.load(Ordering::SeqCst) {
            // The group is over for this device, which may be in another by now.
            if !self.lan().is_some_and(|now| now.is(lan)) {
                nearby.be(At::default());
                self.port.store(0, Ordering::SeqCst);
                return;
            }
            let moved = self.moved.swap(false, Ordering::SeqCst);
            if moved || looked.is_none_or(|t| t.elapsed() >= LOOK) {
                self.networks.look();
                looked = Some(Instant::now());
            }
            let serves = self.networks.here();
            let looks = serves.iter().cloned().chain(self.networks.strange()).collect();
            if nearby.be(At { looks, serves, port }) {
                self.port.store(lan.port().unwrap_or(0).into(), Ordering::SeqCst);
                self.say_where();
            }
            nearby.step(STEP);
        }
    }

    /// The system said that this computer is on another network, or that it
    /// slept: the thread looks where it is, and the engine whether its
    /// connections live.
    pub(super) fn is_elsewhere(&self) {
        self.moved.store(true, Ordering::SeqCst);
        if let Err(e) = self.engine().call(Op::HostNetwork(HostNetwork {})) {
            (self.log)(&cbb_core::said!(
                "cbb: the engine did not hear of the other network: {} ({})",
                e.code,
                e.details
            ));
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

    /// Where a new device reaches this computer: in the networks of its group.
    pub(super) fn reached(&self, lan: &Lan) -> Vec<std::net::SocketAddr> {
        let Some(port) = self.reach.port else { return Vec::new() };
        let log = self.log.clone();
        crate::nearby::reached(lan, &self.networks.here(), port, &move |l| log(&cbb_core::said!("cbb: {}", l)))
    }

    /// The interfaces in other networks, while this computer is on none of
    /// its group's and so nobody can connect to it.
    pub(super) fn quiet(&self) -> Vec<String> {
        if self.networks.here().is_empty() { self.strange() } else { Vec::new() }
    }

    /// The interfaces in networks that are none of its group's.
    pub(super) fn strange(&self) -> Vec<String> {
        self.networks.strange().into_iter().map(|f| f.name).collect()
    }
}
