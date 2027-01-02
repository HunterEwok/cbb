// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Every example of the shared screens in the window, in English and Russian.

use super::drawn::draws;

#[gtk::test]
async fn the_first_third_in_english() {
    draws("en", 0).await;
}

#[gtk::test]
async fn the_second_third_in_english() {
    draws("en", 1).await;
}

#[gtk::test]
async fn the_last_third_in_english() {
    draws("en", 2).await;
}

#[gtk::test]
async fn the_first_third_in_russian() {
    draws("ru", 0).await;
}

#[gtk::test]
async fn the_second_third_in_russian() {
    draws("ru", 1).await;
}

#[gtk::test]
async fn the_last_third_in_russian() {
    draws("ru", 2).await;
}
