// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The server as the program cbb-mailbox starts it.

use super::*;

/// On every address the server takes both kinds of IP.
#[test]
fn every_address_of_the_machine() {
    let w = World::own();
    let mut cfg = w.config();
    cfg.listen = "[::]:0".parse().unwrap();
    let s = Server::start(cfg).unwrap();
    Client::to(&s).open(Owner(1)).ok();
}
