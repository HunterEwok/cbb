// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app API's engine inside the app (docs/api.md, "The engine inside the
//! app"): `cbb_engine_open` starts it from an `EngineConfig`, with the host's
//! callbacks (`cbb_host`); `cbb_engine_call` answers a `Request` with a
//! `Response`; events go to the host's event callback as `Event`s. The
//! config's `fake` runs the fake engine.

use std::sync::Arc;

use cbb_api::v1 as api;
use cbb_engine::{Dispatcher, Events, Log, error};
use prost::Message;

use crate::room;

mod chip;
mod host;
mod near;
mod owner;
mod phone;

/// Keeps the keys of the group owner under a key of the system's hardware
/// that serves only after the person confirms: seals the `len` bytes at
/// `bytes`, or with `open` 1 opens what it sealed. The answer goes to `out`
/// (512 bytes of room), its length to `out_len`. 0 when it did; 1 when the
/// person did not confirm; 2 when the system does not have that key any
/// more; else it failed and may work later.
pub type OwnerKeyFn = unsafe extern "C" fn(
    ctx: *mut core::ffi::c_void,
    open: i32,
    bytes: *const u8,
    len: usize,
    out: *mut u8,
    out_len: *mut usize,
) -> i32;

/// Gets bytes: an encoded `Event`, or a UTF-8 log line.
pub type BytesFn = unsafe extern "C" fn(ctx: *mut core::ffi::c_void, bytes: *const u8, len: usize);

/// What the app's platform code does for the engine (`cbb_host`). Every
/// callback may be called from any thread, also briefly after
/// `cbb_engine_close`, so `ctx` stays valid for the process.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Host {
    pub ctx: *mut core::ffi::c_void,
    pub event: Option<BytesFn>,
    pub log: Option<BytesFn>,
    /// Carries an APDU to a YubiKey (`host.card`).
    pub transmit: Option<crate::piv::TransmitFn>,
    /// Seals and opens the keys of the group owner.
    pub owner: Option<OwnerKeyFn>,
    /// The security chip that makes owner keys: all four, or none.
    pub chip_make: Option<chip::ChipMakeFn>,
    pub chip_sign: Option<chip::ChipSignFn>,
    pub chip_cancel: Option<chip::ChipCancelFn>,
    pub chip_keep_only: Option<chip::ChipKeepOnlyFn>,
}

// SAFETY: the host's contract: its callbacks may be called from any thread
// with ctx, which stays valid for the process.
unsafe impl Send for Host {}
// SAFETY: as above.
unsafe impl Sync for Host {}

impl Host {
    fn send_event(&self, e: &api::Event) {
        if let Some(f) = self.event {
            let b = e.encode_to_vec();
            // SAFETY: the host's event callback reads len bytes, on any
            // thread, with its ctx.
            unsafe { f(self.ctx, b.as_ptr(), b.len()) }
        }
    }

    fn send_log(&self, line: &str) {
        if let Some(f) = self.log {
            // SAFETY: as send_event.
            unsafe { f(self.ctx, line.as_ptr(), line.len()) }
        }
    }

    fn events(self) -> Events {
        Arc::new(move |e: api::Event| self.send_event(&e))
    }

    fn log(self) -> Log {
        Arc::new(move |line: &str| self.send_log(line))
    }
}

/// A running engine.
pub struct Engine {
    d: Dispatcher,
    chip: Option<Arc<chip::Chip>>,
}

pub use chip::signed;

fn refused(err: api::Error) -> Vec<u8> {
    api::Response { id: 0, result: Some(api::response::Result::Error(err)) }.encode_to_vec()
}

/// The answer to a call that panicked outside the dispatcher.
pub fn panicked() -> Vec<u8> {
    refused(error::bug("engine/panic", "a panic outside the engine's dispatcher"))
}

/// The answer when the system makes no thread for a call.
fn no_thread(e: &std::io::Error) -> Vec<u8> {
    refused(error::bug("engine/thread", format!("no thread for a call: {e}")))
}

impl Engine {
    /// Starts the engine `config` (an encoded `EngineConfig`) asks for; the
    /// answer is a `Response` with `done` or the error.
    pub fn open(config: &[u8], host: Host) -> (Option<Engine>, Vec<u8>) {
        room::with(|| Engine::start(config, host)).unwrap_or_else(|e| (None, no_thread(&e)))
    }

    fn start(config: &[u8], host: Host) -> (Option<Engine>, Vec<u8>) {
        let cfg = match api::EngineConfig::decode(config) {
            Ok(c) => c,
            Err(e) => {
                let err = error::refused("api/decode", "The engine's settings could not be read.");
                return (None, refused(api::Error { details: e.to_string(), ..err }));
            }
        };
        let mode = cbb_engine::error_mode(api::ErrorMode::try_from(cfg.errors).unwrap_or_default());
        let chip = chip::Chip::of(host).map(Arc::new);
        match start(&cfg, host, chip.clone()) {
            Ok(engine) => {
                let d = Dispatcher::new(engine, mode, host.log());
                let done = api::Response { id: 0, result: Some(api::response::Result::Done(api::Done {})) };
                (Some(Engine { d, chip }), done.encode_to_vec())
            }
            Err(err) => {
                (host.log())(&format!("the engine did not start: {} ({})", err.message, err.details));
                (None, refused(err))
            }
        }
    }

    pub fn call(&self, request: &[u8]) -> Vec<u8> {
        room::with(|| self.d.call_bytes(request)).unwrap_or_else(|e| no_thread(&e))
    }

    pub fn close(&self) {
        let close = || {
            self.d.close();
            if let Some(chip) = &self.chip {
                chip.close();
            }
        };
        // An end cannot be refused: without a thread it takes the caller's.
        if room::with(close).is_err() {
            close();
        }
    }
}

/// The engine `cfg` asks for, behind the keeper of the app's state
/// (docs/api.md, "The app's state").
fn start(
    cfg: &api::EngineConfig,
    host: Host,
    chip: Option<Arc<chip::Chip>>,
) -> Result<Arc<dyn cbb_engine::Engine>, api::Error> {
    let engine = engine(cfg, host, chip)?;
    // On the others the app hears it from the system and says it.
    if cfg.fake.is_none() && matches!(cfg.os.as_str(), "aurora" | "sailfish") {
        let engine = Arc::downgrade(&engine);
        cbb_member::changes::follow(&*host.log(), move || {
            let Some(engine) = engine.upgrade() else { return false };
            let _ = engine.call(api::request::Op::HostNetwork(api::HostNetwork {}));
            true
        });
    }
    Ok(Arc::new(cbb_engine::state::Stateful::new(engine, host.events(), cbb_engine::state::Timing::default())))
}

fn engine(
    cfg: &api::EngineConfig,
    host: Host,
    chip: Option<Arc<chip::Chip>>,
) -> Result<Arc<dyn cbb_engine::Engine>, api::Error> {
    if let Some(fake) = &cfg.fake {
        let f = cbb_engine::fake::Fake::new(fake, &cfg.name, &cfg.os, host.events())?;
        return Ok(Arc::new(f));
    }
    Ok(Arc::new(phone::open(cfg, host, chip)?))
}

#[cfg(test)]
mod tests;
