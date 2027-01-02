// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The real window under a display, over engines of the tests: every example
//! of the shared screens, what it does with each state, the whole app on the
//! engine's made-up groups, the program itself, and a real service (docs/testing.md).

mod app;
#[path = "../../../../desk/testkit/examples.rs"]
mod drawn;
mod examples;
#[path = "../../../../desk/testkit/fakes.rs"]
mod fakes;
mod groups;
mod program;
mod real;
mod shown;
#[path = "../../../../desk/testkit/states.rs"]
mod states;
