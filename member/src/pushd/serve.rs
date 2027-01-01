// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The service: it answers the two requests of docs/wake.md. Nothing that it logs
//! names a phone, an address or who asked.

use std::io::{BufReader, Write};
use std::net::{IpAddr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use cbb_core::cbor::Encoder;
use cbb_core::wake::{Code, MAX_REQUEST, Platform, REGISTER, Register, WAKE, Wake, write_address};

use super::address::{Address, Keys};
use super::budget::{Bucket, Rate, share, take};
use super::settings::Settings;
use super::shares::Shared;
use super::voids::Voids;
use super::{Outcome, Push, Way};
use crate::bugd::{Request, linger, read_request_up_to};
use crate::error::{Context as _, Result};

/// How long a connection may take to say what it wants.
const TIMEOUT: Duration = Duration::from_secs(20);
/// The most of a request that is read and dropped after its answer.
const DROPPED: usize = 64 << 10;
const DAY_MS: u64 = 86_400_000;

/// When a request came: by the clock, and by the time since the start, which no one
/// sets.
#[derive(Clone, Copy)]
pub struct Now {
    pub wall_ms: u64,
    pub at: Instant,
}

impl Now {
    fn read() -> Now {
        Now { wall_ms: u64::try_from(crate::uptime::wall_ms()).unwrap_or(0), at: Instant::now() }
    }
}

/// Why a request was not done.
#[derive(Debug)]
struct Fail {
    code: Code,
    /// The cause, for the log and for debug mode.
    why: String,
    wait: Option<Duration>,
}

impl Fail {
    fn new(code: Code, why: impl Into<String>) -> Fail {
        Fail { code, why: why.into(), wait: None }
    }

    fn after(self, wait: Duration) -> Fail {
        Fail { wait: Some(wait), ..self }
    }

    /// The map that the answer carries; the cause only with debug.
    fn body(&self, debug: bool) -> Vec<u8> {
        let mut e = Encoder::new();
        e.map(3 + usize::from(debug) + usize::from(self.wait.is_some()));
        e.uint(0).text(self.code.text());
        e.uint(1).uint(self.code.kind() as u64);
        e.uint(2).text(self.code.message());
        if debug {
            e.uint(3).text(&self.why);
        }
        if let Some(w) = self.wait {
            // Never less than the wait, so that the next request is not too early too.
            e.uint(4).uint(w.as_secs() + u64::from(w.subsec_nanos() > 0));
        }
        e.finish()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub body: Vec<u8>,
}

/// How often was asked, all in memory.
struct Counts {
    sources: Shared<Bucket>,
    phones: Shared<Bucket>,
}

/// The ways to the platforms that this service has.
pub type Ways = Vec<(Platform, Box<dyn Way>)>;

pub struct Service {
    settings: Settings,
    keys: Keys,
    voids: Mutex<Voids>,
    counts: Mutex<Counts>,
    ways: Ways,
    debug: bool,
    log: Box<dyn Fn(&str) + Send + Sync>,
}

/// The addresses that count as one asker: an IPv4 address or a /64, and a /48.
fn networks(source: &str) -> [Vec<u8>; 2] {
    match source.parse::<IpAddr>().map(|a| a.to_canonical()) {
        Ok(IpAddr::V4(a)) => [a.octets().to_vec(), a.octets().to_vec()],
        Ok(IpAddr::V6(a)) => [a.octets()[..8].to_vec(), a.octets()[..6].to_vec()],
        // Whoever nginx did not name shares one.
        Err(_) => [b"unknown".to_vec(), b"unknown".to_vec()],
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Service {
    pub fn new(
        settings: Settings,
        folder: &Path,
        ways: Ways,
        debug: bool,
        log: impl Fn(&str) + Send + Sync + 'static,
    ) -> Result<Service> {
        std::fs::create_dir_all(folder).context(format!("cannot make the folder {}", folder.display()))?;
        let oldest = Now::read().wall_ms.saturating_sub(u64::from(settings.address_days) * DAY_MS);
        let phones = settings.phones as usize;
        Ok(Service {
            keys: Keys::in_file(&folder.join("key"))?,
            voids: Mutex::new(Voids::open(&folder.join("voids"), phones, oldest)?),
            counts: Mutex::new(Counts { sources: Shared::new(phones), phones: Shared::new(2 * phones) }),
            settings,
            ways,
            debug,
            log: Box::new(log),
        })
    }

    /// Answers a request that came now.
    fn answer(&self, q: &Request, now: Now) -> Answer {
        let source = match self.source(&q.from.narrow, now) {
            Ok(source) => source,
            // Whoever asks without end would fill the log too.
            Err(f) if !self.debug => return Answer { status: f.code.status(), body: f.body(false) },
            Err(f) => return self.refuse(&f),
        };
        match self.done(q, source, now) {
            Ok(body) if body.is_empty() => Answer { status: 204, body },
            Ok(body) => Answer { status: 200, body },
            Err(f) => self.refuse(&f),
        }
    }

    fn done(&self, q: &Request, source: [u8; 32], now: Now) -> std::result::Result<Vec<u8>, Fail> {
        let malformed = || Fail::new(Code::Malformed, "the body is not of the format");
        match (q.method.as_str(), q.path.as_str()) {
            ("POST", REGISTER) => self.register(&Register::read(&q.body).ok_or_else(malformed)?, now),
            ("POST", WAKE) => self.wake(&Wake::read(&q.body).ok_or_else(malformed)?, source, now).map(|()| Vec::new()),
            _ => Err(Fail::new(Code::Unknown, "another path or method was asked for")),
        }
    }

    /// Counts a request of this source; what stands for it.
    fn source(&self, from: &str, now: Now) -> std::result::Result<[u8; 32], Fail> {
        let [narrow, wide] = networks(from);
        let (narrow, wide) = (self.keys.name(b"source", &narrow), self.keys.name(b"network", &wide));
        let mut counts = lock(&self.counts);
        for (name, most) in [(narrow, self.settings.requests_per_hour), (wide, self.settings.requests_per_hour_wide)] {
            if let Some(w) = take(&mut counts.sources, name, share(&wide), Rate::hourly(most), now.at) {
                return Err(Fail::new(Code::Often, "one source asks too often").after(w));
            }
        }
        Ok(narrow)
    }

    fn way(&self, platform: Platform) -> std::result::Result<&dyn Way, Fail> {
        let way = self.ways.iter().find(|(p, _)| *p == platform);
        way.map(|(_, w)| &**w).ok_or_else(|| Fail::new(Code::NoWay, format!("{platform:?} has no key in the settings")))
    }

    fn register(&self, r: &Register, now: Now) -> std::result::Result<Vec<u8>, Fail> {
        self.way(r.platform)?;
        let broken = |e: crate::error::Error| Fail::new(Code::Broken, e.for_log());
        let phone = self.phone(r.platform, &r.token);
        let given_ms = {
            let mut voids = lock(&self.voids);
            let since = voids.since(&phone);
            if r.voids {
                // After every address given before, in this millisecond too.
                let since = now.wall_ms.max(since.unwrap_or(0)) + 1;
                voids.say(phone, since).map_err(broken)?;
                since
            } else {
                now.wall_ms.max(since.unwrap_or(0))
            }
        };
        let address = Address { platform: r.platform, given_ms, token: r.token.clone() };
        Ok(write_address(&self.keys.seal(&address).map_err(broken)?))
    }

    /// What stands for a phone.
    fn phone(&self, platform: Platform, token: &[u8]) -> [u8; 32] {
        self.keys.name(b"phone", &[&[platform as u8], token].concat())
    }

    /// Asks the platform once. Whatever comes of it, the service does not ask again:
    /// whoever needs the phone gets to know.
    fn wake(&self, w: &Wake, source: [u8; 32], now: Now) -> std::result::Result<(), Fail> {
        let gone = |why: &str| Fail::new(Code::Gone, why);
        let a = self.keys.open(&w.address).ok_or_else(|| gone("the address is none of this service's"))?;
        if now.wall_ms.saturating_sub(a.given_ms) > u64::from(self.settings.address_days) * DAY_MS {
            return Err(gone("the address is over by its age"));
        }
        let phone = self.phone(a.platform, &a.token);
        if lock(&self.voids).since(&phone).is_some_and(|since| a.given_ms < since) {
            return Err(gone("the phone has other addresses since a device was removed"));
        }
        let way = self.way(a.platform)?;
        let (kind, most) = match w.loud {
            true => ("loud", self.settings.loud_per_hour),
            false => ("silent", self.settings.silent_per_hour),
        };
        let bucket = self.keys.name(kind.as_bytes(), &phone);
        let wait = take(&mut lock(&self.counts).phones, bucket, share(&source), Rate::hourly(most), now.at);
        if let Some(wait) = wait {
            return Err(Fail::new(Code::Often, format!("a phone gets too many {kind} pushes")).after(wait));
        }
        let expires_s = now.wall_ms / 1000 + u64::from(self.settings.keep_seconds);
        let done = way.send(&Push { token: &a.token, loud: w.loud, expires_s, source });
        let why = format!("{:?}: {}", a.platform, done.why);
        match done.outcome {
            Outcome::Sent => Ok(()),
            Outcome::Gone => Err(Fail::new(Code::Gone, why)),
            Outcome::Later(wait) => Err(Fail::new(Code::NotTaken, why).after(wait)),
            Outcome::NoPath => Err(Fail::new(Code::NoWay, why)),
        }
    }

    /// Serves one connection: one request, then it closes. Without room it hears that
    /// at once.
    fn serve_one(&self, stream: &TcpStream, room: bool) -> Result<()> {
        stream.set_read_timeout(Some(TIMEOUT)).context("a connection")?;
        stream.set_write_timeout(Some(TIMEOUT)).context("a connection")?;
        let mut r = BufReader::new(stream.try_clone().context("a connection")?);
        let answer = if room {
            match read_request_up_to(&mut r, MAX_REQUEST) {
                Ok(q) => self.answer(&q, Now::read()),
                Err(e) => self.refuse(&Fail::new(Code::Malformed, e.for_log())),
            }
        } else {
            self.refuse(&Fail::new(Code::Busy, "all connections are taken").after(Duration::from_secs(1)))
        };
        write_answer(stream, &answer)?;
        linger(stream, r, DROPPED);
        Ok(())
    }

    fn refuse(&self, f: &Fail) -> Answer {
        (self.log)(&cbb_core::said!("cbb-wake: {}: {}", f.code.text(), f.why));
        Answer { status: f.code.status(), body: f.body(self.debug) }
    }

    /// Serves what comes to `on` until the process ends.
    pub fn serve(self: &Arc<Service>, on: &TcpListener) {
        let busy = Arc::new(AtomicUsize::new(0));
        for s in on.incoming() {
            let s = match s {
                Ok(s) => s,
                Err(e) => {
                    // Out of descriptors, most likely: the connections end soon.
                    (self.log)(&cbb_core::said!("cbb-wake: cannot take a connection: {e}"));
                    std::thread::sleep(Duration::from_millis(100));
                    continue;
                }
            };
            let one = Busy::one(&busy);
            let (count, most) = (busy.load(Ordering::SeqCst), self.settings.connections as usize);
            if count > 2 * most {
                // Even those who hear that there is no room take a thread each.
                continue;
            }
            let service = self.clone();
            let started = std::thread::Builder::new().name("cbb-wake".into()).spawn(move || {
                let _one = one;
                if let Err(e) = service.serve_one(&s, count <= most) {
                    // Nobody is there to hear it.
                    (service.log)(&cbb_core::said!("cbb-wake: a connection ended early: {}", e.for_log()));
                }
            });
            if let Err(e) = started {
                (self.log)(&cbb_core::said!("cbb-wake: cannot start a thread: {e}"));
            }
        }
    }
}

/// One of the connections under way, until it is dropped.
struct Busy(Arc<AtomicUsize>);

impl Busy {
    fn one(all: &Arc<AtomicUsize>) -> Busy {
        all.fetch_add(1, Ordering::SeqCst);
        Busy(all.clone())
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

fn write_answer(mut w: impl Write, a: &Answer) -> Result<()> {
    let reason = match a.status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        404 => "Not Found",
        410 => "Gone",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        _ => "Service Unavailable",
    };
    // An answer of 204 has no body and says no length (RFC 9110, 8.6).
    let about = match a.status {
        204 => String::new(),
        _ => format!("Content-Type: application/cbor\r\nContent-Length: {}\r\n", a.body.len()),
    };
    let head = format!("HTTP/1.1 {} {reason}\r\n{about}Cache-Control: no-store\r\nConnection: close\r\n\r\n", a.status);
    w.write_all(&[head.as_bytes(), &a.body].concat()).and_then(|()| w.flush()).context("cannot answer")
}

#[cfg(test)]
#[path = "serve_tests.rs"]
mod tests;
