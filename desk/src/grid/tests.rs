// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::*;

#[test]
fn a_recovery_key_is_typed_and_pasted() {
    let mut grid = RecoveryGrid::default();
    assert!(grid.is_empty());
    assert_eq!(grid.take("ab", 0), 0);
    assert_eq!(grid.take("ab-c d", 0), 1);
    assert_eq!(grid.cells()[0], "ABCD");
    assert_eq!(grid.take("1111 2222", 1), 3);
    assert_eq!(grid.take("zzzz", 15), 15);
    let key: String = (10..26).map(|i| format!("aa{i}")).collect();
    assert_eq!(grid.take(&key, 7), 15);
    assert_eq!(clean(&grid.text()), key.to_uppercase());
    assert_eq!(grid.text().lines().count(), 4);
    grid.clear();
    assert!(grid.is_empty());
}

#[test]
fn the_camera_gives_a_code_once() {
    let mut seen = SeenCode::default();
    let begin = Instant::now();
    let at = |secs| begin + Duration::from_secs(secs);
    assert!(seen.takes("a", at(0)));
    assert!(!seen.takes(" a ", at(1)));
    assert!(seen.takes("b", at(1)));
    assert!(seen.takes("b", at(4)));
    seen.again(at(8));
    assert!(!seen.takes("b", at(9)));
    seen.forget();
    assert!(seen.takes("b", at(9)));
}
