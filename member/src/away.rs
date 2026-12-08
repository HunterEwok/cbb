// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Sync over the internet on cbb (docs/protocol.md, section 11):
//! off until the user turns it on (cbb global on), then the hellos offer the
//! device's tunnel key and its own preshared key, it keeps the offers of the
//! group's hubs, and whenever no hub is found on the local network or connected it dials,
//! through the tunnel, the first hub in the group's order that answers
//! ("Several hubs"). It fails closed: without the tunnel, it syncs on the local network
//! only, and cbb global says why.
//!
//! The state of sync over the internet that the member of 0.6 drives
//! (`crate::live`, live/away.rs): the hubs' offers kept (held.rs, offer.rs),
//! the way toward a hub (toward.rs), a hub's own keys and registration
//! (serve.rs), and the relay's small parts (meet.rs).

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use crate::certs::DeviceId;
use crate::error::{Error, Result};
use crate::tunnel::{self, State};
use crate::wire::TunnelOffer;

mod held;
pub(crate) mod meet;
mod offer;
mod serve;
mod toward;

pub use held::{GuestWay, forwarder_named, offer_result};
pub(crate) use offer::vless_json;

/// Sync over the internet on this device.
pub struct Away {
    dir: PathBuf,
    group: String,
    me: DeviceId,
    st: Mutex<Option<State>>,
    /// What went wrong last, for the user, and the details behind it.
    error: Mutex<Option<(String, String)>>,
    /// A connection to the hub through the tunnel is being made or is up.
    through: AtomicBool,
    /// The hub this member dials through the tunnel now, and how many
    /// links it started, so a timer ends only its own.
    using: Mutex<Option<(String, u64)>>,
    /// The hub and the key of the link up through the tunnel, while a
    /// member connection goes through it.
    link_up: Mutex<Option<(String, Vec<u8>)>>,
    /// Where the tunnel sends its packets instead of the hubs' addresses.
    via: Option<SocketAddr>,
    /// The hub is moving to another device: it offers itself to no member
    /// that connects meanwhile, which would keep it as a hub after the move.
    moving: AtomicBool,
    /// The hub of 0.6's registration with its forwarder, while it serves.
    hub_report: Mutex<Option<Arc<Mutex<crate::forward::Report>>>>,
    log: Arc<dyn Fn(&str) + Send + Sync>,
}

impl Away {
    /// Reads the tunnel state; a state of another group is dropped, so the
    /// user turns sync over the internet on again for this one.
    /// The state directory, which holds the Hub setting too (huballow.rs).
    pub fn dir(&self) -> &std::path::Path {
        &self.dir
    }

    pub fn new(dir: PathBuf, group: String, me: DeviceId, log: Arc<dyn Fn(&str) + Send + Sync>) -> Away {
        let mut error = None;
        let st = match State::load(&dir) {
            Ok(Some(st)) if st.group == group => Some(st),
            // A state made before this device joined, as one that turned
            // sync over the internet on in no group, takes this group.
            Ok(Some(mut st)) if st.group.is_empty() => {
                st.group = group.clone();
                match st.save(&dir) {
                    Ok(()) => Some(st),
                    Err(e) => {
                        log(&cbb_core::said!("cbb: sync over the internet is off: {}", e.for_log()));
                        None
                    }
                }
            }
            Ok(Some(_)) => {
                match State::remove(&dir) {
                    Ok(()) => log(&cbb_core::said!(
                        "cbb: sync over the internet is off, since this device is in another group now"
                    )),
                    Err(e) => log(&cbb_core::said!("cbb: sync over the internet is off: {}", e.for_log())),
                }
                None
            }
            Ok(None) => None,
            Err(e) => {
                // Fails closed: off, and cbb global says why.
                log(&cbb_core::said!("cbb: sync over the internet is off: {}", e.for_log()));
                error = Some((e.message().to_string(), e.details()));
                None
            }
        };
        Away {
            dir,
            group,
            me,
            st: Mutex::new(st),
            error: Mutex::new(error),
            through: AtomicBool::new(false),
            using: Mutex::new(None),
            link_up: Mutex::new(None),
            via: None,
            moving: AtomicBool::new(false),
            hub_report: Mutex::new(None),
            log,
        }
    }

    /// Sends the tunnel's packets to via, a local UDP port that leads to
    /// the hub, instead of the hubs' own addresses.
    pub fn via(mut self, via: Option<SocketAddr>) -> Away {
        self.via = via;
        self
    }

    /// Whether this device is one of the group's hubs.
    pub fn is_hub(&self) -> bool {
        self.st.lock().unwrap().as_ref().is_some_and(|s| s.is_hub)
    }

    /// The tunnel key and preshared key the hellos offer; None while sync
    /// over the internet is off.
    pub fn key(&self) -> Option<(Vec<u8>, Vec<u8>)> {
        self.st.lock().unwrap().as_ref().map(|s| (s.public_key(), s.psk.clone()))
    }

    /// Turns sync over the internet on, with new keys if it was off, and
    /// returns them.
    pub fn turn_on(&self) -> Result<(Vec<u8>, Vec<u8>)> {
        let mut st = self.st.lock().unwrap();
        match st.as_mut() {
            None => {
                let mut next = State::new(&self.group)?;
                next.save(&self.dir)?;
                *st = Some(next);
                (self.log)(&cbb_core::said!("cbb: sync over the internet is on"));
            }
            Some(cur) if cur.paused => {
                let mut next = cur.clone();
                next.paused = false;
                next.save(&self.dir)?;
                *cur = next;
                (self.log)(&cbb_core::said!("cbb: sync over the internet is on"));
            }
            Some(_) => {}
        }
        *self.error.lock().unwrap() = None;
        let st = st.as_ref().unwrap();
        Ok((st.public_key(), st.psk.clone()))
    }

    /// Turns sync over the internet off: the device keeps its keys and the
    /// hubs' offers, and goes on asking the hubs it meets for theirs, but
    /// goes through none (State::paused). A hub stops being one, as with
    /// cbb global hub off.
    pub fn turn_off(&self) -> Result<()> {
        let mut st = self.st.lock().unwrap();
        if let Some(cur) = st.as_mut().filter(|s| !s.paused) {
            let mut next = cur.clone();
            next.paused = true;
            if next.is_hub {
                next.is_hub = false;
                next.retired = true;
                next.endpoints.clear();
                next.listen_port = 0;
                next.held.clear();
                next.forwarder = None;
                next.obfuscation = None;
            }
            next.save(&self.dir)?;
            *cur = next;
            self.through.store(false, std::sync::atomic::Ordering::SeqCst);
            (self.log)(&cbb_core::said!("cbb: sync over the internet is off"));
        }
        *self.error.lock().unwrap() = None;
        Ok(())
    }

    /// Makes the keys of a device with no tunnel state yet, with sync over the
    /// internet off, so that it asks the hubs it meets for their offers
    /// from the start and knows its hubs before its user turns sync over the
    /// internet on (State::paused, D-150); on at once on a device that has
    /// just joined (D-152). A state that did not read stays as it is, and
    /// cbb global says why.
    pub fn prepare(&self) -> Result<()> {
        let mut st = self.st.lock().unwrap();
        if st.is_some() || self.error.lock().unwrap().is_some() {
            return Ok(());
        }
        let mut next = State::new(&self.group)?;
        // A device that has just joined starts with sync over the internet
        // on (D-152); any other start keeps it off until its user or an
        // admin turns it on.
        let on = crate::joined::take_away_on(&self.dir);
        next.paused = !on;
        next.save(&self.dir)?;
        *st = Some(next);
        if on {
            (self.log)(&cbb_core::said!("cbb: sync over the internet is on"));
        }
        Ok(())
    }

    /// Forgets the offer of the hub `hub`, which said it is no hub any
    /// more; true when one was kept.
    pub fn forget_hub(&self, hub: &DeviceId) -> bool {
        let mut st = self.st.lock().unwrap();
        let Some(cur) = st.as_mut() else { return false };
        let name = hub.as_str();
        if !cur.hubs.iter().any(|h| h.device == name) {
            return false;
        }
        let mut next = cur.clone();
        next.hubs.retain(|h| h.device != name);
        if let Err(e) = next.save(&self.dir) {
            (self.log)(&cbb_core::said!("cbb: forgetting the offer of hub {hub}: {}", e.for_log()));
            return false;
        }
        *cur = next;
        (self.log)(&cbb_core::said!("cbb: forgot the offer of {hub}, which is no hub any more"));
        true
    }

    /// Keeps an offer the group's root or an admin sent, while this device
    /// has its tunnel keys, with sync over the internet on or off: the sender's own, or that of another of the group's hubs
    /// the sender passes on, one per hub. One passed on when the sender
    /// moved the hub elsewhere (`moved`) makes it forget the sender's own.
    /// An offer naming a device `may_host` does not take, and one that does
    /// not decode, are ignored. Returns the hub the offer is for, when it
    /// changed what is kept, so the caller tries it if it is above the hub
    /// in use.
    pub fn offered(&self, from: &DeviceId, v: &serde_json::Value, may_host: &dyn Fn(&str) -> bool) -> Option<DeviceId> {
        let mut st = self.st.lock().unwrap();
        let cur = st.as_mut()?;
        let offer = match serde_json::from_value::<TunnelOffer>(v.clone()) {
            Ok(o) => o,
            Err(e) => {
                let e = Error::with(cbb_core::en!("the hub's offer does not decode"), e);
                (self.log)(&cbb_core::said!("cbb: ignored a tunnel offer from {from}: {}", e.for_log()));
                *self.error.lock().unwrap() = Some((e.message().to_string(), e.details()));
                return None;
            }
        };
        let hub_id = match &offer.hub {
            None => from.clone(),
            Some(h) => match DeviceId::parse(h) {
                Ok(id) if id == self.me => return None,
                Ok(id) if may_host(id.as_str()) => id,
                _ => {
                    (self.log)(&cbb_core::said!(
                        "cbb: ignored the tunnel offer from {from}: it names {h} as a hub, which is not the group's root or an admin"
                    ));
                    return None;
                }
            },
        };
        let hub = match tunnel::hub_from_offer(&hub_id, &offer) {
            Ok(h) => h,
            Err(e) => {
                (self.log)(&cbb_core::said!("cbb: ignored a tunnel offer from {from}: {}", e.for_log()));
                *self.error.lock().unwrap() = Some((e.message().to_string(), e.details()));
                return None;
            }
        };
        let mut next = cur.clone();
        let forgot = offer.moved && next.hubs.iter().any(|h| h.device == from.as_str());
        if forgot {
            next.hubs.retain(|h| h.device != from.as_str());
        }
        let known = next.hub(hub_id.as_str()).is_some();
        if next.hub(hub_id.as_str()) == Some(&hub) && !forgot {
            return None;
        }
        // The link up is already through the hub's key in the new offer,
        // which reaches it the same way: it stays up, and the next try takes
        // the new offer, as Go's addHubOffer. Starting it again would try the
        // hubs above it first, which may be off, before this one again.
        let keeps_link = !forgot
            && next.hub(hub_id.as_str()).is_some_and(|p| same_way(p, &hub))
            && self.link_up.lock().unwrap().as_ref().is_some_and(|(d, k)| *d == hub_id.as_str() && *k == hub.key);
        next.hubs.retain(|h| h.device != hub_id.as_str());
        next.hubs.push(hub);
        if let Err(e) = next.save(&self.dir) {
            (self.log)(&cbb_core::said!("cbb: {}", e.for_log()));
            return None;
        }
        if forgot {
            (self.log)(&cbb_core::said!("cbb: {from} is no hub any more; the group's hub is {hub_id}"));
        } else if !known {
            (self.log)(&cbb_core::said!("cbb: {hub_id} is one of the group's hubs for sync over the internet"));
        }
        *cur = next;
        if keeps_link { None } else { Some(hub_id) }
    }

    /// The way of [`Away::update_way`] in the group's order of hubs
    /// `order` (device IDs in hex): the member on the records of 0.6 gives
    /// its own order (`Live::update_way`).
    pub fn update_way_in(&self, order: &[String]) -> Option<serde_json::Value> {
        let cur = self.st.lock().unwrap();
        let st = cur.as_ref()?;
        if st.is_hub {
            let f = st.forwarder.as_ref().filter(|f| !f.vless_id.is_empty())?;
            let mut v = f.vless.clone()?;
            v.as_object_mut()?.insert("id".into(), f.vless_id.clone().into());
            return Some(v);
        }
        let using = self.using.lock().unwrap().as_ref().map(|(d, _)| d.clone());
        let hub = using.and_then(|d| st.hub(&d).cloned()).or_else(|| st.hubs_to_try(order).into_iter().next());
        hub?.vless
    }

    fn fail(&self, e: &Error) {
        let mut cur = self.error.lock().unwrap();
        if cur.as_ref().is_none_or(|(m, _)| m != e.message()) {
            (self.log)(&cbb_core::said!("cbb: over the internet: {}", e.for_log()));
        }
        *cur = Some((e.message().to_string(), e.details()));
    }
}

/// Whether two offers of a hub reach it the same way, apart from its keys,
/// as Go's sameWay.
fn same_way(a: &tunnel::Hub, b: &tunnel::Hub) -> bool {
    a.psk == b.psk && a.endpoints == b.endpoints && a.obfuscation == b.obfuscation && a.vless == b.vless
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The offers kept, one per hub: the sender's own, one passed on for
    /// another hub, a moved one that drops the sender's, and none naming a
    /// device that is no admin.
    #[test]
    fn keeps_every_hubs_offer() {
        let dir = std::env::temp_dir().join(format!("cbb-away-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let id = |c: char| DeviceId::parse(&c.to_string().repeat(32)).unwrap();
        let (me, pi, mac, deck) = (id('d'), id('a'), id('b'), id('c'));
        let away = Away::new(dir.clone(), "g".into(), me.clone(), Arc::new(|_: &str| {}));
        away.turn_on().unwrap();
        let offer = |key: u8, hub: Option<&DeviceId>, moved: bool| {
            serde_json::to_value(TunnelOffer {
                hub_key: vec![key; 32],
                psk: vec![9; 32],
                endpoints: vec!["192.0.2.1:8764".into()],
                hub: hub.map(ToString::to_string),
                moved,
                ..Default::default()
            })
            .unwrap()
        };
        let admins = |d: &str| d != deck.as_str();
        assert_eq!(away.offered(&pi, &offer(1, None, false), &admins), Some(pi.clone()));
        assert_eq!(away.offered(&pi, &offer(1, None, false), &admins), None, "the same offer again");
        assert_eq!(away.offered(&pi, &offer(2, Some(&mac), false), &admins), Some(mac.clone()));
        assert_eq!(away.offered(&pi, &offer(3, Some(&deck), false), &admins), None, "a device that is no admin");
        assert_eq!(away.offered(&pi, &offer(3, Some(&me), false), &admins), None, "this device's own");
        let kept = |d: &DeviceId| away.st.lock().unwrap().as_ref().unwrap().hub(d.as_str()).cloned();
        assert_eq!(kept(&pi).unwrap().key, vec![1; 32]);
        assert_eq!(kept(&mac).unwrap().key, vec![2; 32]);
        assert_eq!(away.offered(&pi, &offer(4, Some(&mac), true), &admins), Some(mac.clone()));
        assert!(kept(&pi).is_none(), "a hub that moved is forgotten");
        assert_eq!(kept(&mac).unwrap().key, vec![4; 32]);
        let st = State::load(&dir).unwrap().unwrap();
        assert_eq!(st.hubs_to_try(&[pi.to_string(), mac.to_string()]).len(), 1);
        assert_eq!(st.psk.len(), 32);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A new offer of the hub the link up goes through, with the link's key
    /// and the same way to it, is kept without starting the link again; any
    /// other change starts it again.
    #[test]
    fn keeps_the_link_up_through_the_offered_key() {
        let dir = std::env::temp_dir().join(format!("cbb-away-link-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let id = |c: char| DeviceId::parse(&c.to_string().repeat(32)).unwrap();
        let (me, pi) = (id('d'), id('a'));
        let away = Away::new(dir.clone(), "g".into(), me.clone(), Arc::new(|_: &str| {}));
        away.turn_on().unwrap();
        let offer = |key: u8, next: u8, port: u16| {
            serde_json::to_value(TunnelOffer {
                hub_key: vec![key; 32],
                psk: vec![9; 32],
                endpoints: vec![format!("192.0.2.1:{port}")],
                next_key: if next == 0 { Vec::new() } else { vec![next; 32] },
                ..Default::default()
            })
            .unwrap()
        };
        let admins = |_: &str| true;
        assert_eq!(away.offered(&pi, &offer(1, 0, 8764), &admins), Some(pi.clone()));
        *away.link_up.lock().unwrap() = Some((pi.to_string(), vec![1; 32]));
        assert_eq!(away.offered(&pi, &offer(1, 2, 8764), &admins), None, "only the next key is new");
        let kept = || away.st.lock().unwrap().as_ref().unwrap().hub(pi.as_str()).cloned().unwrap();
        assert_eq!(kept().next, vec![2; 32], "the new offer is kept");
        assert_eq!(away.offered(&pi, &offer(1, 2, 8765), &admins), Some(pi.clone()), "another address");
        assert_eq!(away.offered(&pi, &offer(3, 0, 8765), &admins), Some(pi.clone()), "another key");
        *away.link_up.lock().unwrap() = None;
        assert_eq!(away.offered(&pi, &offer(3, 4, 8765), &admins), Some(pi.clone()), "no link up");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A hub serves plain WireGuard unless asked for AmneziaWG or VLESS;
    /// set again with no switch, as another device's hub command sets it,
    /// it keeps what it had; a switch off turns it off, and VLESS goes off
    /// with AmneziaWG.
    #[test]
    fn a_hub_hides_its_tunnel_only_when_asked_and_keeps_it() {
        let dir = std::env::temp_dir().join(format!("cbb-away-strict-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let me = DeviceId::parse(&"e".repeat(32)).unwrap();
        let away = Away::new(dir.clone(), "g".into(), me, Arc::new(|_: &str| {}));
        let base = crate::control::Header {
            forwarder: "192.0.2.9:8764".into(),
            forwarder_key: "default".into(),
            consent: true,
            ..Default::default()
        };
        let hidden = || {
            let st = away.st.lock().unwrap();
            let st = st.as_ref().unwrap();
            (st.obfuscation.is_some(), st.forwarder.as_ref().is_some_and(|f| !f.vless_id.is_empty()))
        };
        away.make_hub(&base).unwrap();
        assert_eq!(hidden(), (false, false), "a hub set with no switch serves plain WireGuard");
        away.make_hub(&crate::control::Header { vless_on: true, ..base.clone() }).unwrap();
        assert_eq!(hidden(), (true, true), "VLESS comes with AmneziaWG");
        let obf = away.st.lock().unwrap().as_ref().unwrap().obfuscation.clone();
        away.make_hub(&base).unwrap();
        assert_eq!(hidden(), (true, true), "set again with no switch, it keeps both");
        assert_eq!(away.st.lock().unwrap().as_ref().unwrap().obfuscation, obf, "and the same settings");
        away.make_hub(&crate::control::Header { vless_off: true, ..base.clone() }).unwrap();
        assert_eq!(hidden(), (true, false), "VLESS off keeps AmneziaWG");
        away.make_hub(&crate::control::Header { vless_on: true, ..base.clone() }).unwrap();
        away.make_hub(&crate::control::Header { obfuscate_off: true, ..base.clone() }).unwrap();
        assert_eq!(hidden(), (false, false), "AmneziaWG off takes VLESS with it");
        assert!(
            away.make_hub(&crate::control::Header { obfuscate_off: true, vless_on: true, ..base.clone() }).is_err()
        );
        assert!(away.make_hub(&crate::control::Header { obfuscate_on: true, obfuscate_off: true, ..base }).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A hub with a forwarder offers VLESS when asked (docs/protocol.md,
    /// section 11, "VLESS"): its offer waits for the forwarder's VLESS settings, then
    /// carries them (field 4); a VLESS user ID another group registered is
    /// replaced; a forwarder that registers the hub without VLESS takes
    /// VLESS out of the offer.
    #[test]
    fn a_hubs_offer_follows_its_forwarders_vless() {
        let dir = std::env::temp_dir().join(format!("cbb-away-vless-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let me = DeviceId::parse(&"d".repeat(32)).unwrap();
        let logged = Arc::new(Mutex::new(Vec::<String>::new()));
        let l = logged.clone();
        let away = Away::new(dir.clone(), "g".into(), me, Arc::new(move |s: &str| l.lock().unwrap().push(s.into())));
        let said = |what: &str| logged.lock().unwrap().iter().any(|l| l.contains(what));
        let h = crate::control::Header {
            forwarder: "192.0.2.9:8764".into(),
            forwarder_key: "default".into(),
            consent: true,
            vless_on: true,
            ..Default::default()
        };
        away.make_hub(&h).unwrap();
        let confirm = [5u8; 32];
        assert!(away.offer_encoding(&confirm).is_none(), "the offer waits for the forwarder's VLESS settings");
        let id = || {
            let st = away.st.lock().unwrap();
            st.as_ref().unwrap().forwarder.as_ref().unwrap().vless_id.clone()
        };
        let first = id();
        assert!(cbb_core::vless::parse_id(&first).is_ok(), "{first:?}");
        let vless = serde_json::json!({
            "id": first, "endpoint": "192.0.2.9:443", "server_name": "fw.example", "path": "/cbb"
        });
        let report = |vless: Option<serde_json::Value>, registered: bool, error: Option<&str>| crate::forward::Report {
            registered,
            vless,
            error: error.map(str::to_string),
            ..Default::default()
        };
        assert!(away.hub_learned(&report(Some(vless.clone()), true, None)));
        assert!(said("come over VLESS to its forwarder"));
        assert!(!away.hub_learned(&report(Some(vless.clone()), true, None)), "the same settings again");
        assert!(!away.hub_learned(&report(None, false, None)), "not registered: nothing changes");
        let offer = away.offer_encoding(&confirm).unwrap();
        let v = cbb_core::format::cbor::decode(&offer).unwrap();
        let way = v.get(4).expect("the VLESS way");
        assert_eq!(way.get(2).and_then(|p| p.as_uint()), Some(443));
        assert!(matches!(way.get(3), Some(cbb_core::format::cbor::Value::Text("fw.example"))));
        assert!(matches!(way.get(4), Some(cbb_core::format::cbor::Value::Text("/cbb"))));
        assert!(matches!(v.get(8), Some(cbb_core::format::cbor::Value::Bytes(b)) if *b == confirm));

        // Another group's ID: a new one, and only for that error.
        assert!(!away.hub_vless_taken(&report(None, false, Some("the forwarder is busy"))));
        assert!(away.hub_vless_taken(&report(None, false, Some(crate::forward::VLESS_ID_TAKEN))));
        assert_ne!(id(), first, "a new VLESS user ID");
        assert!(said("the hub takes a new one"));

        // Registered without VLESS: the offer goes on without it.
        assert!(away.hub_learned(&report(None, true, None)));
        assert!(said("over UDP alone"));
        assert!(id().is_empty());
        let offer = away.offer_encoding(&confirm).unwrap();
        assert!(cbb_core::format::cbor::decode(&offer).unwrap().get(4).is_none());
        assert!(!away.hub_vless_taken(&report(None, false, Some(crate::forward::VLESS_ID_TAKEN))), "no ID to replace");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The tunnel state a service starts with: its own group's; one made in
    /// no group takes this group; another group's is removed; a damaged one
    /// leaves sync over the internet off and says why. Turning it off keeps
    /// the keys; an offer that does not decode, or that the hub's settings
    /// refuse, is ignored and said.
    #[test]
    fn the_state_a_service_starts_with() {
        let dir = std::env::temp_dir().join(format!("cbb-away-start-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let me = DeviceId::parse(&"d".repeat(32)).unwrap();
        let pi = DeviceId::parse(&"a".repeat(32)).unwrap();
        let logged = Arc::new(Mutex::new(Vec::<String>::new()));
        let away = |group: &str| {
            let l = logged.clone();
            Away::new(dir.clone(), group.into(), me.clone(), Arc::new(move |s: &str| l.lock().unwrap().push(s.into())))
        };
        let said = |what: &str| logged.lock().unwrap().iter().any(|l| l.contains(what));

        let a = away("g");
        assert!(a.key().is_none() && !a.is_hub());
        assert!(a.error.lock().unwrap().is_none());
        let (key, psk) = a.turn_on().unwrap();
        assert!(said("sync over the internet is on"));
        assert_eq!(away("g").key(), Some((key.clone(), psk.clone())), "its own group's state");

        // Made in no group: this group takes it, and keeps it.
        let mut st = State::load(&dir).unwrap().unwrap();
        st.group = String::new();
        st.save(&dir).unwrap();
        assert_eq!(away("g2").key(), Some((key.clone(), psk.clone())));
        assert_eq!(State::load(&dir).unwrap().unwrap().group, "g2");

        // Another group's: removed.
        let other = away("g3");
        assert!(other.key().is_none());
        assert!(said("this device is in another group now"));
        assert!(State::load(&dir).unwrap().is_none());

        // Damaged: off, and why.
        std::fs::write(dir.join(tunnel::FILE_NAME), b"{not json").unwrap();
        let broken = away("g");
        assert!(broken.key().is_none());
        let why = broken.error.lock().unwrap().clone().unwrap().0;
        assert!(why.contains("is damaged"), "{why}");
        broken.turn_on().unwrap();
        assert!(broken.error.lock().unwrap().is_none(), "turning it on again clears why");

        let n = logged.lock().unwrap().len();
        assert_eq!(broken.offered(&pi, &serde_json::json!({"hub_key": 5}), &|_| true), None);
        assert!(said("ignored a tunnel offer from") && said("does not decode"));
        assert!(broken.error.lock().unwrap().is_some());
        let alone = TunnelOffer {
            hub_key: vec![1; 32],
            psk: vec![9; 32],
            endpoints: vec!["192.0.2.1:8764".into()],
            next_obfuscation: Some(serde_json::json!({})),
            ..Default::default()
        };
        assert_eq!(broken.offered(&pi, &serde_json::to_value(alone).unwrap(), &|_| true), None);
        assert!(said("settings for its next key without the key"));
        assert_eq!(logged.lock().unwrap().len(), n + 2);

        // Off: the keys stay, so that the hubs' offers keep coming, but it
        // goes through no hub and its status says off.
        let key = broken.key();
        broken.turn_off().unwrap();
        assert!(!broken.is_on() && broken.has_keys() && broken.live_status().is_none());
        assert_eq!(broken.key(), key, "off keeps the keys");
        assert!(State::load(&dir).unwrap().unwrap().paused);
        assert!(said("sync over the internet is off"));
        let n = logged.lock().unwrap().len();
        broken.turn_off().unwrap();
        assert_eq!(logged.lock().unwrap().len(), n, "off again says nothing");
        assert_eq!(broken.offered(&pi, &serde_json::json!({}), &|_| true), None, "an offer that does not decode");
        // On again: the same keys.
        broken.turn_on().unwrap();
        assert!(broken.is_on() && broken.key() == key && !State::load(&dir).unwrap().unwrap().paused);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A device gets its keys at the start with sync over the internet off,
    /// and turned off it keeps them and the hubs' offers, and goes on
    /// keeping new ones, but is not on, and its status says off; a hub that said it stopped is forgotten; turning it on again
    /// keeps the keys and the offers.
    #[test]
    fn a_device_that_has_just_joined_starts_on() {
        let dir = std::env::temp_dir().join(format!("cbb-away-joined-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        crate::joined::away_on_start(&dir).unwrap();
        let me = DeviceId::parse(&"e".repeat(32)).unwrap();
        let away = Away::new(dir.clone(), "g".into(), me.clone(), Arc::new(|_: &str| {}));
        away.prepare().unwrap();
        assert!(away.is_on(), "on from the start");
        assert!(!dir.join(crate::joined::AWAY_ON).exists(), "the mark is used up");
        // Turned off by its user, it stays off when the member starts again.
        away.turn_off().unwrap();
        let again = Away::new(dir.clone(), "g".into(), me, Arc::new(|_: &str| {}));
        again.prepare().unwrap();
        assert!(!again.is_on());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn keys_and_offers_are_kept_with_sync_away_off() {
        let dir = std::env::temp_dir().join(format!("cbb-away-paused-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let id = |c: char| DeviceId::parse(&c.to_string().repeat(32)).unwrap();
        let (me, pi) = (id('d'), id('a'));
        let away = Away::new(dir.clone(), "g".into(), me.clone(), Arc::new(|_: &str| {}));
        assert!(!away.has_keys());
        away.prepare().unwrap();
        assert!(away.has_keys() && !away.is_on() && away.live_status().is_none(), "keys from the start, off");
        let key = away.key();
        away.prepare().unwrap();
        assert_eq!(away.key(), key, "prepared again: the same keys");
        away.turn_on().unwrap();
        away.turn_off().unwrap();
        assert!(away.has_keys() && !away.is_on() && away.key() == key);
        let offer = serde_json::to_value(TunnelOffer {
            hub_key: vec![1; 32],
            psk: vec![9; 32],
            endpoints: vec!["192.0.2.1:8764".into()],
            ..Default::default()
        })
        .unwrap();
        assert_eq!(away.offered(&pi, &offer, &|_| true), Some(pi.clone()), "kept while off");
        assert_eq!(away.held_hubs(), vec![pi.to_string()]);
        let again = Away::new(dir.clone(), "g".into(), me.clone(), Arc::new(|_: &str| {}));
        assert!(!again.is_on() && again.key() == key && again.held_hubs().len() == 1, "read back off");
        assert!(away.forget_hub(&pi) && away.held_hubs().is_empty());
        assert!(!away.forget_hub(&pi), "none left to forget");
        away.offered(&pi, &offer, &|_| true);
        away.turn_on().unwrap();
        assert!(away.is_on() && away.key() == key && away.held_hubs().len() == 1 && away.live_status().is_some());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
