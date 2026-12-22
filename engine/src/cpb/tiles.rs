// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The tiles of the devices in the order the person gave them, with their
//! collections (docs/apps.md, "Collections and the order of the tiles"; the
//! rules are `cbb_core::arrange`). The order stays on this device.

use cbb_api::v1::{self as api, devices_arrange::Op as Wish, tile::Tile};
use cbb_core::arrange::{Arrangement, Item, Op, Ref};
use cbb_core::bytes::hex;

use super::Place;
use crate::error::{self, Details};

/// Whose arrangement a record is: a device is in one group at a time, and
/// leaving it erases the arrangement.
const GROUP: &str = "";

fn args(message: &str) -> api::Error {
    error::refused("api/args", message)
}

fn reference(t: Option<api::Tile>) -> Option<Ref> {
    Some(match t?.tile? {
        Tile::Device(d) => Ref::Device(hex(&d)),
        Tile::Collection(c) => Ref::Collection(c.id),
    })
}

/// The change `a` asks for.
pub fn change(a: api::DevicesArrange) -> Result<Op, api::Error> {
    Ok(match a.op.ok_or_else(|| args("Say how to arrange the devices."))? {
        Wish::Move(m) => {
            Op::Move { item: reference(m.item).ok_or_else(|| args("Say what to move."))?, before: reference(m.before) }
        }
        Wish::Into(i) => Op::Into { device: hex(&i.device), collection: i.collection },
        Wish::Out(o) => Op::Out { device: hex(&o.device) },
        Wish::New(n) => Op::New { name: n.name, devices: n.devices.iter().map(|d| hex(d)).collect() },
        Wish::Rename(r) => Op::Rename { collection: r.collection, name: r.name },
        Wish::Ungroup(u) => Op::Ungroup { collection: u.collection },
        Wish::Reset(_) => Op::Reset,
    })
}

/// The tiles for `devices`, after `change` when there is one; one that does
/// not fit is refused whole. A device that is not known now keeps its place:
/// the list has only the devices met since the start.
pub fn view(
    place: &dyn Place,
    devices: &[api::Device],
    change: Option<Op>,
) -> Result<api::DevicesViewResult, api::Error> {
    let ids: Vec<String> = devices.iter().map(|d| hex(&d.id)).collect();
    let me = devices.iter().find(|d| d.self_).map(|d| hex(&d.id));
    let kept = place.arrangement().and_then(|b| serde_json::from_slice(&b).ok());
    let mut order = Arrangement::decode(kept.as_ref(), GROUP);
    if let Some(op) = change {
        order.apply(&op, &ids, me.as_deref()).map_err(|e| {
            error::refused("devices/arrange", "The devices cannot be arranged like that.").details(e.to_string())
        })?;
        let bytes = serde_json::to_vec(&order).map_err(|e| error::bug("devices/arrange", e.to_string()))?;
        place.keep_arrangement(&bytes)?;
    }
    let id = |hex: &String| devices.iter().zip(&ids).find(|(_, i)| *i == hex).map(|(d, _)| d.id.clone());
    let tiles = order.view(&ids, me.as_deref()).into_iter().filter_map(|item| {
        let tile = match item {
            Item::Device(d) => Tile::Device(id(&d)?),
            Item::Collection(c) => Tile::Collection(api::Collection {
                devices: c.devices.iter().filter_map(id).collect(),
                id: c.id,
                name: c.name,
            }),
        };
        Some(api::Tile { tile: Some(tile) })
    });
    let others = devices.iter().filter(|d| !d.self_);
    Ok(api::DevicesViewResult {
        tiles: tiles.collect(),
        online: others.clone().filter(|d| d.online).count() as u32,
        others: others.count() as u32,
        custom: !order.items.is_empty(),
        warnings: Vec::new(),
    })
}
