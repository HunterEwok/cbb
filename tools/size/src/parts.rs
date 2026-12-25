// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The parts, each behind its feature. Their input comes through black_box,
//! so the compiler keeps every path of the code they call.

extern crate alloc;

use alloc::vec::Vec;
use core::hint::black_box;

static INPUT: [u8; 64] = [1; 64];

fn input() -> &'static [u8] {
    black_box(&INPUT[..])
}

/// Runs every part this program was built with.
pub fn run() {
    #[cfg(feature = "p256")]
    p256();
    #[cfg(feature = "json")]
    json();
    #[cfg(feature = "seal")]
    seal();
    #[cfg(feature = "tls")]
    tls();
    #[cfg(feature = "bus")]
    bus();
    #[cfg(feature = "api")]
    black_box(cbb_core::api::call(input()));
    black_box(Vec::<u8>::with_capacity(input().len()));
}

/// X.509 and P-256: a certificate made, one read, and its key checking a
/// signature.
#[cfg(feature = "p256")]
fn p256() {
    use cbb_core::certs::{Cert, self_signed, signing_key};
    if let Ok(key) = signing_key(input()) {
        black_box(self_signed("cbb", &key).is_ok());
    }
    if let Ok(c) = Cert::parse(input()) {
        black_box(c.verifies(input(), input()));
    }
}

/// JSON, as the releases' signed files are written.
#[cfg(feature = "json")]
fn json() {
    black_box(serde_json::from_slice::<serde_json::Value>(input()).is_ok());
}

/// Opening a message sealed to this device: X-Wing, HKDF, ChaCha20-Poly1305.
#[cfg(feature = "seal")]
fn seal() {
    black_box(cbb_core::seal::open(input(), input(), input()).is_ok());
}

/// TLS 1.3: a client and a server session and a handshake's bytes.
#[cfg(feature = "tls")]
fn tls() {
    use alloc::sync::Arc;
    use cbb_core::tls::{self, Session, server_name};

    #[derive(Debug)]
    struct Never;
    impl rustls::time_provider::TimeProvider for Never {
        fn current_time(&self) -> Option<rustls::pki_types::UnixTime> {
            black_box(None)
        }
    }

    let clock: tls::Clock = Arc::new(Never);
    if let Ok(cfg) = tls::client(input(), input(), input(), &clock)
        && let Ok(mut s) = Session::client(Arc::new(cfg), server_name())
    {
        black_box(s.feed(input()).is_ok());
        black_box(s.write(input()).is_ok());
        black_box(s.take_outgoing());
    }
    if let Ok(cfg) = tls::server(input(), input(), input(), &clock)
        && let Ok(mut s) = Session::server(Arc::new(cfg))
    {
        black_box(s.feed(input()).is_ok());
        black_box(s.take_outgoing());
    }
}

/// A device of a group on the bus: started from its records, one copy sent
/// and what comes taken in.
#[cfg(feature = "bus")]
fn bus() {
    use alloc::boxed::Box;
    use cbb_core::bus::clip::{Content, Times};
    use cbb_core::bus::local::Time;
    use cbb_core::bus::mail::NoMail;
    use cbb_core::bus::member::{About, Member};
    use cbb_core::bus::memory::Room;
    use cbb_core::bus::node::{DeviceKey, Diagnostics, Parts};
    use cbb_core::bus::records::{RecordError, RecordName, Records, Stored};
    use cbb_core::bus::transport::{Address, Path, SendError, To, Transport};
    use zeroize::Zeroizing;

    struct Flash;
    impl Records for Flash {
        fn load(&mut self) -> Result<Vec<Stored>, RecordError> {
            Ok(alloc::vec![(RecordName::Copies, Zeroizing::new(input().to_vec()))])
        }
        fn write(&mut self, _: RecordName, _: bool, bytes: &[u8]) -> Result<(), RecordError> {
            black_box(bytes);
            Ok(())
        }
        fn delete(&mut self, _: RecordName) -> Result<(), RecordError> {
            Ok(())
        }
        // A board never becomes the host.
        fn replace(&mut self, _: &[Stored]) -> Result<(), RecordError> {
            Err(RecordError { code: 0, doing: "replace" })
        }
    }

    struct Wire;
    impl Transport for Wire {
        fn send(&mut self, _: To, message: &[u8]) -> Result<(), SendError> {
            black_box(message);
            Ok(())
        }
        fn receive(&mut self) -> Option<(Address, Vec<u8>)> {
            black_box(None)
        }
        fn reached(&self) -> Vec<Path> {
            Vec::new()
        }
    }

    let parts = Parts {
        records: Box::new(Flash),
        transport: Box::new(Wire),
        mail: Box::new(NoMail),
        key: DeviceKey::InRecords,
        log: Box::new(|line| {
            black_box(line);
        }),
        diagnostics: Diagnostics::Release,
    };
    let room = Room { devices: 4, transfers: 4, packets: 8, host: false };
    let Ok(mut memory) = parts.memory(room) else {
        return;
    };
    let about = About { version: "0".into(), form: "board".into(), ..Default::default() };
    if let Ok(mut m) =
        Member::start(black_box(Time { now: 0, wall: None }), &mut memory, parts, about, Times::default())
    {
        let text = Content { text: Zeroizing::new("text".into()), ..Content::default() };
        black_box(m.copy(black_box(1), text).is_ok());
        black_box(m.drive(black_box(2)).is_ok());
    }
}
