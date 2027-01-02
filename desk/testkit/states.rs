// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Groups of the tests' own making, as the engine says them.

use cbb_desk::api::{
    AppState, Away as Internet, Can, Collection, Device, DeviceKind, DeviceRef, DevicesViewResult, Endpoint,
    EngineStatusResult, GroupSnapshotResult, KeyLevel, Standing, Tile, engine_hello_result::Role, tile::Tile as Of,
};
use cbb_desk::files::hex;

pub fn id(n: u8) -> Vec<u8> {
    vec![n]
}

pub fn key(n: u8) -> String {
    hex(&id(n))
}

pub fn device(n: u8, name: &str) -> Device {
    let phone = n.is_multiple_of(2);
    Device {
        id: id(n),
        name: name.into(),
        os: if phone { "android" } else { "linux" }.into(),
        kind: if phone { DeviceKind::Phone } else { DeviceKind::Computer } as i32,
        online: true,
        key: KeyLevel::KeyHardware as i32,
        actions: ["rename", "remove", "mute", "send_files"].map(str::to_owned).to_vec(),
        ..Device::default()
    }
}

pub fn of(tile: Of) -> Tile {
    Tile { tile: Some(tile) }
}

pub fn collection(id_: &str, name: &str, devices: &[u8]) -> Tile {
    let devices = devices.iter().map(|n| id(*n)).collect();
    of(Of::Collection(Collection { id: id_.into(), name: name.into(), devices }))
}

/// This device, which is the group's main one, and others.
pub fn group(others: Vec<Device>) -> AppState {
    let me = Device { self_: true, root: true, ..device(1, "Desk") };
    let root = DeviceRef { id: me.id.clone(), name: "Desk".into() };
    let devices: Vec<Device> = std::iter::once(me).chain(others).collect();
    let tiles = devices.iter().map(|d| of(Of::Device(d.id.clone()))).collect();
    let server = Endpoint { connected: true, project: true, ..Endpoint::default() };
    AppState {
        revision: 1,
        engine: Some(EngineStatusResult { group: "7f3a".into(), ..EngineStatusResult::default() }),
        standing: Some(Standing::default()),
        view: Some(DevicesViewResult { tiles, ..DevicesViewResult::default() }),
        group: Some(GroupSnapshotResult {
            group: "7f3a".into(),
            role: Role::Root as i32,
            root: Some(root),
            ..GroupSnapshotResult::default()
        }),
        internet: Some(Internet { on: true, server: Some(server) }),
        can: Some(Can::default()),
        devices,
        ..AppState::default()
    }
}

pub fn devices(names: impl IntoIterator<Item = (u8, &'static str)>) -> Vec<Device> {
    names.into_iter().map(|(n, name)| device(n, name)).collect()
}
