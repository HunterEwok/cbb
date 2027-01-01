// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb-wake wakes closed phones for cbb.tools behind nginx (src/pushd,
//! docs/wake.md).

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(cbb_member::pushd::command::command(&args, &mut std::io::stdout(), &mut std::io::stderr()));
}
