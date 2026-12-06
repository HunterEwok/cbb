// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The admin key a device offers the group's root on its own connection
//! (docs/protocol.md, section 10, "A new admin key"): message
//! `admin-offer` (t 31). A device offers its admin key when it paired; once
//! the root took that key back, the device makes a new one and offers it
//! here, so that the root can make it an admin again without a new
//! pairing. The root keeps the offer as a pairing's (`crate::offered`).

use cbb_core::format::cbor::Value;
use cbb_core::format::{Alg, frame};
use cbb_core::identity::ExternalKey;
use cbb_core::msg::member as m;
use cbb_core::records::body::{ROLE_LEAF, ROLE_WATCH, STORE_ROOTLESS};
use cbb_core::records::{DeviceId, Key, State};

use super::{Mesh, hex};
use crate::error::{Error, Result};

/// The frame of an `admin-offer` of key for device of group.
pub fn frame(key: &dyn ExternalKey, group: &cbb_core::format::GroupId, device: &DeviceId) -> Result<Vec<u8>> {
    let pop = cbb_core::join::sign_admin_offer(key, group, device)?;
    let point = key.public();
    let v = Value::Map(vec![
        (frame::FIELD_T, Value::Uint(m::T_ADMIN_OFFER)),
        (2, Value::Array(vec![Value::Uint(Alg::Es256.number()), Value::Bytes(&point)])),
        (3, Value::Bytes(&pop)),
    ]);
    Ok(frame::write(&v))
}

/// Why the root keeps no offer of key from device, or None when it keeps
/// it: the device must be one that may be an admin and is none now, and
/// the key new to the group.
pub fn refusal(st: &State, device: &DeviceId, key: &Key, taken_back: bool) -> Option<&'static str> {
    let Some(d) = st.device(device) else { return Some("it is no device of the group") };
    if st.root_device == Some(d.id) {
        return Some("it is the group's root");
    }
    if d.admin.is_some() {
        return Some("it is an admin already");
    }
    if d.frozen {
        return Some("it is frozen");
    }
    if d.role == ROLE_LEAF {
        return Some("it is a light device, which holds no admin key");
    }
    if d.store == STORE_ROOTLESS {
        return Some("it is installed without root (D-79)");
    }
    let hash = key.hash();
    let used = st.devices.iter().any(|o| o.key.hash() == hash || o.admin == Some(hash))
        || st.roots.contains(&hash)
        || st.revoked.contains(&hash);
    if used || taken_back {
        return Some("the key is not new to the group");
    }
    None
}

impl Mesh {
    /// Offers key to the group's root of st from now on, on every
    /// connection to it, and at once when it is connected; None offers
    /// nothing. Takes no lock of the set: the records' callbacks call it.
    pub fn offer_admin(&self, key: Option<&dyn ExternalKey>, st: &State) -> Result<()> {
        let changed = {
            let mut held = self.admin_offer.lock().unwrap();
            match key {
                // Signed once a key: the records change often.
                Some(k) if held.as_ref().is_some_and(|(p, _)| *p == k.public()) => false,
                Some(k) => {
                    *held = Some((k.public(), frame(k, &st.group, &self.device())?));
                    true
                }
                None => held.take().is_some(),
            }
        };
        if changed && let Some(root) = st.root_device {
            self.offer_admin_on(&root);
        }
        Ok(())
    }

    /// The frame of an `admin-offer` of key for this device (`frame`),
    /// for a phone that keeps it signed.
    pub fn admin_offer_frame(&self, key: &dyn ExternalKey, st: &State) -> Result<Vec<u8>> {
        frame(key, &st.group, &self.device())
    }

    /// Offers the admin key point with frame, an `admin-offer` signed
    /// before (a phone keeps it, as its key signs only with its person),
    /// as offer_admin does.
    pub fn offer_admin_frame(&self, point: Vec<u8>, frame: Vec<u8>, st: &State) {
        let changed = {
            let mut held = self.admin_offer.lock().unwrap();
            let changed = held.as_ref().is_none_or(|(p, _)| *p != point);
            *held = Some((point, frame));
            changed
        };
        if changed && let Some(root) = st.root_device {
            self.offer_admin_on(&root);
        }
    }

    /// Sends this device's offer to peer when peer is the group's root.
    pub(super) fn offer_admin_to(&self, peer: &DeviceId) {
        if self.state().root_device == Some(*peer) {
            self.offer_admin_on(peer);
        }
    }

    fn offer_admin_on(&self, root: &DeviceId) {
        let f = self.admin_offer.lock().unwrap().as_ref().map(|(_, f)| f.clone());
        if let Some(f) = f
            && self.send_to(root, f)
        {
            self.logf(&cbb_core::said!("cbb: offered the group's root {} a new admin key", hex(&root.0[..4])));
        }
    }

    /// On the group's root: keeps point, the new key a watch of the group
    /// made in its Secure Enclave after the root took its admin key back,
    /// as the watch's offer, which "Make admin" names then (D-144). The
    /// watch has no connection of its own: its phone, the root that added
    /// it, hands the key over the same link as when it added the watch.
    pub fn keep_watch_key(&self, device: &DeviceId, point: &[u8]) -> Result<()> {
        let st = self.state();
        if st.root_device != Some(self.device()) {
            return Err(Error::msg(cbb_core::en!("only the group's root takes a watch's new key")));
        }
        if st.device(device).is_none_or(|d| d.role != ROLE_WATCH) {
            return Err(Error::msg(cbb_core::en!("the device is no watch of the group")));
        }
        let key = Key::es256(point.to_vec());
        let taken_back = self.set.lock().unwrap().admin_key_taken_back(&st, &key.hash());
        if let Some(why) = refusal(&st, device, &key, taken_back) {
            return Err(Error::msg(cbb_core::en!("the watch's new key is not kept: {}", why)));
        }
        crate::offered::keep(&self.dir, &crate::roster::id_text(device), point)?;
        let set = self.set.lock().unwrap();
        if let Some(f) = &*self.on_set.read().unwrap() {
            f(&set);
        }
        Ok(())
    }

    /// On the group's root: an offer from peer, kept for `make_admin` when
    /// it holds; else logged and dropped.
    pub(super) fn take_admin_offer(&self, peer: &DeviceId, msg: &[u8]) {
        let st = self.state();
        if st.root_device != Some(self.device()) {
            return;
        }
        let (key, pop) = match read(msg) {
            Ok(r) => r,
            Err(why) => {
                self.logf(&cbb_core::said!("ignored an admin key offered by {}: {why}", hex(&peer.0[..4])));
                return;
            }
        };
        let taken_back = self.set.lock().unwrap().admin_key_taken_back(&st, &key.hash());
        if let Some(why) = refusal(&st, peer, &key, taken_back) {
            self.logf(&cbb_core::said!("ignored an admin key offered by {}: {why}", hex(&peer.0[..4])));
            return;
        }
        if !cbb_core::join::verify_admin_offer(&key, &st.group, peer, &pop) {
            self.logf(&cbb_core::said!(
                "ignored an admin key offered by {}: its proof does not hold",
                hex(&peer.0[..4])
            ));
            return;
        }
        let id = crate::roster::id_text(peer);
        if crate::offered::get(&self.dir, &id).ok().flatten().as_deref() == Some(key.public()) {
            return;
        }
        if let Err(e) = crate::offered::keep(&self.dir, &id, key.public()) {
            self.logf(&cbb_core::said!("cbb: {}", e.for_log()));
            return;
        }
        let name = st.device(peer).map(|d| d.name.clone()).unwrap_or_default();
        self.logf(&cbb_core::said!("cbb: {name} ({id}) offered a new admin key: it can be made an admin"));
        // The views list what this device may do again.
        let set = self.set.lock().unwrap();
        if let Some(f) = &*self.on_set.read().unwrap() {
            f(&set);
        }
    }
}

/// An `admin-offer`'s key and proof, checked against the message's table.
fn read(msg: &[u8]) -> std::result::Result<(Key, Vec<u8>), String> {
    let v = cbb_core::format::cbor::decode(msg).map_err(|e| e.name().to_string())?;
    let v = cbb_core::msg::read_map(&m::ADMIN_OFFER, &v).map_err(|e| e.name().to_string())?;
    let k = v.get(2).ok_or("no key")?;
    let k = cbb_core::format::Key::from_value(k).map_err(|_| "a key that does not read".to_string())?;
    if k.alg != Alg::Es256 || k.check().is_err() {
        return Err("no P-256 key".into());
    }
    let pop = v.get(3).and_then(Value::as_bytes).ok_or("no proof")?;
    Ok((Key::es256(k.public.to_vec()), pop.to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_offer_reads_back_and_proves_itself() {
        let key = cbb_core::identity::FileKey::new(&cbb_core::identity::new_key().unwrap()).unwrap();
        let (group, device) = (DeviceId([1; 16]), DeviceId([2; 16]));
        let f = frame(&key, &group, &device).unwrap();
        let (k, pop) = read(&f[4..]).unwrap();
        assert_eq!(k.public(), key.public().as_slice());
        assert!(cbb_core::join::verify_admin_offer(&k, &group, &device, &pop));
        assert!(!cbb_core::join::verify_admin_offer(&k, &group, &DeviceId([3; 16]), &pop));
        assert!(!cbb_core::join::verify_admin_offer(&k, &DeviceId([4; 16]), &device, &pop));
    }
}
