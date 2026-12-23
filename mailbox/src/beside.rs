// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The server beside the service of a hub (docs/mailbox-hub.md): a program of a user of its own, to which the service connects, or
//! a second process that the service starts. The two speak over a local
//! socket, or over the standard input and output. The server gets its
//! settings and the hash of the entry, and says what the person's screens
//! show; of the group it learns nothing.

use std::io::{Read, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use cbb_core::cbor::{Value, decode};
use cbb_core::error::Error;

use crate::Log;
use crate::boxes::Openers;
use crate::clock::Clock;
use crate::confine::confine;
use crate::fail::{Code, Fail, Result};
use crate::frames;
use crate::limits::{Tier, Times, Totals};
use crate::server::{Config, Front, Server};
use crate::tls::Keys;

/// The kinds of the frames.
const START: u64 = 1;
const ENTRY: u64 = 2;
const READY: u64 = 3;
const TAKEN: u64 = 4;
const STATE: u64 = 5;
const FAILED: u64 = 6;
const ERASE: u64 = 7;
const ERASED: u64 = 8;

/// The largest frame of the service.
const MOST: usize = 8 << 10;

fn bad(why: &str) -> Fail {
    Fail::why(Code::Malformed, why)
}

fn hash_in(v: &Value<'_>, key: u16) -> Result<[u8; 32]> {
    let b = v.get(key).and_then(Value::as_bytes).and_then(|b| b.try_into().ok());
    b.ok_or_else(|| bad("a frame without the hash of the entry"))
}

/// The settings of the frame start; a limit that it does not name is the
/// hub's own, and a folder of the server's own goes before the named one.
fn settings(v: &Value<'_>, how: How) -> Result<Config> {
    if v.get(0).and_then(Value::as_uint) != Some(START) {
        return Err(bad("the first frame is not start"));
    }
    let How { times, debug, clock, log, folder, .. } = how;
    let text = |k| v.get(k).and_then(Value::as_text);
    let listen: Option<SocketAddr> = text(1).and_then(|a| a.parse().ok());
    let empty = Value::Map(Vec::new());
    let limits = v.get(3).unwrap_or(&empty);
    let n = |k, or| limits.get(k).and_then(Value::as_uint).unwrap_or(or);
    let hub = Totals::HUB;
    let named = || text(2).filter(|d| !d.is_empty()).map(PathBuf::from);
    Ok(Config {
        listen: listen.ok_or_else(|| bad("start without an address"))?,
        dir: folder.or_else(named).ok_or_else(|| bad("start without a folder"))?,
        front: Front::Tls(Keys::Own),
        openers: Openers::Group(hash_in(v, 4)?),
        tiers: vec![limits.get(0).map_or(Tier::HUB, |t| Tier::HUB.read(t))],
        totals: Totals {
            others: n(1, hub.others),
            disk: [n(2, hub.disk[0]), n(3, hub.disk[1])],
            boxes: n(4, hub.boxes),
            live: n(5, hub.live),
            waiting: n(6, hub.waiting),
            groups: n(7, hub.groups),
            places: n(8, hub.places),
            group: n(9, hub.group),
        },
        times,
        debug: v.get(5).and_then(Value::as_uint).map_or(debug, |d| d == 1),
        clock,
        log,
    })
}

/// The error with its details: the service logs them in every mode.
fn failed(f: &Fail) -> Vec<u8> {
    let body = f.body(true);
    let v = decode(&body).unwrap_or(Value::Map(Vec::new()));
    frames::of(FAILED, 1, |e| e.uint(1).value(&v))
}

enum Event {
    Frame(Vec<u8>),
    /// The service is gone, or does not speak this page's language.
    End(Option<std::io::Error>),
    Broken(Option<Error>),
}

/// How the process runs, which the tests set for themselves.
pub struct How {
    pub times: Times,
    /// How often the frame state goes out.
    pub state_every: Duration,
    /// Unless the frame start says it.
    pub debug: bool,
    pub clock: Arc<dyn Clock>,
    pub log: Log,
    /// The server's own folder, which the service cannot name and cannot
    /// empty itself.
    pub folder: Option<PathBuf>,
    /// The process, which has one thread, closes itself to everything but
    /// the folder and the port of the server.
    pub confine: bool,
}

/// Closes the process as far as the system can, and says how far. True when
/// the files of others are out of its reach.
fn close(folder: &Path, port: u16, log: &Log) -> Result<bool> {
    crate::disk::private_dir(folder)
        .map_err(|e| Fail::broken(Error::with(format!("making {}", folder.display()), e)))?;
    let closed = confine(folder, port);
    let files = matches!(closed, Ok(Some(c)) if c.files);
    match closed {
        Ok(Some(c)) => {
            let or = |closed, open| if closed { "" } else { open };
            log(&cbb_core::said!(
                "mailbox: this process reaches its own folder and port only{}{}",
                or(c.network, "; this kernel does not close the network to it"),
                or(c.processes, "; this kernel does not keep signals from it"),
            ));
        }
        Ok(None) => log("mailbox: this system has no way to close the process to the other files of its user"),
        // It serves all the same: the group is not to lose its hub.
        Err(e) => log(&cbb_core::said!("mailbox: the process could not be closed to the other files: {}", e)),
    }
    Ok(files)
}

/// Empties the folder of the server: the group that it kept things for is
/// left.
fn empty(folder: &Path) -> std::io::Result<()> {
    for e in std::fs::read_dir(folder)? {
        let e = e?;
        if e.file_type()?.is_dir() { std::fs::remove_dir_all(e.path())? } else { std::fs::remove_file(e.path())? }
    }
    Ok(())
}

/// Runs the server until the input ends, and returns the exit status.
pub fn run(mut input: impl Read + Send + 'static, mut output: impl Write, how: How) -> i32 {
    let (state_every, closes) = (how.state_every, how.confine);
    let log = how.log.clone();
    let fail = |out: &mut dyn Write, f: Fail| {
        let line = f.log_line().unwrap_or_else(|| cbb_core::said!("mailbox: {}: {}", f.code.text(), f.details));
        log(&line);
        // If the service is gone too, the log has it.
        let _ = out.write_all(&failed(&f)).and_then(|()| out.flush());
        1
    };
    let first = match frames::read(&mut input, MOST) {
        Ok(Some(b)) => b,
        Ok(None) => return 0,
        Err(e) => return fail(&mut output, bad(&format!("the first frame: {e}"))),
    };
    let first = match decode(&first) {
        Ok(v) => v,
        Err(e) => return fail(&mut output, bad(&format!("the first frame: {e:?}"))),
    };
    if let Some(folder) = how.folder.as_deref().filter(|_| first.get(0).and_then(Value::as_uint) == Some(ERASE)) {
        if let Err(e) = empty(folder) {
            return fail(&mut output, Fail::broken(Error::with(format!("erasing {}", folder.display()), e)));
        }
        let said = output.write_all(&frames::of(ERASED, 0, |e| e)).and_then(|()| output.flush());
        return i32::from(said.is_err());
    }
    let server = settings(&first, how).and_then(|cfg| {
        let closed = closes && close(&cfg.dir, cfg.listen.port(), &log)?;
        Ok((Server::start(cfg).map_err(Fail::broken)?, closed))
    });
    let (server, closed) = match server {
        Ok((s, closed)) => (Arc::new(s), u64::from(closed)),
        Err(f) => return fail(&mut output, f),
    };
    let mut say = |b: Vec<u8>| output.write_all(&b).and_then(|()| output.flush()).is_ok();
    let key = server.key().unwrap_or_default();
    if !say(frames::of(READY, 3, |e| e.uint(1).uint(server.port().into()).uint(2).bytes(&key).uint(3).uint(closed))) {
        return 1;
    }
    let (tx, rx) = channel();
    let (heard, watched) = (tx.clone(), server.clone());
    // It waits for the input for as long as the process lives.
    std::thread::spawn(move || {
        loop {
            let e = match frames::read(&mut input, MOST) {
                Ok(Some(b)) => Event::Frame(b),
                Ok(None) => Event::End(None),
                Err(e) => Event::End(Some(e)),
            };
            let last = matches!(e, Event::End(_));
            if heard.send(e).is_err() || last {
                return;
            }
        }
    });
    std::thread::spawn(move || tx.send(Event::Broken(watched.wait())));
    let mut next = Instant::now() + state_every;
    let status = loop {
        match rx.recv_timeout(next.saturating_duration_since(Instant::now())) {
            Ok(Event::Frame(b)) => {
                let entry = decode(&b).ok().filter(|v| v.get(0).and_then(Value::as_uint) == Some(ENTRY));
                // A kind of frame that this server does not know is skipped,
                // like a key that it does not know.
                let Some(v) = entry else { continue };
                match hash_in(&v, 1) {
                    Ok(h) => server.set_entry(h),
                    Err(f) => break Err(f),
                }
                if !say(frames::of(TAKEN, 0, |e| e)) {
                    break Ok(1);
                }
            }
            Ok(Event::End(None)) => break Ok(0),
            Ok(Event::End(Some(e))) => break Err(bad(&format!("a frame: {e}"))),
            Ok(Event::Broken(Some(e))) => break Err(Fail::broken(e)),
            Ok(Event::Broken(None)) => {}
            Err(RecvTimeoutError::Timeout) => {
                next += state_every;
                let c = server.counts();
                let state = frames::of(STATE, 3, |e| e.uint(1).uint(c[0]).uint(2).uint(c[1]).uint(3).uint(c[2]));
                if !say(state) {
                    break Ok(1);
                }
            }
            Err(RecvTimeoutError::Disconnected) => break Ok(1),
        }
    };
    server.stop();
    match status {
        Ok(s) => s,
        Err(f) => fail(&mut output, f),
    }
}

/// A server whose log goes to the standard error, as its process runs it.
pub fn how(folder: Option<PathBuf>) -> How {
    How {
        times: Times::PAGE,
        state_every: Duration::from_secs(60),
        debug: crate::command::debug(std::env::var("CBB_DEBUG").ok().as_deref()),
        clock: Arc::new(crate::clock::System),
        log: Arc::new(|s| eprintln!("{s}")),
        folder,
        confine: true,
    }
}
