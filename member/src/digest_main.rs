// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb-digest, the collector on cbb.tools (src/digestd), and the command
//! with which a machine sends it a run.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(cbb_member::digestd::command(&args, &mut std::io::stderr()));
}
