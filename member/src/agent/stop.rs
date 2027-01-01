// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The end of a piece of the agent's work, which whoever waits hears at
//! once: the whole agent's, a connection's to the service, or a copy's that
//! a newer one replaced. Stopping one stops those made from it.

use std::io::Read;
use std::os::fd::IntoRawFd;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Weak};
use std::time::{Duration, Instant};

use crate::error::{Context, Result};

type Hook = Box<dyn FnOnce() + Send>;

#[derive(Default)]
struct State {
    stopped: bool,
    next: u64,
    hooks: Vec<(u64, Hook)>,
}

#[derive(Default)]
struct Inner {
    state: Mutex<State>,
    told: Condvar,
    /// The hook at the one this was made from, gone with this one.
    _from: Option<Hooked>,
}

impl Inner {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn stop(&self) {
        let hooks = {
            let mut s = self.lock();
            s.stopped = true;
            std::mem::take(&mut s.hooks)
        };
        self.told.notify_all();
        for (_, f) in hooks {
            f();
        }
    }
}

/// See the module.
#[derive(Clone, Default)]
pub struct Stop(Arc<Inner>);

/// What on_stop registered; it is forgotten when this goes.
pub struct Hooked {
    of: Weak<Inner>,
    id: u64,
}

impl Drop for Hooked {
    fn drop(&mut self) {
        if let Some(s) = self.of.upgrade() {
            s.lock().hooks.retain(|(id, _)| *id != self.id);
        }
    }
}

impl Stop {
    pub fn new() -> Stop {
        Stop::default()
    }

    /// One that stops with this one, and can stop before it.
    pub fn child(&self) -> Stop {
        let inner = Arc::new_cyclic(|me: &Weak<Inner>| {
            let me = me.clone();
            let from = self.on_stop(move || {
                if let Some(s) = me.upgrade() {
                    s.stop();
                }
            });
            Inner { _from: Some(from), ..Default::default() }
        });
        let child = Stop(inner);
        // The parent may have stopped before the child was there to hear it.
        if self.stopped() {
            child.stop();
        }
        child
    }

    /// Whether other is this one.
    pub fn same(&self, other: &Stop) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    pub fn stop(&self) {
        self.0.stop();
    }

    pub fn stopped(&self) -> bool {
        self.0.lock().stopped
    }

    /// Waits for d, or until the stop; whether it stopped.
    pub fn wait(&self, d: Duration) -> bool {
        let until = Instant::now() + d;
        let mut s = self.0.lock();
        while !s.stopped {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            s = self.0.told.wait_timeout(s, left).unwrap_or_else(|e| e.into_inner()).0;
        }
        true
    }

    /// Runs f at the stop, at once when it has come already, unless what it
    /// returns is dropped before.
    pub fn on_stop(&self, f: impl FnOnce() + Send + 'static) -> Hooked {
        let mut s = self.0.lock();
        s.next += 1;
        let hooked = Hooked { of: Arc::downgrade(&self.0), id: s.next };
        if s.stopped {
            drop(s);
            f();
        } else {
            s.hooks.push((hooked.id, Box::new(f)));
        }
        hooked
    }

    /// Ends the connection c at the stop, which ends a read or a write that
    /// waits on it.
    pub fn closes(&self, c: &UnixStream) -> std::io::Result<Hooked> {
        let c = c.try_clone()?;
        Ok(self.on_stop(move || {
            let _ = c.shutdown(std::net::Shutdown::Both);
        }))
    }
}

/// The write end of the pipe that on_signal tells.
static TOLD: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);

extern "C" fn on_signal(_: libc::c_int) {
    // SAFETY: write is safe in a signal handler; the descriptor lives as long
    // as the process.
    unsafe { libc::write(TOLD.load(std::sync::atomic::Ordering::SeqCst), [0u8].as_ptr().cast(), 1) };
}

/// A stop that comes with SIGTERM, SIGINT or SIGHUP, so that the process
/// ends its work first.
pub fn at_signals() -> Result<Stop> {
    let (mut told, tell) = std::io::pipe().context("cannot make a pipe")?;
    TOLD.store(tell.into_raw_fd(), std::sync::atomic::Ordering::SeqCst);
    for s in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
        // SAFETY: the handler only writes to a pipe.
        unsafe { libc::signal(s, on_signal as *const () as libc::sighandler_t) };
    }
    let stop = Stop::new();
    let at = stop.clone();
    std::thread::spawn(move || {
        let _ = told.read(&mut [0]);
        at.stop();
    });
    Ok(stop)
}
