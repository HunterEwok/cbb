// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The server beside the service of a hub (docs/mailbox.md, "The server on a
//! hub"): the service starts it as a second process and speaks with it over
//! its standard input and output. It gets its settings and the hash of the
//! entry, and says what the person's screens show; of the group it learns
//! nothing.

use std::io::{Read, Write};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use cbb_core::cbor::{Value, decode};
use cbb_core::error::Error;

use crate::Log;
use crate::boxes::Openers;
use crate::clock::Clock;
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
/// hub's own.
fn settings(b: &[u8], times: Times, debug: bool, clock: Arc<dyn Clock>, log: Log) -> Result<Config> {
    let v = decode(b).map_err(|e| bad(&format!("the first frame: {e:?}")))?;
    if v.get(0).and_then(Value::as_uint) != Some(START) {
        return Err(bad("the first frame is not start"));
    }
    let text = |k| v.get(k).and_then(Value::as_text);
    let listen: Option<SocketAddr> = text(1).and_then(|a| a.parse().ok());
    let empty = Value::Map(Vec::new());
    let limits = v.get(3).unwrap_or(&empty);
    let n = |k, or| limits.get(k).and_then(Value::as_uint).unwrap_or(or);
    let hub = Totals::HUB;
    Ok(Config {
        listen: listen.ok_or_else(|| bad("start without an address"))?,
        dir: PathBuf::from(text(2).filter(|d| !d.is_empty()).ok_or_else(|| bad("start without a folder"))?),
        front: Front::Tls(Keys::Own),
        openers: Openers::Group(hash_in(&v, 4)?),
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
        debug,
        clock,
        log,
    })
}

fn failed(f: &Fail, debug: bool) -> Vec<u8> {
    let body = f.body(debug);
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
    pub debug: bool,
    pub clock: Arc<dyn Clock>,
    pub log: Log,
}

/// Runs the server until the input ends, and returns the exit status.
pub fn run(mut input: impl Read + Send + 'static, mut output: impl Write, how: How) -> i32 {
    let debug = how.debug;
    let log = how.log.clone();
    let fail = |out: &mut dyn Write, f: Fail| {
        let line = f.log_line().unwrap_or_else(|| cbb_core::said!("mailbox: {}: {}", f.code.text(), f.details));
        log(&line);
        // If the service is gone too, the log has it.
        let _ = out.write_all(&failed(&f, debug)).and_then(|()| out.flush());
        1
    };
    let first = match frames::read(&mut input, MOST) {
        Ok(Some(b)) => b,
        Ok(None) => return 0,
        Err(e) => return fail(&mut output, bad(&format!("the first frame: {e}"))),
    };
    let server = settings(&first, how.times, debug, how.clock, how.log.clone())
        .and_then(|cfg| Server::start(cfg).map_err(Fail::broken));
    let server = match server {
        Ok(s) => Arc::new(s),
        Err(f) => return fail(&mut output, f),
    };
    let mut say = |b: Vec<u8>| output.write_all(&b).and_then(|()| output.flush()).is_ok();
    let key = server.key().unwrap_or_default();
    if !say(frames::of(READY, 2, |e| e.uint(1).uint(server.port().into()).uint(2).bytes(&key))) {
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
    let mut next = Instant::now() + how.state_every;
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
                next += how.state_every;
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

/// The process that the service of a hub starts; its log goes to the
/// standard error.
pub fn main() -> i32 {
    let how = How {
        times: Times::PAGE,
        state_every: Duration::from_secs(60),
        debug: crate::command::debug(std::env::var("CBB_DEBUG").ok().as_deref()),
        clock: Arc::new(crate::clock::System),
        log: Arc::new(|s| eprintln!("{s}")),
    };
    run(std::io::stdin(), std::io::stdout(), how)
}
