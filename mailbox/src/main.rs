// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb-mailbox, the server with mailboxes as a program of its own
//! (docs/mailbox.md).

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(cbb_mailbox::command::command(&args, &mut std::io::stdout(), &mut std::io::stderr()));
}
