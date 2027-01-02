// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The edges of the Wayland protocol that no compositor shows on its own: the
//! tests play one that breaks it. What a real one says is tested with the
//! whole agent (tests/agent).

use std::io::{Read as _, Write as _};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::Arc;

use super::{Scratch, alone};
use crate::agent::desktop::wl::{Args, Conn, Events, Request};
use crate::error::Result;

/// The ID of an object that the compositor made.
const OBJECT: u32 = 0xff00_0000;

/// A connection to a compositor that the test plays, which made OBJECT, of
/// the kind 'o'.
fn pair() -> (Arc<Conn<char>>, Events<char>, UnixStream) {
    let (ours, theirs) = UnixStream::pair().unwrap();
    let (conn, events) = Conn::on(ours);
    conn.becomes(OBJECT, 'o');
    (conn, events, theirs)
}

/// A message on the wire: the object, the opcode, the arguments.
fn message(id: u32, op: u16, args: &[u8]) -> Vec<u8> {
    let head = (args.len() as u32 + 8) << 16 | u32::from(op);
    [&id.to_ne_bytes()[..], &head.to_ne_bytes(), args].concat()
}

/// A string on the wire, which ends with a zero and fills whole words.
fn string(s: &str) -> Vec<u8> {
    let mut b = (s.len() as u32 + 1).to_ne_bytes().to_vec();
    b.extend(s.as_bytes());
    b.resize((b.len() + 1).next_multiple_of(4), 0);
    b
}

/// What take makes of an event with args on the wire.
fn read<T>(args: &[u8], take: impl Fn(&mut Args) -> Result<T>) -> Result<T> {
    let (_conn, mut events, mut c) = pair();
    c.write_all(&message(OBJECT, 3, args)).unwrap();
    let mut got = None;
    events.next(&mut |kind, id, op, a| {
        assert_eq!((kind, id, op), ('o', OBJECT, 3));
        got = Some(take(a)?);
        Ok(())
    })?;
    Ok(got.expect("no event"))
}

#[test]
fn writes_and_reads_strings() {
    let (conn, _events, mut c) = pair();
    for s in ["", "abc", "abcd", "wl_seat", "\u{e9}\u{20ac}"] {
        conn.send(OBJECT, 1, &Request::new().uint(7).string(s)).unwrap();
        let want = message(OBJECT, 1, &[&7u32.to_ne_bytes()[..], &string(s)].concat());
        let mut got = vec![0; want.len()];
        c.read_exact(&mut got).unwrap();
        assert_eq!(got, want, "{s:?}");
        assert_eq!(read(&string(s), |a| a.string()).unwrap(), s);
    }
    assert_eq!(read(&[0; 4], |a| a.string()).unwrap(), "", "a null string");
    let after = [string("one"), 9u32.to_ne_bytes().to_vec()].concat();
    assert_eq!(read(&after, |a| Ok((a.string()?, a.uint()?))).unwrap(), ("one".into(), 9));
}

/// Arguments that are cut short or not there are an error, not a panic.
#[test]
fn refuses_broken_arguments() {
    for (name, args) in [
        ("a string longer than its message", [&5u32.to_ne_bytes()[..], b"abcd"].concat()),
        ("a string of 4 GB", [&u32::MAX.to_ne_bytes()[..], b"abcd"].concat()),
        ("a string without its zero", [&2u32.to_ne_bytes()[..], b"abcd"].concat()),
        ("no string", vec![]),
    ] {
        assert!(read(&args, |a| a.string()).is_err(), "{name}");
    }
    assert!(read(&[], |a| a.uint()).is_err(), "no integer");
    assert!(read(&[0; 4], |a| a.fd()).is_err(), "a descriptor that did not come");
}

/// A compositor that ends the connection says why, and a message that cannot
/// be one ends it too: no event comes after either.
#[test]
fn ends_with_the_reason() {
    let words = |n: &[u32]| n.iter().flat_map(|n| n.to_ne_bytes()).collect::<Vec<u8>>();
    let refusal = message(1, 0, &[words(&[5, 1]), string("bad request")].concat());
    for (name, bytes, want) in [
        ("a protocol error", refusal, "wayland: protocol error 1 on object 5: bad request"),
        ("a message shorter than its header", words(&[OBJECT, 4 << 16]), ""),
        ("half a message", words(&[OBJECT, 12 << 16]), ""),
        ("nothing", vec![], ""),
    ] {
        let (conn, mut events, mut c) = pair();
        let answer = conn.sync().unwrap();
        c.write_all(&bytes).unwrap();
        c.shutdown(std::net::Shutdown::Write).unwrap();
        let e = events.next(&mut |_, _, _, _| panic!("{name}: an event")).expect_err(name);
        assert!(e.for_log().contains(want), "{name}: {}", e.for_log());
        assert!(answer.recv().is_err(), "{name}: what waits for the compositor hears that it is gone");
        assert!(conn.sync().is_err(), "{name}: nothing waits for it any more");
    }
}

/// An event of an object that is forgotten, or never was, is read over with
/// its arguments.
#[test]
fn reads_over_what_it_does_not_know() {
    let (conn, mut events, mut c) = pair();
    conn.becomes(OBJECT + 1, 'p');
    conn.forget(OBJECT);
    for id in [OBJECT, 77, OBJECT + 1] {
        c.write_all(&message(id, 2, &string("text"))).unwrap();
    }
    let mut seen = Vec::new();
    for _ in 0..3 {
        events
            .next(&mut |kind, _, op, a| {
                seen.push((kind, op, a.string()?));
                Ok(())
            })
            .unwrap();
    }
    assert_eq!(seen, [('p', 2, "text".to_string())]);
}

/// A message that the compositor would end the session's connection for is
/// not sent.
#[test]
fn sends_no_message_that_is_too_long() {
    let (conn, _events, mut c) = pair();
    assert!(conn.send(OBJECT, 1, &Request::new().string(&"x".repeat(5000))).is_err());
    conn.send(OBJECT, 2, &Request::new()).unwrap();
    let mut got = [0; 8];
    c.read_exact(&mut got).unwrap();
    assert_eq!(got[..], message(OBJECT, 2, &[]));
}

/// A display's name that is no path is looked for only in the session's
/// runtime folder, and is wayland-0 when nothing names it.
#[test]
fn finds_the_compositor() {
    let dir = Scratch::new();
    let folder = dir.path().to_str().unwrap();
    let there = dir.path().join("wayland-1");
    let _listener = UnixListener::bind(&there).unwrap();
    let gone = dir.path().join("gone");
    for (folder, display, want) in [
        ("", "", "XDG_RUNTIME_DIR is not set"),
        ("", "wayland-1", "XDG_RUNTIME_DIR is not set"),
        (folder, "", "wayland-0"),
        (folder, "wayland-7", "wayland-7"),
        ("", gone.to_str().unwrap(), gone.to_str().unwrap()),
        (folder, "wayland-1", ""),
        ("", there.to_str().unwrap(), ""),
    ] {
        let vars = [("XDG_RUNTIME_DIR", folder), ("WAYLAND_DISPLAY", display), ("WANT", want)];
        if !alone("agent::tests::wl::finds_the_compositor", &vars) {
            continue;
        }
        let want = std::env::var("WANT").unwrap();
        match Conn::<char>::connect() {
            Ok(_) => assert_eq!(want, "", "connected"),
            Err(e) => assert!(!want.is_empty() && e.for_log().contains(&want), "{}: {want}", e.for_log()),
        }
        return;
    }
}
