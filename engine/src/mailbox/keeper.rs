// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The owner's side that runs all the time: it keeps the mailbox open and one
//! live connection to it, and connects again when that ends (docs/mailbox.md,
//! "Opening and closing" and "Live").

use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use cbb_core::bytes::random_bytes;
use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::answer::Failure;
use cbb_core::mailbox::ask::Owner;
use cbb_core::mailbox::frames::{End, Heard, Reader};
use cbb_core::mailbox::place::Entry;
use cbb_core::mailbox::tiers::Tier;

use super::conn::Conn;
use super::{Client, Stop};
use crate::Log;
use crate::cpb::lock;

/// How often a mailbox is opened anew while the device runs, and when it is
/// tried again after a refusal.
const DAILY: Duration = Duration::from_secs(24 * 3600);
const HOURLY: Duration = Duration::from_secs(3600);
/// The first wait before connecting again, and the longest. Each is twice
/// the one before it, until a connection held for `HELD`.
const FIRST: Duration = Duration::from_secs(1);
const LONGEST: Duration = Duration::from_secs(300);
const HELD: Duration = Duration::from_secs(60);
/// The bounds of what a server may say about its pings, in seconds.
const PINGS: std::ops::RangeInclusive<u64> = 1..=600;

/// What a [`Keeper`] tells.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum News {
    /// The mailbox is open, with this tier.
    Open(Tier),
    /// From now on messages arrive: list what is kept.
    Here,
    /// A message of a sender.
    Message(Vec<u8>),
    /// Something new is kept: list it.
    Kept,
    /// The connection ended, or none came about. The keeper tries again.
    Gone(Failure),
}

/// What a keeper needs.
pub struct Start {
    pub server: Address,
    pub owner: Owner,
    /// The entry of a hub's group, as it is at the moment of an opening.
    pub entry: Box<dyn Fn() -> Option<Entry> + Send>,
    /// The largest message that this device takes, in bytes.
    pub message: usize,
    /// Gets the news, on the keeper's thread.
    pub hear: Box<dyn FnMut(News) + Send>,
    pub log: Log,
}

#[derive(Default)]
struct Bell {
    rung: Mutex<bool>,
    rings: Condvar,
}

/// The running side. It ends, with its connection, when it is dropped.
pub struct Keeper {
    stop: Stop,
    bell: Arc<Bell>,
    thread: Option<JoinHandle<()>>,
}

impl Keeper {
    pub fn start(s: Start) -> std::io::Result<Keeper> {
        let (stop, bell) = (Stop::default(), Arc::new(Bell::default()));
        let run = Run {
            client: Client::new(s.server.clone(), stop.clone()),
            stop: stop.clone(),
            bell: bell.clone(),
            wait: FIRST,
            said: String::new(),
            s,
        };
        let thread = std::thread::Builder::new().name("mailbox".into()).spawn(move || run.run())?;
        Ok(Keeper { stop, bell, thread: Some(thread) })
    }

    /// Connects anew at once: the network changed, or the entry did.
    pub fn again(&self) {
        *lock(&self.bell.rung) = true;
        self.bell.rings.notify_all();
        self.stop.cut();
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        self.stop.stop();
        self.bell.rings.notify_all();
        if let Some(t) = self.thread.take() {
            // A panic of the listener was reported where it happened.
            let _ = t.join();
        }
    }
}

/// The keeper's thread.
struct Run {
    s: Start,
    client: Client,
    stop: Stop,
    bell: Arc<Bell>,
    /// The next wait before connecting again.
    wait: Duration,
    /// The code that the log said last: the same one again says nothing new.
    said: String,
}

impl Run {
    fn run(mut self) {
        while !self.stop.told() {
            let mut held = None;
            let Err(f) = self.once(&mut held);
            if self.stop.told() {
                return;
            }
            if held.is_some_and(|h: Instant| h.elapsed() >= HELD) {
                self.wait = FIRST;
            }
            // Many devices of one server do not come back in one moment.
            let spread = 0.75 + f64::from(random_bytes::<1>()[0]) / 512.0;
            let named = Duration::from_secs(f.wait.unwrap_or(0).into()).min(HOURLY);
            let wait = self.wait.max(named).mul_f64(spread);
            self.wait = (self.wait * 2).min(LONGEST);
            if self.said != f.code {
                self.said.clone_from(&f.code);
                (self.s.log)(&cbb_core::said!("mailbox: {}: {f}", self.s.server));
            }
            (self.s.hear)(News::Gone(f));
            self.nap(wait);
        }
    }

    /// Waits, unless somebody rings.
    fn nap(&mut self, wait: Duration) {
        let rung = lock(&self.bell.rung);
        let waits = |r: &mut bool| !*r && !self.stop.told();
        let (mut rung, _) =
            self.bell.rings.wait_timeout_while(rung, wait, waits).unwrap_or_else(PoisonError::into_inner);
        if std::mem::take(&mut *rung) {
            self.wait = FIRST;
        }
    }

    /// Opens the mailbox and connects, until the connection ends. `held` is
    /// the moment from which on messages could arrive.
    fn once(&mut self, held: &mut Option<Instant>) -> Result<std::convert::Infallible, Failure> {
        let tier = self.client.open(&self.s.owner, (self.s.entry)().as_ref())?;
        (self.s.hear)(News::Open(tier));
        let mut next_open = Instant::now() + DAILY;
        let most = usize::try_from(tier.message).unwrap_or(usize::MAX).min(self.s.message);
        let mut frames = Reader::new(most);
        let mut c: Conn = self.client.live(&self.s.owner)?;
        let mut silence = Duration::from_secs(75);
        let mut heard = Instant::now();
        loop {
            frames.push(&c.take())?;
            while let Some(h) = frames.take()? {
                heard = Instant::now();
                match h {
                    Heard::Ready(ping) => {
                        // Two pings and a half: one may come late.
                        silence = Duration::from_secs(ping.clamp(*PINGS.start(), *PINGS.end())) * 5 / 2;
                        *held = Some(heard);
                        self.said.clear();
                        (self.s.log)(&cbb_core::said!("mailbox: connected to {}", self.s.server));
                        (self.s.hear)(News::Here);
                    }
                    Heard::Message(m) => (self.s.hear)(News::Message(m)),
                    Heard::Kept => (self.s.hear)(News::Kept),
                    Heard::Ping => {}
                    Heard::End(why) => return Err(Failure::cut(ended(why))),
                }
            }
            if frames.over() {
                return Err(Failure::cut("the answer ended"));
            }
            if Instant::now() >= next_open {
                next_open = Instant::now() + self.prolong();
                continue;
            }
            let end = heard + silence;
            match c.more(end.min(next_open)) {
                Ok(true) => {}
                Ok(false) => return Err(Failure::cut("the server ended the connection")),
                Err(_) if Instant::now() < end && Instant::now() >= next_open => {}
                Err(f) => return Err(f),
            }
        }
    }

    /// Opens the mailbox anew beside the live connection, and says when the
    /// next time is.
    fn prolong(&mut self) -> Duration {
        match self.client.open(&self.s.owner, (self.s.entry)().as_ref()) {
            Ok(_) => DAILY,
            Err(f) => {
                (self.s.log)(&cbb_core::said!("mailbox: {}: cannot prolong: {f}", self.s.server));
                HOURLY
            }
        }
    }
}

fn ended(why: End) -> &'static str {
    match why {
        End::Another => "another connection took its place",
        End::Closed => "the mailbox closed",
        End::Stops => "the server stops",
        End::Other(_) => "the server ended it for a reason that cbb does not know",
    }
}
