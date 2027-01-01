// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A phone on the local network (docs/bus.md, "Finding each other"): one
//! thread looks where the phone is and finds the devices of its group there.
//! With the exchange of this phone off it does nothing at all. The port and
//! the announcement are there only while the app is on the screen as well.

use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use cbb_engine::Log;
use cbb_engine::cpb::lan::{Gate, Home, Lan, PORT, plain};
use cbb_member::nearby::{At, Interface, Nearby, of_phone};

/// How often the thread asks the system for its networks and how soon it
/// sees a change, while a person looks at the app and while nobody does.
const LOOK: Duration = Duration::from_secs(3);
const STEP: Duration = Duration::from_millis(250);
const LOOK_UNSEEN: Duration = Duration::from_secs(15);
const STEP_UNSEEN: Duration = Duration::from_secs(1);
/// How long leaving the screen waits for the goodbye to the network: the
/// system may stop the app right after it.
const GOODBYE: Duration = Duration::from_secs(2);

const NOTHING: Duration = Duration::ZERO;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The addresses of this phone where devices of the group may connect to it.
#[derive(Clone, Default)]
pub struct Own(Arc<Mutex<Vec<IpAddr>>>);

/// The connections a phone takes: from its local networks, never from the
/// mobile one or a tunnel.
pub struct OwnNetworks {
    pub own: Own,
    /// The app looks for the devices itself, so nobody looks where it is.
    pub anywhere: bool,
}

impl Gate for OwnNetworks {
    fn takes(&self, local: SocketAddr, remote: SocketAddr) -> bool {
        let at = plain(local.ip());
        self.dials(remote.ip()) && (self.anywhere || at.is_loopback() || lock(&self.own.0).contains(&at))
    }

    fn dials(&self, remote: IpAddr) -> bool {
        Home { cgnat: false }.dials(remote)
    }
}

/// What the phone does on the network.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Does {
    #[default]
    Nothing,
    /// It looks for the others and connects to them.
    Search,
    /// The others find it as well.
    Serve,
}

#[derive(Default)]
struct State {
    screen: bool,
    exchange: bool,
    /// The system said that the phone is on another network.
    moved: bool,
    /// What the thread does by now.
    does: Does,
    over: bool,
}

impl State {
    /// `goes_on`: the system lets the app work while it is not on the screen.
    fn wants(&self, goes_on: bool) -> Does {
        match (self.screen, self.exchange) {
            (true, true) => Does::Serve,
            (false, true) if goes_on => Does::Search,
            _ => Does::Nothing,
        }
    }

    /// Whether the phone keeps its connections and makes new ones.
    fn connects(&self, goes_on: bool) -> bool {
        self.wants(goes_on) != Does::Nothing
    }
}

/// What the thread has of the system.
#[derive(Clone, Copy)]
pub struct System {
    /// Says in which local networks the phone is.
    pub networks: fn() -> Vec<Interface>,
    /// It has mDNS.
    pub mdns: bool,
}

impl System {
    /// The system of this phone. Miri, which the tests run under as well, has
    /// neither networks to ask for nor multicast: a phone there is at home and
    /// only opens its port.
    pub const PHONE: System =
        if cfg!(miri) { System { networks: at_home, mdns: false } } else { System { networks: of_phone, mdns: true } };
}

/// One local network, for where the system tells of none.
fn at_home() -> Vec<Interface> {
    vec![Interface { index: 1, name: "wlan0".into(), prefixes: vec![([192, 168, 1, 5].into(), 24)] }]
}

struct Shared {
    state: Mutex<State>,
    changed: Condvar,
    goes_on: bool,
    own: Own,
    system: System,
}

/// The phone's thread on the network; it ends with this or with the group.
pub struct Near(Arc<Shared>);

impl Near {
    /// Starts it, for an app that is not on the screen yet.
    pub fn start(lan: Lan, own: Own, goes_on: bool, system: System, log: Log) -> std::io::Result<Near> {
        let shared = Arc::new(Shared { state: Mutex::default(), changed: Condvar::new(), goes_on, own, system });
        let me = shared.clone();
        let run = move || me.run(&lan, Nearby::new(lan.clone(), system.mdns, Arc::new(move |l: &str| log(l))));
        std::thread::Builder::new().name("cbb-near".into()).spawn(run)?;
        Ok(Near(shared))
    }

    /// The app came on the screen or left it. Leaving returns once the
    /// network knows. The answer is whether the connections go on.
    pub fn on_screen(&self, on: bool) -> bool {
        let mut s = lock(&self.0.state);
        s.screen = on;
        let connects = s.connects(self.0.goes_on);
        self.0.changed.notify_all();
        if !on {
            let waits = |s: &mut State| s.does != s.wants(self.0.goes_on) && !s.over;
            drop(self.0.changed.wait_timeout_while(s, GOODBYE, waits));
        }
        connects
    }

    /// The exchange of this phone is on, or off. The answer is whether the
    /// connections go on.
    pub fn exchanges(&self, on: bool) -> bool {
        let mut s = lock(&self.0.state);
        s.exchange = on;
        self.0.changed.notify_all();
        s.connects(self.0.goes_on)
    }

    /// The phone is on another network: the thread looks where at its next step.
    pub fn moved(&self) {
        lock(&self.0.state).moved = true;
    }
}

impl Drop for Near {
    fn drop(&mut self) {
        lock(&self.0.state).over = true;
        self.0.changed.notify_all();
    }
}

impl Shared {
    fn run(&self, lan: &Lan, mut nearby: Nearby) {
        let mut at = Vec::new();
        let mut looked: Option<Instant> = None;
        let mut before = Does::Nothing;
        while let Some((does, screen)) = self.next(before).filter(|_| !lan.is_over()) {
            let (look, step) = match does {
                Does::Nothing => (NOTHING, NOTHING),
                _ if screen => (LOOK, STEP),
                _ => (LOOK_UNSEEN, STEP_UNSEEN),
            };
            let moved = std::mem::take(&mut lock(&self.state).moved);
            if does == Does::Nothing {
                at.clear();
                looked = None;
            } else if moved || does != before || looked.is_none_or(|t| t.elapsed() >= look) {
                at = (self.system.networks)();
                looked = Some(Instant::now());
            }
            *lock(&self.own.0) = at.iter().flat_map(|f| f.prefixes.iter().map(|(ip, _)| *ip)).collect();
            let serves = if does == Does::Serve { at.clone() } else { Vec::new() };
            nearby.be(At { looks: at.clone(), serves, port: Some(PORT) });
            self.does(does);
            before = does;
            if does != Does::Nothing {
                nearby.step(step);
            }
        }
        nearby.be(At::default());
        lock(&self.state).over = true;
        self.changed.notify_all();
    }

    /// What there is to do now, and whether the app is on the screen; waits
    /// while there is nothing. None at the end.
    fn next(&self, before: Does) -> Option<(Does, bool)> {
        let mut s = lock(&self.state);
        while before == Does::Nothing && s.wants(self.goes_on) == Does::Nothing && !s.over {
            s = self.changed.wait(s).unwrap_or_else(PoisonError::into_inner);
        }
        (!s.over).then(|| (s.wants(self.goes_on), s.screen))
    }

    fn does(&self, does: Does) {
        let mut s = lock(&self.state);
        if s.does != does {
            s.does = does;
            self.changed.notify_all();
        }
    }
}

#[cfg(test)]
mod tests;
