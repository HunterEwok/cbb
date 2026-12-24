// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The engine through the engine's functions, as an app opens and asks it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::sync::Mutex;

use super::*;

static EVENTS: Mutex<Vec<Vec<u8>>> = Mutex::new(Vec::new());

unsafe extern "C" fn keep(_: *mut core::ffi::c_void, b: *const u8, len: usize) {
    // SAFETY: the engine gives len readable bytes.
    let b = unsafe { core::slice::from_raw_parts(b, len) };
    EVENTS.lock().unwrap().push(b.to_vec());
}

fn host() -> Host {
    Host { ctx: core::ptr::null_mut(), sign: None, event: Some(keep), log: None, transmit: None, owner: None }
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
    let r = e.call(&api::Request { api: cbb_engine::API, id: 3, op: Some(sync), ..Default::default() }.encode_to_vec());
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
