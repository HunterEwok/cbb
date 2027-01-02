// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The engine of the core in this process (docs/api.md, "The engine inside
//! the app"). It works while the app runs.

use std::ffi::c_void;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use cbb_desk::api::{EngineConfig, Event, Response, error::Kind, response::Result as R};
use cbb_desk::engine::{Engine, Failure, Says};
use cbb_desk::{Later, api, aside};
use cbb_ffi::engine::{Engine as Inner, Host};
use prost::Message;
use zeroize::Zeroizing;

use super::card::Yubikey;

/// What the engine opens with, read anew at each try: the key store may answer later.
pub type Config = Box<dyn Fn() -> EngineConfig + Send + Sync>;
pub type Logs = Box<dyn Fn(&str) + Send + Sync>;
const MOST_PAUSE: Duration = Duration::from_secs(300);

type Hears = Arc<dyn Fn(Says) + Send + Sync>;

pub struct Core(Arc<Shared>);

struct Shared {
    config: Config,
    log: Logs,
    /// Before the second try to open the engine, as while the key store does not answer; each one waits longer.
    pause: Duration,
    state: Mutex<State>,
    changed: Condvar,
    card: Yubikey,
}

#[derive(Default)]
struct State {
    engine: Option<Arc<Inner>>,
    over: bool,
    says: Option<Hears>,
    /// The events that came before anybody heard that the engine is there.
    early: Vec<Event>,
}

impl Core {
    pub fn new(config: Config, log: Logs) -> Core {
        Core::pausing(config, log, Duration::from_secs(5))
    }

    pub fn pausing(config: Config, log: Logs, pause: Duration) -> Core {
        let (state, changed, card) = (Mutex::default(), Condvar::new(), Yubikey::default());
        Core(Arc::new(Shared { config, log, pause, state, changed, card }))
    }
}

impl Engine for Core {
    fn call(&self, mut request: api::Request) -> Later<Result<Response, Failure>> {
        let shared = self.0.clone();
        request.api = cbb_desk::engine::API;
        // An operation may wait for the network or the person, so it has a thread of its own.
        aside(move || shared.call(&request))
    }

    fn start(&self, says: Box<dyn Fn(Says) + Send + Sync>) {
        let (shared, says) = (self.0.clone(), Hears::from(says));
        std::thread::spawn(move || shared.open(&says));
    }
}

impl Drop for Core {
    fn drop(&mut self) {
        let engine = {
            let mut state = self.0.state();
            (state.over, state.says) = (true, None);
            state.engine.take()
        };
        self.0.changed.notify_all();
        if let Some(engine) = engine {
            engine.close();
        }
    }
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn open(self: &Arc<Self>, says: &Hears) {
        // The core may call until the process ends, also after the engine closed, so this one never goes.
        let ctx = Arc::into_raw(self.clone()).cast::<c_void>().cast_mut();
        let host =
            Host { ctx, event: Some(on_event), log: Some(on_log), transmit: Some(on_transmit), ..Host::default() };
        let mut pause = self.pause;
        loop {
            let config = Zeroizing::new((self.config)().encode_to_vec());
            let (engine, answer) = Inner::open(&config, host);
            let Some(engine) = engine else {
                let why = match read(&answer) {
                    Ok(_) => Failure::other_answer("the engine did not open and said nothing"),
                    Err(why) => why,
                };
                says(Says::Gone(Some(why)));
                let waits = |s: &mut State| !s.over;
                let (state, _) =
                    self.changed.wait_timeout_while(self.state(), pause, waits).unwrap_or_else(PoisonError::into_inner);
                if state.over {
                    return;
                }
                pause = (pause * 2).min(MOST_PAUSE);
                continue;
            };
            let mut state = self.state();
            if state.over {
                drop(state);
                engine.close();
                return;
            }
            state.engine = Some(Arc::new(engine));
            says(Says::Back);
            for event in std::mem::take(&mut state.early) {
                says(Says::Came(Box::new(event)));
            }
            state.says = Some(says.clone());
            drop(state);
            self.changed.notify_all();
            return;
        }
    }

    fn call(&self, request: &api::Request) -> Result<Response, Failure> {
        let waits = |s: &mut State| s.engine.is_none() && !s.over;
        let state = self.changed.wait_while(self.state(), waits).unwrap_or_else(PoisonError::into_inner);
        let Some(engine) = state.engine.clone() else { return Err(Failure::other_answer("the engine is closed")) };
        drop(state);
        // It may have a PIN or a key.
        read(&engine.call(&Zeroizing::new(request.encode_to_vec())))
    }

    fn came(&self, event: Event) {
        let mut state = self.state();
        match state.says.clone() {
            Some(says) => says(Says::Came(Box::new(event))),
            None if !state.over => state.early.push(event),
            None => {}
        }
    }
}

fn read(bytes: &[u8]) -> Result<Response, Failure> {
    let answer = Response::decode(bytes)
        .map_err(|e| Failure::new("engine/answer", Kind::Bug, "The core's bytes do not read.", e.to_string()))?;
    match answer.result {
        Some(R::Error(e)) if e.code == "owner/declined" => Err(Failure::Cancelled),
        Some(R::Error(e)) => Err(Failure::Engine(e)),
        _ => Ok(answer),
    }
}

// MARK: What the core calls, on any thread

/// SAFETY: `ctx` is the `Shared` that [`Shared::open`] gave and that never goes.
unsafe fn shared<'a>(ctx: *mut c_void) -> &'a Shared {
    // SAFETY: as the caller says.
    unsafe { &*ctx.cast_const().cast::<Shared>() }
}

/// SAFETY: `len` bytes are at `bytes` for the time of the call.
unsafe fn given<'a>(bytes: *const u8, len: usize) -> &'a [u8] {
    // SAFETY: as the caller says; no bytes may come as null.
    if len == 0 { &[] } else { unsafe { std::slice::from_raw_parts(bytes, len) } }
}

unsafe extern "C" fn on_event(ctx: *mut c_void, bytes: *const u8, len: usize) {
    // SAFETY: the contract of `cbb_host`.
    let (shared, bytes) = unsafe { (shared(ctx), given(bytes, len)) };
    match Event::decode(bytes) {
        Ok(event) => shared.came(event),
        Err(e) => (shared.log)(&format!("an event of the engine does not read: {e}")),
    }
}

unsafe extern "C" fn on_log(ctx: *mut c_void, bytes: *const u8, len: usize) {
    // SAFETY: the contract of `cbb_host`.
    let (shared, bytes) = unsafe { (shared(ctx), given(bytes, len)) };
    (shared.log)(&String::from_utf8_lossy(bytes));
}

unsafe extern "C" fn on_transmit(
    ctx: *mut c_void,
    apdu: *const u8,
    len: usize,
    out: *mut u8,
    room: usize,
    out_len: *mut usize,
) -> i32 {
    // SAFETY: the contract of `cbb_host`.
    let (shared, apdu) = unsafe { (shared(ctx), given(apdu, len)) };
    let answer = match shared.card.transmit(apdu) {
        Ok(answer) if answer.len() <= room => answer,
        Ok(answer) => {
            (shared.log)(&format!("the YubiKey: an answer of {} bytes", answer.len()));
            return 1;
        }
        Err(e) => {
            (shared.log)(&format!("the YubiKey: {e}"));
            return 1;
        }
    };
    // SAFETY: the core gives `room` bytes at `out`, and a place for the length.
    unsafe {
        std::ptr::copy_nonoverlapping(answer.as_ptr(), out, answer.len());
        *out_len = answer.len();
    }
    0
}

#[cfg(test)]
mod tests;
