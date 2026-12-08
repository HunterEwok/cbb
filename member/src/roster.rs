// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The devices of the group as `cbb status` and the apps
//! show them (`control::Device`), from the records of 0.6 (`State`) and
//! the hellos of the devices connected now. What a device may do comes
//! from its record; what it says of itself (its form, versions, mode and
//! mute) from its hello, and is only shown.

use std::collections::HashMap;

use cbb_core::format::print::os_name;
use cbb_core::records::body::{
    CAP_ADMIN, CAP_DIALS, CAP_HUB, RIGHT_HUB, ROLE_LEAF, ROLE_MEMBER, ROLE_PHONE, ROLE_WATCH, STORE_FILE,
    STORE_HARDWARE, STORE_PROVEN, STORE_ROOTLESS,
};
use cbb_core::records::eval::DeviceState;
use cbb_core::records::{DeviceId, KeyHash, RecordSet, State};

use crate::control::Device;
use crate::hello::Hello;

/// The names of the hello's `form` numbers (format 9.3), 0 for none.
const FORMS: [&str; 13] = [
    "", "laptop", "desktop", "phone", "tablet", "tv", "board", "server", "router", "console", "watch", "retro", "other",
];

/// The name of a form number; empty for none or one this version does not
/// name.
pub fn form_name(n: u64) -> &'static str {
    usize::try_from(n).ok().and_then(|i| FORMS.get(i)).copied().unwrap_or("")
}

/// The form number of a name, 0 for none.
pub fn form_number(name: &str) -> u64 {
    FORMS.iter().position(|f| !f.is_empty() && *f == name).map_or(0, |i| i as u64)
}

/// A device ID as the views and the commands' targets show it: hex.
pub fn id_text(id: &DeviceId) -> String {
    id.0.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn role_name(r: u64) -> &'static str {
    match r {
        ROLE_MEMBER => "member",
        ROLE_PHONE => "phone",
        ROLE_WATCH => "watch",
        ROLE_LEAF => "leaf",
        _ => "unknown",
    }
}

pub(crate) fn store_name(s: u64) -> &'static str {
    match s {
        STORE_FILE => "file",
        STORE_HARDWARE => "hardware",
        STORE_ROOTLESS => "rootless",
        STORE_PROVEN => "proven",
        _ => "",
    }
}

fn caps_names(c: u64) -> Vec<String> {
    [("admin", CAP_ADMIN), ("dials", CAP_DIALS), ("hub", CAP_HUB)]
        .iter()
        .filter(|(_, b)| c & b != 0)
        .map(|(n, _)| (*n).to_string())
        .collect()
}

/// The caps' bits of their names, as a computer's service is told them;
/// a name this version does not know counts for nothing, and neither does
/// `admin`, which this version writes no more (D-148).
pub fn caps_number(names: &[String]) -> u64 {
    [("dials", CAP_DIALS), ("hub", CAP_HUB)]
        .iter()
        .filter(|(n, _)| names.iter().any(|x| x == n))
        .fold(0, |c, (_, b)| c | b)
}

fn mac_text(m: &[u8; 6]) -> String {
    m.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(":")
}

/// What this device says of itself, as its own hello would.
#[derive(Clone, Debug, Default)]
pub struct Me {
    pub id: DeviceId,
    /// Its mode, `shared` or `own`.
    pub mode: String,
    /// Muted until this wall time, 0 for until it is lifted; None when not
    /// muted.
    pub muted_until_ms: Option<i64>,
    pub form: String,
    pub os_version: String,
    pub version: String,
    pub mac: String,
}

fn from_record(d: &DeviceState, state: &State, is_admin: &dyn Fn(&KeyHash) -> bool) -> Device {
    // An admin key the records name that the set does not count as an
    // admin's (a root's, or the recovery key's) shows as none.
    // A frozen admin is no admin until the freeze ends (core group.rs).
    let admin = !d.frozen && d.admin.is_some_and(|h| is_admin(&h));
    Device {
        id: id_text(&d.id),
        name: d.name.clone(),
        role: role_name(d.role).into(),
        caps: caps_names(d.caps),
        os: if d.os == 0 { String::new() } else { os_name(d.os).into() },
        store: store_name(d.store).into(),
        admin,
        root: state.root_device == Some(d.id),
        frozen: d.frozen,
        listed: true,
        may_hub: !d.frozen && (admin || d.rights & RIGHT_HUB != 0),
        hub: state.hubs.contains(&d.id),
        forward_only: crate::writers::is_forward_only(d.rights),
        ..Device::default()
    }
}

fn with_hello(d: &mut Device, h: &Hello, now_ms: i64) {
    d.online = true;
    d.last_seen_ms = now_ms;
    d.form = form_name(h.device.form).into();
    d.os_version.clone_from(&h.device.os_version);
    d.version.clone_from(&h.device.version);
    d.mac = h.device.mac.as_ref().map(mac_text).unwrap_or_default();
    d.mode = match h.mode {
        1 => "shared".into(),
        2 => "own".into(),
        _ => String::new(),
    };
    d.muted = h.muted;
    d.muted_until_ms = if h.muted && h.muted_for_ms > 0 {
        now_ms.saturating_add(i64::try_from(h.muted_for_ms).unwrap_or(i64::MAX))
    } else {
        0
    };
    if d.os.is_empty() && h.os != 0 {
        d.os = os_name(h.os).into();
    }
}

/// The devices of the group: every device the records name, in their
/// order, this device marked and filled from what it knows of itself, the
/// connected ones from their hellos.
pub fn devices(set: &RecordSet, me: &Me, hellos: &HashMap<DeviceId, Hello>, now_ms: i64) -> Vec<Device> {
    devices_in(&set.state(), &|h| set.is_admin(h), me, hellos, now_ms)
}

/// Adds to the list what the records and hellos do not tell: which devices
/// offered an admin key, at pairing or on their connection since, that no
/// root took back, and wait for the root to make them admins
/// (`offers_admin`, from the keys kept in `mesh`'s folder), and which this
/// device reaches only through a connected member (`through_hub`, shown
/// online).
pub fn reached(list: &mut [Device], mesh: &crate::mesh::Mesh) {
    let through: std::collections::HashSet<String> =
        mesh.connected().iter().flat_map(|p| mesh.reach_of(p)).map(|d| id_text(&d)).collect();
    let st = mesh.state();
    // A key the root took back is no offer: the device makes a new one.
    let fresh = |point: &[u8]| {
        let hash = cbb_core::records::Key::es256(point.to_vec()).hash();
        let set = mesh.set();
        let taken = set.lock().unwrap_or_else(std::sync::PoisonError::into_inner).admin_key_taken_back(&st, &hash);
        !taken && !st.revoked.contains(&hash)
    };
    for d in list.iter_mut() {
        d.offers_admin =
            !d.admin && !d.root && crate::offered::get(mesh.dir(), &d.id).ok().flatten().is_some_and(|p| fresh(&p));
        if !d.this && !d.online && through.contains(&d.id) {
            d.online = true;
            d.through_hub = true;
        }
    }
}

/// Fills in what this device (the one marked `this`) may do to each device
/// now, as the records and the devices' state allow (`Device::actions`):
/// the apps show these actions and no others, the same on every platform.
/// The service still checks each action when it comes.
pub fn actions(list: &mut [Device]) {
    let (root, admin, phone) = list.iter().find(|d| d.this).map_or((false, false, false), |me| {
        // Only a phone has a watch paired with it.
        (me.root, !me.frozen && (me.root || me.admin), me.form == "phone" || me.role == "phone")
    });
    for d in list.iter_mut() {
        let member = d.role == "member";
        let rootless = d.store == "rootless";
        // A key in a file is never an admin's (D-151).
        let in_file = rootless || d.store == "file";
        let mut out: Vec<&str> = Vec::new();
        if admin {
            out.push("rename");
        }
        if !d.this && admin && !d.root {
            out.push("remove");
        }
        if d.this || admin {
            out.push(if d.muted { "unmute" } else { "mute" });
        }
        // A hub stops being one on its own word too.
        if d.this && d.hub && !admin {
            out.push("stop_hub");
        }
        if admin && member && !rootless && !d.frozen {
            if d.hub {
                out.push("stop_hub");
            } else if d.may_hub || (root && d.caps.iter().any(|c| c == "hub")) {
                // The root names a computer that may serve among the hubs
                // as it makes it one (writers::name_hub); an admin cannot.
                out.push("make_hub");
            }
        }
        if root && !d.this && !d.root {
            if d.admin {
                out.push("take_admin");
            } else if (d.offers_admin || (phone && d.role == "watch")) && !d.frozen && !in_file {
                // A watch with no offer makes a new key when the root's
                // phone asks it, as the root makes it an admin (D-144); a
                // root that is no phone has no link to a watch, and waits
                // for the watch's own offer.
                out.push("make_admin");
            }
        }
        if admin && !d.this && !d.root {
            if d.frozen {
                out.push("thaw");
            } else if d.admin {
                out.push("freeze");
            }
        }
        d.actions = out.into_iter().map(str::to_string).collect();
    }
}

/// As devices, from the state, with is_admin telling the keys of admins.
fn devices_in(
    state: &State,
    is_admin: &dyn Fn(&KeyHash) -> bool,
    me: &Me,
    hellos: &HashMap<DeviceId, Hello>,
    now_ms: i64,
) -> Vec<Device> {
    let order = state.hub_order();
    state
        .devices
        .iter()
        .map(|rec| {
            let mut d = from_record(rec, state, is_admin);
            d.hub_rank = order.iter().position(|h| *h == rec.id).map_or(0, |i| i + 1);
            if rec.id == me.id {
                d.this = true;
                d.online = true;
                d.last_seen_ms = now_ms;
                (d.form, d.os_version, d.version, d.mac) =
                    (me.form.clone(), me.os_version.clone(), me.version.clone(), me.mac.clone());
                d.mode.clone_from(&me.mode);
                if let Some(until) = me.muted_until_ms {
                    d.muted = true;
                    d.muted_until_ms = until;
                }
            } else if let Some(h) = hellos.get(&rec.id) {
                with_hello(&mut d, h, now_ms);
            }
            d
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use cbb_core::records::Key;
    use cbb_core::records::eval::DeviceState;

    use super::*;
    use crate::hello;

    fn dev(n: u8, name: &str) -> DeviceState {
        let key = Key::es256(vec![n; 65]);
        DeviceState {
            id: key.device_id(),
            key,
            name: name.into(),
            role: ROLE_MEMBER,
            rights: 0,
            skip: 0,
            caps: CAP_ADMIN,
            os: 1,
            store: STORE_HARDWARE,
            proof: 0,
            admin: None,
            powers: 0,
            commands: 0,
            frozen: false,
            replaces: None,
            guarded: false,
            by_root: true,
        }
    }

    #[test]
    fn devices_come_from_the_records_and_the_hellos() {
        let (a, b, c) = (dev(1, "desk"), dev(2, "laptop"), dev(3, "pi"));
        let mut state = State { devices: vec![a.clone(), b.clone(), c.clone()], ..State::default() };
        state.devices.sort_by_key(|d| d.id);
        state.root_device = Some(a.id);
        state.hubs = vec![c.id];
        let me =
            Me { id: a.id, mode: "shared".into(), muted_until_ms: Some(0), form: "desktop".into(), ..Me::default() };
        let mut h = Hello { mode: 2, muted: true, muted_for_ms: 1000, ..Hello::default() };
        h.device = hello::Device { form: form_number("laptop"), version: "0.6.0".into(), ..hello::Device::default() };
        let hellos = HashMap::from([(b.id, h)]);
        let admin_key = Key::es256(vec![9; 65]).hash();
        state.devices[2].admin = Some(admin_key);
        let out = devices_in(&state, &|_| false, &me, &hellos, 5000);
        assert!(out.iter().all(|d| !d.admin), "a key the set counts as no admin's shows as none");
        let out = devices_in(&state, &|h| *h == admin_key, &me, &hellos, 5000);
        assert!(out.iter().any(|d| d.admin));
        let get = |id: &DeviceId| out.iter().find(|d| d.id == id_text(id)).unwrap();
        let desk = get(&a.id);
        assert!(desk.this && desk.root && desk.online && desk.muted);
        assert_eq!((desk.form.as_str(), desk.os.as_str(), desk.store.as_str()), ("desktop", "linux", "hardware"));
        assert_eq!(desk.caps, vec!["admin".to_string()]);
        let laptop = get(&b.id);
        assert!(laptop.online && !laptop.this);
        assert_eq!((laptop.form.as_str(), laptop.mode.as_str(), laptop.muted_until_ms), ("laptop", "own", 6000));
        let pi = get(&c.id);
        assert!(pi.hub && !pi.online && pi.listed);
        assert_eq!(id_text(&c.id).len(), 32);
        let names = vec!["hub".to_string(), "admin".to_string(), "fly".to_string()];
        assert_eq!(caps_number(&names), CAP_HUB, "admin is written no more");
        assert_eq!(caps_names(CAP_ADMIN | CAP_HUB), vec!["admin".to_string(), "hub".to_string()], "and shown");
    }

    fn shown(name: &str, role: &str) -> Device {
        Device { id: name.into(), name: name.into(), role: role.into(), ..Device::default() }
    }

    fn acts(d: &Device) -> Vec<&str> {
        d.actions.iter().map(String::as_str).collect()
    }

    /// Each device's actions follow what this device may do: the root may
    /// make an admin of a device that offered a key and take an admin's
    /// rights back; an admin manages members, and removes, freezes and
    /// unfreezes other admins (D-148), but not the root nor admins' rights;
    /// a phone is never a hub; a plain member only mutes itself.
    #[test]
    fn actions_follow_this_devices_rights_and_the_devices_state() {
        let mut root = shown("phone", "phone");
        (root.this, root.root) = (true, true);
        let mut pc = shown("pc", "member");
        (pc.offers_admin, pc.may_hub) = (true, true);
        let mut admin = shown("mac", "member");
        (admin.admin, admin.hub) = (true, true);
        let other_phone = shown("ipad", "phone");
        let watch = shown("wrist", "watch");
        let mut list = vec![root, pc, admin, other_phone, watch];
        actions(&mut list);
        assert_eq!(acts(&list[4]), ["rename", "remove", "mute", "make_admin"], "a watch makes a new key when asked");
        // A root computer has no link to a watch: it waits for the watch's
        // own offer.
        let mut desk = list.clone();
        (desk[0].role, desk[0].form) = ("member".into(), "laptop".into());
        actions(&mut desk);
        assert_eq!(acts(&desk[4]), ["rename", "remove", "mute"], "no key asked of a watch by a computer");
        desk[4].offers_admin = true;
        actions(&mut desk);
        assert_eq!(acts(&desk[4]), ["rename", "remove", "mute", "make_admin"], "the watch's own offer");
        list.pop();
        assert_eq!(acts(&list[0]), ["rename", "mute"], "the root's own device");
        assert_eq!(acts(&list[1]), ["rename", "remove", "mute", "make_hub", "make_admin"]);
        assert_eq!(acts(&list[2]), ["rename", "remove", "mute", "stop_hub", "take_admin", "freeze"]);
        assert_eq!(acts(&list[3]), ["rename", "remove", "mute"], "a phone is never a hub");
        list[1].store = "file".into();
        actions(&mut list);
        assert_eq!(
            acts(&list[1]),
            ["rename", "remove", "mute", "make_hub"],
            "a key in a file is a hub's, never an admin's"
        );
        list[1].store = "hardware".into();
        actions(&mut list);

        // On an admin: no rights of admins to give or take, but another
        // admin is removed, frozen and unfrozen like any admin does.
        for d in &mut list {
            d.this = false;
        }
        (list[0].this, list[2].this) = (false, true);
        list[1].muted = true;
        list[3].admin = true;
        actions(&mut list);
        assert_eq!(acts(&list[0]), ["rename", "mute"], "the root is never removed");
        assert_eq!(acts(&list[1]), ["rename", "remove", "unmute", "make_hub"]);
        assert_eq!(acts(&list[3]), ["rename", "remove", "mute", "freeze"], "another admin");
        list[3].frozen = true;
        actions(&mut list);
        assert_eq!(acts(&list[3]), ["rename", "remove", "mute", "thaw"], "a frozen admin");
        (list[3].admin, list[3].frozen) = (false, false);

        // On a plain member: only its own mute.
        list[2].this = false;
        list[3].this = true;
        actions(&mut list);
        assert_eq!(acts(&list[3]), ["mute"]);
        assert!(acts(&list[1]).is_empty());
    }
}
