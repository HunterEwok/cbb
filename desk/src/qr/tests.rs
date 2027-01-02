// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::*;

/// The picture of a code, four pixels a module, with the white edge that it has.
fn drawn(rows: &[String]) -> (Vec<u8>, usize) {
    let side = (rows.len() + 8) * 4;
    let dark = |at: usize| (at / 4).checked_sub(4).filter(|n| *n < rows.len());
    let pixel = |x, y| match (dark(x), dark(y)) {
        (Some(col), Some(row)) if rows[row].as_bytes()[col] == b'1' => 0,
        _ => 255,
    };
    ((0..side * side).map(|i| pixel(i % side, i / side)).collect(), side)
}

#[test]
fn a_code_is_read_as_it_was_made() {
    let rows = make("cbb://pair?x");
    assert!(rows.len() > 20);
    let (gray, side) = drawn(&rows);
    assert_eq!(read(&gray, side, side), ["cbb://pair?x"]);
}

#[test]
fn what_is_no_code() {
    assert!(make(&"x".repeat(5000)).is_empty());
    assert!(read(&[255; 10_000], 100, 100).is_empty());
    // A picture that is smaller than it says.
    assert!(read(&[0; 99], 10, 10).is_empty());
    assert!(read(&[], 0, 0).is_empty());
    assert!(read(&[0], usize::MAX, 2).is_empty());
}
