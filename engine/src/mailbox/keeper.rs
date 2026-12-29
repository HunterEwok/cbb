// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The owner's side that runs all the time: it keeps the mailbox open and one
//! live answer of it, and connects again when that ends (docs/mailbox.md,
//! "Opening and closing" and "Live").

use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use cbb_core::bytes::random_bytes;
use cbb_core::mailbox::answer::Failure;
use cbb_core::mailbox::ask::Owner;
use cbb_core::mailbox::frames::{End, Heard, Reader};
use cbb_core::mailbox::tiers::Tier;

use super::link::{Changes, Hears, Ring};
use super::{Client, Live};
use crate::Log;

/// How often a mailbox is opened anew while the device runs, and when it is
/// tried again after a refusal.
const DAILY: Duration = Duration::from_secs(24 * 3600);
const HOURLY: Duration = Duration::from_secs(3600);
/// The first wait before connecting again, and the longest. Each is twice
/// the one before it, until a connection held for `HELD`.
const FIRST: Duration = Duration::from_secs(1);
const LONGEST: Duration = Duration::from_secs(300);
const HELD: Duration = Duration::from_secs(60);
/// A connection that ends so soon after the network changed ended because of that:
/// the next one has nothing to wait for.
const FRESH: Duration = Duration::from_secs(10);
/// The most that chance adds to a wait, in seconds.
const CHANCE: f64 = 3.0;
/// How long a server may be silent before it said how often it pings.
const SILENCE: Duration = Duration::from_secs(75);
/// The bounds of what a server may say about its pings, in seconds.
const PINGS: std::ops::RangeInclusive<u64> = 1..=600;

/// What a [`Keeper`] tells.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum News {
    /// The mailbox is open, with this tier.
    Open(Tier),
    /// The mailbox is connected: what lies there comes now.
    Here,
    /// A unit, with its number if it stays until it is erased.
    Unit(Option<u64>, Vec<u8>),
    /// Everything that lay there has come; what follows is new.
    All,
    /// The connection ended, or none came about. The keeper tries again.
    Gone(Failure),
}

/// What a keeper needs.
pub struct Start {
    pub client: Client,
    pub owner: Owner,
    /// Gets the news, on the keeper's thread.
    pub hear: Box<dyn FnMut(News) + Send>,
    pub log: Log,
}

/// What the keeper's thread hears. The number says which request it is about.
enum Word {
    Opened(u64, Result<Tier, Failure>),
    Lives(u64, Result<Live, Failure>),
    /// A live answer has something to take.
    Came(u64),
    Ring(Ring),
    Stop,
}

/// The running side. It ends, with its live answer, when it is dropped.
pub struct Keeper {
    tell: Sender<Word>,
    thread: Option<JoinHandle<()>>,
}

impl Keeper {
    pub fn start(s: Start) -> std::io::Result<Keeper> {
        let (tell, words) = channel();
        let to = tell.clone();
        // The thread is there for as long as it is told anything.
        let hears: Hears = Arc::new(move |r| drop(to.send(Word::Ring(r))));
        s.client.tells(&hears);
        let run = Run {
            tell: tell.clone(),
            words,
            _hears: hears,
            number: 0,
            wait: FIRST,
            changed: None,
            said: String::new(),
            stopped: false,
            s,
        };
        let thread = std::thread::Builder::new().name("mailbox-keep".into()).spawn(move || run.run())?;
        Ok(Keeper { tell, thread: Some(thread) })
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        let _ = self.tell.send(Word::Stop);
        if let Some(t) = self.thread.take() {
            // A panic of the listener was reported where it happened.
            let _ = t.join();
        }
    }
}

/// The keeper's thread.
struct Run {
    s: Start,
    tell: Sender<Word>,
    words: Receiver<Word>,
    _hears: Hears,
    /// The last request.
    number: u64,
    /// The next wait before connecting again.
    wait: Duration,
    /// When the network changed last while a connection was there or came about.
    changed: Option<Instant>,
    /// The code that the log said last: the same one again says nothing new.
    said: String,
    stopped: bool,
}

/// A live answer that is read.
struct Reads {
    number: u64,
    live: Live,
    frames: Reader,
    /// When a frame came last, and how long none may come.
    heard: Instant,
    silence: Duration,
    /// Its connection takes no more requests, so another live answer was asked for.
    closing: bool,
}

impl Reads {
    fn end(&self) -> Instant {
        self.heard + self.silence
    }
}

impl Run {
    fn run(mut self) {
        while !self.stopped {
            let mut held = None;
            let f = self.once(&mut held);
            if self.stopped {
                return;
            }
            if held.is_some_and(|h: Instant| h.elapsed() >= HELD) {
                self.wait = FIRST;
            }
            // Many devices of one server do not come back in one moment.
            let chance = || f64::from(u16::from_be_bytes(random_bytes())) / 65_536.0;
            let named = f.wait.map(|s| Duration::from_secs(s.into()).min(HOURLY));
            let changed = self.changed.take().is_some_and(|c| c.elapsed() < FRESH);
            if changed {
                self.wait = FIRST;
            }
            let wait = self.wait.max(named.unwrap_or_default()).mul_f64(0.75 + chance() / 2.0);
            // The first try on the new network is none after a failure.
            self.wait = if changed { FIRST } else { (self.wait * 2).min(LONGEST) };
            if self.said != f.code {
                self.said.clone_from(&f.code);
                (self.s.log)(&cbb_core::said!("mailbox: {}: {f}", self.s.client.address()));
            }
            (self.s.hear)(News::Gone(f));
            if !changed || named.is_some() {
                self.nap(wait + Duration::from_secs_f64(CHANCE * chance()), named.is_some());
            }
        }
    }

    /// Waits, unless somebody rings. A connection that another request opened is
    /// as good as one of the keeper's own, and another network may lead to the
    /// server, but the time that the server `named` holds.
    fn nap(&mut self, wait: Duration, named: bool) {
        let (mut end, opened) = (Instant::now() + wait, self.s.client.opened());
        let mut changes = None;
        loop {
            match self.words.recv_timeout(end.saturating_duration_since(Instant::now())) {
                Ok(Word::Ring(Ring::Changed)) => {
                    self.wait = FIRST;
                    Changes::one(&mut changes);
                    end = changes.filter(|_| !named).map_or(end, |c| c.end());
                }
                Ok(Word::Ring(Ring::Connected)) if !named && self.s.client.opened() != opened => return,
                Ok(Word::Stop) => return self.stopped = true,
                Ok(_) => {}
                Err(_) => return,
            }
        }
    }

    /// The next word before `end`; None at the end of it.
    fn word(&mut self, end: Instant) -> Option<Word> {
        let word = match self.words.recv_timeout(end.saturating_duration_since(Instant::now())) {
            Ok(word) => word,
            Err(RecvTimeoutError::Timeout) => return None,
            Err(RecvTimeoutError::Disconnected) => Word::Stop,
        };
        match word {
            Word::Stop => self.stopped = true,
            Word::Ring(Ring::Changed) => self.changed = Some(Instant::now()),
            _ => {}
        }
        Some(word)
    }

    fn opens(&mut self) -> u64 {
        self.number = self.number.wrapping_add(1);
        let (number, tell) = (self.number, self.tell.clone());
        // Nobody wants the answer when the thread is gone.
        self.s.client.opens(&self.s.owner, move |r| drop(tell.send(Word::Opened(number, r))));
        number
    }

    fn lives(&mut self) -> u64 {
        self.number = self.number.wrapping_add(1);
        let (number, tell, came) = (self.number, self.tell.clone(), self.tell.clone());
        let wake = move || drop(came.send(Word::Came(number)));
        self.s.client.lives(&self.s.owner, wake, move |r| drop(tell.send(Word::Lives(number, r))));
        number
    }

    /// Opens the mailbox and connects, until there is no live answer any more, and
    /// says why. `held` is the moment from which on units could arrive.
    fn once(&mut self, held: &mut Option<Instant>) -> Failure {
        let number = self.opens();
        // Every request has an end, so this wait has one too.
        let far = Instant::now() + DAILY;
        let tier = loop {
            match self.word(far) {
                Some(Word::Opened(n, r)) if n == number => break r,
                Some(Word::Stop) | None => return Failure::stopped(),
                Some(_) => {}
            }
        };
        match tier {
            Ok(tier) => (self.s.hear)(News::Open(tier)),
            Err(f) => return f,
        }
        let mut now = Alive {
            all: Vec::new(),
            next: Some(self.lives()),
            prolongs: None,
            prolong: Instant::now() + DAILY,
            ended: None,
            refused: None,
            held,
        };
        loop {
            // One that is only asked for has its own end.
            let end = now.all.iter().map(Reads::end).fold(now.prolong, Instant::min);
            let word = self.word(end);
            if self.stopped {
                return Failure::stopped();
            }
            match word {
                Some(word) => self.hears(&mut now, word),
                None if Instant::now() >= now.prolong => {
                    now.prolongs = Some(self.opens());
                    now.prolong = Instant::now() + DAILY;
                }
                None => {
                    for r in now.all.extract_if(.., |r| Instant::now() >= r.end()) {
                        // Nothing else on its connection lives either.
                        r.live.is_silent();
                        now.ended = Some(Failure::cut("the server is silent"));
                    }
                }
            }
            if now.all.is_empty() && now.next.is_none() {
                return now.why();
            }
        }
    }

    fn hears(&mut self, now: &mut Alive<'_>, word: Word) {
        match word {
            Word::Opened(n, r) if now.prolongs == Some(n) => {
                now.prolongs = None;
                if let Err(f) = r {
                    (self.s.log)(&cbb_core::said!("mailbox: {}: cannot prolong: {f}", self.s.client.address()));
                    now.prolong = Instant::now() + HOURLY;
                }
            }
            Word::Lives(n, r) if now.next == Some(n) => {
                now.next = None;
                match r {
                    Ok(live) => {
                        now.ended = None;
                        let (frames, heard) = (Reader::default(), Instant::now());
                        now.all.push(Reads { number: n, live, frames, heard, silence: SILENCE, closing: false });
                        // What came before this word rang for nobody.
                        self.hears(now, Word::Came(n));
                    }
                    Err(f) => now.refused = Some(f),
                }
            }
            Word::Came(n) => {
                let Some(i) = now.all.iter().position(|r| r.number == n) else { return };
                match self.reads(now, i) {
                    // The next one carries on, and this one is read until the server
                    // ends it.
                    Ok(true) if now.next.is_none() => now.next = Some(self.lives()),
                    Ok(_) => {}
                    Err(f) => {
                        now.ended = Some(f);
                        now.all.remove(i);
                    }
                }
            }
            _ => {}
        }
    }

    /// Reads what came of a live answer. It says whether its connection takes no
    /// more requests from now on.
    fn reads(&mut self, now: &mut Alive<'_>, i: usize) -> Result<bool, Failure> {
        let Some(r) = now.all.get_mut(i) else { return Ok(false) };
        let came = r.live.take();
        r.frames.push(&came.bytes);
        while let Some(h) = r.frames.take()? {
            r.heard = Instant::now();
            match h {
                Heard::Ready(ping) => {
                    // Twice the longest time: a ping may come late.
                    r.silence = Duration::from_secs(ping.clamp(*PINGS.start(), *PINGS.end())) * 2;
                    if now.held.is_none() {
                        *now.held = Some(r.heard);
                        self.said.clear();
                        (self.s.log)(&cbb_core::said!("mailbox: connected to {}", self.s.client.address()));
                        (self.s.hear)(News::Here);
                    }
                }
                Heard::Unit(number, bytes) => (self.s.hear)(News::Unit(number, bytes)),
                Heard::All => (self.s.hear)(News::All),
                Heard::Ping => {}
                Heard::End(why) => return Err(Failure::cut(ended(why))),
            }
        }
        if let Some(f) = came.end {
            return Err(f);
        }
        Ok(came.closing && !std::mem::replace(&mut r.closing, true))
    }
}

/// How the owner is connected now.
struct Alive<'h> {
    /// The live answers that are read: the last one, and the one before it until
    /// it ends.
    all: Vec<Reads>,
    /// The number of one that is asked for.
    next: Option<u64>,
    /// The request that prolongs the mailbox, and when the next one is due.
    prolongs: Option<u64>,
    prolong: Instant,
    /// Why the last live answer ended, and why there is no next one.
    ended: Option<Failure>,
    refused: Option<Failure>,
    held: &'h mut Option<Instant>,
}

impl Alive<'_> {
    /// Why there is none any more. A server that stops says so on its connection and
    /// takes no other one, in either order: the first is the reason. A time that it
    /// names holds in any case.
    fn why(&mut self) -> Failure {
        let (ended, refused) = (self.ended.take(), self.refused.take());
        let wait = refused.as_ref().and_then(|f| f.wait);
        let ended = ended.map(|f| Failure { wait: f.wait.or(wait), ..f });
        ended.or(refused).unwrap_or_else(Failure::stopped)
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
