// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The way to one server (docs/mailbox-client.md, "One connection"): whoever asks
//! something of it, asks here, and all of it goes over one connection. A second
//! one is there only while the first, which takes nothing new, comes to its end.

use std::net::{Shutdown, TcpStream};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::answer::Failure;

use super::app::App;
use super::wire::{Question, Wire};
use crate::cpb::lock;

/// From the beginning of one handshake to that of the next.
const BETWEEN: Duration = Duration::from_secs(1);
/// A request that so many connections did not take goes to no other.
const TRIES: u8 = 2;

/// What a link tells.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ring {
    /// A connection came about.
    Connected,
    /// The network of this device is another one, or the device slept.
    Changed,
}

/// Whoever wants to hear of it.
pub type Hears = Arc<dyn Fn(Ring) + Send + Sync>;

/// Changes of the network come in a row: a network goes, another comes, and it
/// gets its addresses and its routes. They count as one, which is over when it was
/// calm for so long, or after the most.
#[derive(Clone, Copy)]
pub struct Changes {
    first: Instant,
    last: Instant,
}

impl Changes {
    const CALM: Duration = Duration::from_millis(300);
    const MOST: Duration = Duration::from_secs(1);

    /// One more, now.
    pub fn one(all: &mut Option<Changes>) {
        let now = Instant::now();
        all.get_or_insert(Changes { first: now, last: now }).last = now;
    }

    pub fn end(&self) -> Instant {
        (self.last + Self::CALM).min(self.first + Self::MOST)
    }
}

pub struct Link {
    to: Address,
    /// Sends the requests, where this device has no sockets.
    app: Option<Arc<App>>,
    state: Mutex<State>,
    /// Something ended what a connecting thread waits for.
    turns: Condvar,
}

#[derive(Default)]
struct State {
    now: Option<Arc<Wire>>,
    /// Those before it, which bring to an end what they began.
    old: Vec<Arc<Wire>>,
    /// What waits for a connection.
    waiting: Vec<Question>,
    /// Whether a thread connects, and its socket.
    opening: bool,
    dialing: Option<TcpStream>,
    /// Counts the threads that connect: only the last one still does.
    turn: u64,
    /// The network changed while one connected, so another one does once it is calm.
    changes: Option<Changes>,
    /// When the last handshake began.
    last: Option<Instant>,
    /// Counts the cuts: what began before one is over.
    cuts: u64,
    /// The connections that came about.
    opened: u64,
    /// Over the app: whether the server answered the last request.
    answers: bool,
    hears: Vec<Weak<dyn Fn(Ring) + Send + Sync>>,
}

impl Link {
    pub fn new(to: Address, app: Option<Arc<App>>) -> Arc<Link> {
        Arc::new(Link { to, app, state: Mutex::default(), turns: Condvar::new() })
    }

    /// The server answered the app. The first answer after a failure is as good as a new
    /// connection.
    pub fn answers(&self) {
        let hears: Vec<Hears> = {
            let mut s = lock(&self.state);
            if std::mem::replace(&mut s.answers, true) {
                return;
            }
            s.opened = s.opened.wrapping_add(1);
            s.hears.iter().filter_map(Weak::upgrade).collect()
        };
        hears.iter().for_each(|h| h(Ring::Connected));
    }

    /// A request over the app failed.
    pub fn lost(&self) {
        lock(&self.state).answers = false;
    }

    pub fn address(&self) -> &Address {
        &self.to
    }

    /// How many connections there were; over the app, how often the server began to answer.
    pub fn opened(&self) -> u64 {
        lock(&self.state).opened
    }

    /// Calls `hears` with what happens, for as long as it is there.
    pub fn tells(&self, hears: &Hears) {
        let mut s = lock(&self.state);
        s.hears.retain(|h| h.strong_count() > 0);
        s.hears.push(Arc::downgrade(hears));
    }

    /// Whether it is of use to anybody: it has a connection, or gets one.
    fn is_busy(&self) -> bool {
        if let Some(app) = &self.app {
            return app.has(self);
        }
        let s = lock(&self.state);
        s.now.is_some() || !s.old.is_empty() || s.opening
    }

    /// Asks over the connection there is, else over a new one: at once, though not
    /// sooner than a second after the last handshake began.
    pub fn ask(self: &Arc<Self>, mut q: Question) {
        let mut s = lock(&self.state);
        if let Some(app) = &self.app {
            let goes = q.opens || s.answers;
            drop(s);
            return if goes { app.ask(self, q) } else { q.wants.fails(Failure::cut("there is no connection")) };
        }
        let mut why = None;
        if *q.since.get_or_insert(s.cuts) != s.cuts {
            why = Some(Failure::stopped());
        } else if q.tried >= TRIES {
            why = Some(Failure::cut("the server takes no request"));
        } else if let Some(wire) = s.now.clone() {
            match wire.ask(q) {
                Ok(()) => return,
                Err(back) => (q, why) = *back,
            }
        }
        if why.is_none() && !q.opens {
            why = Some(Failure::cut("there is no connection"));
        }
        if let Some(f) = why {
            drop(s);
            return q.wants.fails(f);
        }
        s.waiting.push(q);
        if std::mem::replace(&mut s.opening, true) {
            return;
        }
        self.connects(s);
    }

    /// Has a thread connect, in the place of one that does already.
    fn connects(self: &Arc<Self>, mut s: MutexGuard<'_, State>) {
        s.turn = s.turn.wrapping_add(1);
        let turn = s.turn;
        drop(s);
        let me = self.clone();
        let run = move || me.opens(turn);
        if let Err(e) = std::thread::Builder::new().name("mailbox".into()).spawn(run) {
            self.gives_up(turn, &Failure::unreachable(&format!("no thread: {e}")));
        }
    }

    /// Nothing of what waits gets a connection.
    fn gives_up(&self, turn: u64, f: &Failure) {
        let waiting = {
            let mut s = lock(&self.state);
            if s.turn != turn {
                return;
            }
            (s.opening, s.dialing, s.changes) = (false, None, None);
            std::mem::take(&mut s.waiting)
        };
        waiting.into_iter().for_each(|q| q.wants.fails(f.clone()));
    }

    /// Connects, and then writes for the connection.
    fn opens(self: Arc<Self>, turn: u64) {
        let older = {
            let mut s = lock(&self.state);
            loop {
                if s.turn != turn {
                    return;
                }
                let now = Instant::now();
                let next = s.last.map(|l| l + BETWEEN).max(s.changes.map(|c| c.end()));
                let Some(next) = next.filter(|next| now < *next) else { break };
                s = self.turns.wait_timeout(s, next - now).unwrap_or_else(PoisonError::into_inner).0;
            }
            (s.last, s.changes) = (Some(Instant::now()), None);
            // Whoever watches the line never sees more than two at once.
            let last = s.now.take();
            s.old.extend(last);
            let most = s.old.len().saturating_sub(1);
            s.old.drain(..most).collect::<Vec<_>>()
        };
        older.iter().for_each(|w| w.fails(&Failure::cut("another connection took its place")));
        let dialed = |sock: &TcpStream| {
            let mut s = lock(&self.state);
            if s.turn == turn {
                s.dialing = sock.try_clone().ok();
            } else {
                // Over before the socket was there to be ended.
                let _ = sock.shutdown(Shutdown::Both);
            }
            s.turn == turn
        };
        let wire = match Wire::open(&self.to, &Arc::downgrade(&self), dialed) {
            Ok(wire) => wire,
            Err(f) => return self.gives_up(turn, &f),
        };
        let reader = wire.clone();
        let reads = std::thread::Builder::new().name("mailbox-read".into()).spawn(move || reader.reads());
        if let Err(e) = reads {
            return self.gives_up(turn, &Failure::unreachable(&format!("no thread: {e}")));
        }
        let (waiting, hears) = {
            let mut s = lock(&self.state);
            if s.turn != turn {
                drop(s);
                return wire.fails(&Failure::stopped());
            }
            (s.opening, s.dialing) = (false, None);
            s.opened = s.opened.wrapping_add(1);
            s.now = Some(wire.clone());
            let hears: Vec<Hears> = s.hears.iter().filter_map(Weak::upgrade).collect();
            (std::mem::take(&mut s.waiting), hears)
        };
        waiting.into_iter().for_each(|q| self.ask(q));
        hears.iter().for_each(|h| h(Ring::Connected));
        // From here on the connection lives without the link.
        drop((self, hears));
        wire.writes();
    }

    /// `wire` takes no more: the next request gets another one.
    pub fn closes(&self, wire: &Wire) {
        let mut s = lock(&self.state);
        let last = s.now.take_if(|w| std::ptr::eq(&**w, wire));
        s.old.extend(last);
        if wire.is_over() {
            s.old.retain(|w| !std::ptr::eq(&**w, wire));
        }
    }

    /// The network of this device is another one, or the device slept. What is
    /// connected gives a sign of life or ends. What connects may do so from an
    /// address that is gone, and begins anew.
    pub fn changed(self: &Arc<Self>) {
        let (wires, hears) = {
            let mut s = lock(&self.state);
            let wires: Vec<_> = s.now.iter().chain(&s.old).cloned().collect();
            let hears: Vec<Hears> = s.hears.iter().filter_map(Weak::upgrade).collect();
            if s.opening {
                let waits = s.changes.is_some();
                Changes::one(&mut s.changes);
                if !waits {
                    if let Some(sock) = s.dialing.take() {
                        let _ = sock.shutdown(Shutdown::Both);
                    }
                    self.connects(s);
                }
            }
            (wires, hears)
        };
        wires.iter().for_each(|w| w.doubt());
        hears.iter().for_each(|h| h(Ring::Changed));
        if let Some(app) = &self.app {
            // Nobody can ask the system for a sign of life. What was short has its own end.
            app.cuts(self, &Failure::cut("the network changed"), true);
        }
    }

    /// Ends the connections, and whatever is asked. The next request gets a new one.
    pub fn cut(&self, f: &Failure) {
        if let Some(app) = &self.app {
            self.lost();
            return app.cuts(self, f, false);
        }
        let (waiting, wires) = {
            let mut s = lock(&self.state);
            (s.cuts, s.turn) = (s.cuts.wrapping_add(1), s.turn.wrapping_add(1));
            (s.opening, s.changes) = (false, None);
            if let Some(sock) = s.dialing.take() {
                let _ = sock.shutdown(Shutdown::Both);
            }
            let last = s.now.take();
            s.old.extend(last);
            (std::mem::take(&mut s.waiting), std::mem::take(&mut s.old))
        };
        self.turns.notify_all();
        waiting.into_iter().for_each(|q| q.wants.fails(f.clone()));
        wires.into_iter().for_each(|w| w.fails(f));
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.cut(&Failure::stopped());
    }
}

/// The ways to all servers that this device talks to: whoever asks one of them
/// anything shares its connection. With an [`App`] that one sends the requests.
#[derive(Clone, Default)]
pub struct Links(Arc<Mutex<Vec<Arc<Link>>>>, Option<Arc<App>>);

impl Links {
    pub fn over(app: Arc<App>) -> Links {
        Links(Arc::default(), Some(app))
    }

    pub fn to(&self, at: &Address) -> Arc<Link> {
        let mut all = lock(&self.0);
        if let Some(link) = all.iter().find(|l| l.to == *at) {
            return link.clone();
        }
        all.retain(|l| Arc::strong_count(l) > 1 || l.is_busy());
        let link = Link::new(at.clone(), self.1.clone());
        all.push(link.clone());
        link
    }

    /// The network of this device is another one, or the device slept.
    pub fn changed(&self) {
        let all = lock(&self.0).clone();
        all.iter().for_each(|l| l.changed());
    }

    /// Ends all connections.
    pub fn cut(&self) {
        let all = lock(&self.0).clone();
        all.iter().for_each(|l| l.cut(&Failure::stopped()));
    }
}
