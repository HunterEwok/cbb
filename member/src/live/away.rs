// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Sync over the internet on the records of 0.6, the device's side: on each
//! member connection with a device that may be its hub, with sync over the
//! internet on or off here (off, it keeps the offers but goes through no
//! hub), this device sends `tunnel` (t 15) with its key
//! toward that hub and the tag of the connection's pre-shared key; the
//! hub's offer comes back in field 6 of a `result` (docs/protocol.md,
//! section 11).

use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use cbb_core::records::DeviceId;

use super::{Live, id_text4};
use crate::away::Away;
use crate::discovery::Peers as _;

impl Live {
    /// Gives this member its sync over the internet, which then sends
    /// `tunnel` to its hubs and keeps their offers.
    pub fn with_away(self: &Arc<Self>, away: Arc<Away>) {
        if self.away.set(away).is_err() {
            return;
        }
        let w: Weak<Live> = Arc::downgrade(self);
        self.mesh.on_connected(Box::new(move |peer| {
            if let Some(l) = w.upgrade() {
                l.tunnel_toward(peer);
                if l.hub.lock().unwrap().is_some() && l.handoff.lock().unwrap().is_none() {
                    l.hubs_say(Some(peer), cbb_core::hubkey::HubSays::Serving, true);
                }
                l.hub_tell(peer);
            }
        }));
        let w: Weak<Live> = Arc::downgrade(self);
        self.mesh.on_other(Box::new(move |peer, t, msg| {
            let Some(l) = w.upgrade() else { return };
            match t {
                cbb_core::msg::tables::T_RESULT => l.offered(peer, msg),
                cbb_core::msg::tables::T_TUNNEL => l.tunnel_from(peer, msg),
                cbb_core::msg::tables::T_HUBS => l.hubs_from(peer, msg),
                cbb_core::msg::tables::T_GUEST => l.guest_from(peer, msg),
                _ => return,
            }
            // A hub's word or offer, or a command's result: what an app's
            // state shows may have changed.
            l.mesh.tell_change();
        }));
        let w: Weak<Live> = Arc::downgrade(self);
        std::thread::spawn(move || reach_hubs(&w));
        let w: Weak<Live> = Arc::downgrade(self);
        std::thread::spawn(move || serve_hub(&w));
        let w: Weak<Live> = Arc::downgrade(self);
        std::thread::spawn(move || super::relay::meet(&w));
    }

    /// Starts sync over the internet with its state in `dir`, as the service
    /// and a phone's app do: on when the state holds its keys (a device
    /// that joined by an invitation keeps them there), and `via` sends the
    /// tunnel's packets to a local UDP port that leads to the hub.
    pub fn start_away(
        self: &Arc<Self>,
        dir: std::path::PathBuf,
        via: Option<std::net::SocketAddr>,
        log: Arc<dyn Fn(&str) + Send + Sync>,
    ) -> crate::error::Result<()> {
        let me = cbb_core::certs::DeviceId::parse(&super::id_text(&self.mesh.device()))
            .map_err(|_| crate::error::Error::msg(cbb_core::en!("this device's ID does not read")))?;
        let away = Arc::new(Away::new(dir, self.tag(), me, log.clone()).via(via));
        // The keys are there from the start, with sync over the internet off,
        // so that the device learns its hubs' offers whenever it meets them
        // (D-150).
        if let Err(e) = away.prepare() {
            log(&cbb_core::said!("cbb: the tunnel's keys: {}", e.for_log()));
        }
        self.with_away(away);
        Ok(())
    }

    /// Sync over the internet for a status: where it stands and, on a hub,
    /// its forwarder and relay; None while it was not started.
    pub fn away_status(&self) -> Option<crate::control::Away> {
        let away = self.away()?;
        let standby = away.is_hub_now() && self.is_standing_by();
        // The hubs this member is connected to first, by any way, then the
        // rest, each in the group's order of hubs: the status names the
        // first it keeps an offer of.
        let connected = self.mesh.connected();
        let (mut order, rest): (Vec<_>, Vec<_>) =
            self.mesh.hub_order().into_iter().partition(|id| connected.contains(id));
        order.extend(rest);
        let order: Vec<String> = order.iter().map(|id| cbb_core::bytes::hex(&id.0)).collect();
        let mut a = away.live_status_as(standby, &order)?;
        let entries_held = self.mesh.entries().and_then(|e| e.current(crate::uptime::wall_ms())).is_some();
        a.forwarder = away.live_forwarder(entries_held);
        a.relay = self.relay_status();
        a.standby = standby;
        Some(a)
    }

    /// Turns sync over the internet on with new tunnel keys and sends
    /// `tunnel` to the hubs connected.
    pub fn away_on(&self) -> crate::error::Result<()> {
        let away = self.away().ok_or_else(|| {
            crate::error::Error::msg(cbb_core::en!("sync over the internet did not start on this device"))
        })?;
        away.turn_on()?;
        self.tunnel_to_hubs();
        Ok(())
    }

    /// Whether this hub stands by while a hub above it serves.
    pub fn is_standing_by(&self) -> bool {
        self.standing_by.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Sync over the internet, once with_away gave it.
    pub fn away(&self) -> Option<&Arc<Away>> {
        self.away.get()
    }

    /// The way over VLESS by which `cbb update` reaches the mirror on the
    /// hub's forwarder (protocol.md section 16): a hub's own forwarder's,
    /// with the group's VLESS user ID, or that of the hub this member goes
    /// through or tries first in the group's order of hubs; None without
    /// sync over the internet or without VLESS.
    pub fn update_way(&self) -> Option<serde_json::Value> {
        let order: Vec<String> = self.mesh.hub_order().iter().map(|d| cbb_core::bytes::hex(&d.0)).collect();
        self.away.get()?.update_way_in(&order)
    }

    /// Sends `tunnel` to every device connected that may be a hub: sync
    /// over the internet was turned on.
    pub fn tunnel_to_hubs(&self) {
        for peer in self.mesh.connected() {
            self.tunnel_toward(&peer);
        }
    }

    /// Turns sync over the internet off: its keys go, and the connection
    /// through the tunnel ends after `after`, so that the result of a
    /// command that came on it goes back first.
    pub fn away_off(&self, after: Duration) -> crate::error::Result<()> {
        let Some(away) = self.away.get() else { return Ok(()) };
        let through = away.live_status().filter(|s| s.through).and_then(|s| hub_id(&s.hub_device));
        away.turn_off()?;
        if let Some(hub) = through {
            let mesh = Arc::downgrade(&self.mesh);
            std::thread::spawn(move || {
                std::thread::sleep(after);
                if let Some(m) = mesh.upgrade() {
                    m.disconnect(&hub);
                }
            });
        }
        Ok(())
    }

    /// Sends `tunnel` again to the devices connected that may be hubs and
    /// whose offers are not held, RETUNNEL after it last went to each.
    fn tunnel_again(&self, away: &Away) {
        if !away.has_keys() {
            return;
        }
        let connected = self.mesh.connected();
        self.toward.lock().unwrap().retain(|d, _| connected.contains(d));
        let held: Vec<String> = away.hubs_kept().into_iter().map(|h| h.device).collect();
        for peer in connected {
            let due = self.toward.lock().unwrap().get(&peer).is_none_or(|t| t.elapsed() >= RETUNNEL);
            if due && !held.contains(&cbb_core::bytes::hex(&peer.0)) {
                self.toward.lock().unwrap().insert(peer, Instant::now());
                self.tunnel_toward(&peer);
            }
        }
    }

    /// Sends `tunnel` to the device peer, connected now, if it may be a hub
    /// and this device has its tunnel keys, with sync over the internet on or
    /// off.
    fn tunnel_toward(&self, peer: &DeviceId) {
        let Some(away) = self.away.get() else { return };
        if !self.mesh.may_be_hub(peer) {
            return;
        }
        let Some(psk) = self.mesh.tunnel_psk(peer, false) else {
            // A connection whose key exchange was not the hybrid gives no
            // key; the next one may.
            return;
        };
        match away.tunnel_to(peer, psk) {
            Ok(Some(f)) => {
                if self.mesh.send(peer, f) && self.toward.lock().unwrap().insert(*peer, Instant::now()).is_none() {
                    // Once a connection: the steps toward the hub show in
                    // the log (the offer kept, or why not, follows).
                    self.logf(&cbb_core::said!("cbb: asked {} for its offer as a hub", id_text4(peer)));
                }
            }
            Ok(None) => {}
            Err(e) => {
                self.logf(&cbb_core::said!("cbb: the tunnel's key toward hub {}: {}", id_text4(peer), e.for_log()))
            }
        }
    }

    /// A client sent this hub `tunnel`: the key is kept, the hub answers
    /// with its offer confirming the tag, and its tunnel takes the keys.
    fn tunnel_from(&self, peer: &DeviceId, msg: &[u8]) {
        let Some(away) = self.away.get() else { return };
        // A hub that does not serve yet, starting or only named a hub by the
        // records, keeps the client's `tunnel` until it serves (a client asks
        // as soon as it connects to a device the records name a hub, which
        // can be long before, and asks again only RETUNNEL later). One is
        // kept for each device, and only those connected then get an answer.
        let named = away.hub_settings().is_some() || self.mesh.may_be_hub(&self.mesh.device());
        if named && self.hub.lock().unwrap().is_none() && !self.standing_by.load(std::sync::atomic::Ordering::SeqCst) {
            self.early_tunnels.lock().unwrap().insert(*peer, msg.to_vec());
            return;
        }
        let Ok((key, confirm)) = cbb_core::hubkey::read(msg) else { return };
        let Some(psk) = self.mesh.tunnel_psk(peer, true) else { return };
        let tag = match away.tunnel_from(peer, key, &confirm, psk) {
            Ok(Some(tag)) => tag,
            Ok(None) => return,
            Err(e) => {
                self.logf(&cbb_core::said!("cbb: the tunnel key of {}: {}", id_text4(peer), e.for_log()));
                return;
            }
        };
        self.give_hub_peers();
        let Some(offer) = away.offer_encoding(&tag) else { return };
        match crate::away::offer_result(&self.mesh.device(), &tag, &offer) {
            Ok(f) => {
                if self.mesh.send(peer, f) {
                    self.guest_offered(peer);
                }
            }
            Err(e) => self.logf(&cbb_core::said!("cbb: the hub's offer: {}", e.for_log())),
        }
    }

    /// Sends `hubs` (t 16) to the device to, or to every device connected:
    /// to those that may be hubs, which serve by it, and, unless only_hubs,
    /// to the others too, whose cards show which devices are hubs.
    fn hubs_say(&self, to: Option<&DeviceId>, says: cbb_core::hubkey::HubSays, only_hubs: bool) {
        let msg = cbb_core::hubkey::hubs_message(says);
        let Ok(v) = cbb_core::format::cbor::decode(&msg) else { return };
        let f = cbb_core::format::frame::write(&v);
        let peers = to.map_or_else(|| self.mesh.connected().into_iter().collect(), |p| vec![*p]);
        for p in peers.iter().filter(|p| !only_hubs || self.mesh.may_be_hub(p)) {
            self.mesh.send(p, f.clone());
        }
    }

    /// Tells a device connected that cannot be a hub that this device is
    /// one, serving or standing by, so that its cards show it.
    fn hub_tell(&self, peer: &DeviceId) {
        if !self.mesh.may_be_hub(peer) && self.away.get().is_some_and(|a| a.is_hub_now()) {
            self.hubs_say(Some(peer), cbb_core::hubkey::HubSays::Serving, false);
        }
    }

    /// What the hub `id` last said on a connection with this device: true
    /// for serving or standing by, false for stopped; None when it said
    /// nothing.
    pub(super) fn hub_said(&self, id: &DeviceId) -> Option<bool> {
        self.ladder.lock().unwrap().said.get(id).copied()
    }

    /// Another hub said it serves, or that it stopped being a hub (mesh
    /// takes `hubs` only from a device that may be a hub).
    fn hubs_from(&self, peer: &DeviceId, msg: &[u8]) {
        match cbb_core::hubkey::read_hubs(msg) {
            Ok(cbb_core::hubkey::HubSays::Serving) => {
                let mut ladder = self.ladder.lock().unwrap();
                ladder.serving.insert(*peer);
                ladder.said.insert(*peer, true);
            }
            Ok(cbb_core::hubkey::HubSays::Stopped) => {
                // A hub that says it stopped leaves no grace behind it, as
                // a hub that moves away (D-122): the next one serves at once.
                {
                    let mut ladder = self.ladder.lock().unwrap();
                    if ladder.serving.remove(peer) {
                        (ladder.above, ladder.lost) = (false, None);
                    }
                    ladder.said.insert(*peer, false);
                }
                // A device that cannot be a hub hears it only from a hub
                // that stopped for good, not one that moves away: its offer
                // goes, so that the cards stop showing it as a hub.
                if !self.mesh.may_be_hub(&self.mesh.device())
                    && let Some(away) = self.away.get()
                    && let Ok(id) = cbb_core::certs::DeviceId::parse(&super::id_text(peer))
                {
                    away.forget_hub(&id);
                }
            }
            Err(e) => self.logf(&cbb_core::said!("cbb: ignored message hubs from {}: {e}", id_text4(peer))),
        }
    }

    /// Whether this hub stands by: a hub above it in the order is
    /// connected and said it serves, or was until less than a minute ago
    /// and did not say it stopped.
    pub(super) fn stands_by(&self) -> bool {
        let order = self.mesh.hub_order();
        let me = self.mesh.device();
        let at = order.iter().position(|d| *d == me).unwrap_or(order.len());
        let connected = self.mesh.connected();
        let mut ladder = self.ladder.lock().unwrap();
        ladder.serving.retain(|d| connected.contains(d));
        let above = ladder.serving.iter().any(|d| order.iter().position(|o| o == d).is_some_and(|p| p < at));
        if above {
            ladder.lost = None;
            ladder.above = true;
        } else if ladder.above {
            ladder.above = false;
            ladder.lost = Some(Instant::now());
        }
        above || ladder.lost.is_some_and(|t| t.elapsed() < again_after())
    }

    /// The hub's offer changed (its next key, or its forwarder's VLESS):
    /// each client connected gets the new one on its connection, which
    /// stays up, confirming the key it sent there (a client that sent none
    /// on it gets it with its next `tunnel`).
    fn offer_again(&self, away: &Away) {
        let connected = self.mesh.connected();
        for d in away.held_devices().iter().filter(|d| connected.contains(d)) {
            let Some(psk) = self.mesh.tunnel_psk(d, true) else { continue };
            let Some(offer) = away.offer_encoding(&psk.confirm) else { continue };
            if let Ok(f) = crate::away::offer_result(&self.mesh.device(), &psk.confirm, &offer) {
                self.mesh.send(d, f);
            }
        }
    }

    /// This hub of 0.6 stops being one: each client connected gets an offer
    /// that says the hub moved, so that it takes the next hub in the order,
    /// and then the hub's settings go; its tunnel stops, and it tells the
    /// other hubs, once the loop sees it.
    pub fn stop_being_hub(&self) -> crate::error::Result<()> {
        let away = self
            .away
            .get()
            .ok_or_else(|| crate::error::Error::msg(cbb_core::en!("this device is no hub of the group")))?;
        if !away.is_hub_now() {
            return Err(crate::error::Error::msg(cbb_core::en!("this device is no hub of the group")));
        }
        let connected = self.mesh.connected();
        for d in away.held_devices().iter().filter(|d| connected.contains(d)) {
            let Some(psk) = self.mesh.tunnel_psk(d, true) else { continue };
            let Some(offer) = away.moved_encoding(&psk.confirm) else { continue };
            if let Ok(f) = crate::away::offer_result(&self.mesh.device(), &psk.confirm, &offer) {
                self.mesh.send(d, f);
            }
        }
        // The tunnel stops here, not at the loop's next turn: a hub made one
        // again before that turn would serve on and never say so, and the
        // hub below it would not give way. A hub that stood by never
        // served; it says it stopped all the same, or the devices it told
        // it is a hub (hub_tell) would show it as one still.
        away.unhub()?;
        let served = self.hub.lock().unwrap().take().is_some();
        if served {
            away.hub_stopped();
            self.note_own_forwarder(away);
            self.logf(&cbb_core::said!("cbb: the hub stopped"));
        }
        self.hubs_say(None, cbb_core::hubkey::HubSays::Stopped, false);
        Ok(())
    }

    /// The Hub setting at work (huballow.rs; docs/protocol.md, section 11,
    /// "Several hubs"), as the hub's loop sees it each turn: a device the
    /// records let be a hub, with the setting on and sync over the internet
    /// on, makes itself one at the project's forwarder; with the setting
    /// off it stops being one. A try that failed waits [`AUTO_HUB_AGAIN`].
    /// A hub that moves away is left as it is.
    fn auto_hub(&self, away: &Away) {
        use std::sync::atomic::Ordering;
        if !self.auto_hub.on.load(Ordering::SeqCst) || self.handoff.lock().unwrap().is_some() {
            return;
        }
        let on = crate::huballow::on(away.dir());
        if away.is_hub_now() {
            if !on {
                match self.stop_being_hub() {
                    Ok(()) => self.logf(&cbb_core::said!("cbb: the Hub setting is off here, so this device is no hub")),
                    Err(e) => self.logf(&cbb_core::said!("cbb: stopping the hub: {}", e.for_log())),
                }
            }
            return;
        }
        if !on || !away.is_on() || !self.mesh.may_be_hub(&self.mesh.device()) {
            return;
        }
        {
            let mut tried = self.auto_hub.tried.lock().unwrap();
            if tried.is_some_and(|t| t.elapsed() < AUTO_HUB_AGAIN) {
                return;
            }
            *tried = Some(Instant::now());
        }
        let (forwarder, forwarder_key) = self.auto_hub.forwarder.lock().unwrap().clone();
        let h = crate::control::Header { forwarder, forwarder_key, ..Default::default() };
        match away.make_hub(&h) {
            Ok(_) => {
                *self.auto_hub.tried.lock().unwrap() = None;
                self.logf(&cbb_core::said!(
                    "cbb: the Hub setting is on here, so this device is one of the group's hubs"
                ));
            }
            Err(e) => self.logf(&cbb_core::said!("cbb: this device could not become a hub: {}", e.for_log())),
        }
    }

    /// This hub moves to the hub `to`, which the order made one (option C
    /// of the move, D-122): it tells the other hubs it stopped, so that the
    /// new hub serves even below it in the order, and keeps serving the
    /// clients that came through its tunnel meanwhile, which meet the new
    /// hub on the local network or at the group's relay and take its offer there. Once
    /// the new hub said it serves, it sends them `moved` and stops when
    /// none comes through its tunnel any more, or after [`move_linger`];
    /// it stops after that time too when the new hub never said it serves.
    /// A client away with neither the local network nor a relay holds no offer of the
    /// new hub, and loses the hub until it meets it.
    pub fn hand_hub_to(self: &Arc<Self>, to: DeviceId) -> crate::error::Result<()> {
        let away = self
            .away
            .get()
            .ok_or_else(|| crate::error::Error::msg(cbb_core::en!("this device is no hub of the group")))?;
        if !away.is_hub_now() {
            return Err(crate::error::Error::msg(cbb_core::en!("this device is no hub of the group")));
        }
        if self.handoff.lock().unwrap().replace(to).is_some() {
            return Ok(());
        }
        self.hubs_say(None, cbb_core::hubkey::HubSays::Stopped, true);
        let w = Arc::downgrade(self);
        std::thread::spawn(move || {
            let started = Instant::now();
            let mut serving: Option<Instant> = None;
            loop {
                std::thread::sleep(Duration::from_millis(500));
                let Some(l) = w.upgrade() else { return };
                if l.is_closed() || !l.away.get().is_some_and(|a| a.is_hub_now()) {
                    l.handoff.lock().unwrap().take();
                    return;
                }
                // Moved again meanwhile: the last order counts.
                let Some(to) = *l.handoff.lock().unwrap() else { return };
                if serving.is_none()
                    && l.mesh.connected().contains(&to)
                    && l.ladder.lock().unwrap().serving.contains(&to)
                {
                    l.logf(&cbb_core::said!("cbb: {} serves now; this hub hands its clients over", id_text4(&to)));
                    serving = Some(Instant::now());
                }
                let done = match serving {
                    Some(t) => l.tunnel_clients() == 0 || t.elapsed() >= move_linger(),
                    None => started.elapsed() >= move_linger(),
                };
                if !done {
                    continue;
                }
                if serving.is_none() {
                    l.logf(&cbb_core::said!(
                        "cbb: {} did not say it serves; this hub stops all the same",
                        id_text4(&to)
                    ));
                }
                l.handoff.lock().unwrap().take();
                match l.stop_being_hub() {
                    Ok(()) => l.logf(&cbb_core::said!("cbb: the hub moved to {}", id_text4(&to))),
                    Err(e) => l.logf(&cbb_core::said!("cbb: the hub's move: {}", e.for_log())),
                }
                return;
            }
        });
        Ok(())
    }

    /// The clients held whose connection with this hub comes through its
    /// tunnel: from the loopback port the tunnel dialed from.
    fn tunnel_clients(&self) -> usize {
        let Some(hub) = self.hub.lock().unwrap().as_ref().map(|r| r.hub.clone()) else { return 0 };
        let Some(away) = self.away.get() else { return 0 };
        away.held_devices()
            .iter()
            .filter_map(|d| self.mesh.peer_addr(d))
            .filter(|a| a.ip().is_loopback() && hub.tunnel_addr(a.port()).is_some())
            .count()
    }

    /// Gives the hub's tunnel, while it runs, the clients and keys held.
    pub(super) fn give_hub_peers(&self) {
        let hub = self.hub.lock().unwrap().as_ref().map(|r| r.hub.clone());
        let (Some(away), Some(hub)) = (self.away.get(), hub) else { return };
        let st = self.mesh.state();
        let mut peers = away.held_peers(&|id| st.device(id).is_some_and(|d| !d.frozen));
        peers.extend(self.guest_peers());
        if let Err(e) = hub.set_peers_at(peers, self.own_tunnel_addr()) {
            self.logf(&cbb_core::said!("cbb: the hub could not take its clients: {}", e.for_log()));
        }
    }

    fn own_tunnel_addr(&self) -> std::net::Ipv6Addr {
        crate::tunnel::addr(&cbb_core::bytes::hex(&self.me.0)).unwrap_or(std::net::Ipv6Addr::UNSPECIFIED)
    }

    /// A `result` with a hub's offer came from peer.
    fn offered(&self, peer: &DeviceId, msg: &[u8]) {
        let Some(away) = self.away.get() else { return };
        if !self.mesh.may_be_hub(peer) {
            self.logf(&cbb_core::said!(
                "cbb: ignored an offer from {}: it may not be a hub of the group",
                id_text4(peer)
            ));
            return;
        }
        let Ok((_, v, _)) = cbb_core::msg::read_noted(msg) else { return };
        let Some(offer) = v.get(6) else { return };
        // A hub that moved or stopped: a connection through its tunnel
        // ends, and the next hub in the order is tried.
        if offer.get(6).is_some() && away.through_hub().is_some_and(|d| hub_id(&d) == Some(*peer)) {
            let (mesh, peer) = (self.mesh.clone(), *peer);
            std::thread::spawn(move || mesh.disconnect(&peer));
        }
        match away.take_offer(peer, offer) {
            Ok(true) => self.logf(&cbb_core::said!(
                "cbb: {} is one of the group's hubs for sync over the internet",
                id_text4(peer)
            )),
            Ok(false) => {}
            Err(e) => self.logf(&cbb_core::said!("cbb: ignored the offer of hub {}: {}", id_text4(peer), e.for_log())),
        }
    }
}

/// How long the service waits after it starts before it tries the tunnel,
/// so that discovery finds the hub on the local network first.
const FIRST_WAIT: Duration = Duration::from_secs(5);
/// The longest wait between rounds of tries.
const MAX_WAIT: Duration = Duration::from_secs(30);
/// How long the links of one pre-shared key wait for the hub's answer
/// before the next key is tried, besides the time each further endpoint
/// takes.
const KEY_WAIT: Duration = Duration::from_secs(5);
/// A connection through the tunnel that lasted this long resets the wait.
const STEADY: Duration = Duration::from_secs(30);
/// How often `tunnel` goes again to a device connected that may be a hub
/// and whose offer this member does not hold: it may have become a hub, or
/// one by the records, since the connection began.
pub(super) const RETUNNEL: Duration = Duration::from_secs(15);

/// Dials, through the tunnel, the first hub whose offer is kept that
/// answers, whenever no hub is connected or on the local network, until the member
/// closes. Each hub is tried with the pre-shared keys of this device's
/// connections with it, one key at a time, newest confirmed first
/// (`DeviceSide::to_try`), each key over every way of the hub at once (its
/// own key and each forwarder face's, and its next key).
fn reach_hubs(w: &Weak<Live>) {
    std::thread::sleep(FIRST_WAIT);
    let mut wait = Duration::from_secs(1);
    loop {
        let Some(l) = w.upgrade() else { return };
        if l.is_closed() {
            return;
        }
        let Some(away) = l.away.get().cloned() else { return };
        l.tunnel_again(&away);
        // The hubs kept, in the order in which they serve; one outside the
        // order is not tried.
        let order = l.mesh.hub_order();
        let mut kept: Vec<(usize, crate::tunnel::Hub, DeviceId)> = away
            .hubs_kept()
            .into_iter()
            .filter_map(|h| {
                let id = hub_id(&h.device)?;
                Some((order.iter().position(|o| *o == id)?, h, id))
            })
            .collect();
        kept.sort_by_key(|(at, ..)| *at);
        let (hubs, ids): (Vec<_>, Vec<_>) = kept.into_iter().map(|(_, h, id)| (h, id)).unzip();
        // A device that joined by invitation reaches the hub through the
        // invitation's guest tunnel until it holds the hub's offer.
        if hubs.is_empty() && !l.is_paused() && away.is_on() && l.through_guest(&away) {
            continue;
        }
        let connected = l.mesh.connected();
        if ids.iter().any(|id| connected.contains(id) || l.at_home(id)) {
            // A hub reached on the local network or connected by its own dial: what went
            // wrong through the tunnel before is over.
            away.failed(None);
        }
        // Off here (State::paused), it keeps the offers but goes through
        // no hub.
        if hubs.is_empty()
            || l.is_paused()
            || !away.is_on()
            || ids.iter().any(|id| connected.contains(id) || l.at_home(id))
        {
            drop(l);
            std::thread::sleep(Duration::from_secs(1));
            continue;
        }
        let mut reached = false;
        for (hub, id) in hubs.iter().zip(&ids) {
            if l.is_closed() {
                return;
            }
            let start = Instant::now();
            match l.through_hub(&away, hub, id) {
                Ok(true) => {
                    reached = true;
                    away.failed(None);
                    if start.elapsed() > STEADY {
                        wait = Duration::from_secs(1);
                    }
                    break;
                }
                Ok(false) => {}
                Err(e) => away.failed(Some(&e)),
            }
        }
        drop(l);
        if !reached {
            std::thread::sleep(wait);
            wait = (wait * 2).min(MAX_WAIT);
        }
    }
}

fn hub_id(device: &str) -> Option<DeviceId> {
    super::id_of_hex(device)
}

impl Live {
    /// Tries the hub through the tunnel with each pre-shared key in turn;
    /// once it answers, the member connection runs through it until it
    /// ends. Whether the hub answered.
    fn through_hub(&self, away: &Arc<Away>, hub: &crate::tunnel::Hub, id: &DeviceId) -> crate::error::Result<bool> {
        let Some(secret) = away.secret_toward(id) else { return Ok(false) };
        let psks = away.keys_toward(id);
        if psks.is_empty() {
            // Never met on the local network: no key to try.
            return Err(crate::error::Error::msg(cbb_core::en!(
                "this device has not met hub {} on the local network since sync over the internet was turned on",
                id_text4(id)
            )));
        }
        let mut ways = hub.ways();
        if !hub.next.is_empty() {
            ways.extend(hub.with_next().ways());
        }
        if let Some(v) = away.tunnel_via() {
            for w in &mut ways {
                w.endpoints = vec![v];
            }
        }
        let mut last = None;
        for psk in psks {
            let mut started = Vec::new();
            for way in &ways {
                match crate::tunnel::Link::start_toward(secret, psk, way, &self.me, self.log.clone()) {
                    Ok(link) => started.push(link),
                    Err(e) => last = Some(e),
                }
            }
            let n = ways.iter().map(|h| h.endpoints.len() + usize::from(h.vless.is_some())).max().unwrap_or(1);
            let until = Instant::now()
                + KEY_WAIT
                + crate::tunnel::ENDPOINT_WAIT.saturating_mul(u32::try_from(n.saturating_sub(1)).unwrap_or(u32::MAX));
            while Instant::now() < until && !started.iter().any(crate::tunnel::Link::answered) && !self.is_closed() {
                std::thread::sleep(Duration::from_millis(50));
            }
            let Some(link) = started.into_iter().find(crate::tunnel::Link::answered) else { continue };
            away.handshaked(id, &psk)?;
            away.set_through(Some(&hub.device));
            let res = self.mesh.dial_away(link.local(), Some(*id));
            away.set_through(None);
            return res.map(|_| true).or_else(|e| {
                away.failed(Some(&e));
                Ok(true)
            });
        }
        Err(last.unwrap_or_else(|| {
            crate::error::Error::msg(cbb_core::en!("the hub {} does not answer through the tunnel: it may be off, its UDP port closed, or the network on the way down", id_text4(id)))
        }))
    }
}

/// Serves as a hub of 0.6 while this device is one: the hub's tunnel with
/// the clients held, each connection through it to this member as a member
/// connection, and the clients' handshakes noted; until the member closes.
fn serve_hub(w: &Weak<Live>) {
    loop {
        let Some(l) = w.upgrade() else { return };
        let Some(away) = l.away.get().cloned() else { return };
        if l.is_closed() {
            l.hub.lock().unwrap().take();
            away.hub_stopped();
            return;
        }
        l.auto_hub(&away);
        let settings = away.hub_settings();
        // A hub stands by while a hub above it serves: its clients go to
        // that one.
        // A hub that moves keeps serving its clients until it hands them
        // over, whatever the hubs above it say.
        let standby = settings.is_some() && l.handoff.lock().unwrap().is_none() && l.stands_by();
        l.standing_by.store(standby, std::sync::atomic::Ordering::SeqCst);
        let is_hub = settings.is_some();
        let settings = settings.filter(|_| !standby);
        // Set again with another port, obfuscation or forwarder: it starts
        // again with them.
        let changed = settings.is_some() && l.hub.lock().unwrap().as_ref().is_some_and(|r| r.started != started(&away));
        if changed {
            l.hub.lock().unwrap().take();
            l.logf(&cbb_core::said!("cbb: the hub starts again with its new settings"));
        }
        let running = l.hub.lock().unwrap().as_ref().map(|r| (r.hub.clone(), r.report.clone()));
        match (settings, running) {
            (None, Some(_)) => {
                l.hub.lock().unwrap().take();
                away.hub_stopped();
                if is_hub {
                    l.logf(&cbb_core::said!("cbb: the hub stands by, since a hub above it serves"));
                } else {
                    l.note_own_forwarder(&away);
                    l.hubs_say(None, cbb_core::hubkey::HubSays::Stopped, false);
                    l.logf(&cbb_core::said!("cbb: the hub stopped"));
                }
            }
            (Some(_), None) if away.rotate_live(&l.hub_period(&away)).1 => {
                // The keys for the period are made before the hub listens,
                // so that its first clients get the offer it serves with.
            }
            (Some(s), None) => match l.start_hub(&away, s) {
                Ok(r) => {
                    l.note_own_forwarder(&away);
                    *l.hub.lock().unwrap() = Some(r);
                    // A hub that moves away, ordered before it served,
                    // serves its clients but tells the other hubs nothing:
                    // it said it stopped, so that the new one serves.
                    if l.handoff.lock().unwrap().is_none() {
                        l.hubs_say(None, cbb_core::hubkey::HubSays::Serving, false);
                    }
                    // The clients that asked before it served get the offer
                    // it serves with now.
                    let early = std::mem::take(&mut *l.early_tunnels.lock().unwrap());
                    let connected = l.mesh.connected();
                    for (peer, msg) in early.iter().filter(|(p, _)| connected.contains(p)) {
                        l.tunnel_from(peer, msg);
                    }
                }
                Err(e) => away.failed(Some(&e)),
            },
            (Some(_), Some((h, report))) => {
                // A new period of the forwarder's face: the next key, and
                // the hub serves with it once due, starting again.
                let (changed, switched) = away.rotate_live(&l.hub_period(&away));
                if switched {
                    l.hub.lock().unwrap().take();
                }
                if changed {
                    l.offer_again(&away);
                }
                // Each client's tunnel shows in the log as it begins and as
                // it goes quiet.
                let short = |key: &[u8; 32]| {
                    away.held_name(key).map_or_else(|| "a client".to_string(), |n| n.chars().take(8).collect())
                };
                for (key, psk) in h.take_handshakes() {
                    l.logf(&cbb_core::said!("cbb: the hub serves {} through its tunnel", short(&key)));
                    if let Err(e) = away.hub_handshaked(&key, &psk) {
                        l.logf(&cbb_core::said!("cbb: {}", e.for_log()));
                    }
                }
                for key in h.take_ended() {
                    l.logf(&cbb_core::said!(
                        "cbb: nothing came from {} through the hub's tunnel for 3 minutes",
                        short(&key)
                    ));
                }
                // The forwarder's VLESS settings change the offer: the
                // clients connected get it again on their connections,
                // which stay up.
                let r = report.and_then(|r| r.lock().ok().map(|r| r.clone()));
                if r.as_ref().is_some_and(|r| away.hub_vless_taken(r)) {
                    // Registered again with the new user ID.
                    l.hub.lock().unwrap().take();
                    l.offer_again(&away);
                } else if r.is_some_and(|r| away.hub_learned(&r)) {
                    l.offer_again(&away);
                }
            }
            (None, None) => {}
        }
        drop(l);
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// What a hub started with that it starts again for when it changes: its
/// port and obfuscation settings, and its forwarder and the pins it takes
/// there. Its key changes with the period without that.
type Started = (Option<(Option<serde_json::Value>, u16)>, Option<String>, Option<Vec<[u8; 32]>>);

fn started(away: &Away) -> Started {
    (
        away.hub_settings().map(|(_, o, port)| (o, port)),
        away.live_forwarder(false).map(|f| f.endpoint),
        away.hub_forwarder_pins(),
    )
}

/// How long a device whose Hub setting is on waits after it failed to
/// become a hub before it tries again.
const AUTO_HUB_AGAIN: Duration = Duration::from_secs(60);

/// The Hub setting at work (`Live::auto_hub`): whether it makes this
/// device a hub by itself, when it last tried and failed, and the forwarder
/// it serves at, the project's.
pub(super) struct AutoHub {
    pub(super) on: std::sync::atomic::AtomicBool,
    tried: Mutex<Option<Instant>>,
    pub(super) forwarder: Mutex<(String, String)>,
}

impl Default for AutoHub {
    fn default() -> AutoHub {
        AutoHub {
            on: std::sync::atomic::AtomicBool::new(auto_hub_default()),
            tried: Mutex::new(None),
            forwarder: Mutex::new(("default".into(), String::new())),
        }
    }
}

/// Whether the Hub setting makes a device a hub by itself: always in a
/// build a release ships; in a build for tests unless CBB_TEST_AUTO_HUB is
/// `off`, for the tests that make their hubs one by one; never in the unit
/// tests, which turn it on where they need it.
fn auto_hub_default() -> bool {
    crate::testbuild::env("CBB_TEST_AUTO_HUB").map_or(!cfg!(test), |v| v != "off")
}

/// How long a hub that moves keeps serving its clients after the new hub
/// serves: five minutes, or CBB_TEST_MOVE_LINGER seconds in a build for
/// tests.
fn move_linger() -> Duration {
    crate::testbuild::env("CBB_TEST_MOVE_LINGER")
        .and_then(|v| v.parse().ok())
        .map_or(Duration::from_secs(300), Duration::from_secs)
}

/// How long a hub that lost the hub above it waits before it serves again:
/// a minute, or CBB_TEST_STANDBY_GRACE seconds in a build for tests.
#[cfg(not(test))]
fn again_after() -> Duration {
    static GRACE: std::sync::OnceLock<Duration> = std::sync::OnceLock::new();
    *GRACE.get_or_init(|| {
        let s = crate::testbuild::env("CBB_TEST_STANDBY_GRACE").and_then(|v| v.parse().ok()).unwrap_or(60);
        Duration::from_secs(s)
    })
}
#[cfg(test)]
fn again_after() -> Duration {
    Duration::from_secs(2)
}

/// The hubs that said they serve (`hubs`, t 16), and whether one above
/// this hub did when last looked at, and since when it is gone.
#[derive(Default)]
pub(super) struct Ladder {
    serving: std::collections::BTreeSet<DeviceId>,
    /// What each hub last said, serving (or standing by) or stopped, as
    /// the devices' cards show it.
    said: std::collections::BTreeMap<DeviceId, bool>,
    above: bool,
    lost: Option<Instant>,
}

/// The hub of 0.6 while it serves: its registration with its forwarder,
/// dropped first, and its tunnel, and what it started with.
pub(super) struct HubRun {
    _registration: Option<crate::forward::Registration>,
    started: Started,
    report: Option<Arc<std::sync::Mutex<crate::forward::Report>>>,
    hub: Arc<crate::hub::Hub>,
}

impl Live {
    /// The period a hub of 0.6 serves its key for: the tag, in hex, of its
    /// forwarder's face, else of the project's forwarder's; empty without
    /// one (the hub serves with the key its hello offers).
    fn hub_period(&self, away: &Away) -> String {
        let project = crate::faces::PROJECT_FORWARDER_PINS.iter().filter_map(|p| {
            use base64::Engine as _;
            base64::engine::general_purpose::STANDARD.decode(p).ok().and_then(|b| <[u8; 32]>::try_from(b).ok())
        });
        let pins: Vec<[u8; 32]> = away.hub_forwarder_pins().unwrap_or_default().into_iter().chain(project).collect();
        let faces = self.mesh.faces();
        pins.iter().find_map(|p| faces.kept(p).tag()).map(|t| cbb_core::bytes::hex(&t)).unwrap_or_default()
    }

    /// On the root, the forwarder its own hub serves with gets a face of its
    /// own (`Mesh::set_hub_forwarders`), and none once it stopped.
    fn note_own_forwarder(&self, away: &Away) {
        if !self.mesh.is_root() {
            return;
        }
        let servers = away.own_forwarder().map(|(address, pin)| crate::faces::Server { pin, address });
        if let Err(e) = self.mesh.set_hub_forwarders(self.me, servers.into_iter().collect()) {
            self.logf(&cbb_core::said!("cbb: the hub's forwarder: {}", e.for_log()));
        }
    }

    /// Starts the hub's tunnel with settings, its connections going to a
    /// loopback port where this member takes them, and its registration with
    /// its forwarder under the hubs' credential of the forwarder's face.
    fn start_hub(
        self: &Arc<Self>,
        away: &Arc<Away>,
        (key, obfuscation, port): ([u8; 32], Option<serde_json::Value>, u16),
    ) -> crate::error::Result<HubRun> {
        use crate::error::Context as _;
        let port = if port == 0 { crate::tunnel::MEMBER_PORT } else { port };
        let ln =
            std::net::TcpListener::bind("127.0.0.1:0").context(cbb_core::en!("cannot open the hub's local port"))?;
        let local = ln.local_addr().context(cbb_core::en!("cannot open the hub's local port"))?.port();
        // A guest's connections go to their own port (docs/protocol.md,
        // section 12): its invitation's pairing, or its admitted device.
        let guest_ln =
            std::net::TcpListener::bind("127.0.0.1:0").context(cbb_core::en!("cannot open the hub's local port"))?;
        let guest_port = guest_ln.local_addr().context(cbb_core::en!("cannot open the hub's local port"))?.port();
        let st = self.mesh.state();
        let mut peers = away.held_peers(&|id| st.device(id).is_some_and(|d| !d.frozen));
        peers.extend(self.guest_peers());
        let target: crate::hub::Target =
            Arc::new(move |a| Some(if crate::hub::is_guest(&a) { guest_port } else { local }));
        let start = |ip: std::net::IpAddr| {
            crate::hub::Hub::start(
                &key,
                &cbb_core::bytes::hex(&self.me.0),
                obfuscation.as_ref(),
                peers.clone(),
                std::net::SocketAddr::from((ip, port)),
                target.clone(),
                self.log.clone(),
            )
        };
        let hub = start(std::net::Ipv6Addr::UNSPECIFIED.into())
            .or_else(|_| start(std::net::Ipv4Addr::UNSPECIFIED.into()))
            .map_err(|e| e.context(cbb_core::en!("the hub could not listen on UDP port {}", port)))?;
        let hub = Arc::new(hub);
        let (w, h) = (Arc::downgrade(self), Arc::downgrade(&hub));
        std::thread::spawn(move || {
            let to = ln.local_addr().ok();
            for sock in ln.incoming() {
                let (Some(l), Some(hub), Ok(sock)) = (w.upgrade(), h.upgrade(), sock) else { return };
                // Only the hub's own dials come through its tunnel, each
                // from the client's tunnel address (docs/protocol.md,
                // section 11); any other connection to the port is closed.
                let from = sock.peer_addr().ok().and_then(|a| hub.dialed_from(a, to));
                drop(hub);
                let Some(from) = from else { continue };
                let mesh = l.mesh.clone();
                drop(l);
                std::thread::spawn(move || {
                    let _ = mesh.accept_tunneled(sock, from);
                });
            }
        });
        let (w, h) = (Arc::downgrade(self), Arc::downgrade(&hub));
        std::thread::spawn(move || {
            let to = guest_ln.local_addr().ok();
            for sock in guest_ln.incoming() {
                let (Some(l), Some(hub), Ok(sock)) = (w.upgrade(), h.upgrade(), sock) else { return };
                // The hub notes the address before its connection is made,
                // from 127.0.0.1 and as this user.
                let from = sock.peer_addr().ok().and_then(|a| hub.dialed_from(a, to));
                drop(hub);
                let Some(from) = from.filter(crate::hub::is_guest) else { continue };
                std::thread::spawn(move || l.serve_guest(sock, from));
            }
        });
        self.logf(&cbb_core::said!("cbb: the hub serves on UDP port {}", hub.udp_port()));
        let pins = away.hub_forwarder_pins().unwrap_or_default();
        let w = Arc::downgrade(self);
        let credential: crate::forward::CredentialFn =
            Arc::new(move || w.upgrade().and_then(|l| pins.iter().find_map(|p| l.mesh.hub_credential(p))));
        let (registration, report) = match away.hub_registration(hub.sender(), credential).transpose()? {
            Some((r, report)) => (Some(r), Some(report)),
            None => (None, None),
        };
        Ok(HubRun { _registration: registration, started: started(away), report, hub })
    }
}
