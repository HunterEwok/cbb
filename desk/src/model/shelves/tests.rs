// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::*;

fn device(n: u8) -> Tile {
    device_tile(vec![n])
}

fn collection(id: &str) -> Tile {
    Tile { tile: Some(tile::Tile::Collection(Collection { id: id.into(), ..Collection::default() })) }
}

/// What the change puts the tile before; nothing for the end.
fn before(change: Option<DevicesArrange>) -> Option<Tile> {
    match change.expect("a change").op {
        Some(devices_arrange::Op::Move(m)) => m.before,
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_shelves_of_an_order() {
    let devices: Vec<Device> = [1, 2, 3].map(|n| Device { id: vec![n], ..Device::default() }).into();
    let inside = Collection { id: "c".into(), devices: vec![vec![3], vec![9]], ..Collection::default() };
    // One that is no device of the group anymore has no tile.
    let tiles =
        vec![device(2), device(8), Tile { tile: Some(tile::Tile::Collection(inside)) }, device(1), Tile::default()];
    let shelves = of(&DevicesViewResult { tiles, ..DevicesViewResult::default() }, &devices);
    let keys: Vec<String> = shelves.iter().map(Shelf::key).collect();
    assert_eq!(keys, ["d:02", "c:c", "d:01"]);
    assert_eq!(shelves[0].tile(), device(2));
    assert_eq!(shelves[1].tile(), collection("c"));
    assert_eq!(flat(&shelves).iter().map(|d| d.id[0]).collect::<Vec<_>>(), [2, 3, 1]);
}

#[test]
fn a_tile_moves_within_its_level() {
    let level = vec![device(1), collection("c"), device(2), device(3)];
    let moves = |item| Moves { item, level: level.clone() };
    let first = moves(device(1));
    assert!(!first.can_earlier() && first.earlier().is_none() && first.to_start().is_none());
    assert_eq!(before(first.later()), Some(device(2)));
    assert_eq!(before(first.to_end()), None);
    let third = moves(device(2));
    assert_eq!(before(third.earlier()), Some(collection("c")));
    assert_eq!(before(third.to_start()), Some(device(1)));
    assert_eq!(before(third.later()), None);
    let last = moves(device(3));
    assert!(!last.can_later() && last.later().is_none() && last.to_end().is_none());
    let none = moves(device(7));
    assert!(!none.can_earlier() && !none.can_later());
}

#[test]
fn a_tile_is_dragged_over_others() {
    let level = [device(1), collection("c"), device(2), device(3)];
    assert_eq!(before(over(&device(1), &device(2), &level)), Some(device(3)));
    assert_eq!(before(over(&device(1), &device(3), &level)), None);
    assert_eq!(before(over(&device(3), &device(1), &level)), Some(device(1)));
    assert_eq!(before(over(&collection("c"), &device(1), &level)), Some(device(1)));
    // A device goes into a collection, when it is dropped there.
    assert!(over(&device(1), &collection("c"), &level).is_none());
    assert!(over(&device(1), &device(1), &level).is_none());
    assert!(over(&device(1), &device(7), &level).is_none());
}

#[test]
fn the_tiles_fit_their_window() {
    assert!(Metrics::choose("large", 50, 10.0, 10.0).large);
    assert!(!Metrics::choose("normal", 1, 2000.0, 2000.0).large);
    assert!(!Metrics::choose("auto", 1, 0.0, 0.0).large);
    assert!(Metrics::choose("auto", 3, 900.0, 600.0).large);
    assert!(!Metrics::choose("auto", 30, 900.0, 600.0).large);
    let (large, small) = (Metrics { large: true }, Metrics { large: false });
    assert!(large.height() > small.height() && large.icon() > small.icon());
    assert_eq!((small.columns(10.0), large.columns(10_000.0)), (1, small.columns(10_000.0) * 162 / 232));
}
