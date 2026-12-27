// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The way to one server (docs/mailbox-client.md, "One connection"): whoever asks
//! something of it, asks here, and all of it goes over one connection. A second
//! one is there only while the first, which takes nothing new, comes to its end.

use std::net::{Shutdown, TcpStream};
use std::sync::{Arc, Condvar, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant};

use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::answer::Failure;

use super::wire::{Question, Wire};
use crate::cpb::lock;

/// From the beginning of one handshake to that of the next.
const BETWEEN: Duration = Duration::from_secs(1);
/// A request that so many connections did not take goes to no other.
const TRIES: u8 = 2;

/// Whoever wants to hear of a new connection.
pub type Hears = Arc<dyn Fn() + Send + Sync>;

pub struct Link {
    to: Address,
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
    /// When the last handshake began.
    last: Option<Instant>,
    /// Counts the cuts: what began before one is over.
    cuts: u64,
    /// The connections that came about.
    opened: u64,
    hears: Vec<Weak<dyn Fn() + Send + Sync>>,
}

impl Link {
    pub fn new(to: Address) -> Arc<Link> {
        Arc::new(Link { to, state: Mutex::default(), turns: Condvar::new() })
    }

    pub fn address(&self) -> &Address {
        &self.to
    }

    /// How many connections there were.
    pub fn opened(&self) -> u64 {
        lock(&self.state).opened
    }

    /// Calls `hears` whenever a connection came about, for as long as it is there.
    pub fn tells(&self, hears: &Hears) {
        let mut s = lock(&self.state);
        s.hears.retain(|h| h.strong_count() > 0);
        s.hears.push(Arc::downgrade(hears));
    }

    /// Whether it is of use to anybody: it has a connection, or gets one.
    fn is_busy(&self) -> bool {
        let s = lock(&self.state);
        s.now.is_some() || !s.old.is_empty() || s.opening
    }

    /// Asks over the connection there is, else over a new one: at once, though not
    /// sooner than a second after the last handshake began.
    pub fn ask(self: &Arc<Self>, mut q: Question) {
        let mut s = lock(&self.state);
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
        let cuts = s.cuts;
        drop(s);
        let me = self.clone();
        let run = move || me.opens(cuts);
        if let Err(e) = std::thread::Builder::new().name("mailbox".into()).spawn(run) {
            self.gives_up(cuts, &Failure::unreachable(&format!("no thread: {e}")));
        }
    }

    /// Nothing of what waits gets a connection.
    fn gives_up(&self, cuts: u64, f: &Failure) {
        let waiting = {
            let mut s = lock(&self.state);
            if s.cuts != cuts {
                return;
            }
            (s.opening, s.dialing) = (false, None);
            std::mem::take(&mut s.waiting)
        };
        waiting.into_iter().for_each(|q| q.wants.fails(f.clone()));
    }

    /// Connects, and then writes for the connection.
    fn opens(self: Arc<Self>, cuts: u64) {
        let older = {
            let mut s = lock(&self.state);
            loop {
                if s.cuts != cuts {
                    return;
                }
                let now = Instant::now();
                let Some(next) = s.last.map(|l| l + BETWEEN).filter(|next| now < *next) else { break };
                s = self.turns.wait_timeout(s, next - now).unwrap_or_else(PoisonError::into_inner).0;
            }
            s.last = Some(Instant::now());
            // Whoever watches the line never sees more than two at once.
            let last = s.now.take();
            s.old.extend(last);
            let most = s.old.len().saturating_sub(1);
            s.old.drain(..most).collect::<Vec<_>>()
        };
        older.iter().for_each(|w| w.fails(&Failure::cut("another connection took its place")));
        let dialed = |sock: &TcpStream| {
            let mut s = lock(&self.state);
            if s.cuts == cuts {
                s.dialing = sock.try_clone().ok();
            } else {
                // Cut before the socket was there to be ended.
                let _ = sock.shutdown(Shutdown::Both);
            }
        };
        let wire = match Wire::open(&self.to, Arc::downgrade(&self), dialed) {
            Ok(wire) => wire,
            Err(f) => return self.gives_up(cuts, &f),
        };
        let reader = wire.clone();
        let reads = std::thread::Builder::new().name("mailbox-read".into()).spawn(move || reader.reads());
        if let Err(e) = reads {
            return self.gives_up(cuts, &Failure::unreachable(&format!("no thread: {e}")));
        }
        let (waiting, hears) = {
            let mut s = lock(&self.state);
            if s.cuts != cuts {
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
        hears.iter().for_each(|h| h());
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

    /// Looks whether the connection is alive: the network changed.
    pub fn check(&self) {
        let now = lock(&self.state).now.clone();
        now.iter().for_each(|w| w.check());
    }

    /// Ends the connections, and whatever is asked. The next request gets a new one.
    pub fn cut(&self, f: &Failure) {
        let (waiting, wires) = {
            let mut s = lock(&self.state);
            s.cuts = s.cuts.wrapping_add(1);
            s.opening = false;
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
/// anything shares its connection.
#[derive(Clone, Default)]
pub struct Links(Arc<Mutex<Vec<Arc<Link>>>>);

impl Links {
    pub fn to(&self, at: &Address) -> Arc<Link> {
        let mut all = lock(&self.0);
        if let Some(link) = all.iter().find(|l| l.to == *at) {
            return link.clone();
        }
        all.retain(|l| Arc::strong_count(l) > 1 || l.is_busy());
        let link = Link::new(at.clone());
        all.push(link.clone());
        link
    }

    /// Ends all connections.
    pub fn cut(&self) {
        let all = lock(&self.0).clone();
        all.iter().for_each(|l| l.cut(&Failure::stopped()));
    }
}
