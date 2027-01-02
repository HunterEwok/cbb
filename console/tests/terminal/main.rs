// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app on a terminal of cells, over engines of the tests: every example
//! of the shared screens, and what a person does in it with the keys
//! (docs/testing.md).

#[path = "../../../desk/testkit/examples.rs"]
mod drawn;
mod examples;
#[path = "../../../desk/testkit/fakes.rs"]
mod fakes;
mod keys;
mod session;
mod shown;
#[path = "../../../desk/testkit/states.rs"]
mod states;
