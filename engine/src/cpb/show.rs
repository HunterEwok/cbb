// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The group and its copy as the app API says them.

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use cbb_api::v1::{self as api, engine_hello_result::Role, group_snapshot_result::Stop, why::Level};
use cbb_core::bus::DeviceId;
use cbb_core::bus::clip::Held;
use cbb_core::bus::member::{Member, Met, Waiting};
use cbb_core::bus::message::Mac;
use cbb_core::bus::node::{Role as BusRole, StopReason};

use super::Setup;

/// How long a copy and a secret live in a group whose settings say nothing
/// else.
const COPY_MS: u64 = 300_000;
const SECRET_MS: u64 = 60_000;

/// What the devices are called: another device by the name the group owner
/// gave it, this one by its own.
pub struct Names {
    me: Option<DeviceId>,
    own: String,
    others: BTreeMap<DeviceId, String>,
}

impl Names {
    pub fn of(m: &Member<'_>, own: &str) -> Names {
        let others = m.devices().into_iter().map(|d| (d.peer.id, d.peer.name)).collect();
        Names { me: m.standing().me, own: own.to_owned(), others }
    }

    pub fn device(&self, id: DeviceId) -> api::DeviceRef {
        let other = || self.others.get(&id).cloned().unwrap_or_default();
        let name = if self.me == Some(id) { self.own.clone() } else { other() };
        api::DeviceRef { id: id.0.to_vec(), name }
    }

    pub fn me(&self) -> api::DeviceRef {
        self.me.map(|id| self.device(id)).unwrap_or_default()
    }

    pub fn all(&self) -> Vec<String> {
        self.others.values().chain([&self.own]).filter(|n| !n.is_empty()).cloned().collect()
    }
}

pub fn role(m: &Member<'_>) -> Role {
    match m.standing().role {
        BusRole::Host | BusRole::HostAfterClosure => Role::Root,
        BusRole::Member | BusRole::NewDevice => Role::Member,
        // One that stopped no longer knows what it was.
        BusRole::Outside | BusRole::Stopped => Role::Unspecified,
    }
}

pub fn copy(h: &Held, now: u64, names: &Names) -> api::Copy {
    api::Copy {
        id: h.id.0.to_vec(),
        origin: Some(names.device(h.source)),
        age_ms: h.age(now),
        kind: api::CopyKind::Text as i32,
        text: h.text.as_ref().map(|t| t.as_str().to_owned()).unwrap_or_default(),
        ttl_ms: COPY_MS,
        ..Default::default()
    }
}

/// Milliseconds since 1970.
pub fn wall_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or_default()
}

/// Whether this device exchanges copies.
pub fn standing(m: &Member<'_>) -> api::Standing {
    let off = m.off();
    api::Standing { sync_off: off.is_some(), sync_off_until_ms: off.map_or(0, |o| o.wall), ..Default::default() }
}

fn host(m: &Member<'_>, names: &Names) -> Option<api::DeviceRef> {
    if role(m) == Role::Root {
        return Some(names.me());
    }
    m.devices().iter().find(|d| d.peer.host).map(|d| names.device(d.peer.id))
}

/// What the person tells one group from another by. The bus names a group by
/// its host, so this is the start of the host's ID; before the host answered
/// in this session it is not known.
pub fn group(m: &Member<'_>, names: &Names) -> String {
    let Some(host) = host(m, names) else { return "…".to_owned() };
    let pairs = host.id.chunks(2).take(4).map(cbb_core::bytes::hex);
    pairs.collect::<Vec<_>>().join(" ")
}

pub fn snapshot(m: &Member<'_>, names: &Names) -> api::GroupSnapshotResult {
    let stopped = matches!(m.waiting(), Some(Waiting::Stopped(_)));
    api::GroupSnapshotResult {
        group: group(m, names),
        root: host(m, names),
        role: role(m) as i32,
        frozen: m.waiting() == Some(Waiting::Suspended),
        stop: if stopped { Stop::Full } else { Stop::None } as i32,
        halted: stopped,
        copy_ttl_ms: COPY_MS,
        secret_ttl_ms: SECRET_MS,
        ..Default::default()
    }
}

fn kind(form: &str) -> api::DeviceKind {
    match form {
        "phone" | "tablet" => api::DeviceKind::Phone,
        "watch" => api::DeviceKind::Watch,
        "board" => api::DeviceKind::Small,
        "" => api::DeviceKind::Unspecified,
        _ => api::DeviceKind::Computer,
    }
}

/// A hardware address as people write it; empty for none.
fn mac(m: Option<Mac>) -> String {
    m.map(|m| m.map(|b| cbb_core::bytes::hex(&[b])).join(":")).unwrap_or_default()
}

/// The devices of the group this one met since its start, itself first.
/// `near` are those the app reaches over a link of its own.
pub fn devices(m: &Member<'_>, now: u64, names: &Names, setup: &Setup, near: &[Vec<u8>]) -> Vec<api::Device> {
    let me = api::Device {
        id: names.me().id,
        name: setup.name.clone(),
        kind: kind(&setup.about.form) as i32,
        os: setup.about.os.clone(),
        os_version: setup.about.os_version.clone(),
        version: setup.about.version.clone(),
        mac: mac(setup.about.mac),
        form: setup.about.form.clone(),
        online: true,
        root: role(m) == Role::Root,
        self_: true,
        ..Default::default()
    };
    // The bus has the person's changes of the group on its host alone, and
    // no name of its own beside the group owner's.
    let actions: Vec<String> = if me.root { ["rename", "remove"].map(String::from).to_vec() } else { Vec::new() };
    let wall = wall_ms();
    let other = |d: Met| {
        let about = d.about.unwrap_or_default();
        let id = d.peer.id.0.to_vec();
        let close = !d.near && near.contains(&id);
        api::Device {
            id,
            name: d.peer.name,
            kind: kind(&about.form) as i32,
            os: about.os,
            os_version: about.os_version,
            version: about.version,
            form: about.form,
            mac: mac(about.mac),
            online: d.near || close,
            near: close,
            last_seen_ms: wall.saturating_sub(now.saturating_sub(d.peer.heard)),
            root: d.peer.host,
            actions: actions.clone(),
            standing: d.off.then(|| api::Standing { sync_off: true, ..Default::default() }),
            ..Default::default()
        }
    };
    let others = m.devices().into_iter().map(other);
    [me].into_iter().chain(others).collect()
}

fn reason(code: &str, level: Level) -> api::Why {
    api::Why { code: code.into(), level: level as i32, ..Default::default() }
}

pub fn not_in_group() -> api::Why {
    reason("not_in_group", Level::Stop)
}

/// The group stopped on this device by an error.
pub fn broken(e: &api::Error) -> api::Why {
    let detail = format!("{}: {} ({})", e.code, e.message, e.details);
    api::Why { value: e.code.clone(), detail, ..reason("broken", Level::Stop) }
}

/// Why this device does not sync, the reason that stops the most first;
/// empty when everything does.
pub fn why(m: &Member<'_>, names: &Names, quiet: &[String]) -> Vec<api::Why> {
    let near_any = m.devices().iter().any(|d| d.near);
    match m.waiting() {
        Some(Waiting::Stopped(StopReason::Removed)) => return vec![reason("removed", Level::Stop)],
        Some(Waiting::Stopped(r)) => {
            return vec![api::Why { detail: r.name().to_owned(), ..reason("stopped", Level::Stop) }];
        }
        Some(Waiting::Suspended) => return vec![reason("nothing_here", Level::Stop)],
        _ if m.off().is_some() => {
            let until_ms = m.off().map_or(0, |o| o.wall);
            return vec![api::Why { until_ms, ..reason("sync_off", Level::Stop) }];
        }
        // A device that keeps silent here meets nobody, the host neither.
        _ if !quiet.is_empty() && !near_any => {
            let devices = quiet.iter().map(|n| api::DeviceRef { name: n.clone(), ..Default::default() }).collect();
            return vec![api::Why { devices, ..reason("new_network", Level::Stop) }];
        }
        // The host answers each session of a device before it exchanges.
        Some(Waiting::Host) => {
            return vec![api::Why { device: host(m, names), ..reason("host_silent", Level::Stop) }];
        }
        None => {}
    }
    let (near, away): (Vec<Met>, Vec<Met>) = m.devices().into_iter().partition(|d| d.near);
    if near.is_empty() {
        return vec![reason("alone", Level::Stop)];
    }
    let off = near.iter().filter(|d| d.off);
    let of = |code, devices: Vec<api::DeviceRef>| api::Why { devices, ..reason(code, Level::Info) };
    let found = [
        of("devices_offline", away.iter().map(|d| names.device(d.peer.id)).collect()),
        of("devices_sync_off", off.map(|d| names.device(d.peer.id)).collect()),
    ];
    found.into_iter().filter(|w| !w.devices.is_empty()).collect()
}
