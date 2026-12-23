// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Both ends of a connection in memory: two devices make their keys and
//! self-signed certificates, run a TLS 1.3 handshake through the core's
//! sans-I/O sessions and pass a message, with the time each step takes.

use alloc::vec::Vec;

use cbb_core::bus::recognition::EXPORTER;
use cbb_core::certs::{new_key, self_signed, signing_key};
use cbb_core::error::{Error, Result};
use cbb_core::tls::{self, Session, server_name};
use esp_hal::time::Instant;

use crate::clock;
use crate::println;

/// The protocol both ends name in the handshake.
const PROTOCOL: &[u8] = b"cbb-selftest";

fn step(name: &str, start: Instant) {
    println!("cbb-esp32:   {name}: {} ms", start.elapsed().as_millis());
}

fn device() -> Result<(Vec<u8>, Vec<u8>)> {
    let key = new_key()?;
    let cert = self_signed("cbb-selftest", &signing_key(&key)?)?;
    Ok((cert, key))
}

/// Moves the bytes between the two sessions until neither has any to send.
fn shuttle(a: &mut Session, b: &mut Session) -> Result<()> {
    loop {
        let (x, y) = (a.take_outgoing(), b.take_outgoing());
        if x.is_empty() && y.is_empty() {
            return Ok(());
        }
        b.feed(&x)?;
        a.feed(&y)?;
    }
}

pub fn run() -> Result<()> {
    let clock = clock::fixed();
    let t = Instant::now();
    let ((jc, jk), (mc, mk)) = (device()?, device()?);
    step("two keys and certificates", t);

    let t = Instant::now();
    let scfg = tls::server(&jc, &jk, PROTOCOL, &clock)?;
    let ccfg = tls::client(&mc, &mk, PROTOCOL, &clock)?;
    // As two devices of a group connect: X25519MLKEM768 alone, and a value
    // of the connection for the proof (docs/bus.md, "The local secret").
    let mut client = Session::exporting_client(ccfg, server_name())?;
    let mut server = Session::exporting_server(scfg)?;
    shuttle(&mut client, &mut server)?;
    if client.is_handshaking() || server.is_handshaking() {
        return Err(Error::msg("the handshake did not finish"));
    }
    match (client.exported(EXPORTER), server.exported(EXPORTER)) {
        (Some(a), Some(b)) if a == b => {}
        _ => return Err(Error::msg("the ends have no common value of the connection")),
    }
    step("TLS 1.3 handshake (X25519MLKEM768)", t);

    let t = Instant::now();
    client.write(b"hello from the chip")?;
    shuttle(&mut client, &mut server)?;
    let mut buf = [0u8; 64];
    let n = server.read(&mut buf);
    if &buf[..n] != b"hello from the chip" {
        return Err(Error::msg("the message did not arrive"));
    }
    step("a message", t);
    Ok(())
}
