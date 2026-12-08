// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app API's engine inside the app (docs/api.md, "The engine inside the
//! app"): `cbb_engine_open` starts it from an `EngineConfig`, with the host's
//! callbacks (`cbb_host`); `cbb_engine_call` answers a `Request` with a
//! `Response`; events go to the host's event callback as `Event`s. The
//! config's `fake` runs the fake engine; otherwise the engine runs on the
//! core 0.6 (`v06`, feature `member`).

use std::sync::Arc;

use cbb_api::v1 as api;
use cbb_engine::{Dispatcher, Events, Log, error};
use prost::Message;

#[cfg(feature = "member")]
mod v06;

/// Signs a 32-byte SHA-256 digest with ECDSA P-256 with the key whose
/// 65-byte public point is at `key`: the DER signature goes to `sig`
/// (72 bytes of room), its length to `sig_len`; 0 when it signed. The host
/// asks the person first when the key needs it.
pub type SignKeyFn = unsafe extern "C" fn(
    ctx: *mut core::ffi::c_void,
    key: *const u8,
    key_len: usize,
    digest: *const u8,
    sig: *mut u8,
    sig_len: *mut usize,
) -> i32;

/// Gets bytes: an encoded `Event`, or a UTF-8 log line.
pub type BytesFn = unsafe extern "C" fn(ctx: *mut core::ffi::c_void, bytes: *const u8, len: usize);

/// What the app's platform code does for the engine (`cbb_host`). Every
/// callback may be called from any thread, also briefly after
/// `cbb_engine_close`, so `ctx` stays valid for the process.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Host {
    pub ctx: *mut core::ffi::c_void,
    pub sign: Option<SignKeyFn>,
    pub event: Option<BytesFn>,
    pub log: Option<BytesFn>,
    /// Carries an APDU to a YubiKey (`host.card`), as cbb_piv's callback.
    #[cfg(feature = "member")]
    pub transmit: Option<crate::piv::TransmitFn>,
    #[cfg(not(feature = "member"))]
    pub transmit: Option<unsafe extern "C" fn()>,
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
}

fn refused(err: api::Error) -> Vec<u8> {
    api::Response { id: 0, result: Some(api::response::Result::Error(err)) }.encode_to_vec()
}

/// The answer to a call that panicked outside the dispatcher.
pub fn panicked() -> Vec<u8> {
    refused(error::bug("engine/panic", "a panic outside the engine's dispatcher"))
}

impl Engine {
    /// Starts the engine `config` (an encoded `EngineConfig`) asks for; the
    /// answer is a `Response` with `done` or the error.
    pub fn open(config: &[u8], host: Host) -> (Option<Engine>, Vec<u8>) {
        let cfg = match api::EngineConfig::decode(config) {
            Ok(c) => c,
            Err(e) => {
                let err = error::refused("api/decode", "The engine's settings could not be read.");
                return (None, refused(api::Error { details: e.to_string(), ..err }));
            }
        };
        let mode = cbb_engine::error_mode(api::ErrorMode::try_from(cfg.errors).unwrap_or_default());
        match start(&cfg, host) {
            Ok(engine) => {
                let d = Dispatcher::new(engine, mode, host.log());
                let done = api::Response { id: 0, result: Some(api::response::Result::Done(api::Done {})) };
                (Some(Engine { d }), done.encode_to_vec())
            }
            Err(err) => {
                (host.log())(&format!("the engine did not start: {} ({})", err.message, err.details));
                (None, refused(err))
            }
        }
    }

    pub fn call(&self, request: &[u8]) -> Vec<u8> {
        self.d.call_bytes(request)
    }

    pub fn close(&self) {
        self.d.close();
    }
}

/// The engine `cfg` asks for, behind the keeper of the app's state
/// (docs/api.md, "The app's state").
fn start(cfg: &api::EngineConfig, host: Host) -> Result<Arc<dyn cbb_engine::Engine>, api::Error> {
    let engine = engine(cfg, host)?;
    Ok(Arc::new(cbb_engine::state::Stateful::new(engine, host.events(), cbb_engine::state::Timing::default())))
}

fn engine(cfg: &api::EngineConfig, host: Host) -> Result<Arc<dyn cbb_engine::Engine>, api::Error> {
    if let Some(fake) = &cfg.fake {
        let f = cbb_engine::fake::Fake::new(fake, &cfg.name, &cfg.os, host.events())?;
        return Ok(Arc::new(f));
    }
    #[cfg(feature = "member")]
    {
        Ok(Arc::new(v06::V06::open(cfg, host)?))
    }
    #[cfg(not(feature = "member"))]
    {
        Err(error::unavailable("an engine on the core 0.6 in a build without the member"))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::sync::Mutex;

    static EVENTS: Mutex<Vec<Vec<u8>>> = Mutex::new(Vec::new());

    unsafe extern "C" fn keep(_: *mut core::ffi::c_void, b: *const u8, len: usize) {
        // SAFETY: the engine gives len readable bytes.
        let b = unsafe { core::slice::from_raw_parts(b, len) };
        EVENTS.lock().unwrap().push(b.to_vec());
    }

    fn host() -> Host {
        Host { ctx: core::ptr::null_mut(), sign: None, event: Some(keep), log: None, transmit: None }
    }

    fn response(b: &[u8]) -> api::response::Result {
        api::Response::decode(b).unwrap().result.unwrap()
    }

    #[test]
    fn the_fake_runs_through_the_engine_functions() {
        let cfg = api::EngineConfig {
            name: "Pixel".into(),
            os: "android".into(),
            fake: Some(api::engine_config::Fake { scenario: "member".into(), step_ms: 0 }),
            ..Default::default()
        };
        let (e, a) = Engine::open(&cfg.encode_to_vec(), host());
        assert!(matches!(response(&a), api::response::Result::Done(_)));
        let e = e.unwrap();
        let sync = api::request::Op::ClipSync(api::ClipSync { on: false, for_ms: 0 });
        let r =
            e.call(&api::Request { api: cbb_engine::API, id: 3, op: Some(sync), ..Default::default() }.encode_to_vec());
        assert!(matches!(response(&r), api::response::Result::Standing(s) if s.sync_off));
        // The engine's state comes as events of their own too, from another
        // thread: the standing is among the events, not always the last.
        let standing = EVENTS.lock().unwrap().iter().any(|b| {
            matches!(api::Event::decode(b.as_slice()).map(|ev| ev.event), Ok(Some(api::event::Event::ClipStanding(_))))
        });
        e.close();
        assert!(standing, "no standing among the events");
    }

    #[test]
    fn settings_that_do_not_decode_start_nothing() {
        let (e, a) = Engine::open(&[0xff, 0xff], host());
        assert!(e.is_none());
        assert!(matches!(response(&a), api::response::Result::Error(err) if err.code == "api/decode"));
        let cfg = api::EngineConfig {
            fake: Some(api::engine_config::Fake { scenario: "nope".into(), step_ms: 0 }),
            ..Default::default()
        };
        let (e, a) = Engine::open(&cfg.encode_to_vec(), host());
        assert!(e.is_none());
        assert!(matches!(response(&a), api::response::Result::Error(err) if err.code == "engine/scenario"));
    }
}
