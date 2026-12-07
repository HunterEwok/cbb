// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The hub's side of the tunnel's keys on the records of 0.6
//! (`cbb_core::hubkey`, A-22): each client's WireGuard key toward this hub
//! and the pre-shared keys of its member connections with the hub, which
//! the client confirms in `tunnel` (t 15); the hub keeps them in
//! `tunnel.json` (`held`), answers with its offer (field 6 of a `result`)
//! and serves each client under every key it holds.

use cbb_core::format::cbor::Value;
use cbb_core::hubkey::{self, Psk};
use cbb_core::join::invitation::VlessWay;
use cbb_core::records::DeviceId;

use super::Away;
use crate::error::{Error, Result};
use crate::tunnel::Held;

impl Away {
    /// The client from sent `tunnel` with its key toward this hub and the
    /// tag confirm over a connection whose pre-shared key is psk: when the
    /// tag matches, the key is kept beside the ones held and the tag comes
    /// back for the offer. None while this device is no hub, or for a tag of
    /// another key. A key that another client or the hub itself holds is
    /// refused.
    pub fn tunnel_from(
        &self,
        from: &DeviceId,
        key: [u8; 32],
        confirm: &[u8; 32],
        psk: Psk,
    ) -> Result<Option<[u8; 32]>> {
        let mut cur = self.st.lock().unwrap();
        let Some(st) = cur.as_mut().filter(|s| s.is_hub && !self.moving.load(std::sync::atomic::Ordering::SeqCst))
        else {
            return Ok(None);
        };
        let name = cbb_core::bytes::hex(&from.0);
        if st.own_key(&key) || st.held.iter().any(|(d, h)| *d != name && h.key == key) {
            return Err(Error::msg(cbb_core::en!("{} sent a tunnel key that another device or this hub holds", name)));
        }
        let mut side = match st.held.get(&name) {
            // A new key toward this hub starts afresh.
            Some(h) if h.key == key => h.side(),
            _ => hubkey::HubSide::default(),
        };
        let Some(tag) = side.tunnel(psk, confirm) else { return Ok(None) };
        let mut next = st.clone();
        next.held.insert(name, Held::of(key, &side));
        if next.held != st.held {
            next.save(&self.dir)?;
            *st = next;
        }
        Ok(Some(tag))
    }

    /// Forgets the keys of the clients that are no devices of the group any
    /// more (`is_device` false), as a removal makes them: the hub serves
    /// them no longer and keeps nothing of them. A frozen device's keys
    /// stay, unserved, for when it is thawed.
    pub fn drop_held_gone(&self, is_device: &dyn Fn(&DeviceId) -> bool) {
        let mut cur = self.st.lock().unwrap();
        let Some(st) = cur.as_mut() else { return };
        let mut next = st.clone();
        next.held.retain(|name, _| crate::live::id_of_hex(name).is_some_and(|id| is_device(&id)));
        if next.held.len() == st.held.len() {
            return;
        }
        match next.save(&self.dir) {
            Ok(()) => *st = next,
            Err(e) => (self.log)(&cbb_core::said!("cbb: saving the tunnel state: {}", e.for_log())),
        }
    }

    /// The device, as its ID in hex, of the client the hub knows by key.
    pub fn held_name(&self, key: &[u8; 32]) -> Option<String> {
        let cur = self.st.lock().unwrap();
        cur.as_ref()?.held.iter().find(|(_, h)| h.key == key).map(|(n, _)| n.clone())
    }

    /// A handshake from the client whose key is key answered under psk: the
    /// hub keeps it among the last handshakes' keys.
    pub fn hub_handshaked(&self, key: &[u8; 32], psk: &[u8; 32]) -> Result<()> {
        let mut cur = self.st.lock().unwrap();
        let Some(st) = cur.as_mut() else { return Ok(()) };
        let Some((name, held)) = st.held.iter().find(|(_, h)| h.key == key) else { return Ok(()) };
        let mut side = held.side();
        side.handshake(psk);
        let (name, kept) = (name.clone(), Held::of(*key, &side));
        if st.held.get(&name) == Some(&kept) {
            return Ok(());
        }
        let mut next = st.clone();
        next.held.insert(name, kept);
        next.save(&self.dir)?;
        *st = next;
        Ok(())
    }

    /// The clients the hub's tunnel serves on the records of 0.6: each with
    /// its key and every pre-shared key held for it, the newest first, at
    /// its tunnel address. Devices that `keep` says no longer belong (not
    /// current members) are left out.
    pub fn held_peers(&self, keep: &dyn Fn(&DeviceId) -> bool) -> Vec<crate::hub::Peer> {
        let cur = self.st.lock().unwrap();
        let Some(st) = cur.as_ref() else { return Vec::new() };
        st.held
            .iter()
            .filter_map(|(name, h)| {
                let id = crate::live::id_of_hex(name)?;
                if !keep(&id) {
                    return None;
                }
                let mut psks = h.side().accepts().into_iter();
                let psk = psks.next()?;
                Some(crate::hub::Peer {
                    key: crate::tunnel::key32(&h.key).ok()?,
                    psk,
                    older_psks: psks.take(crate::hub::MAX_PSKS - 1).collect(),
                    addr: crate::tunnel::addr(name)?,
                    until: None,
                    source: None,
                })
            })
            .collect()
    }

    /// What the hub's tunnel starts with while this device is a hub: the
    /// key it serves under, the group's AmneziaWG settings, and its UDP
    /// port (0 for the member port).
    pub fn hub_settings(&self) -> Option<([u8; 32], Option<serde_json::Value>, u16)> {
        let cur = self.st.lock().unwrap();
        let st = cur.as_ref().filter(|s| s.is_hub)?;
        Some((st.serving_key().ok()?, st.obfuscation.clone(), st.listen_port))
    }

    /// What a remote invitation's guest path gives of this hub of 0.6
    /// (docs/protocol.md, section 12): the key it serves under, its
    /// addresses over the internet (its forwarder's after its own, at most
    /// eight) and the group's AmneziaWG settings, in the format's table.
    pub fn guest_way(&self) -> Result<GuestWay> {
        let cur = self.st.lock().unwrap();
        let st = cur
            .as_ref()
            .filter(|s| s.is_hub)
            .ok_or_else(|| Error::msg(cbb_core::en!("this device is no hub of the group")))?;
        let endpoints: Vec<String> = st
            .hub_endpoints()
            .iter()
            .take(cbb_core::join::invitation::MAX_ENDPOINTS)
            .map(ToString::to_string)
            .collect();
        if endpoints.is_empty() {
            return Err(Error::msg(cbb_core::en!(
                "the hub has no address on the internet yet; run cbb global hub with its addresses or a forwarder there"
            )));
        }
        let key = crate::tunnel::key32(&crate::tunnel::public_key_of(&st.serving_key()?))?;
        let obfuscation = match &st.obfuscation {
            Some(o) => {
                let cbor = crate::awg::Obfuscation::from_offer(o)?.to_cbor();
                Some(
                    cbb_core::msg::Obfuscation::decode(&cbor, "invite/obfuscation")
                        .map_err(|r| Error::msg(cbb_core::en!("the group's obfuscation settings break {}", r)))?,
                )
            }
            None => None,
        };
        // The way through the forwarder over VLESS, once the forwarder gave
        // the group its way (D-146): the forwarder's endpoint, where the hub
        // serves under its own key as in its offer's field 9.
        let bypass = st
            .forwarder
            .as_ref()
            .filter(|f| !f.vless_id.is_empty())
            .and_then(|f| Some((f.endpoint.to_string(), vless_parts(f.vless.as_ref()?)?)))
            .map(|(endpoint, (id, port, host, path))| {
                (endpoint, VlessWay { id, port: Some(port), host: Some(host), path })
            });
        Ok(GuestWay { key, endpoints, obfuscation, bypass })
    }

    /// The pins the hub's forwarder's key may have, while this device is a
    /// hub with a forwarder: the project's, or the one it was given.
    pub fn hub_forwarder_pins(&self) -> Option<Vec<[u8; 32]>> {
        let cur = self.st.lock().unwrap();
        let f = cur.as_ref().filter(|s| s.is_hub)?.forwarder.as_ref()?;
        let pins: Result<Vec<[u8; 32]>> = if f.project {
            super::serve::PROJECT_PINS.iter().map(|p| super::serve::pin_bytes(p)).collect()
        } else {
            super::serve::pin_bytes(&f.pin).map(|p| vec![p])
        };
        pins.ok()
    }

    /// Starts the hub's registration with its forwarder on the records of
    /// 0.6, its datagrams going out by send and the hubs' credential of the
    /// forwarder's face asked of credential; None without a forwarder.
    pub fn hub_registration(
        &self,
        send: crate::forward::SendFn,
        credential: crate::forward::CredentialFn,
    ) -> Option<Result<(crate::forward::Registration, std::sync::Arc<std::sync::Mutex<crate::forward::Report>>)>> {
        let pins = self.hub_forwarder_pins()?;
        let cur = self.st.lock().unwrap();
        let st = cur.as_ref()?;
        let f = st.forwarder.as_ref()?;
        let wg_key = match st.serving_key() {
            Ok(k) => k,
            Err(e) => return Some(Err(e)),
        };
        let cfg = crate::forward::Config {
            endpoint: f.endpoint,
            pins: pins.clone(),
            wg_key,
            obfuscation: st.obfuscation.clone(),
            vless_id: Some(f.vless_id.clone()).filter(|id| !id.is_empty()),
            send,
            credential: Some(credential),
            ways: Default::default(),
            learned: Default::default(),
        };
        drop(cur);
        let report = std::sync::Arc::new(std::sync::Mutex::new(crate::forward::Report::default()));
        let r = crate::forward::Registration::start(cfg, report.clone(), self.log.clone());
        *self.hub_report.lock().unwrap() = Some(report.clone());
        Some(Ok((r, report)))
    }

    /// The hub of 0.6 stopped serving: its forwarder leaves its status.
    pub fn hub_stopped(&self) {
        self.hub_report.lock().unwrap().take();
    }

    /// The hub of 0.6's forwarder for its status, entries_held telling
    /// whether this device holds signed entry points that have not
    /// expired; None on a device that is no hub or has no forwarder.
    pub fn live_forwarder(&self, entries_held: bool) -> Option<crate::control::Forwarder> {
        let (endpoint, project) = {
            let cur = self.st.lock().unwrap();
            let f = cur.as_ref().filter(|s| s.is_hub)?.forwarder.as_ref()?;
            (f.endpoint.to_string(), f.project)
        };
        let report = self.hub_report.lock().unwrap().clone();
        let Some(r) = report.and_then(|r| r.lock().ok().map(|r| r.clone())) else {
            return Some(crate::control::Forwarder { endpoint, project, ..Default::default() });
        };
        let detail = r.error.unwrap_or_default();
        Some(crate::control::Forwarder {
            endpoint,
            registered: r.registered,
            seen: r.seen.unwrap_or_default(),
            error: super::serve::forwarder_problem(&detail),
            entries_stale: super::serve::entries_stale(project, !detail.is_empty(), entries_held),
            project,
            detail,
        })
    }

    /// Keeps the VLESS settings the forwarder's answer gave (report), or
    /// forgets the VLESS user ID of a forwarder that registered the hub
    /// without VLESS. Whether the offer changed, so the clients take it
    /// again.
    pub fn hub_learned(&self, report: &crate::forward::Report) -> bool {
        let mut cur = self.st.lock().unwrap();
        let Some(st) = cur.as_mut() else { return false };
        let Some(f) = st.forwarder.as_ref().filter(|f| !f.vless_id.is_empty()) else { return false };
        let vless = match (&report.vless, report.registered) {
            (Some(v), _) if f.vless.as_ref() != Some(v) => Some(v.clone()),
            (None, true) => None,
            _ => return false,
        };
        let mut next = st.clone();
        if let Some(f) = next.forwarder.as_mut() {
            match &vless {
                Some(v) => f.vless = Some(v.clone()),
                None => (f.vless_id, f.vless) = (String::new(), None),
            }
        }
        if let Err(e) = next.save(&self.dir) {
            (self.log)(&cbb_core::said!("cbb: saving the tunnel state: {}", e.for_log()));
            return false;
        }
        *st = next;
        (self.log)(&match vless {
            Some(_) => "cbb: sync over the internet: the hub's clients come over VLESS to its forwarder".to_string(),
            None => "cbb: sync over the internet: the forwarder has no VLESS, so the hub's clients come over UDP alone"
                .to_string(),
        });
        true
    }

    /// Takes a new VLESS user ID when the hub's forwarder holds this one
    /// for another group, as the hub before 0.6 did: true when it did, so
    /// that the hub registers again with it and its clients take the new
    /// offer.
    pub fn hub_vless_taken(&self, report: &crate::forward::Report) -> bool {
        if !report.error.as_deref().is_some_and(|e| e.contains(crate::forward::VLESS_ID_TAKEN)) {
            return false;
        }
        let mut cur = self.st.lock().unwrap();
        let Some(st) = cur.as_mut() else { return false };
        let mut next = st.clone();
        if !next.new_vless_id() {
            return false;
        }
        if let Err(e) = next.save(&self.dir) {
            (self.log)(&cbb_core::said!("cbb: saving the tunnel state: {}", e.for_log()));
            return false;
        }
        *st = next;
        (self.log)(
            "cbb: sync over the internet: the forwarder holds the hub's VLESS user ID for another group; the hub takes a new one",
        );
        true
    }

    /// The devices the hub holds keys of, by their IDs.
    pub fn held_devices(&self) -> Vec<DeviceId> {
        let cur = self.st.lock().unwrap();
        cur.as_ref().map(|st| st.held.keys().filter_map(|n| crate::live::id_of_hex(n)).collect()).unwrap_or_default()
    }

    /// The hub's offer as the format's table `offer` encodes it, confirming
    /// the tag confirm; None while this device is no hub or its offer waits
    /// for the forwarder's VLESS settings. The forwarder's endpoint comes
    /// with the key the hub serves there (field 9), so that a client knows
    /// it as the forwarder's.
    pub fn offer_encoding(&self, confirm: &[u8; 32]) -> Option<Vec<u8>> {
        let cur = self.st.lock().unwrap();
        let st = cur.as_ref().filter(|s| s.is_hub)?;
        if st.forwarder.as_ref().is_some_and(|f| !f.vless_id.is_empty() && f.vless.is_none()) {
            return None;
        }
        let hub_key = crate::tunnel::public_key_of(&st.serving_key().ok()?);
        let endpoints: Vec<String> = st.hub_endpoints().iter().map(ToString::to_string).collect();
        let fw = st.forwarder.as_ref().map(|f| f.endpoint.to_string());
        let obfuscation = st.obfuscation.as_ref().and_then(|o| crate::awg::Obfuscation::from_offer(o).ok());
        let obf_cbor = obfuscation.as_ref().map(crate::awg::Obfuscation::to_cbor);
        let vless = st.forwarder.as_ref().filter(|f| !f.vless_id.is_empty()).and_then(|f| f.vless.clone());
        let now_parts = vless.as_ref().and_then(vless_parts);
        let next = st.next_public();
        // The settings and the way that go with the next key, which the hub
        // takes at the switch (`State::rotate`): a client away across it
        // reaches the hub with them.
        let next_obf_cbor = (next.len() == 32 && obf_cbor.is_some())
            .then(|| st.next_obfuscation())
            .flatten()
            .and_then(|o| crate::awg::Obfuscation::from_offer(&o).ok())
            .map(|o| o.to_cbor());
        let next_vless = (next.len() == 32 && now_parts.is_some()).then(|| st.next_vless()).flatten();
        let next_vless_parts = next_vless.as_ref().and_then(vless_parts);
        let mut m: Vec<(u16, Value<'_>)> = vec![(1, key_value(&hub_key))];
        if !endpoints.is_empty() {
            m.push((2, Value::Array(endpoints.iter().map(|e| Value::Text(e)).collect())));
        }
        if let Some(o) = &obf_cbor {
            m.push((3, cbb_core::format::cbor::decode(o).ok()?));
        }
        if let Some(parts) = &now_parts {
            m.push((4, vless_map(parts)));
        }
        if next.len() == 32 {
            m.push((7, key_value(&next)));
        }
        m.push((8, Value::Bytes(confirm)));
        if let Some(f) = &fw {
            m.push((9, Value::Array(vec![Value::Map(vec![(1, Value::Text(f)), (2, key_value(&hub_key))])])));
        }
        if let Some(o) = &next_obf_cbor {
            m.push((10, cbb_core::format::cbor::decode(o).ok()?));
        }
        if let Some(parts) = &next_vless_parts {
            m.push((11, vless_map(parts)));
        }
        let v = Value::Map(m);
        let b = v.encode();
        cbb_core::msg::read_map(&cbb_core::msg::tables::OFFER, &v).ok()?;
        Some(b)
    }
}

impl Away {
    /// The offer that tells a client this hub moved, or stopped being one,
    /// confirming the tag confirm: the hub's key and `moved`; None while
    /// this device is no hub. The client forgets the hub and takes the next
    /// in the order.
    pub fn moved_encoding(&self, confirm: &[u8; 32]) -> Option<Vec<u8>> {
        let cur = self.st.lock().unwrap();
        let st = cur.as_ref().filter(|s| s.is_hub)?;
        let hub_key = crate::tunnel::public_key_of(&st.serving_key().ok()?);
        let v = Value::Map(vec![(1, key_value(&hub_key)), (6, Value::Uint(1)), (8, Value::Bytes(confirm))]);
        cbb_core::msg::read_map(&cbb_core::msg::tables::OFFER, &v).ok()?;
        Some(v.encode())
    }

    /// This device stops being a hub of 0.6: its settings and the clients
    /// it held go, and its tunnel stops once the loop sees it. Refused on a
    /// device that is no hub.
    pub fn unhub(&self) -> Result<()> {
        let mut cur = self.st.lock().unwrap();
        let st = cur
            .as_mut()
            .filter(|s| s.is_hub)
            .ok_or_else(|| Error::msg(cbb_core::en!("this device is no hub of the group")))?;
        let mut next = st.clone();
        next.is_hub = false;
        next.retired = true;
        next.endpoints.clear();
        next.listen_port = 0;
        next.held.clear();
        next.forwarder = None;
        next.obfuscation = None;
        next.save(&self.dir)?;
        *st = next;
        drop(cur);
        (self.log)(&cbb_core::said!("cbb: this device is no hub of the group any more"));
        Ok(())
    }

    /// The hub's own forwarder, its address and its pin, while it is a hub
    /// with one.
    pub fn own_forwarder(&self) -> Option<(String, [u8; 32])> {
        let cur = self.st.lock().unwrap();
        let f = cur.as_ref().filter(|s| s.is_hub)?.forwarder.as_ref()?;
        Some((f.endpoint.to_string(), super::serve::pin_bytes(&f.pin).ok()?))
    }

    /// Whether sync over the internet is on here: the device goes through
    /// its hubs.
    pub fn is_on(&self) -> bool {
        self.st.lock().unwrap().as_ref().is_some_and(|s| !s.paused)
    }

    /// Whether the device has its tunnel keys, with sync over the internet on
    /// or off: it asks the hubs it meets for their offers then.
    pub fn has_keys(&self) -> bool {
        self.st.lock().unwrap().is_some()
    }

    /// Whether this device is a hub now.
    pub fn is_hub_now(&self) -> bool {
        self.st.lock().unwrap().as_ref().is_some_and(|s| s.is_hub)
    }

    /// The hubs whose offers this device keeps, by device ID in hex.
    pub fn held_hubs(&self) -> Vec<String> {
        self.st.lock().unwrap().as_ref().map(|s| s.hubs.iter().map(|h| h.device.clone()).collect()).unwrap_or_default()
    }

    /// The hub a member connection goes through the tunnel to now, if any.
    pub fn through_hub(&self) -> Option<String> {
        if !self.through.load(std::sync::atomic::Ordering::SeqCst) {
            return None;
        }
        self.using.lock().unwrap().as_ref().map(|(d, _)| d.clone())
    }
}

/// A forwarder as a hub command names it (field 11): its address with a
/// port and the pin of its key, from `-forwarder` and `-forwarder-key`
/// (`default` for the project's).
pub fn forwarder_named(fwd: &str, key: &str) -> Result<Option<(String, [u8; 32])>> {
    let Some(f) = super::serve::forwarder_of(fwd, key)? else { return Ok(None) };
    Ok(Some((f.endpoint.to_string(), super::serve::pin_bytes(&f.pin)?)))
}

fn key_value(k: &[u8]) -> Value<'_> {
    cbb_core::format::Key::new(cbb_core::format::Alg::X25519, k).to_value()
}

/// The parts of the tunnel's VLESS settings that the offer carries: the user
/// ID, the web server's port, the site's name and the path.
/// The offer's map of a way over VLESS (`tables::VLESS`) from its parts.
/// What an invitation of this hub says of it (`Away::guest_way`): its
/// key, its addresses, the group's obfuscation settings, and its way
/// through the forwarder over VLESS, the forwarder's endpoint with it.
pub struct GuestWay {
    pub key: [u8; 32],
    pub endpoints: Vec<String>,
    pub obfuscation: Option<cbb_core::msg::Obfuscation>,
    pub bypass: Option<(String, VlessWay)>,
}

fn vless_map((id, port, host, path): &([u8; 16], u16, String, Option<String>)) -> Value<'_> {
    let mut v = vec![(1, Value::Bytes(id)), (2, Value::Uint(u64::from(*port))), (3, Value::Text(host))];
    if let Some(p) = path {
        v.push((4, Value::Text(p)));
    }
    Value::Map(v)
}

fn vless_parts(v: &serde_json::Value) -> Option<([u8; 16], u16, String, Option<String>)> {
    let id = cbb_core::vless::parse_id(v.get("id")?.as_str()?).ok()?;
    let port = v.get("endpoint")?.as_str()?.parse::<std::net::SocketAddr>().ok()?.port();
    let host = v.get("server_name")?.as_str()?.to_string();
    let path = v.get("path").and_then(|p| p.as_str()).map(str::to_string);
    Some((id, port, host, path))
}

/// The `result` that answers a client's `tunnel` with the hub's offer: its ID
/// from the tag (`hubkey::offer_id`), the hub, done, and the offer.
pub fn offer_result(hub: &DeviceId, confirm: &[u8; 32], offer: &[u8]) -> Result<Vec<u8>> {
    let offer =
        cbb_core::format::cbor::decode(offer).map_err(|r| Error::msg(cbb_core::en!("the hub's offer breaks {}", r)))?;
    let id = hubkey::offer_id(confirm);
    let v = Value::Map(vec![
        (cbb_core::format::frame::FIELD_T, Value::Uint(cbb_core::msg::tables::T_RESULT)),
        (2, Value::Bytes(&id)),
        (3, Value::Bytes(&hub.0)),
        (4, Value::Uint(1)),
        (6, offer),
    ]);
    Ok(cbb_core::format::frame::write(&v))
}
