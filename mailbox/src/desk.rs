// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What each request of docs/mailbox.md does, and what its answer says, however
//! the request came: over HTTP/2 from a device ([`crate::line`]), or over
//! HTTP/1.1 from a web server in front ([`crate::server`]).

use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Weak};
use std::time::Duration;

use cbb_core::cbor::Encoder;
use cbb_core::mailbox::address::SecretPath;
use cbb_core::mailbox::names::{Name, Token};
use cbb_core::mailbox::pad;
use cbb_core::mailbox::unit::UNIT;

use crate::Log;
use crate::boxes::{Boxes, Meter, Put};
use crate::budget::{LASTING_REQUEST, REQUEST, Source};
use crate::clock::Clock;
use crate::crew::Crew;
use crate::fail::{Code, Fail, Result};
use crate::gate::{Gate, Held, What};
use crate::http::{Answer, BYTES, Body, CBOR, Head, Method, Target};
use crate::limits::Times;
use crate::live::{Given, Owner, Queue};

/// A request of more units than this waits behind the shorter ones.
const LONG: u64 = 16;

/// What the requests work with.
pub struct Desk {
    pub boxes: Arc<Boxes>,
    pub gate: Arc<Gate>,
    /// The words with which a path begins; without any the server answers
    /// everybody.
    pub paths: Vec<SecretPath>,
    /// The header that names the client, behind a web server.
    pub source_header: Option<String>,
    pub times: Times,
    /// Shows the details of errors to clients, and logs each request.
    pub debug: bool,
    pub clock: Arc<dyn Clock>,
    pub log: Log,
    pub crew: Arc<Crew>,
    pub stop: Arc<AtomicBool>,
    pub hour: Hour,
}

/// What the log says once an hour.
#[derive(Default)]
pub struct Hour {
    /// How often each code was the answer since the last line, in the order of
    /// Code::ALL. Not an AtomicU64, which 32-bit MIPS has not.
    refused: [AtomicUsize; Code::ALL.len()],
    /// Whether it says already that the disk has no room.
    full: AtomicBool,
}

/// The body of an answer to a request that was done; none for a status that says
/// it all.
pub type Said = Option<Vec<u8>>;

/// What a request needs before its answer.
pub enum Does {
    Says(Said),
    /// The disk writes it down first, and this waits for it.
    Waits(Box<dyn FnOnce() -> Result<Said> + Send>),
    /// Its body, which the caller hands over as it comes.
    Takes(Box<Takes>),
    /// The answer goes on for as long as the connection does.
    Lives(Live),
}

/// What a request was told, for the log: nothing in it tells whose it was.
#[derive(Clone, Copy)]
pub struct Asked(&'static str);

impl Asked {
    pub const ANOTHER: Asked = Asked("another request");

    pub fn of(h: &Head) -> Asked {
        Asked(match (h.method, Target::of(&h.path).ok()) {
            (Method::Get, Some(Target::Server)) => "server",
            (Method::Put, Some(Target::Box(_))) => "open",
            (Method::Delete, Some(Target::Box(_))) => "close",
            (Method::Get, Some(Target::Live(_))) => "live",
            (Method::Post, Some(Target::Units(_))) => "put",
            (Method::Delete, Some(Target::Upto(..))) => "erase",
            _ => return Asked::ANOTHER,
        })
    }
}

impl Desk {
    pub fn stopping(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    /// Writes a bug to the log, and once an hour that the disk has no room;
    /// counts every refusal.
    pub fn note(&self, f: &Fail) {
        if let Some(n) = Code::ALL.iter().position(|c| *c == f.code).and_then(|i| self.hour.refused.get(i)) {
            n.fetch_add(1, Ordering::Relaxed);
        }
        if let Some(line) = f.log_line() {
            (self.log)(&line);
        }
        if let Some(line) = f.full_disk_line().filter(|_| !self.hour.full.swap(true, Ordering::Relaxed)) {
            (self.log)(&line);
        }
    }

    /// Says how the server does, and how often each limit refused, but not
    /// whom.
    pub fn hourly(&self) {
        self.hour.full.store(false, Ordering::Relaxed);
        let [boxes, bytes, lives] = self.boxes.counts();
        (self.log)(&cbb_core::said!("mailbox: {boxes} mailboxes, {bytes} bytes on the disk, {lives} live connections"));
        let refused: Vec<String> = Code::ALL
            .iter()
            .zip(&self.hour.refused)
            .map(|(c, n)| (c, n.swap(0, Ordering::Relaxed)))
            .filter(|(_, n)| *n > 0)
            .map(|(c, n)| format!("{} {n}", c.text()))
            .collect();
        if !refused.is_empty() {
            (self.log)(&cbb_core::said!("mailbox: refused in the last hour: {}", refused.join(", ")));
        }
    }

    /// The line of a request, in debug mode.
    pub fn said(&self, what: Asked, bytes: u64, status: u16, took: Duration, f: Option<&Fail>) {
        if self.debug {
            let why = f.map_or(String::new(), |f| format!(", {} {}", f.code.text(), f.details));
            let (what, took, why) = (what.0, took.as_millis(), why.trim_end());
            (self.log)(&cbb_core::said!("mailbox: {what}, {bytes} bytes: {status} in {took} ms{why}"));
        }
    }

    /// Takes the server's own word off the path, so that nothing after this sees
    /// it, the log least; true for a stranger, who does not name it.
    pub fn takes_off(&self, h: &mut Head) -> bool {
        if self.paths.is_empty() {
            return false;
        }
        let rest = self.paths.iter().find_map(|word| word.strip(&h.path)).map(str::to_string);
        let stranger = rest.is_none();
        h.path = rest.unwrap_or_default();
        stranger
    }

    /// Checks a request and begins it. `source` is the connection's own, `arrived`
    /// the server's clock when its first line came, and `queue` makes what waits
    /// for an owner on this connection.
    pub fn begin(
        self: &Arc<Desk>,
        h: &Head,
        source: Source,
        arrived: u64,
        queue: impl FnOnce() -> Arc<Queue>,
    ) -> Result<Does> {
        let source = self.source(h, source)?;
        let place = Target::of(&h.path);
        let units = match (h.method, &place) {
            (Method::Put | Method::Delete, Ok(Target::Box(_))) => LASTING_REQUEST,
            _ => REQUEST,
        };
        self.gate.work(source, units, self.clock.boot())?;
        if self.stopping() {
            return Err(Fail::new(Code::Stopping).after(5));
        }
        let place = place?;
        let has_body = matches!((h.method, place), (Method::Post, Target::Units(_)));
        match h.length {
            None if has_body => return Err(Fail::new(Code::NoLength)),
            Some(n) if has_body && n < UNIT as u64 => {
                return Err(Fail::why(Code::Malformed, "a body without a whole unit"));
            }
            Some(1..) if !has_body => return Err(Fail::why(Code::Malformed, "a body where none is expected")),
            _ => {}
        }
        // What is over a whole number of units hides how many there are.
        let size = h.length.unwrap_or(0) / UNIT as u64 * UNIT as u64;
        let boxes = &self.boxes;
        Ok(match (h.method, place) {
            (Method::Get, Target::Server) => Does::Says(Some(self.about())),
            (Method::Put, Target::Box(name)) => {
                let (desk, token) = (self.clone(), h.token()?);
                Does::Waits(Box::new(move || {
                    let mut e = Encoder::new();
                    desk.boxes.open_box(&name, &token, source)?.encode(&mut e);
                    Ok(Some(e.finish()))
                }))
            }
            (Method::Delete, Target::Box(name)) => {
                let (desk, token) = (self.clone(), h.token()?);
                Does::Waits(Box::new(move || desk.boxes.close_box(&name, &token).map(|()| None)))
            }
            (Method::Get, Target::Live(name)) => {
                let queue = queue();
                boxes.attach(&name, &h.token()?, source, &queue)?;
                Does::Lives(Live { desk: Arc::downgrade(self), name, source, queue })
            }
            (Method::Post, Target::Units(name)) => {
                let token = h.token()?;
                let how = match h.life()? {
                    0 => {
                        let long = size > LONG * UNIT as u64;
                        How::Pass { meter: boxes.may_pass(&name, &token, size)?, name, token, source, long }
                    }
                    life => How::Keep(boxes.put(&name, &token, size / UNIT as u64, life, source, arrived)?),
                };
                let seat = self.gate.take(What::Bodies, source, 1)?;
                Does::Takes(Box::new(Takes { desk: self.clone(), how, left: size, part: Vec::new(), _seat: seat }))
            }
            (Method::Delete, Target::Upto(name, n)) => {
                boxes.erase(&name, &h.token()?, n)?;
                Does::Says(None)
            }
            _ => return Err(Fail::new(Code::Unknown)),
        })
    }

    /// Whom the request is charged to.
    fn source(&self, h: &Head, own: Source) -> Result<Source> {
        match &self.source_header {
            None => Ok(own),
            Some(name) => {
                let a: Option<IpAddr> = h.one(name)?.and_then(|v| v.parse().ok());
                Ok(a.map_or(Source::Unknown, Source::at))
            }
        }
    }

    /// What the server takes.
    fn about(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        e.map(1).uint(1).array(self.boxes.tiers().len());
        for t in self.boxes.tiers() {
            t.encode(&mut e);
        }
        e.finish()
    }

    /// The answer to a request that was done.
    pub fn done(&self, said: Said) -> Answer {
        let answer = match said {
            Some(body) => Answer::new(200, Body::Whole(Some(CBOR), body)),
            None => Answer::new(204, Body::None),
        };
        answer.header(pad::FIELD, pad::text())
    }

    /// The answer that a live connection begins with.
    pub fn lives(&self) -> Answer {
        Answer::new(200, Body::Goes(BYTES)).header(pad::FIELD, pad::text())
    }

    /// The answer of an error. A stranger gets the bare status that any web server
    /// answers with.
    pub fn refusal(&self, f: &Fail, stranger: bool) -> Answer {
        if stranger {
            return Answer::new(f.code.status(), Body::Whole(None, Vec::new()));
        }
        let mut a = Answer::new(f.code.status(), Body::Whole(Some(CBOR), f.body(self.debug)));
        if let Some(w) = f.wait {
            a = a.header("Retry-After", w.to_string());
        }
        a.header(pad::FIELD, pad::text())
    }
}

/// An owner's connection.
pub struct Live {
    desk: Weak<Desk>,
    name: Name,
    source: Source,
    pub queue: Arc<Queue>,
}

impl Owner for Live {
    fn give(&mut self, from: u64, to: u64) -> Given {
        let Some(s) = self.desk.upgrade() else { return Given::Nothing };
        // A unit that the disk does not give keeps nobody from the next.
        s.boxes.give(&self.name, from, to, self.source).unwrap_or_else(|(number, f)| {
            s.note(&f);
            Given::Unread(number)
        })
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        if let Some(s) = self.desk.upgrade() {
            s.boxes.detach(&self.name, &self.queue);
        }
    }
}

enum How {
    /// The units go on to an owner who is connected, as they come, or nowhere.
    Pass {
        name: Name,
        token: Token,
        meter: Arc<Meter>,
        source: Source,
        long: bool,
    },
    Keep(Put),
}

/// A body on its way.
pub struct Takes {
    desk: Arc<Desk>,
    how: How,
    /// What is still to come of its units, in bytes.
    left: u64,
    /// The first bytes of the next unit.
    part: Vec<u8>,
    _seat: Held,
}

impl Takes {
    /// Takes the next bytes, and says how long the mailbox's speed has the rest
    /// wait.
    pub fn take(&mut self, data: &[u8]) -> Result<Duration> {
        // What follows the last unit says nothing.
        let n = usize::try_from(self.left).unwrap_or(usize::MAX).min(data.len());
        self.left -= n as u64;
        self.part.extend_from_slice(data.get(..n).unwrap_or_default());
        let part = self.part.split_off(self.part.len() / UNIT * UNIT);
        let whole = std::mem::replace(&mut self.part, part);
        let (desk, bytes) = (&self.desk, n as u64);
        match &mut self.how {
            How::Pass { name, token, meter, source, long } => {
                if !whole.is_empty() {
                    let held = desk.gate.take(What::Waiting, *source, whole.len() as u64)?;
                    desk.boxes.pass(name, token, whole, held, *long)?;
                }
                // It goes in here and out to the owner.
                Ok(meter.pass(2 * bytes, desk.clock.boot()))
            }
            How::Keep(put) => {
                whole.as_chunks().0.iter().try_for_each(|u| put.unit(u))?;
                Ok(put.meter().pass(bytes, desk.clock.boot()))
            }
        }
    }

    /// The answer once the body has come.
    pub fn end(self) -> Result<Said> {
        if self.left > 0 {
            return Err(Fail::why(Code::Slow, "the body broke off"));
        }
        let connected = match &self.how {
            How::Pass { .. } => true,
            How::Keep(put) => put.connected(),
        };
        let mut e = Encoder::new();
        e.map(usize::from(connected));
        if connected {
            e.uint(0).uint(1);
        }
        Ok(Some(e.finish()))
    }
}
