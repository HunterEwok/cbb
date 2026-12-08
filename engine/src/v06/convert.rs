// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The answers and events of the core 0.6's JSON (docs/core-api.md, "The
//! member's operations") as the API's messages, and the API's arrangement
//! edits as the member's JSON.

use crate::error;
use cbb_api::v1 as api;
use cbb_core::bytes::b64;
use serde_json::{Value, json};

use super::At;

/// The bytes of a hex text; nothing when it is no hex.
pub fn id_bytes(s: &str) -> Vec<u8> {
    let s = s.trim();
    if !s.len().is_multiple_of(2) || !s.is_ascii() {
        return Vec::new();
    }
    s.as_bytes()
        .chunks(2)
        .map(|h| core::str::from_utf8(h).ok().and_then(|h| u8::from_str_radix(h, 16).ok()))
        .collect::<Option<Vec<u8>>>()
        .unwrap_or_default()
}

pub fn device_ref(id: &str, name: &str) -> api::DeviceRef {
    api::DeviceRef { id: id_bytes(id), name: name.into() }
}

/// A device as manage's answers name it: `{device, name}`.
pub fn named(v: &Value) -> api::DeviceRef {
    device_ref(&text(v.at("device")), &text(v.at("name")))
}

pub fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

pub fn b64_field(v: &Value) -> Vec<u8> {
    v.as_str().and_then(b64::decode_str).unwrap_or_default()
}

fn int(v: &Value) -> u64 {
    v.as_u64().or_else(|| v.as_i64().map(|i| i.max(0).unsigned_abs())).unwrap_or_default()
}

/// The wall clock in Unix milliseconds.
pub fn wall_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// A part of a manifest or of a fetch's answer.
fn part(p: &Value) -> api::MediaPart {
    api::MediaPart {
        r#type: text(p.at("type")),
        path: text(p.at("path")),
        dir: p.at("dir").as_bool().unwrap_or(false),
        size: int(p.at("size")),
        file: text(p.at("file")),
        data: Vec::new(),
    }
}

pub fn parts(v: &Value) -> Vec<api::MediaPart> {
    v.as_array().map(|ps| ps.iter().map(part).collect()).unwrap_or_default()
}

/// A copy, as `current` and the event `copy` give it.
pub fn copy(c: &Value) -> api::Copy {
    let media = parts(c.at("media").at("parts"));
    let kind = match c.at("kind").as_str() {
        Some("secret") => api::CopyKind::Secret,
        Some("media") if media.iter().any(|p| !p.path.is_empty()) => api::CopyKind::Files,
        Some("media") => api::CopyKind::Media,
        _ => api::CopyKind::Text,
    };
    api::Copy {
        id: id_bytes(&text(c.at("id"))),
        origin: Some(device_ref(&text(c.at("origin")), "")),
        age_ms: int(c.at("age_ms")),
        kind: kind as i32,
        text: text(c.at("text")),
        media,
        unread: c.at("unread").as_bool().unwrap_or(false),
        ttl_ms: int(c.at("ttl_ms")),
    }
}

/// The answer of swap and opened.
pub fn swap(v: &Value) -> api::ClipButtonResult {
    api::ClipButtonResult {
        sends: v.at("sends").as_bool().unwrap_or(false),
        copy: (!v.at("copy").is_null()).then(|| copy(v.at("copy"))),
    }
}

/// The member's standing, `{sync_off, sync_off_ms, muted, muted_ms}`, whose
/// times are what is left (0 for until lifted), as the API's ends.
pub fn standing(v: &Value) -> api::Standing {
    let until = |left: u64| if left == 0 { 0 } else { wall_ms().saturating_add(left) };
    api::Standing {
        sync_off: v.at("sync_off").as_bool().unwrap_or(false),
        sync_off_until_ms: until(int(v.at("sync_off_ms"))),
        muted: v.at("muted").as_bool().unwrap_or(false),
        muted_until_ms: until(int(v.at("muted_ms"))),
        by: None,
    }
}

fn key_level(s: &str) -> api::KeyLevel {
    match s {
        "proven" => api::KeyLevel::KeyProven,
        "hardware" => api::KeyLevel::KeyHardware,
        "file" => api::KeyLevel::KeyFiles,
        _ => api::KeyLevel::Unspecified,
    }
}

/// The op `group` and the event `state`.
pub fn snapshot(g: &Value) -> api::GroupSnapshotResult {
    use api::engine_hello_result::Role;
    use api::group_snapshot_result::Stop;
    let me = text(g.at("me").at("device"));
    let root = text(g.at("root_device"));
    let name_of = |id: &str| {
        g.at("devices")
            .as_array()
            .and_then(|ds| ds.iter().find(|d| d.at("device").as_str() == Some(id)))
            .map(|d| text(d.at("name")))
    };
    let role = if !me.is_empty() && me == root {
        Role::Root
    } else if g.at("me").at("admin").as_bool() == Some(true) {
        Role::Admin
    } else {
        Role::Member
    };
    let stop = match g.at("stop").as_str() {
        Some("secrets") => Stop::Secrets,
        Some("full") => Stop::Full,
        _ => Stop::None,
    };
    api::GroupSnapshotResult {
        group: text(g.at("group")),
        root: (!root.is_empty()).then(|| device_ref(&root, &name_of(&root).unwrap_or_default())),
        root_generation: 0,
        role: role as i32,
        rights: None,
        frozen: g.at("me").at("frozen").as_bool().unwrap_or(false),
        stop: stop as i32,
        halted: g.at("halted").as_bool().unwrap_or(false),
        update_needed: g.at("update_needed").as_bool().unwrap_or(false) || g.at("too_old").as_bool().unwrap_or(false),
        copy_ttl_ms: g.at("ttl_ms").as_u64().unwrap_or(300_000),
        secret_ttl_ms: g.at("secret_ttl_ms").as_u64().unwrap_or(60_000),
        key_level: key_level(g.at("key_level").as_str().unwrap_or_default()) as i32,
        hardware_for_helpers: false,
        change_arriving: g.at("change_arriving").as_bool().unwrap_or(false),
        // The phone's group view names no conflicts; why says the group
        // stopped.
        conflicts: Vec::new(),
    }
}

pub fn notice(n: &Value) -> api::Notice {
    let args = n
        .at("args")
        .as_object()
        .map(|o| o.iter().map(|(k, v)| (k.clone(), v.as_str().map_or_else(|| v.to_string(), str::to_string))).collect())
        .unwrap_or_default();
    api::Notice {
        id: text(n.at("id")),
        kind: text(n.at("kind")),
        args,
        // As testdata/interop/member-group.json reads a notice that does
        // not say: the member refuses to dismiss one that is not.
        dismissable: n.at("dismissable").as_bool().unwrap_or(true),
    }
}

pub fn whys(v: &Value) -> Vec<api::Why> {
    use api::why::Level;
    let one = |w: &Value| api::Why {
        code: text(w.at("code")),
        level: match w.at("level").as_str() {
            Some("stop") => Level::Stop,
            Some("warn") => Level::Warn,
            Some("info") => Level::Info,
            _ => Level::Unspecified,
        } as i32,
        until_ms: int(w.at("until_ms")),
        device: w.at("device").as_str().map(|d| device_ref("", d)),
        devices: w
            .at("devices")
            .as_array()
            .map(|ds| ds.iter().map(|d| device_ref("", d.as_str().unwrap_or_default())).collect())
            .unwrap_or_default(),
        value: w.at("value").as_str().map_or_else(
            || if w.at("value").is_null() { String::new() } else { w.at("value").to_string() },
            str::to_string,
        ),
        detail: text(w.at("detail")),
    };
    v.as_array().map(|ws| ws.iter().map(one).collect()).unwrap_or_default()
}

/// A device of the op `devices` (`control::Device`).
fn device(d: &Value) -> api::Device {
    let kind = match d.at("role").as_str() {
        Some("phone") => api::DeviceKind::Phone,
        Some("watch") => api::DeviceKind::Watch,
        Some("leaf") => api::DeviceKind::Small,
        Some(_) => api::DeviceKind::Computer,
        None => api::DeviceKind::Unspecified,
    };
    let muted = d.at("muted").as_bool().unwrap_or(false);
    api::Device {
        id: id_bytes(&text(d.at("id"))),
        name: text(d.at("name")),
        display_name: String::new(),
        kind: kind as i32,
        os: text(d.at("os")),
        os_version: text(d.at("os_version")),
        version: text(d.at("version")),
        online: d.at("online").as_bool().unwrap_or(false),
        last_seen_ms: int(d.at("last_seen_ms")),
        root: d.at("root").as_bool().unwrap_or(false),
        admin: d.at("admin").as_bool().unwrap_or(false),
        frozen: d.at("frozen").as_bool().unwrap_or(false),
        relay: d.at("hub").as_bool().unwrap_or(false),
        hub_rank: int(d.at("hub_rank")) as u32,
        rights: None,
        standing: Some(api::Standing {
            sync_off: d.at("mode").as_str() == Some("own"),
            sync_off_until_ms: 0,
            muted,
            muted_until_ms: if muted { int(d.at("muted_until_ms")) } else { 0 },
            by: None,
        }),
        key: key_level(d.at("store").as_str().unwrap_or_default()) as i32,
        self_: d.at("self").as_bool().unwrap_or(false),
        unlisted: d.get("listed").is_some_and(|l| l == &Value::Bool(false)),
        leaving: false,
        offers_admin: d.at("offers_admin").as_bool().unwrap_or(false),
        through_hub: d.at("through_hub").as_bool().unwrap_or(false),
        near: false,
        // The app's state sets it (state.rs).
        hub_stage: 0,
        rootless: d.at("store").as_str() == Some("rootless"),
        may_hub: d.at("may_hub").as_bool().unwrap_or(false),
        forward_only: d.at("forward_only").as_bool().unwrap_or(false),
        mode: text(d.at("mode")),
        mac: text(d.at("mac")),
        caps: d.at("caps").as_array().map(|c| c.iter().map(text).collect()).unwrap_or_default(),
        form: text(d.at("form")),
        actions: d.at("actions").as_array().map(|c| c.iter().map(text).collect()).unwrap_or_default(),
    }
}

pub fn devices(v: &Value) -> Vec<api::Device> {
    v.as_array().map(|ds| ds.iter().map(device).collect()).unwrap_or_default()
}

/// The view's tiles (`member/src/view.rs`): each device as the op
/// `devices` gives it, named here by its ID.
pub fn view(v: &Value) -> api::DevicesViewResult {
    let id = |d: &Value| id_bytes(&text(d.at("id")));
    let tile = |t: &Value| -> Option<api::Tile> {
        let t = if let Some(d) = t.get("device") {
            api::tile::Tile::Device(id(d))
        } else {
            let c = t.get("collection")?;
            api::tile::Tile::Collection(api::Collection {
                id: text(c.at("id")),
                name: text(c.at("name")),
                devices: c.at("devices").as_array()?.iter().map(id).collect(),
            })
        };
        Some(api::Tile { tile: Some(t) })
    };
    api::DevicesViewResult {
        tiles: v.at("tiles").as_array().map(|ts| ts.iter().filter_map(tile).collect()).unwrap_or_default(),
        online: int(v.at("online")) as u32,
        others: int(v.at("others")) as u32,
        custom: v.at("custom").as_bool().unwrap_or(false),
        warnings: whys(v.at("warnings")),
    }
}

fn tile_ref(t: Option<api::Tile>) -> Option<Value> {
    Some(match t?.tile? {
        api::tile::Tile::Device(d) => json!({ "device": cbb_core::bytes::hex(&d) }),
        api::tile::Tile::Collection(c) => json!({ "collection": c.id }),
    })
}

/// An arrangement edit as the member's `arrange` (core/src/arrange.rs, Op).
pub fn arrange(a: api::DevicesArrange) -> Result<Value, api::Error> {
    use api::devices_arrange::Op;
    let hex = |d: &[u8]| cbb_core::bytes::hex(d);
    Ok(match a.op.ok_or_else(|| error::refused("api/args", "Say how to arrange the devices."))? {
        Op::Move(m) => {
            let item = tile_ref(m.item).ok_or_else(|| error::refused("api/args", "Say what to move."))?;
            json!({ "op": "move", "item": item, "before": tile_ref(m.before) })
        }
        Op::Into(i) => json!({ "op": "into", "device": hex(&i.device), "collection": i.collection }),
        Op::Out(o) => json!({ "op": "out", "device": hex(&o.device) }),
        Op::New(n) => {
            json!({ "op": "new", "name": n.name, "devices": n.devices.iter().map(|d| hex(d)).collect::<Vec<_>>() })
        }
        Op::Rename(r) => json!({ "op": "rename", "collection": r.collection, "name": r.name }),
        Op::Ungroup(u) => json!({ "op": "ungroup", "collection": u.collection }),
        Op::Reset(_) => json!({ "op": "reset" }),
    })
}

/// `away` and `away_status`: `{away, period_due, period_overdue}`, with
/// `away` null while sync over the internet is off.
pub fn away(v: &Value) -> api::Away {
    let a = v.at("away");
    let hub = a.at("hub_device").as_str().filter(|s| !s.is_empty()).map(|d| device_ref(d, ""));
    let endpoint = |e: &Value| -> Option<api::Endpoint> {
        if e.is_null() {
            return None;
        }
        Some(api::Endpoint {
            endpoint: text(e.at("endpoint")),
            connected: e.at("connected").as_bool().unwrap_or(false),
            online: e.at("online").as_array().map_or(0, |o| o.len() as u32),
            registered: e.at("registered").as_bool().unwrap_or(false),
            seen_ms: 0,
            entries_stale: e.at("entries_stale").as_bool().unwrap_or(false),
            project: e.at("project").as_bool().unwrap_or(false),
            error: text(e.at("error")),
            detail: text(e.at("detail")),
        })
    };
    api::Away {
        on: !a.is_null(),
        through: hub.clone().filter(|_| a.at("through").as_bool() == Some(true)),
        hub,
        standby: a.at("standby").as_bool().unwrap_or(false),
        relay: endpoint(a.at("relay")),
        forwarder: endpoint(a.at("forwarder")),
        keys_in_file: a.at("keys_in_file").as_bool().unwrap_or(false),
        error: text(a.at("error")),
        detail: text(a.at("detail")),
        period_due: v.at("period_due").as_bool().unwrap_or(false),
        period_overdue: v.at("period_overdue").as_bool().unwrap_or(false),
        serving: a.at("hub").as_bool().unwrap_or(false),
        obfuscated: a.at("obfuscated").as_bool().unwrap_or(false),
        vless: a.at("vless").as_bool().unwrap_or(false),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn ids_are_hex_or_nothing() {
        assert_eq!(id_bytes("0aff"), vec![0x0a, 0xff]);
        assert!(id_bytes("abc").is_empty());
        assert!(id_bytes("zz").is_empty());
    }

    #[test]
    fn a_copy_of_files_and_a_secret() {
        let c = copy(&json!({
            "id": "0102", "origin": "0a0b", "age_ms": 5, "kind": "media", "text": "",
            "media": {"size": 3, "parts": [{"type": "", "path": "a.txt", "size": 3}]},
            "unread": true, "key": "0102", "ttl_ms": null,
        }));
        assert_eq!((c.id, c.kind, c.media.len(), c.ttl_ms), (vec![1, 2], api::CopyKind::Files as i32, 1, 0));
        let s = copy(&json!({ "id": "01", "origin": "02", "kind": "secret", "text": "pw", "ttl_ms": 60000 }));
        assert_eq!((s.kind, s.ttl_ms), (api::CopyKind::Secret as i32, 60_000));
    }

    #[test]
    fn a_device_says_whether_it_may_be_a_hub_and_how_it_syncs() {
        let d = devices(&json!([{ "id": "0a", "name": "pi", "role": "member", "may_hub": true,
            "forward_only": true, "mode": "receive", "mac": "aa:bb:cc:dd:ee:ff", "hub": true,
            "caps": ["admin", "hub"], "form": "board" }]));
        assert_eq!(d.len(), 1);
        assert_eq!((d[0].caps.clone(), d[0].form.as_str()), (vec!["admin".to_string(), "hub".to_string()], "board"));
        assert!(d[0].may_hub && d[0].forward_only && d[0].relay);
        assert_eq!((d[0].mode.as_str(), d[0].mac.as_str()), ("receive", "aa:bb:cc:dd:ee:ff"));
        let bare = devices(&json!([{ "id": "0b", "name": "deck" }]));
        assert!(!bare[0].may_hub && !bare[0].forward_only && bare[0].mode.is_empty());
        assert!(bare[0].caps.is_empty() && bare[0].form.is_empty());
    }

    #[test]
    fn a_hub_says_how_its_tunnel_hides() {
        let a = away(&json!({ "away": { "hub": true, "obfuscated": true, "vless": true } }));
        assert!(a.on && a.serving && a.obfuscated && a.vless);
        let off = away(&json!({ "away": null }));
        assert!(!off.on && !off.serving);
    }

    #[test]
    fn the_standing_ends_at_a_time() {
        let s = standing(&json!({ "sync_off": true, "sync_off_ms": 0, "muted": true, "muted_ms": 1000 }));
        assert!(s.sync_off && s.muted);
        assert_eq!(s.sync_off_until_ms, 0);
        assert!(s.muted_until_ms >= wall_ms());
    }

    #[test]
    fn the_group_names_its_role_and_root() {
        let g = json!({
            "group": "R0", "root": "x", "root_device": "aa", "me": {"device": "aa", "admin": false, "frozen": false},
            "stop": "secrets", "halted": false, "update_needed": false, "too_old": true, "change_arriving": false,
            "key_level": "hardware", "ttl_ms": null, "secret_ttl_ms": 30000,
            "devices": [{"device": "aa", "name": "Phone"}],
        });
        let s = snapshot(&g);
        assert_eq!(s.role, api::engine_hello_result::Role::Root as i32);
        assert_eq!(s.root.unwrap().name, "Phone");
        assert_eq!((s.copy_ttl_ms, s.secret_ttl_ms), (300_000, 30_000));
        assert!(s.update_needed);
        assert_eq!(s.stop, api::group_snapshot_result::Stop::Secrets as i32);
    }

    #[test]
    fn arrangement_edits_become_the_members() {
        let a = api::DevicesArrange {
            op: Some(api::devices_arrange::Op::Move(api::devices_arrange::Move {
                item: Some(api::Tile { tile: Some(api::tile::Tile::Device(vec![0xab])) }),
                before: Some(api::Tile {
                    tile: Some(api::tile::Tile::Collection(api::Collection { id: "c1".into(), ..Default::default() })),
                }),
            })),
        };
        let v = arrange(a).unwrap();
        assert_eq!(v, json!({ "op": "move", "item": {"device": "ab"}, "before": {"collection": "c1"} }));
        let op: cbb_core::arrange::Op = serde_json::from_value(v).unwrap();
        assert!(matches!(op, cbb_core::arrange::Op::Move { .. }));
        assert!(arrange(api::DevicesArrange { op: None }).is_err());
    }

    /// The member's view (member/src/view.rs, Tile) carries each device
    /// whole; a tile that is neither is left out.
    #[test]
    fn the_view_names_each_tiles_devices() {
        let v = view(&json!({
            "tiles": [
                {"device": {"id": "0a", "name": "Phone", "self": true}},
                {"collection": {"id": "c1", "name": "Desk", "devices": [{"id": "0b"}, {"id": "0c"}]}},
                {"other": {}},
            ],
            "online": 1, "others": 2, "custom": true,
        }));
        let tiles: Vec<_> = v.tiles.into_iter().map(|t| t.tile.unwrap()).collect();
        assert_eq!(tiles.len(), 2);
        assert!(matches!(&tiles[0], api::tile::Tile::Device(d) if d == &[0x0a]));
        let api::tile::Tile::Collection(c) = &tiles[1] else { panic!() };
        assert_eq!((c.id.as_str(), c.name.as_str(), c.devices.clone()), ("c1", "Desk", vec![vec![0x0b], vec![0x0c]]));
        assert_eq!((v.online, v.others, v.custom), (1, 2, true));
        let fresh = view(&json!({ "tiles": [], "custom": "no" }));
        assert!(fresh.tiles.is_empty() && !fresh.custom);
    }

    /// testdata/interop/member-group.json: the member's group and notices,
    /// as an admin phone sees them.
    #[test]
    fn the_members_group_and_notices_read_as_the_api() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../testdata/interop/member-group.json");
        let v: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let g = snapshot(v.at("group"));
        assert_eq!(g.group, "q83vEjRWeJCrze8SNFZ4kA==");
        let root = g.root.unwrap();
        assert_eq!((root.id, root.name.as_str()), (vec![1; 16], "Root phone"));
        assert_eq!(g.role, api::engine_hello_result::Role::Admin as i32);
        assert_eq!(g.stop, api::group_snapshot_result::Stop::Secrets as i32);
        assert!(!g.halted && !g.frozen);
        assert!(g.update_needed, "too old is an update needed");
        assert!(g.change_arriving);
        let mut me = v.at("group").clone();
        me["me"]["device"] = me["root_device"].clone();
        assert_eq!(snapshot(&me).role, api::engine_hello_result::Role::Root as i32);

        let notices: Vec<api::Notice> = v.at("notices").as_array().unwrap().iter().map(notice).collect();
        assert_eq!(
            notices.iter().map(|n| n.kind.as_str()).collect::<Vec<_>>(),
            ["admins_silent", "change_arriving", "root_room_waiting"]
        );
        assert_eq!(notices[0].args["days_left"], "5");
        assert_eq!(notices[2].args["percent"], "72");
        assert_eq!(notices.iter().map(|n| n.dismissable).collect::<Vec<_>>(), [true, false, true]);
    }

    /// Every edit the apps send becomes the core's (cbb_core::arrange::Op).
    #[test]
    fn every_arrangement_edit_is_the_cores() {
        use api::devices_arrange::{Into, New, Op, Out, Rename, Reset, Ungroup};
        for op in [
            Op::Into(Into { device: vec![0xab], collection: "c1".into() }),
            Op::Out(Out { device: vec![0xab] }),
            Op::New(New { name: "Desk".into(), devices: vec![vec![0xab], vec![0xcd]] }),
            Op::Rename(Rename { collection: "c1".into(), name: "Home".into() }),
            Op::Ungroup(Ungroup { collection: "c1".into() }),
            Op::Reset(Reset {}),
        ] {
            let v = arrange(api::DevicesArrange { op: Some(op) }).unwrap();
            let parsed: Result<cbb_core::arrange::Op, _> = serde_json::from_value(v.clone());
            assert!(parsed.is_ok(), "{v}");
        }
        let new = arrange(api::DevicesArrange { op: Some(Op::New(New { name: "D".into(), devices: Vec::new() })) });
        assert_eq!(new.unwrap(), json!({ "op": "new", "name": "D", "devices": [] }));
    }

    #[test]
    fn away_off_is_null() {
        let a = away(&json!({ "away": null, "period_due": true }));
        assert!(!a.on && a.period_due);
        let a = away(
            &json!({ "away": {"hub_device": "0a", "through": true, "relay": {"endpoint": "r", "online": ["x"]}} }),
        );
        assert!(a.on);
        assert_eq!(a.through.unwrap().id, vec![0x0a]);
        assert_eq!(a.relay.unwrap().online, 1);
    }
}
