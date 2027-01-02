// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Every example of the shared screens on 80 by 24 cells, in English and Russian.

use super::drawn::draws;
use super::shown::run;

#[test]
fn the_first_third_in_english() {
    run(draws("en", 0));
}

#[test]
fn the_second_third_in_english() {
    run(draws("en", 1));
}

#[test]
fn the_last_third_in_english() {
    run(draws("en", 2));
}

#[test]
fn the_first_third_in_russian() {
    run(draws("ru", 0));
}

#[test]
fn the_second_third_in_russian() {
    run(draws("ru", 1));
}

#[test]
fn the_last_third_in_russian() {
    run(draws("ru", 2));
}
