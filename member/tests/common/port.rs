// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A port for a program that does not say which one it took.

use std::hash::{BuildHasher, RandomState};
use std::net::{Ipv4Addr, SocketAddr};

use socket2::{Domain, Socket, Type};

/// A port of 127.0.0.1 that is kept for the program under test, before it
/// starts and while it runs. A port that is only found free goes to the next
/// connection or listener of another test.
///
/// It is below those that the systems give to connections and to listeners
/// that name none. A socket that does not listen has it too. A program's
/// listener may open beside that one, since both allow it; another holder may
/// not. Windows has no such pair, so there the socket goes.
pub struct Port {
    pub at: SocketAddr,
    _held: Option<Socket>,
}

impl Port {
    pub fn held() -> Port {
        const FIRST: u16 = 20_000;
        const COUNT: u16 = 10_000;
        let from = (RandomState::new().hash_one(0) % u64::from(COUNT)) as u16;
        for n in 0..COUNT {
            let port = FIRST + (from + n) % COUNT;
            let held = Socket::new(Domain::IPV4, Type::STREAM, None).unwrap();
            if held.bind(&SocketAddr::from((Ipv4Addr::UNSPECIFIED, port)).into()).is_ok() {
                // Not before the bind, which would take a port that another holds.
                held.set_reuse_address(true).unwrap();
                return Port { at: (Ipv4Addr::LOCALHOST, port).into(), _held: cfg!(unix).then_some(held) };
            }
        }
        panic!("no port is free");
    }
}
