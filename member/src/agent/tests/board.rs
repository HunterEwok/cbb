// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The link between the service and a clipboard that fails, which no desktop
//! of the whole agent's tests does when it is told to.

use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use super::Scratch;
use crate::agent::connector::{self, Board, Config, Gone, Item, Takes, Target};
use crate::agent::stop::Stop;
use crate::control::{self, Header, Message};
use crate::error::{Error, Result};

/// A clipboard that takes no write, and whose display can go; or, if it
/// writes, one that says when it is emptied.
#[derive(Default)]
struct Broken {
    writes_well: bool,
    cleared: AtomicBool,
    writes: Mutex<Vec<Vec<u8>>>,
    gone: AtomicBool,
}

impl Board for Broken {
    fn current(&self) -> Result<Option<Item>> {
        Err(Error::msg("the clipboard cannot be read"))
    }

    fn next(&self, stop: &Stop) -> Result<Option<Item>> {
        while !stop.wait(Duration::from_millis(5)) {
            if self.gone.load(Ordering::SeqCst) {
                return Err(Gone::error("the display went"));
            }
        }
        Ok(None)
    }

    fn write(&self, it: &Item) -> Result<()> {
        self.writes.lock().unwrap().push(it.text.clone());
        if self.writes_well {
            return Ok(());
        }
        Err(Error::msg("the clipboard is locked"))
    }

    fn settled(&self) -> Result<()> {
        Ok(())
    }

    fn clear_if_unchanged(&self) -> Result<()> {
        self.cleared.store(true, Ordering::SeqCst);
        Err(Error::msg("the clipboard is locked"))
    }

    fn holds(&self, _: &[u8]) -> bool {
        false
    }

    fn takes(&self) -> Takes {
        Takes { images: false, files: false, html: false }
    }

    fn target(&self) -> Option<&dyn Target> {
        None
    }

    fn close(&self) {}
}

/// The next message on a connection to the service.
fn read(c: &UnixStream) -> Message {
    c.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
    control::Reader::new(c.try_clone().unwrap()).read().unwrap().expect("the agent hung up")
}

/// Each failure is told in the log, the link lasts, and only a display that
/// is gone ends it.
#[test]
fn outlives_a_clipboard_that_fails() {
    let dir = Scratch::new();
    let socket = dir.path().join("s");
    let listener = UnixListener::bind(&socket).unwrap();
    let board = Arc::new(Broken::default());
    let (to, lines) = mpsc::channel();
    let to = Mutex::new(to);
    let cfg = Config {
        socket,
        board: board.clone(),
        files: None,
        downloads: None,
        log: Arc::new(move |l: &str| {
            let _ = to.lock().unwrap().send(l.to_string());
        }),
    };
    let logged = |want: &str| {
        let mut all = Vec::new();
        while !all.last().is_some_and(|l: &String| l.contains(want)) {
            all.push(lines.recv_timeout(Duration::from_secs(30)).unwrap_or_else(|e| panic!("{want}: {e}: {all:?}")));
        }
    };
    let (ended, end) = mpsc::channel();
    std::thread::spawn(move || ended.send(connector::run(cfg, &Stop::new())));

    let (mut c, _) = listener.accept().unwrap();
    let m = read(&c);
    assert_eq!((m.header.op.as_str(), &m.payload[..]), ("watch", &b""[..]), "what cannot be read is not sent");
    let mut send = |h: Header, text: &[u8]| control::write(&mut c, &Message::new(h, text.to_vec())).unwrap();
    send(Header { op: "reply".into(), ..Default::default() }, b"");
    send(Header { op: "write".into(), seq: 1, ..Default::default() }, b"text");
    logged("the clipboard is locked");
    let secret = Header { op: "write".into(), seq: 2, kind: "secret".into(), ttl_ms: 20, ..Default::default() };
    send(secret, b"hunter2");
    logged("the clipboard is locked");
    send(Header { op: "write".into(), seq: 3, ..Default::default() }, b"after them");
    logged("the clipboard is locked");
    assert_eq!(*board.writes.lock().unwrap(), [&b"text"[..], b"hunter2", b"after them"]);

    assert!(end.try_recv().is_err(), "the link lasts");
    board.gone.store(true, Ordering::SeqCst);
    let e = end.recv_timeout(Duration::from_secs(30)).unwrap().expect_err("the display is gone");
    assert!(e.find::<Gone>().is_some() && e.for_log().contains("the display went"), "{}", e.for_log());
}

/// An agent that is stopped takes its secret along, however long the secret
/// had yet: a clipboard manager may keep what the agent leaves.
#[test]
fn gives_a_secret_up_when_it_stops() {
    let dir = Scratch::new();
    let socket = dir.path().join("s");
    let listener = UnixListener::bind(&socket).unwrap();
    for (kind, secret) in [("secret", true), ("", false)] {
        let board = Arc::new(Broken { writes_well: true, ..Default::default() });
        let cfg = Config {
            socket: socket.clone(),
            board: board.clone(),
            files: None,
            downloads: None,
            log: Arc::new(|_| {}),
        };
        let stop = Stop::new();
        let run = {
            let stop = stop.clone();
            std::thread::spawn(move || connector::run(cfg, &stop))
        };
        let (mut c, _) = listener.accept().unwrap();
        read(&c);
        let mut send = |h: Header, text: &[u8]| control::write(&mut c, &Message::new(h, text.to_vec())).unwrap();
        send(Header { op: "reply".into(), ..Default::default() }, b"");
        send(Header { op: "write".into(), seq: 1, kind: kind.into(), ttl_ms: 600_000, ..Default::default() }, b"text");
        // An answer to what comes after the write: the write is done by then.
        send(Header { op: "inject".into(), seq: 2, ..Default::default() }, b"x");
        assert_eq!(read(&c).header.op, "injected");
        assert!(!board.cleared.load(Ordering::SeqCst));
        stop.stop();
        run.join().unwrap().unwrap();
        assert_eq!(board.cleared.load(Ordering::SeqCst), secret, "{kind:?}");
    }
}
