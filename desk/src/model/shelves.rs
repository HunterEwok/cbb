// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The devices and collections in the order of the person, as the engine
//! keeps it (docs/apps.md, "Collections and the order of the tiles").

use std::collections::HashMap;

use super::devices::Reads;
use crate::api::{Collection, Device, DevicesArrange, DevicesViewResult, Tile, devices_arrange, tile};

/// A tile of the window: a device, or a collection with its devices as the group lists them.
#[derive(Debug, Clone)]
pub enum Shelf {
    One(Box<Device>),
    Many(Collection, Vec<Device>),
}

pub fn device_key(id: &str) -> String {
    format!("d:{id}")
}

pub fn device_tile(id: Vec<u8>) -> Tile {
    Tile { tile: Some(tile::Tile::Device(id)) }
}

impl Shelf {
    pub fn of(device: Device) -> Shelf {
        Shelf::One(Box::new(device))
    }

    /// What a change of the order names it by.
    pub fn tile(&self) -> Tile {
        match self {
            Shelf::One(d) => device_tile(d.id.clone()),
            Shelf::Many(c, _) => {
                Tile { tile: Some(tile::Tile::Collection(Collection { id: c.id.clone(), ..Default::default() })) }
            }
        }
    }

    pub fn key(&self) -> String {
        match self {
            Shelf::One(d) => device_key(&d.id_hex()),
            Shelf::Many(c, _) => format!("c:{}", c.id),
        }
    }
}

pub fn of(view: &DevicesViewResult, devices: &[Device]) -> Vec<Shelf> {
    let by_id: HashMap<&[u8], &Device> = devices.iter().rev().map(|d| (&d.id[..], d)).collect();
    let tiles = view.tiles.iter().filter_map(|t| t.tile.as_ref());
    tiles
        .filter_map(|tile| match tile {
            tile::Tile::Device(id) => by_id.get(&id[..]).map(|d| Shelf::of((*d).clone())),
            tile::Tile::Collection(c) => {
                let inside = c.devices.iter().filter_map(|id| by_id.get(&id[..])).map(|d| (*d).clone()).collect();
                Some(Shelf::Many(c.clone(), inside))
            }
        })
        .collect()
}

/// The devices in their order, those in collections among them.
pub fn flat(shelves: &[Shelf]) -> Vec<Device> {
    let of = |s: &Shelf| match s {
        Shelf::One(d) => vec![(**d).clone()],
        Shelf::Many(_, devices) => devices.clone(),
    };
    shelves.iter().flat_map(of).collect()
}

/// The moves of a tile within its level, the same for its menu, the keys and
/// the pointer. This device stays first and is no part of a level.
#[derive(Debug, Clone)]
pub struct Moves {
    pub item: Tile,
    pub level: Vec<Tile>,
}

impl Moves {
    fn index(&self) -> Option<usize> {
        self.level.iter().position(|t| *t == self.item)
    }

    pub fn can_earlier(&self) -> bool {
        self.index().is_some_and(|i| i > 0)
    }

    pub fn can_later(&self) -> bool {
        self.index().is_some_and(|i| i + 1 < self.level.len())
    }

    pub fn to_start(&self) -> Option<DevicesArrange> {
        self.can_earlier().then(|| place(&self.item, self.level.first()))
    }

    pub fn to_end(&self) -> Option<DevicesArrange> {
        self.can_later().then(|| place(&self.item, None))
    }

    pub fn earlier(&self) -> Option<DevicesArrange> {
        self.can_earlier().then(|| place(&self.item, self.index().and_then(|i| self.level.get(i - 1))))
    }

    pub fn later(&self) -> Option<DevicesArrange> {
        self.can_later().then(|| place(&self.item, self.index().and_then(|i| self.level.get(i + 2))))
    }
}

/// The dragged item passes over the target and takes its place.
pub fn over(dragged: &Tile, target: &Tile, level: &[Tile]) -> Option<DevicesArrange> {
    let at = |tile: &Tile| level.iter().position(|t| t == tile);
    let (from, to) = (at(dragged)?, at(target)?);
    // A device on a collection goes into it, when it is dropped there.
    let into = matches!((&dragged.tile, &target.tile), (Some(tile::Tile::Device(_)), Some(tile::Tile::Collection(_))));
    if from == to || into {
        return None;
    }
    Some(place(dragged, if from > to { Some(target) } else { level.get(to + 1) }))
}

fn place(item: &Tile, before: Option<&Tile>) -> DevicesArrange {
    let to = devices_arrange::Move { item: Some(item.clone()), before: before.cloned() };
    DevicesArrange { op: Some(devices_arrange::Op::Move(to)) }
}

/// How large the tiles are: two sizes, chosen by the room of the window
/// unless the person fixed one. A tile is never wider than [`MOST_WIDTH`], so
/// a few devices never fill a wide window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metrics {
    pub large: bool,
}

pub const MOST_WIDTH: f64 = 320.0;
pub const GAP: f64 = 12.0;
/// The widest the tiles go, centred in the window.
pub const GRID_WIDTH: f64 = 6.0 * MOST_WIDTH + 5.0 * GAP;

impl Metrics {
    pub const fn least_width(self) -> f64 {
        if self.large { 220.0 } else { 150.0 }
    }

    /// Its icon, name and system with the spacing between them.
    pub const fn height(self) -> f64 {
        if self.large { 138.0 } else { 122.0 }
    }

    pub const fn icon(self) -> f64 {
        if self.large { 56.0 } else { 44.0 }
    }

    pub fn columns(self, width: f64) -> usize {
        (((width.min(GRID_WIDTH) + GAP) / (self.least_width() + GAP)) as usize).max(1)
    }

    /// The size that the person fixed, or else large while the tiles fit as large ones.
    pub fn choose(size: &str, count: usize, width: f64, height: f64) -> Metrics {
        if matches!(size, "large" | "normal") {
            return Metrics { large: size == "large" };
        }
        let big = Metrics { large: true };
        let rows = count.div_ceil(big.columns(width)) as f64;
        Metrics { large: count > 0 && width > 0.0 && rows * (big.height() + GAP) - GAP <= height }
    }
}

#[cfg(test)]
mod tests;
