// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Why a device does not sync (docs/apps.md, "Why it does not sync"): from
//! what a member knows about itself, its group and its link over the internet,
//! the reasons the screen shows, the one that matters most first, each with
//! a stable code, a level and its parameters. The apps only draw them, in
//! their own words for each code; `cbb status` prints the first. Every app
//! and the command line take them from here, so a reason has one test:
//! testdata/why/vectors.json.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::records::DeviceId;
use crate::records::eval::{ConflictKind, State, Stop};

/// What a member knows that bears on its sync. Every field is optional in
/// JSON, so a member fills in what it has; a phone has no quiet networks,
/// for example.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Facts {
    /// The device is in a group.
    pub in_group: bool,
    /// The group's records revoke this device.
    pub removed: bool,
    /// The records freeze this device's keys.
    pub frozen: bool,
    /// How far the group's records stop the exchange: "secrets", "full", or
    /// empty (docs/protocol.md, section 10, "Stopping the exchange").
    pub stop: String,
    /// Two admins conflict: the group stops until a root resolves it.
    pub admins_conflict: bool,
    /// Devices that count for nothing until the root decides: two admins
    /// admitted each differently, or two keys share its ID; by name.
    pub admits_conflict: Vec<String>,
    /// The group's current root has two histories: the group stops.
    pub root_two_histories: bool,
    /// Two records at one step of the recovery chain: the group stops for
    /// good (halted, rule 33).
    pub recovery_fork: bool,
    /// A change of root is arriving: a record of it is not here yet
    /// (`first_missing` or `list_missing`); the peers are asked.
    pub change_arriving: bool,
    /// The records the root's checkpoint names stay missing round after
    /// round (`records::set::MISSING_ROUNDS`).
    pub checkpoint_stuck: bool,
    /// The peers whose recovery chain parts from this device's: they count
    /// another owner, by name.
    pub owner_disagrees: Vec<String>,
    /// The records seal no secrets to this device (`no_secrets_to`).
    pub no_secrets_here: bool,
    /// The records give this device nothing (`nothing_to`).
    pub nothing_here: bool,
    /// Copies that wait for their senders' records: the senders, by name or
    /// ID.
    pub copy_waits: Vec<String>,
    /// The records hold one this version cannot read, or the settings ask
    /// for newer rules: this device stops until it is updated.
    pub update_needed: bool,
    /// Sync is off here (the clipboard is this device's own), until
    /// sync_until_ms in Unix milliseconds, 0 for until it is turned on.
    pub sync_off: bool,
    pub sync_until_ms: i64,
    /// An admin muted this device, until muted_until_ms, 0 for until an
    /// admin unmutes it.
    pub muted: bool,
    pub muted_until_ms: i64,
    /// How many records of a later version this member keeps.
    pub newer: usize,
    /// A newer release the group passed around, which this device does not
    /// run yet.
    pub update: String,
    /// The members connected now.
    pub connected: usize,
    /// The other devices of the group, as this member lists them.
    pub devices: Vec<DeviceFacts>,
    /// The interfaces on networks where this computer has not met its
    /// group, where it does not publish itself.
    pub quiet: Vec<String>,
    /// Members on the local network that could not connect to this device.
    pub unreached: Vec<String>,
    /// Sync over the internet; None while it is off.
    pub away: Option<AwayFacts>,
    /// The group's records let another device than this one be a hub
    /// (`State::hub_order`): with sync over the internet on and no hub's offer
    /// kept, this device has not met that hub on the local network yet.
    pub hub_named: bool,
}

/// Another device of the group.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeviceFacts {
    pub name: String,
    pub online: bool,
    /// Its sync is off, as its hello said.
    pub sync_off: bool,
    pub muted: bool,
}

/// Sync over the internet, as a member's away status says.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AwayFacts {
    /// This device is a hub of the group, waiting (standby) while a hub
    /// above it serves.
    pub hub: bool,
    pub standby: bool,
    /// The hub this device uses; empty while it knows none.
    pub hub_device: String,
    /// Connected to that hub through the tunnel now.
    pub through: bool,
    /// The hub hides its tunnel (AmneziaWG or VLESS).
    pub hidden: bool,
    /// This device meets the others at a relay: whether it is connected.
    pub relay: bool,
    pub relay_connected: bool,
    /// On a hub with a forwarder: whether the forwarder took its
    /// registration, and whether the list of entry points may be stale.
    pub forwarder: bool,
    pub forwarder_registered: bool,
    pub entries_stale: bool,
    /// What went wrong last, for the user.
    pub error: String,
}

/// How much a reason stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// Nothing syncs on this device.
    Stop,
    /// Some copies or some devices do not sync.
    Warn,
    /// Worth knowing; sync works.
    Info,
}

/// One reason, as the screen shows it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reason {
    /// The stable code the apps translate (docs/apps.md lists them).
    pub code: String,
    pub level: Level,
    /// A time, in Unix milliseconds: when sync turns on again, a mute ends
    /// or the certificate ends; 0 when the reason has none.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub until_ms: i64,
    /// A device's name: the hub.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub device: String,
    /// The devices a reason is about, by name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub devices: Vec<String>,
    /// A version, or a count of records as text.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub value: String,
    /// The member's own words for what went wrong, for the details.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub detail: String,
}

fn is_zero(n: &i64) -> bool {
    *n == 0
}

impl Reason {
    fn new(code: &str, level: Level) -> Reason {
        Reason {
            code: code.to_string(),
            level,
            until_ms: 0,
            device: String::new(),
            devices: Vec::new(),
            value: String::new(),
            detail: String::new(),
        }
    }
}

/// The facts the group's records of 0.6 give for the device me: whether
/// they removed or froze it, the group's stops, a change of root arriving,
/// what they give this device, and records of a later version. The member
/// adds what only it knows (the peers that disagree about the owner, the
/// copies that wait, a checkpoint that stays missing, its links).
pub fn group_facts(f: &mut Facts, st: &State, me: &DeviceId) {
    let dev = st.device(me);
    f.in_group = true;
    f.removed = dev.is_none();
    f.frozen = dev.is_some_and(|d| d.frozen);
    f.stop = match st.stop {
        Stop::None => String::new(),
        Stop::Secrets => "secrets".to_string(),
        Stop::Full => "full".to_string(),
    };
    f.admins_conflict = st.conflicts.iter().any(|c| c.kind == ConflictKind::Admins);
    f.admits_conflict = st.conflicts.iter().flat_map(|c| c.blocked.iter().map(|(_, name)| name.clone())).collect();
    f.root_two_histories = st.root_pair.is_some();
    f.recovery_fork = st.fork.is_some();
    f.change_arriving = st.first_missing.is_some() || st.list_missing.is_some();
    f.no_secrets_here = st.no_secrets_to.contains(me);
    f.nothing_here = st.nothing_to.contains(me);
    f.update_needed = st.update_needed || st.too_old;
    f.newer = st.newer.len();
    f.hub_named = st.hub_order().iter().any(|h| h != me);
}

/// The reasons from facts, the one that stops the most first; empty when everything syncs. A device in no group
/// has the one reason `not_in_group`; a removed one only `removed`, since
/// nothing else matters until it leaves.
pub fn diagnose(f: &Facts, _now_ms: i64) -> Vec<Reason> {
    let mut out = Vec::new();
    if !f.in_group {
        out.push(Reason::new("not_in_group", Level::Stop));
        return out;
    }
    if f.removed {
        out.push(Reason::new("removed", Level::Stop));
        return out;
    }
    // The group's stops, the one that halts for good first. Any other
    // full stop of the records is `stopped`.
    let named = f.recovery_fork || f.root_two_histories || f.admins_conflict;
    for (on, code) in [
        (f.recovery_fork, "recovery_fork"),
        (f.root_two_histories, "root_two_histories"),
        (f.admins_conflict, "admins_conflict"),
    ] {
        if on {
            out.push(Reason::new(code, Level::Stop));
        }
    }
    if !f.owner_disagrees.is_empty() {
        let mut r = Reason::new("owner_disagrees", Level::Stop);
        r.devices = f.owner_disagrees.clone();
        out.push(r);
    }
    if f.frozen {
        out.push(Reason::new("frozen", Level::Stop));
    }
    if !f.admits_conflict.is_empty() {
        let mut r = Reason::new("admits_conflict", Level::Warn);
        r.devices = f.admits_conflict.clone();
        out.push(r);
    }
    if f.nothing_here {
        out.push(Reason::new("nothing_here", Level::Stop));
    }
    match f.stop.as_str() {
        "full" if !named => out.push(Reason::new("stopped", Level::Stop)),
        "secrets" => out.push(Reason::new("secrets_stopped", Level::Warn)),
        _ => {}
    }
    if f.no_secrets_here {
        out.push(Reason::new("no_secrets_here", Level::Warn));
    }
    if f.sync_off {
        let mut r = Reason::new("sync_off", Level::Stop);
        r.until_ms = f.sync_until_ms;
        out.push(r);
    }
    if f.connected == 0 {
        out.push(not_connected(f));
    }
    if f.muted {
        let mut r = Reason::new("muted", Level::Warn);
        r.until_ms = f.muted_until_ms;
        out.push(r);
    }
    if let Some(a) = &f.away
        && a.forwarder
        && !a.forwarder_registered
    {
        let mut r = Reason::new(if a.entries_stale { "entries_stale" } else { "forwarder_down" }, Level::Warn);
        r.detail = a.error.clone();
        out.push(r);
    }
    if f.newer > 0 || f.update_needed {
        // A record or a setting this version cannot follow stops it.
        let mut r = Reason::new("newer", if f.update_needed { Level::Stop } else { Level::Warn });
        if f.newer > 0 {
            r.value = f.newer.to_string();
        }
        out.push(r);
    }
    if f.change_arriving {
        out.push(Reason::new("change_arriving", Level::Warn));
    }
    if f.checkpoint_stuck {
        out.push(Reason::new("checkpoint_stuck", Level::Warn));
    }
    if !f.unreached.is_empty() {
        let mut r = Reason::new("unreached", Level::Warn);
        r.devices = f.unreached.clone();
        out.push(r);
    }
    let names = |p: fn(&DeviceFacts) -> bool| -> Vec<String> {
        f.devices.iter().filter(|d| p(d)).map(|d| d.name.clone()).collect()
    };
    // Offline devices matter only while some member is connected: with
    // none, the reason above already says why.
    for (code, list) in [
        ("devices_offline", if f.connected > 0 { names(|d| !d.online) } else { Vec::new() }),
        ("devices_sync_off", names(|d| d.sync_off)),
        ("devices_muted", names(|d| d.muted)),
    ] {
        if !list.is_empty() {
            let mut r = Reason::new(code, Level::Info);
            r.devices = list;
            out.push(r);
        }
    }
    if !f.copy_waits.is_empty() {
        let mut r = Reason::new("copy_waits", Level::Info);
        r.devices = f.copy_waits.clone();
        out.push(r);
    }
    if !f.update.is_empty() {
        let mut r = Reason::new("update", Level::Info);
        r.value = f.update.clone();
        out.push(r);
    }
    // Stable: the order above within a level.
    out.sort_by_key(|r| r.level);
    out
}

/// Why no member is connected: the group's only device, a network where it
/// has not met its group, sync over the internet off, no hub, a hub not met at
/// home yet, the relay or the hub out of reach.
fn not_connected(f: &Facts) -> Reason {
    if f.devices.is_empty() {
        return Reason::new("only_device", Level::Info);
    }
    let Some(a) = &f.away else {
        let mut r = Reason::new(if f.quiet.is_empty() { "away_off" } else { "new_network" }, Level::Stop);
        r.devices = f.quiet.clone();
        return r;
    };
    let mut r = if a.relay {
        Reason::new(if a.relay_connected { "alone" } else { "relay_down" }, Level::Stop)
    } else if a.hub && !a.standby {
        // A serving hub waits for the others to come.
        Reason::new("hub_waiting", Level::Stop)
    } else if a.hub_device.is_empty() && f.hub_named {
        // A hub gives its offer only on a member connection on the local network, or
        // through the group's relay or an invitation's guest tunnel
        // (docs/protocol.md, section 11).
        Reason::new("hub_not_met", Level::Stop)
    } else if a.hub_device.is_empty() {
        Reason::new("no_hub", Level::Stop)
    } else if a.through {
        Reason::new("alone", Level::Stop)
    } else {
        let mut r = Reason::new(if a.hidden { "hub_unreachable" } else { "tunnel_blocked" }, Level::Stop);
        r.device = a.hub_device.clone();
        r
    };
    r.detail = a.error.clone();
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Vector {
        name: String,
        now_ms: i64,
        facts: Facts,
        want: Vec<Reason>,
    }

    #[test]
    fn vectors() {
        let vs: Vec<Vector> = serde_json::from_str(include_str!("../../testdata/why/vectors.json")).unwrap();
        assert!(vs.len() >= 20);
        for v in vs {
            assert_eq!(diagnose(&v.facts, v.now_ms), v.want, "{}", v.name);
        }
    }

    #[test]
    fn everything_syncs() {
        let f = Facts {
            in_group: true,
            connected: 1,
            devices: alloc::vec![DeviceFacts { name: "mac".into(), online: true, ..Default::default() }],
            ..Default::default()
        };
        assert!(diagnose(&f, 1).is_empty());
    }
}
