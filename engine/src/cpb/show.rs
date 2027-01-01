// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The group and its copy as the app API says them.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use cbb_api::v1::{self as api, engine_hello_result::Role, why::Level};
use cbb_core::bus::DeviceId;
use cbb_core::bus::clip::Held;
use cbb_core::bus::error::FULL;
use cbb_core::bus::group_copy::{Former, NAME};
use cbb_core::bus::mark::{DeviceKind, KeyPlace};
use cbb_core::bus::member::{Member, Met, Waiting};
use cbb_core::bus::message::{Id, Mac};
use cbb_core::bus::node::{Role as BusRole, StopReason};

use super::content::{html, shown};
use super::disk::{KEY_LOST, Over};
use super::{Setup, lock};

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
        BusRole::Member if m.standing().me.is_some_and(|me| m.settings().is_admin(me)) => Role::Admin,
        BusRole::Member | BusRole::NewDevice => Role::Member,
        // One that stopped no longer knows what it was, and a group that is
        // still being made has nobody in it.
        BusRole::Outside | BusRole::HostWithoutGroupState | BusRole::Stopped => Role::Unspecified,
    }
}

/// The copy `h` of the device `m`.
pub fn copy(m: &Member<'_>, h: &Held, now: u64, names: &Names) -> api::Copy {
    let hidden = h.text.is_none();
    let (copy_ms, secret_ms) = (m.settings().copy_ms, m.settings().hidden_ms);
    let (kind, life) = match (h.hidden, &h.media) {
        (true, _) if hidden => (api::CopyKind::SecretHidden, secret_ms),
        (true, _) => (api::CopyKind::Secret, secret_ms),
        (false, None) => (api::CopyKind::Text, copy_ms),
        (false, Some(m)) if m.files() => (api::CopyKind::Files, copy_ms),
        (false, Some(_)) => (api::CopyKind::Media, copy_ms),
    };
    let formatting = h.html.as_ref().map(|t| shown(&html(t.len())));
    api::Copy {
        id: h.id.0.to_vec(),
        origin: Some(names.device(h.source)),
        age_ms: h.here(now),
        kind: kind as i32,
        text: h.text.as_ref().map(|t| t.as_str().to_owned()).unwrap_or_default(),
        media: h.media.iter().flat_map(|m| &m.parts).map(shown).chain(formatting).collect(),
        unread: hidden,
        // What the copy lived before it came here is over.
        ttl_ms: life.saturating_sub(h.age(now).saturating_sub(h.here(now))).max(1),
        place: place(h.id),
    }
}

/// The place of the current copy `id` among those this program showed. Only the
/// group's thread shows copies, and each time the current one, so the places
/// grow in the order in which the copies were made, in another group too.
fn place(id: Id) -> u64 {
    static LAST: Mutex<(Option<Id>, u64)> = Mutex::new((None, 0));
    let mut last = lock(&LAST);
    if last.0 != Some(id) {
        *last = (Some(id), last.1 + 1);
    }
    last.1
}

/// Milliseconds since 1970.
pub fn wall_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or_default()
}

/// Milliseconds since 1970, unless the clock of this device was never set: a
/// small one without a battery begins somewhere in the past.
pub fn time_of_day() -> Option<u64> {
    Some(wall_ms()).filter(|ms| *ms >= FIRST_MS)
}

/// The first of January 2026: no clock that is right says an earlier time.
const FIRST_MS: u64 = 1_767_225_600_000;

/// Whether this device exchanges copies, and whether it is muted.
pub fn standing(m: &Member<'_>, names: &Names) -> api::Standing {
    let (off, muted) = (m.off(), m.muted());
    api::Standing {
        sync_off: off.is_some(),
        sync_off_until_ms: off.map_or(0, |o| o.wall),
        muted: muted.is_some(),
        muted_until_ms: muted.map_or(0, |o| o.wall),
        by: off.and_then(|o| o.by).or(muted.and_then(|o| o.by)).map(|d| names.device(d)),
    }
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
    let halted = matches!(m.waiting(), Some(Waiting::Stopped(_)));
    api::GroupSnapshotResult {
        group: group(m, names),
        root: host(m, names),
        role: role(m) as i32,
        halted,
        copy_ttl_ms: m.settings().copy_ms,
        secret_ttl_ms: m.settings().hidden_ms,
        admins_alone: m.settings().alone,
        ..Default::default()
    }
}

pub fn kind(kind: DeviceKind) -> api::DeviceKind {
    match kind {
        DeviceKind::Unknown => api::DeviceKind::Unspecified,
        DeviceKind::Computer => api::DeviceKind::Computer,
        DeviceKind::Phone => api::DeviceKind::Phone,
        DeviceKind::Watch => api::DeviceKind::Watch,
        DeviceKind::Small => api::DeviceKind::Small,
    }
}

/// Where a device says its key is. Nothing proves it, so it is never
/// `KEY_PROVEN`.
pub fn key(key: KeyPlace) -> api::KeyLevel {
    match key {
        KeyPlace::Unknown => api::KeyLevel::Unspecified,
        KeyPlace::File => api::KeyLevel::KeyFiles,
        KeyPlace::Hardware => api::KeyLevel::KeyHardware,
    }
}

/// A hardware address as people write it; empty for none.
fn mac(m: Option<Mac>) -> String {
    m.map(|m| m.map(|b| cbb_core::bytes::hex(&[b])).join(":")).unwrap_or_default()
}

/// The devices of the group this one knows of ([`Member::devices`]), itself
/// first.
/// `near` are those the app reaches over a link of its own.
pub fn devices(m: &Member<'_>, now: u64, names: &Names, setup: &Setup, near: &[Vec<u8>]) -> Vec<api::Device> {
    let me = api::Device {
        id: names.me().id,
        name: setup.name.clone(),
        kind: kind(DeviceKind::of(&setup.about.form)) as i32,
        key: key(m.about().key) as i32,
        os: setup.about.os.clone(),
        os_version: setup.about.os_version.clone(),
        version: setup.about.version.clone(),
        mac: mac(setup.about.mac),
        form: setup.about.form.clone(),
        online: true,
        root: role(m) == Role::Root,
        admin: role(m) == Role::Admin,
        self_: true,
        actions: m.muted().iter().map(|_| "unmute".to_owned()).collect(),
        standing: Some(standing(m, names)).filter(|s| s.sync_off || s.muted),
        ..Default::default()
    };
    // The bus has the person's changes of the group on its host alone. A
    // new name for a device is not among them: it is not built yet.
    let host = m.standing().role == BusRole::Host;
    let actions = |d: &Met, muted: bool| -> Vec<String> {
        let (near, carries, wakes) = (d.near, d.carries, m.push_address(d.peer.id).is_some());
        // A closed phone is woken for what it alone gets. One that this device has not met
        // since its start says then whether it takes files.
        let files = d.takes_files.unwrap_or(wakes) && (near || wakes);
        let d = d.peer.id;
        let mark = if m.settings().is_admin(d) { "take_admin" } else { "make_admin" };
        let copy = if m.settings().lets_keep(d) { "drop_copy" } else { "keep_copy" };
        let copy = m.settings().says(d).kind.keeps_copy().then_some(copy);
        let ask = m.adds_alone(d).then_some("ask_again");
        let owner = ["remove", mark].into_iter().chain(copy).chain(ask).filter(|_| host);
        // Any device mutes another one that hears it now, or wakes for it.
        let mute = (near || wakes).then_some(if muted { "unmute" } else { "mute" });
        let does = [("paste", near && carries.paste), ("actions", near && carries.actions), ("send_files", files)];
        let does = does.into_iter().filter(|(_, on)| *on).map(|(a, _)| a);
        owner.chain(mute).chain(does).map(String::from).collect()
    };
    let wall = wall_ms();
    let other = |d: Met| {
        let muted = d.muted.filter(|o| !o.over(now));
        let actions = actions(&d, muted.is_some());
        let about = d.about.unwrap_or_default();
        let id = d.peer.id.0.to_vec();
        let close = !d.near && near.contains(&id);
        let admin = m.settings().is_admin(d.peer.id);
        // What the main device noted at its admission stays, whatever the
        // device says of itself later.
        let noted = m.says_now(d.peer.id);
        let is = if noted.kind == DeviceKind::Unknown { DeviceKind::of(&about.form) } else { noted.kind };
        let standing = api::Standing {
            sync_off: d.off,
            muted: muted.is_some(),
            muted_until_ms: muted.map_or(0, |o| o.wall),
            ..Default::default()
        };
        api::Device {
            id,
            name: d.peer.name,
            kind: kind(is) as i32,
            key: key(noted.key) as i32,
            os: about.os,
            os_version: about.os_version,
            version: about.version,
            form: about.form,
            mac: mac(about.mac),
            online: d.near || close,
            near: close,
            last_seen_ms: d.peer.heard.map_or(0, |at| wall.saturating_sub(now.saturating_sub(at))),
            root: d.peer.host,
            admin,
            leaving: d.left,
            group_copy: d.copy,
            adds_alone: m.adds_alone(d.peer.id),
            actions,
            standing: (d.off || muted.is_some()).then_some(standing),
            ..Default::default()
        }
    };
    // One that left is the host's to remove; for the others it is gone.
    let others = m.devices().into_iter().filter(|d| host || !d.left).map(other);
    let others: Vec<api::Device> = others.collect();
    [me].into_iter().chain(others).collect()
}

/// What the group tells the person: which devices left it by themselves, whose
/// key another device uses too, and after a move that the recovery key of before is needed until another device
/// has the new copy of the group.
pub fn notices(m: &Member<'_>) -> Vec<api::Notice> {
    let left = m.devices().into_iter().filter(|d| d.left).map(|d| {
        let device = cbb_core::bytes::hex(&d.peer.id.0);
        api::Notice {
            // The number of its session: it may come and leave once more.
            id: format!("left/{device}/{}", d.peer.boots),
            kind: "device_left".into(),
            args: [("device".to_owned(), device), ("name".to_owned(), d.peer.name)].into(),
            dismissable: true,
        }
    });
    let here = |kind: &str| {
        let device = m.standing().me.map(|d| cbb_core::bytes::hex(&d.0)).unwrap_or_default();
        api::Notice { id: format!("{kind}/{device}"), kind: kind.into(), args: Default::default(), dismissable: false }
    };
    let last = m.needs_last_key().then(|| here("last_recovery_key"));
    let former = former_keys(m);
    let copied = m.devices().into_iter().filter(|d| d.peer.copied && !d.left).map(|d| {
        let (kind, device) = ("device_key_copied", cbb_core::bytes::hex(&d.peer.id.0));
        api::Notice {
            id: format!("{kind}/{device}"),
            kind: kind.into(),
            args: [("device".to_owned(), device), ("name".to_owned(), d.peer.name)].into(),
            dismissable: false,
        }
    });
    let conflict = m.conflict().map(|e| {
        let kind = "group_conflict";
        let id = format!("{kind}/{}.{}", e.epoch, e.state);
        api::Notice { id, kind: kind.into(), args: Default::default(), dismissable: false }
    });
    conflict.into_iter().chain(last).chain(former).chain(copied).chain(left).collect()
}

/// The admins of a group that moved here may add no device alone any more, since
/// the owner key is in the chip.
pub fn asks_each_time(process: &str) -> api::Notice {
    let kind = "admins_chip_key";
    api::Notice { id: format!("{kind}/{process}"), kind: kind.into(), args: Default::default(), dismissable: true }
}

/// The recovery keys that moved the group here act for it until the person is
/// rid of them, which they can be once another device has the copy that the new
/// one opens.
fn former_keys(m: &Member<'_>) -> Vec<api::Notice> {
    if m.standing().role != BusRole::Host || m.needs_last_key() {
        return Vec::new();
    }
    let fresh = m.fresh_copy_on().and_then(|d| m.devices().into_iter().find(|x| x.peer.id == d));
    let fresh = fresh.map(|d| ("name".to_owned(), d.peer.name));
    let former = m.group_copy().map_or(&[][..], |c| c.recoveries.former());
    let one = |f: &Former| {
        let card = f
            .place
            .map(|p| [("yubikey".to_owned(), p.serial.to_string()), ("slot".to_owned(), format!("{:02X}", p.slot))]);
        api::Notice {
            id: format!("{FORMER}/{}", cbb_core::bytes::hex(&f.name)),
            kind: FORMER.into(),
            args: fresh.clone().into_iter().chain(card.into_iter().flatten()).collect(),
            dismissable: true,
        }
    };
    former.iter().map(one).collect()
}

const FORMER: &str = "former_recovery_key";

/// The recovery key that such a notice is about.
pub fn former_key(id: &str) -> Option<[u8; NAME]> {
    let name = id.strip_prefix(FORMER)?.strip_prefix('/')?;
    let (pairs, rest) = name.as_bytes().as_chunks::<2>();
    let byte = |p: &[u8; 2]| u8::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok();
    let name: Option<Vec<u8>> = pairs.iter().map(byte).collect();
    name.filter(|_| rest.is_empty())?.try_into().ok()
}

/// The person made the group and kept no recovery key: only this device can
/// change the group, for as long as it lives.
pub fn recovery_not_saved(m: &Member<'_>) -> api::Notice {
    let kind = "recovery_not_saved";
    let device = m.standing().me.map(|d| cbb_core::bytes::hex(&d.0)).unwrap_or_default();
    api::Notice { id: format!("{kind}/{device}"), kind: kind.into(), args: Default::default(), dismissable: true }
}

fn reason(code: &str, level: Level) -> api::Why {
    api::Why { code: code.into(), level: level as i32, ..Default::default() }
}

const REMOVED: &str = "removed";
const CLOSED: &str = "group_closed";

/// Why this device is in its last group no longer.
pub fn over(over: Over) -> api::Why {
    let code = match over {
        Over::Removed => REMOVED,
        Over::Closed => CLOSED,
    };
    reason(code, Level::Stop)
}

/// The group stopped on this device by an error. A key that is lost has a
/// reason of its own, and so have damaged records and a group of an earlier
/// CBB: the person leaves the group, and joins it again or makes a new one. A
/// full disk is one that they put right themselves.
pub fn broken(e: &api::Error) -> api::Why {
    let detail = format!("{}: {} ({})", e.code, e.message, e.details);
    let code = match e.code.as_str() {
        KEY_LOST => "key_lost",
        "records/older" => "group_older",
        "records/damaged" | "bus/broken_record" => "damaged",
        FULL => "disk_full",
        _ => "broken",
    };
    api::Why { value: e.code.clone(), detail, ..reason(code, Level::Stop) }
}

/// What the local network says of this device.
#[derive(Default)]
pub struct Network {
    /// The interfaces in networks where it opens no port, while it opens it in
    /// no other one.
    pub quiet: Vec<String>,
    /// A place whose clock is off, or else the one here, and by how many
    /// minutes it is ahead.
    pub clock_off: Option<(String, i64)>,
    /// The addresses a person named where somebody else is.
    pub unproven: Vec<String>,
}

/// After so many days without the host a device says so: a weekend may pass
/// without it. The device may have been removed while it was off, or the group
/// went on with another host that it cannot follow, and nobody tells it.
const UNMET_DAYS: u64 = 3;

/// Whether this device did not meet its host for days.
fn unmet(m: &Member<'_>, now: u64) -> Option<api::Why> {
    let (met, days) = m.met(now).filter(|(_, days)| *days >= UNMET_DAYS && role(m) != Role::Root)?;
    let detail = format!("last met at {met} ms since 1970");
    Some(api::Why { value: days.to_string(), detail, ..reason("not_met", Level::Stop) })
}

/// Why nobody of the group is here, what the person can change first.
fn nobody(m: &Member<'_>, now: u64, net: &Network) -> Vec<api::Why> {
    let named = |n: &String| api::DeviceRef { name: n.clone(), ..Default::default() };
    let stop = |code, detail| api::Why { detail, ..reason(code, Level::Stop) };
    let mut all = Vec::new();
    if let Some((place, ahead)) = &net.clock_off {
        all.push(stop("clock_off", format!("the clock of {place} is {ahead} min ahead of the one here")));
    }
    if !net.quiet.is_empty() {
        all.push(api::Why { devices: net.quiet.iter().map(named).collect(), ..reason("new_network", Level::Stop) });
    }
    all.extend(unmet(m, now));
    all
}

/// The addresses a person named that are of no device of the group.
fn no_proof(net: &Network, level: Level) -> impl Iterator<Item = api::Why> {
    net.unproven.iter().map(move |at| api::Why { value: at.clone(), ..reason("no_proof", level) })
}

/// Why this device does not sync, the reason that stops the most first;
/// empty when everything does.
pub fn why(m: &Member<'_>, now: u64, names: &Names, net: &Network) -> Vec<api::Why> {
    let near_any = m.devices().iter().any(|d| d.near);
    let mut here = if near_any { Vec::new() } else { nobody(m, now, net) };
    here.extend(no_proof(net, Level::Stop).filter(|_| !near_any));
    match m.waiting() {
        Some(Waiting::Stopped(StopReason::Removed)) => return vec![reason(REMOVED, Level::Stop)],
        Some(Waiting::Stopped(StopReason::GroupClosed)) => return vec![reason(CLOSED, Level::Stop)],
        Some(Waiting::Stopped(r)) => {
            // The bus stops for one reason more, a boot count at its end, which
            // only a copy of the key that counted on brings about.
            return vec![api::Why { detail: r.name().to_owned(), ..reason("key_copied", Level::Stop) }];
        }
        Some(Waiting::Behind) => {
            return vec![api::Why { detail: "CPB_EVENT_UPDATE_UNAVAILABLE".into(), ..reason("behind", Level::Stop) }];
        }
        Some(Waiting::Suspended) => return vec![reason("nothing_here", Level::Stop)],
        _ if m.off().is_some() => {
            let until_ms = m.off().map_or(0, |o| o.wall);
            return vec![api::Why { until_ms, ..reason("sync_off", Level::Stop) }];
        }
        // A device that meets nobody does not meet the host either.
        _ if !here.is_empty() => return here,
        // The host answers each session of a device before it exchanges.
        Some(Waiting::Host) => {
            if let Some(w) = unmet(m, now) {
                return vec![w];
            }
            return vec![api::Why { device: host(m, names), ..reason("host_silent", Level::Stop) }];
        }
        None => {}
    }
    let (near, away): (Vec<Met>, Vec<Met>) = m.devices().into_iter().filter(|d| !d.left).partition(|d| d.near);
    if near.is_empty() {
        return vec![reason("alone", Level::Stop)];
    }
    let off = near.iter().filter(|d| d.off);
    let muted = near.iter().filter(|d| d.muted.is_some_and(|o| !o.over(now)));
    let of = |code, devices: Vec<api::DeviceRef>| api::Why { devices, ..reason(code, Level::Info) };
    let found = [
        of("devices_offline", away.iter().map(|d| names.device(d.peer.id)).collect()),
        of("devices_sync_off", off.map(|d| names.device(d.peer.id)).collect()),
        of("devices_muted", muted.map(|d| names.device(d.peer.id)).collect()),
    ];
    let found = found.into_iter().filter(|w| !w.devices.is_empty());
    let me = m.muted().map(|o| api::Why { until_ms: o.wall, ..reason("muted", Level::Warn) });
    me.into_iter().chain(found).chain(no_proof(net, Level::Info)).collect()
}
