// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Servers of emulated input that break the protocol (libei,
//! proto/protocol.xml) or hang up. A server that keeps to it is the portal's
//! of the whole agent's tests (tests/agent/portal.rs).

use std::io::Write as _;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use crate::agent::desktop::ei::Keyboard;

const CONNECTION: u64 = 0xff00_0000_0000_0001;

/// A message on the wire: the object, the opcode, the arguments.
fn message(id: u64, op: u32, args: &[&[u8]]) -> Vec<u8> {
    let args = args.concat();
    [&id.to_ne_bytes()[..], &(args.len() as u32 + 16).to_ne_bytes(), &op.to_ne_bytes(), &args].concat()
}

fn string(s: &str) -> Vec<u8> {
    let mut b = (s.len() as u32 + 1).to_ne_bytes().to_vec();
    b.extend(s.as_bytes());
    b.resize((b.len() + 1).next_multiple_of(4), 0);
    b
}

/// Why no keyboard comes of fd within wait.
fn refused(fd: impl Into<OwnedFd>, wait: Duration) -> String {
    match Keyboard::on(fd.into(), "cbb test", wait) {
        Ok(_) => panic!("a keyboard"),
        Err(e) => e.for_log(),
    }
}

#[test]
fn says_why_there_is_no_keyboard() {
    let one = 1u32.to_ne_bytes();
    let hello = [message(0, 0, &[&one]), message(0, 2, &[&one, &CONNECTION.to_ne_bytes(), &one])].concat();
    let goodbye = message(CONNECTION, 0, &[&2u32.to_ne_bytes(), &3u32.to_ne_bytes(), &string("the user said no")]);
    for (name, bytes, want) in [
        (
            "a message shorter than its header",
            [&[0; 8][..], &8u32.to_ne_bytes(), &[0; 4]].concat(),
            "bad message length",
        ),
        ("a message of 4 GB", [&[0; 8][..], &u32::MAX.to_ne_bytes(), &[0; 4]].concat(), "bad message length"),
        ("an event shorter than its arguments", message(0, 2, &[&one]), "shorter than its arguments"),
        ("disconnected", [hello, goodbye].concat(), "(reason 3): the user said no"),
        ("closed", vec![], "closed the connection"),
    ] {
        let (ours, mut theirs) = UnixStream::pair().unwrap();
        theirs.write_all(&bytes).unwrap();
        theirs.shutdown(std::net::Shutdown::Write).unwrap();
        let why = refused(ours, Duration::from_secs(60));
        assert!(why.contains(want), "{name}: {why}");
    }
}

/// A server that says nothing is given up after the wait.
#[test]
fn gives_up_a_silent_server() {
    let (ours, _theirs) = UnixStream::pair().unwrap();
    let start = Instant::now();
    refused(ours, Duration::from_millis(100));
    let took = start.elapsed();
    assert!(took >= Duration::from_millis(100) && took < Duration::from_secs(10), "{took:?}");
}

/// The portal may hand over a descriptor that is no Unix socket.
#[test]
fn takes_only_a_unix_socket() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let tcp = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (pipe, _end) = std::io::pipe().unwrap();
    for (name, fd) in [("TCP", OwnedFd::from(tcp)), ("a pipe", OwnedFd::from(pipe))] {
        let start = Instant::now();
        refused(fd, Duration::from_secs(20));
        assert!(start.elapsed() < Duration::from_secs(5), "{name} is refused at once");
    }
}
